//! Rede: Wi-Fi, conexões salvas (VPN, hotspot, celular) no NetworkManager,
//! o modem no ModemManager e o uso de dados por interface em
//! `/sys/class/net`.

use std::collections::HashMap;

use serde::Serialize;
use zbus::{Connection, OwnedObjectPath, Variant};

use super::dbus::{failure, managed, prop, proxy, root_path, ConnectionSettings, Properties, NM, NM_PATH, NM_SETTINGS_PATH};
use super::format::format_bytes;

// ---------------------------------------------------------------------------
// Uso de dados

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum IfaceKind {
    Cellular,
    Wifi,
    Ethernet,
}

impl IfaceKind {
    pub fn label(self) -> &'static str {
        match self {
            IfaceKind::Cellular => "Celular",
            IfaceKind::Wifi => "Wi-Fi",
            IfaceKind::Ethernet => "Ethernet",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct DataUsage {
    pub name: String,
    pub bytes: u64,
    pub label: String,
}

const DEVTYPES: [(&str, IfaceKind); 2] = [("wlan", IfaceKind::Wifi), ("wwan", IfaceKind::Cellular)];

const NAME_PREFIXES: [(&str, IfaceKind); 6] = [
    ("wl", IfaceKind::Wifi),
    ("rmnet", IfaceKind::Cellular),
    ("wwan", IfaceKind::Cellular),
    ("ccmni", IfaceKind::Cellular),
    ("en", IfaceKind::Ethernet),
    ("eth", IfaceKind::Ethernet),
];

/// Que tipo de rede é a interface, pelo `DEVTYPE` do uevent ou pelo nome.
/// Loopback, pontes, túneis e afins ficam de fora (None).
pub fn iface_kind(name: &str, uevent: &str) -> Option<IfaceKind> {
    let devtype = uevent.lines().find_map(|l| l.trim().strip_prefix("DEVTYPE="));
    if let Some(devtype) = devtype {
        return DEVTYPES.iter().find(|(t, _)| *t == devtype).map(|(_, k)| *k);
    }
    NAME_PREFIXES.iter().find(|(p, _)| name.starts_with(p)).map(|(_, k)| *k)
}

/// Soma por tipo, na ordem do telefone: celular, Wi-Fi, Ethernet.
pub fn sum_usage(entries: &[(IfaceKind, u64)]) -> Vec<DataUsage> {
    let mut totals: std::collections::BTreeMap<IfaceKind, u64> = std::collections::BTreeMap::new();
    for (kind, bytes) in entries {
        *totals.entry(*kind).or_default() += bytes;
    }
    totals
        .into_iter()
        .map(|(kind, bytes)| DataUsage { name: kind.label().to_string(), bytes, label: format_bytes(bytes) })
        .collect()
}

// ---------------------------------------------------------------------------
// Conexões do NetworkManager

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnKind {
    Wifi,
    Hotspot,
    Vpn,
    Cellular,
    Other,
}

/// O tipo da conexão salva (`connection.type` e `802-11-wireless.mode`).
pub fn connection_kind(conn_type: &str, wifi_mode: Option<&str>) -> ConnKind {
    match (conn_type, wifi_mode) {
        ("802-11-wireless", Some("ap")) => ConnKind::Hotspot,
        ("802-11-wireless", _) => ConnKind::Wifi,
        ("vpn" | "wireguard", _) => ConnKind::Vpn,
        ("gsm" | "cdma", _) => ConnKind::Cellular,
        _ => ConnKind::Other,
    }
}

/// Argumentos do `nmcli` que liga o hotspot. Sem nome ou senha, o
/// NetworkManager escolhe.
pub fn hotspot_args(ssid: &str, password: &str) -> Vec<String> {
    let optional = [("ssid", ssid), ("password", password)];
    ["device", "wifi", "hotspot"]
        .into_iter()
        .map(String::from)
        .chain(optional.into_iter().filter(|(_, v)| !v.is_empty()).flat_map(|(k, v)| [k.to_string(), v.to_string()]))
        .collect()
}

/// Vazia (o sistema escolhe) ou de 8 a 63 caracteres, como pede o WPA2.
pub fn is_valid_hotspot_password(password: &str) -> bool {
    password.is_empty() || (8..=63).contains(&password.chars().count())
}

/// Argumentos do `nmcli` que permitem ou não o roaming numa conexão celular.
pub fn roaming_args(uuid: &str, allow: bool) -> Vec<String> {
    let home_only = if allow { "no" } else { "yes" };
    ["connection", "modify", uuid, "gsm.home-only", home_only].map(String::from).to_vec()
}

/// Endereços IPv4 da saída de `ip -4 -o addr show scope global`.
pub fn parse_ipv4_addresses(output: &str) -> Vec<String> {
    output
        .lines()
        .filter_map(|l| {
            let mut words = l.split_whitespace().skip_while(|w| *w != "inet");
            words.nth(1)
        })
        .filter_map(|cidr| cidr.split('/').next())
        .map(String::from)
        .collect()
}

// ---------------------------------------------------------------------------
// Modem (ModemManager)

/// Bits de `MMModemMode`.
pub const MODE_2G: u32 = 1 << 1;
pub const MODE_3G: u32 = 1 << 2;
pub const MODE_4G: u32 = 1 << 3;
pub const MODE_5G: u32 = 1 << 4;

/// Do bit mais alto para o mais baixo.
const GENERATIONS: [(u32, u8); 4] = [(MODE_5G, 5), (MODE_4G, 4), (MODE_3G, 3), (MODE_2G, 2)];

/// A geração mais alta (2 a 5) que a máscara permite.
pub fn highest_generation(mask: u32) -> Option<u8> {
    GENERATIONS.iter().find(|(bit, _)| mask & bit != 0).map(|(_, g)| *g)
}

fn generation_bit(generation: u8) -> u32 {
    GENERATIONS.iter().find(|(_, g)| *g == generation).map_or(0, |(bit, _)| *bit)
}

/// As gerações que dá para escolher como "mais alta", da maior para a menor.
pub fn generations(supported: &[(u32, u32)]) -> Vec<u8> {
    let mut list: Vec<u8> = supported.iter().filter_map(|(allowed, _)| highest_generation(*allowed)).collect();
    list.sort_unstable_by(|a, b| b.cmp(a));
    list.dedup();
    list
}

/// A combinação suportada (permitidos, preferido) para usar até `generation`:
/// a que permite mais gerações, preferindo a própria `generation`.
pub fn pick_modes(supported: &[(u32, u32)], generation: u8) -> Option<(u32, u32)> {
    let preferred_bit = generation_bit(generation);
    supported
        .iter()
        .filter(|(allowed, _)| highest_generation(*allowed) == Some(generation))
        .max_by_key(|(allowed, preferred)| (allowed.count_ones(), *preferred == preferred_bit))
        .copied()
}

/// Situação do modem para mostrar na tela (`MMModemState` e
/// `MMModemStateFailedReason`).
pub fn modem_status(state: i32, failed_reason: u32) -> &'static str {
    const SIM_MISSING: u32 = 2;
    match state {
        -1 if failed_reason == SIM_MISSING => "Sem SIM",
        0 | 1 => "Iniciando",
        2 => "SIM bloqueado",
        3 | 4 => "Desligado",
        5 => "Ligando",
        6 => "Sem serviço",
        7 => "Procurando rede",
        8..=11 => "Conectado",
        _ => "Não disponível",
    }
}

// ---------------------------------------------------------------------------
// Leitura do sistema

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct WifiNetwork {
    pub ssid: String,
    pub strength: u8,
    pub secured: bool,
    pub active: bool,
    pub saved: bool,
    /// AccessPoint object path, used to connect.
    pub path: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct VpnConnection {
    pub name: String,
    pub uuid: String,
    pub active: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Hotspot {
    /// Há Wi-Fi para compartilhar.
    pub available: bool,
    pub active: bool,
    pub ssid: String,
    /// Só depois de `Command::LoadHotspotPassword`.
    pub password: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Cellular {
    pub available: bool,
    pub status: String,
    pub operator: String,
    pub number: String,
    /// Há uma conexão de dados móveis salva (o roaming é dela).
    pub has_connection: bool,
    pub roaming_allowed: bool,
    /// Geração mais alta permitida agora (2 a 5), 0 se o modem não diz.
    pub generation: u8,
    pub generations: Vec<u8>,
}

/// Uma conexão salva no NetworkManager, só com o que as páginas usam.
#[derive(Debug, Clone)]
pub struct SavedConnection {
    pub path: OwnedObjectPath,
    pub name: String,
    pub uuid: String,
    pub kind: ConnKind,
    pub ssid: Vec<u8>,
    pub home_only: bool,
}

/// Conexão ativa: uuid e o objeto `Connection.Active`.
pub type ActiveConnection = (String, OwnedObjectPath);

fn parse_saved(path: OwnedObjectPath, cfg: &ConnectionSettings) -> Option<SavedConnection> {
    let conn = cfg.get("connection")?;
    let wifi = cfg.get("802-11-wireless");
    let mode: Option<String> = wifi.and_then(|w| prop(w, "mode"));
    let conn_type: String = prop(conn, "type")?;
    Some(SavedConnection {
        path,
        name: prop(conn, "id").unwrap_or_default(),
        uuid: prop(conn, "uuid").unwrap_or_default(),
        kind: connection_kind(&conn_type, mode.as_deref()),
        ssid: wifi.and_then(|w| prop(w, "ssid")).unwrap_or_default(),
        home_only: cfg.get("gsm").and_then(|g| prop(g, "home-only")).unwrap_or(false),
    })
}

pub async fn read_saved(c: &Connection) -> Vec<SavedConnection> {
    let Ok(settings) = proxy(c, NM, NM_SETTINGS_PATH, "org.freedesktop.NetworkManager.Settings").await else {
        return vec![];
    };
    let paths: Vec<OwnedObjectPath> = settings.call("ListConnections", &()).await.unwrap_or_default();
    let mut out = Vec::new();
    for path in paths {
        let Ok(p) = proxy(c, NM, path.as_str(), "org.freedesktop.NetworkManager.Settings.Connection").await else { continue };
        let Ok(cfg) = p.call::<_, _, ConnectionSettings>("GetSettings", &()).await else { continue };
        out.extend(parse_saved(path, &cfg));
    }
    out
}

pub async fn read_active(c: &Connection) -> Vec<ActiveConnection> {
    let Ok(nm) = proxy(c, NM, NM_PATH, NM).await else { return vec![] };
    let paths: Vec<OwnedObjectPath> = nm.get_property("ActiveConnections").await.unwrap_or_default();
    let mut out = Vec::new();
    for path in paths {
        let Ok(a) = proxy(c, NM, path.as_str(), "org.freedesktop.NetworkManager.Connection.Active").await else { continue };
        let Ok(uuid) = a.get_property::<String>("Uuid").await else { continue };
        out.push((uuid, path));
    }
    out
}

fn is_active(active: &[ActiveConnection], uuid: &str) -> bool {
    active.iter().any(|(u, _)| u == uuid)
}

pub fn build_vpns(saved: &[SavedConnection], active: &[ActiveConnection]) -> Vec<VpnConnection> {
    let mut list: Vec<VpnConnection> = saved
        .iter()
        .filter(|s| s.kind == ConnKind::Vpn)
        .map(|s| VpnConnection { name: s.name.clone(), uuid: s.uuid.clone(), active: is_active(active, &s.uuid) })
        .collect();
    list.sort_by_key(|v| v.name.to_lowercase());
    list
}

pub fn find_hotspot(saved: &[SavedConnection]) -> Option<&SavedConnection> {
    saved.iter().find(|s| s.kind == ConnKind::Hotspot)
}

pub fn build_hotspot(saved: &[SavedConnection], active: &[ActiveConnection], has_wifi: bool, password: &str) -> Hotspot {
    let conn = find_hotspot(saved);
    Hotspot {
        available: has_wifi,
        active: conn.is_some_and(|h| is_active(active, &h.uuid)),
        ssid: conn.map(|h| String::from_utf8_lossy(&h.ssid).into_owned()).unwrap_or_default(),
        password: password.to_string(),
    }
}

pub async fn wifi_device(c: &Connection) -> Option<OwnedObjectPath> {
    let nm = proxy(c, NM, NM_PATH, NM).await.ok()?;
    let devices: Vec<OwnedObjectPath> = nm.get_property("Devices").await.ok()?;
    for dev in devices {
        let Ok(d) = proxy(c, NM, dev.as_str(), "org.freedesktop.NetworkManager.Device").await else { continue };
        if d.get_property::<u32>("DeviceType").await.unwrap_or(0) == 2 {
            return Some(dev);
        }
    }
    None
}

pub async fn read_networks(c: &Connection, dev: &str, saved: &[SavedConnection]) -> Vec<WifiNetwork> {
    let Ok(w) = proxy(c, NM, dev, "org.freedesktop.NetworkManager.Device.Wireless").await else { return vec![] };
    let Ok(active) = w.get_property::<OwnedObjectPath>("ActiveAccessPoint").await else { return vec![] };
    let aps: Vec<OwnedObjectPath> = w.call("GetAllAccessPoints", &()).await.unwrap_or_default();
    let saved_ssids: Vec<&[u8]> = saved.iter().filter(|s| s.kind == ConnKind::Wifi).map(|s| s.ssid.as_slice()).collect();

    let mut by_ssid: HashMap<String, WifiNetwork> = HashMap::new();
    for ap in aps {
        let Ok(a) = proxy(c, NM, ap.as_str(), "org.freedesktop.NetworkManager.AccessPoint").await else { continue };
        let raw: Vec<u8> = a.get_property("Ssid").await.unwrap_or_default();
        if raw.is_empty() {
            continue; // rede oculta
        }
        let ssid = String::from_utf8_lossy(&raw).into_owned();
        let flags: u32 = a.get_property("Flags").await.unwrap_or(0);
        let wpa: u32 = a.get_property("WpaFlags").await.unwrap_or(0);
        let rsn: u32 = a.get_property("RsnFlags").await.unwrap_or(0);
        let net = WifiNetwork {
            secured: flags & 1 != 0 || wpa != 0 || rsn != 0,
            active: ap.as_str() == active.as_str(),
            saved: saved_ssids.contains(&raw.as_slice()),
            strength: a.get_property("Strength").await.unwrap_or(0),
            path: ap.to_string(),
            ssid: ssid.clone(),
        };
        match by_ssid.get(&ssid) {
            Some(old) if old.active || (old.strength >= net.strength && !net.active) => {}
            _ => {
                by_ssid.insert(ssid, net);
            }
        }
    }
    let mut list: Vec<WifiNetwork> = by_ssid.into_values().collect();
    list.sort_by(|a, b| b.active.cmp(&a.active).then(b.strength.cmp(&a.strength)));
    list
}

const MM: &str = "org.freedesktop.ModemManager1";
const MM_MODEM: &str = "org.freedesktop.ModemManager1.Modem";
const MM_3GPP: &str = "org.freedesktop.ModemManager1.Modem.Modem3gpp";

/// O primeiro modem do ModemManager: caminho e interfaces.
async fn find_modem(c: &Connection) -> Option<(OwnedObjectPath, HashMap<String, Properties>)> {
    let objs = managed(c, MM, "/org/freedesktop/ModemManager1").await.ok()?;
    objs.into_iter().find(|(_, ifaces)| ifaces.contains_key(MM_MODEM))
}

pub async fn read_cellular(c: &Connection, saved: &[SavedConnection]) -> Cellular {
    let gsm = saved.iter().find(|s| s.kind == ConnKind::Cellular);
    let base = Cellular {
        has_connection: gsm.is_some(),
        roaming_allowed: gsm.is_some_and(|g| !g.home_only),
        ..Default::default()
    };
    let Some((_, ifaces)) = find_modem(c).await else { return base };
    let modem = &ifaces[MM_MODEM];
    let supported: Vec<(u32, u32)> = prop(modem, "SupportedModes").unwrap_or_default();
    let current: (u32, u32) = prop(modem, "CurrentModes").unwrap_or((0, 0));
    let numbers: Vec<String> = prop(modem, "OwnNumbers").unwrap_or_default();
    Cellular {
        available: true,
        status: modem_status(prop(modem, "State").unwrap_or(0), prop(modem, "StateFailedReason").unwrap_or(0)).into(),
        operator: ifaces.get(MM_3GPP).and_then(|g| prop(g, "OperatorName")).unwrap_or_default(),
        number: numbers.into_iter().next().unwrap_or_default(),
        generation: highest_generation(current.0).unwrap_or(0),
        generations: generations(&supported),
        ..base
    }
}

fn read_sys(path: &std::path::Path) -> String {
    std::fs::read_to_string(path).unwrap_or_default()
}

fn read_counter(path: &std::path::Path) -> u64 {
    read_sys(path).trim().parse().unwrap_or(0)
}

/// Bytes recebidos e enviados desde que o telefone foi ligado, por tipo.
pub fn read_data_usage() -> Vec<DataUsage> {
    let Ok(dir) = std::fs::read_dir("/sys/class/net") else { return vec![] };
    let entries: Vec<(IfaceKind, u64)> = dir
        .flatten()
        .filter_map(|e| {
            let path = e.path();
            let name = e.file_name().to_string_lossy().into_owned();
            let kind = iface_kind(&name, &read_sys(&path.join("uevent")))?;
            let stats = path.join("statistics");
            Some((kind, read_counter(&stats.join("rx_bytes")) + read_counter(&stats.join("tx_bytes"))))
        })
        .collect();
    sum_usage(&entries)
}

pub fn read_addresses() -> Vec<String> {
    let Ok(out) = std::process::Command::new("ip").args(["-4", "-o", "addr", "show", "scope", "global"]).output() else {
        return vec![];
    };
    parse_ipv4_addresses(&String::from_utf8_lossy(&out.stdout))
}

// ---------------------------------------------------------------------------
// Ações

pub async fn set_nm(c: &Connection, prop_name: &str, on: bool) -> zbus::Result<()> {
    proxy(c, NM, NM_PATH, NM).await?.set_property(prop_name, on).await.map_err(Into::into)
}

pub async fn scan(c: &Connection) -> zbus::Result<()> {
    let Some(dev) = wifi_device(c).await else { return Ok(()) };
    let opts: HashMap<&str, Variant> = HashMap::new();
    proxy(c, NM, dev.as_str(), "org.freedesktop.NetworkManager.Device.Wireless")
        .await?
        .call::<_, _, ()>("RequestScan", &(opts,))
        .await
}

/// Conecta a `ssid`: usa a conexão salva quando há, senão cria uma (com a
/// senha, se a rede for protegida).
pub async fn connect_wifi(c: &Connection, ssid: &str, password: &str, ap: &str) -> zbus::Result<()> {
    let dev = wifi_device(c).await.ok_or_else(|| failure("sem Wi-Fi"))?;
    let nm = proxy(c, NM, NM_PATH, NM).await?;
    let saved = read_saved(c).await;
    let known = saved.iter().find(|s| s.kind == ConnKind::Wifi && s.ssid == ssid.as_bytes());
    if let Some(conn) = known {
        let _: OwnedObjectPath = nm.call("ActivateConnection", &(conn.path.clone(), dev, root_path())).await?;
        return Ok(());
    }
    // Conexão nova; o NetworkManager pega o SSID do ponto de acesso.
    let mut cfg: HashMap<&str, HashMap<&str, Variant>> = HashMap::new();
    if !password.is_empty() {
        let sec = HashMap::from([("key-mgmt", Variant::from("wpa-psk")), ("psk", Variant::from(password))]);
        cfg.insert("802-11-wireless-security", sec);
    }
    let ap = OwnedObjectPath::try_from(ap.to_string())?;
    let _: (OwnedObjectPath, OwnedObjectPath) = nm.call("AddAndActivateConnection", &(cfg, dev, ap)).await?;
    Ok(())
}

async fn activate(c: &Connection, path: OwnedObjectPath) -> zbus::Result<()> {
    let nm = proxy(c, NM, NM_PATH, NM).await?;
    let _: OwnedObjectPath = nm.call("ActivateConnection", &(path, root_path(), root_path())).await?;
    Ok(())
}

async fn deactivate(c: &Connection, uuid: &str) -> zbus::Result<()> {
    let nm = proxy(c, NM, NM_PATH, NM).await?;
    for (_, path) in read_active(c).await.into_iter().filter(|(u, _)| u == uuid) {
        nm.call::<_, _, ()>("DeactivateConnection", &(path,)).await?;
    }
    Ok(())
}

pub async fn set_vpn(c: &Connection, uuid: &str, on: bool) -> zbus::Result<()> {
    if !on {
        return deactivate(c, uuid).await;
    }
    let saved = read_saved(c).await;
    let conn = saved.into_iter().find(|s| s.uuid == uuid).ok_or_else(|| failure("conexão não encontrada"))?;
    activate(c, conn.path).await
}

pub async fn set_hotspot(c: &Connection, on: bool, ssid: &str, password: &str) -> zbus::Result<()> {
    if on && !is_valid_hotspot_password(password) {
        return Err(failure("senha do hotspot inválida"));
    }
    if on {
        return run_nmcli(&hotspot_args(ssid, password)).map_err(|e| failure(&e));
    }
    let saved = read_saved(c).await;
    let Some(h) = find_hotspot(&saved) else { return Ok(()) };
    deactivate(c, &h.uuid).await
}

/// A senha do hotspot salvo ("" se não há ou se o sistema não mostra).
pub async fn read_hotspot_password(c: &Connection) -> String {
    let saved = read_saved(c).await;
    let Some(h) = find_hotspot(&saved) else { return String::new() };
    let Ok(p) = proxy(c, NM, h.path.as_str(), "org.freedesktop.NetworkManager.Settings.Connection").await else {
        return String::new();
    };
    let secrets: ConnectionSettings = p.call("GetSecrets", &("802-11-wireless-security",)).await.unwrap_or_default();
    secrets.get("802-11-wireless-security").and_then(|s| prop(s, "psk")).unwrap_or_default()
}

pub async fn set_roaming(c: &Connection, allow: bool) -> zbus::Result<()> {
    let saved = read_saved(c).await;
    saved
        .iter()
        .filter(|s| s.kind == ConnKind::Cellular)
        .try_for_each(|s| run_nmcli(&roaming_args(&s.uuid, allow)))
        .map_err(|e| failure(&e))
}

pub async fn set_network_mode(c: &Connection, generation: u8) -> zbus::Result<()> {
    let (path, ifaces) = find_modem(c).await.ok_or_else(|| failure("sem modem"))?;
    let supported: Vec<(u32, u32)> = prop(&ifaces[MM_MODEM], "SupportedModes").unwrap_or_default();
    let modes = pick_modes(&supported, generation).ok_or_else(|| failure("modo não suportado"))?;
    proxy(c, MM, path.as_str(), MM_MODEM).await?.call::<_, _, ()>("SetCurrentModes", &(modes,)).await
}

fn run_nmcli(args: &[String]) -> Result<(), String> {
    let out = std::process::Command::new("nmcli").args(args).output().map_err(|e| e.to_string())?;
    if out.status.success() {
        return Ok(());
    }
    Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iface_kind_prefers_devtype() {
        assert_eq!(iface_kind("foo0", "INTERFACE=foo0\nDEVTYPE=wlan\n"), Some(IfaceKind::Wifi));
        assert_eq!(iface_kind("foo1", "DEVTYPE=wwan\n"), Some(IfaceKind::Cellular));
    }

    #[test]
    fn iface_kind_falls_back_to_the_name() {
        assert_eq!(iface_kind("wlan0", ""), Some(IfaceKind::Wifi));
        assert_eq!(iface_kind("wlp2s0", ""), Some(IfaceKind::Wifi));
        assert_eq!(iface_kind("rmnet_data0", ""), Some(IfaceKind::Cellular));
        assert_eq!(iface_kind("wwan0", ""), Some(IfaceKind::Cellular));
        assert_eq!(iface_kind("enp3s0", ""), Some(IfaceKind::Ethernet));
        assert_eq!(iface_kind("eth0", ""), Some(IfaceKind::Ethernet));
    }

    #[test]
    fn iface_kind_skips_loopback_and_virtual_interfaces() {
        assert_eq!(iface_kind("lo", ""), None);
        assert_eq!(iface_kind("docker0", "DEVTYPE=bridge\n"), None);
        assert_eq!(iface_kind("tun0", ""), None);
        assert_eq!(iface_kind("wg0", "DEVTYPE=wireguard\n"), None);
    }

    #[test]
    fn sum_usage_groups_by_kind_in_phone_order() {
        let usage = sum_usage(&[
            (IfaceKind::Wifi, 1024),
            (IfaceKind::Cellular, 100),
            (IfaceKind::Wifi, 1024),
        ]);
        assert_eq!(
            usage,
            vec![
                DataUsage { name: "Celular".into(), bytes: 100, label: "100 bytes".into() },
                DataUsage { name: "Wi-Fi".into(), bytes: 2048, label: "2,0 KB".into() },
            ]
        );
        assert!(sum_usage(&[]).is_empty());
    }

    #[test]
    fn connection_kind_maps_nm_types() {
        assert_eq!(connection_kind("802-11-wireless", Some("infrastructure")), ConnKind::Wifi);
        assert_eq!(connection_kind("802-11-wireless", None), ConnKind::Wifi);
        assert_eq!(connection_kind("802-11-wireless", Some("ap")), ConnKind::Hotspot);
        assert_eq!(connection_kind("vpn", None), ConnKind::Vpn);
        assert_eq!(connection_kind("wireguard", None), ConnKind::Vpn);
        assert_eq!(connection_kind("gsm", None), ConnKind::Cellular);
        assert_eq!(connection_kind("802-3-ethernet", None), ConnKind::Other);
    }

    #[test]
    fn hotspot_args_only_pass_what_was_filled() {
        assert_eq!(hotspot_args("", ""), ["device", "wifi", "hotspot"]);
        assert_eq!(
            hotspot_args("Meu telefone", "segredo123"),
            ["device", "wifi", "hotspot", "ssid", "Meu telefone", "password", "segredo123"]
        );
    }

    #[test]
    fn hotspot_password_length_follows_wpa2() {
        assert!(is_valid_hotspot_password(""));
        assert!(is_valid_hotspot_password("12345678"));
        assert!(!is_valid_hotspot_password("1234567"));
        assert!(!is_valid_hotspot_password(&"x".repeat(64)));
    }

    #[test]
    fn roaming_args_set_home_only() {
        assert_eq!(roaming_args("abc", true), ["connection", "modify", "abc", "gsm.home-only", "no"]);
        assert_eq!(roaming_args("abc", false), ["connection", "modify", "abc", "gsm.home-only", "yes"]);
    }

    #[test]
    fn parse_ipv4_addresses_reads_the_inet_column() {
        let out = "2: wlan0    inet 192.168.0.10/24 brd 192.168.0.255 scope global dynamic wlan0\\       valid_lft 86000sec\n\
                   3: rmnet0    inet 10.20.30.40/30 scope global rmnet0\\       valid_lft forever\n";
        assert_eq!(parse_ipv4_addresses(out), ["192.168.0.10", "10.20.30.40"]);
        assert!(parse_ipv4_addresses("").is_empty());
    }

    #[test]
    fn highest_generation_reads_the_top_bit() {
        assert_eq!(highest_generation(MODE_2G | MODE_3G | MODE_4G), Some(4));
        assert_eq!(highest_generation(MODE_2G), Some(2));
        assert_eq!(highest_generation(MODE_5G | MODE_4G), Some(5));
        assert_eq!(highest_generation(0), None);
        assert_eq!(highest_generation(1), None);
    }

    const SUPPORTED: [(u32, u32); 7] = [
        (MODE_2G | MODE_3G | MODE_4G, MODE_4G),
        (MODE_2G | MODE_3G | MODE_4G, MODE_3G),
        (MODE_2G | MODE_3G, MODE_3G),
        (MODE_2G | MODE_3G, 0),
        (MODE_2G, 0),
        (MODE_3G, 0),
        (MODE_4G, 0),
    ];

    #[test]
    fn generations_lists_each_top_generation_once() {
        assert_eq!(generations(&SUPPORTED), [4, 3, 2]);
        assert!(generations(&[]).is_empty());
    }

    #[test]
    fn pick_modes_allows_the_most_and_prefers_the_chosen_generation() {
        assert_eq!(pick_modes(&SUPPORTED, 4), Some((MODE_2G | MODE_3G | MODE_4G, MODE_4G)));
        assert_eq!(pick_modes(&SUPPORTED, 3), Some((MODE_2G | MODE_3G, MODE_3G)));
        assert_eq!(pick_modes(&SUPPORTED, 2), Some((MODE_2G, 0)));
        assert_eq!(pick_modes(&SUPPORTED, 5), None);
    }

    #[test]
    fn modem_status_describes_each_state() {
        assert_eq!(modem_status(-1, 2), "Sem SIM");
        assert_eq!(modem_status(-1, 0), "Não disponível");
        assert_eq!(modem_status(2, 0), "SIM bloqueado");
        assert_eq!(modem_status(3, 0), "Desligado");
        assert_eq!(modem_status(6, 0), "Sem serviço");
        assert_eq!(modem_status(7, 0), "Procurando rede");
        assert_eq!(modem_status(8, 0), "Conectado");
        assert_eq!(modem_status(11, 0), "Conectado");
        assert_eq!(modem_status(1, 0), "Iniciando");
        assert_eq!(modem_status(42, 0), "Não disponível");
    }
}
