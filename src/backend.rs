//! Everything Settings reads and changes on the system, over D-Bus
//! (NetworkManager, BlueZ, UPower, logind, timedated) plus sysfs, /proc
//! and wpctl.

use std::collections::HashMap;
use std::fs;

use serde::Serialize;
use zbus::proxy::{Builder, CacheProperties};
use zbus::{Connection, OwnedObjectPath, OwnedVariant, Proxy, Variant};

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
pub struct BtDevice {
    pub name: String,
    pub paired: bool,
    pub connected: bool,
    pub icon: String,
    pub path: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct About {
    pub hostname: String,
    pub os: String,
    pub kernel: String,
    pub model: String,
    pub cpu: String,
    pub memory_gb: f64,
    pub storage_total_gb: f64,
    pub storage_free_gb: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct State {
    pub wifi_enabled: bool,
    pub wwan_enabled: bool,
    pub networks: Vec<WifiNetwork>,
    pub bt_available: bool,
    pub bt_enabled: bool,
    pub bt_devices: Vec<BtDevice>,
    pub brightness: f64,
    pub battery: i32,
    pub charging: bool,
    /// Seconds to empty (discharging) or to full (charging), 0 if unknown.
    pub battery_time: i64,
    pub volume: i32,
    pub muted: bool,
    pub ntp: bool,
    pub timezone: String,
    pub about: About,
}

impl Default for State {
    fn default() -> Self {
        Self {
            wifi_enabled: false,
            wwan_enabled: false,
            networks: vec![],
            bt_available: false,
            bt_enabled: false,
            bt_devices: vec![],
            brightness: -1.0,
            battery: -1,
            charging: false,
            battery_time: 0,
            volume: -1,
            muted: false,
            ntp: false,
            timezone: String::new(),
            about: About::default(),
        }
    }
}

pub enum Command {
    Wifi(bool),
    Scan,
    Connect { ssid: String, password: String, ap: String },
    Bluetooth(bool),
    BtConnect { path: String, connect: bool },
    Airplane(bool),
    Brightness(f64),
    Volume(f64),
    Mute(bool),
    Ntp(bool),
}

const NM: &str = "org.freedesktop.NetworkManager";

async fn proxy<'a>(c: &Connection, dest: &'a str, path: &'a str, iface: &'a str) -> zbus::Result<Proxy<'a>> {
    Builder::<Proxy>::new(c)
        .destination(dest)
        .path(path)
        .interface(iface)
        .cache_properties(CacheProperties::No)
        .build()
        .await
}

type Managed = HashMap<OwnedObjectPath, HashMap<String, HashMap<String, OwnedVariant>>>;

async fn managed(c: &Connection, dest: &str, path: &str) -> zbus::Result<Managed> {
    proxy(c, dest, path, "org.freedesktop.DBus.ObjectManager").await?.call("GetManagedObjects", &()).await
}

fn prop<T: TryFrom<OwnedVariant>>(m: &HashMap<String, OwnedVariant>, k: &str) -> Option<T> {
    m.get(k).and_then(|v| T::try_from(v.clone()).ok())
}

// ---------------------------------------------------------------------------
// Reading

/// Made-up phone data for screenshots (MOSAIC_SETTINGS_DEMO=1), so docs
/// never show the real networks, devices or machine.
fn demo_state() -> State {
    let net = |ssid: &str, strength: u8, secured: bool, active: bool, saved: bool| WifiNetwork {
        ssid: ssid.into(), strength, secured, active, saved, path: "/".into(),
    };
    State {
        wifi_enabled: true,
        wwan_enabled: true,
        networks: vec![
            net("Casa", 92, true, true, true),
            net("Cafeteria Central", 70, false, false, false),
            net("Escritório", 55, true, false, true),
            net("Vizinho 5G", 31, true, false, false),
        ],
        bt_available: true,
        bt_enabled: true,
        bt_devices: vec![
            BtDevice { name: "Fones de ouvido".into(), paired: true, connected: true, icon: "audio-headphones".into(), path: "/".into() },
            BtDevice { name: "Carro".into(), paired: true, connected: false, icon: "audio-card".into(), path: "/".into() },
        ],
        brightness: 0.6,
        battery: 78,
        charging: false,
        battery_time: 6 * 3600 + 40 * 60,
        volume: 60,
        muted: false,
        ntp: true,
        timezone: "America/Campo_Grande".into(),
        about: About {
            hostname: "lisa".into(),
            os: "Arch Linux ARM".into(),
            kernel: "7.2.9".into(),
            model: "Xiaomi 11 Lite 5G NE".into(),
            cpu: "Qualcomm SM7325 (8 núcleos)".into(),
            memory_gb: 7.4,
            storage_total_gb: 111.7,
            storage_free_gb: 87.2,
        },
    }
}

pub async fn read(c: Option<&Connection>) -> State {
    if std::env::var("MOSAIC_SETTINGS_DEMO").as_deref() == Ok("1") {
        return demo_state();
    }
    let mut s = State { about: read_about(), ..Default::default() };
    s.brightness = backlight().map(|(cur, max, _)| cur as f64 / max as f64).unwrap_or(-1.0);
    if let Some((v, m)) = read_volume() {
        s.volume = v;
        s.muted = m;
    }
    let Some(c) = c else { return s };

    if let Ok(nm) = proxy(c, NM, "/org/freedesktop/NetworkManager", NM).await {
        s.wifi_enabled = nm.get_property("WirelessEnabled").await.unwrap_or(false);
        s.wwan_enabled = nm.get_property("WwanEnabled").await.unwrap_or(false);
        if let Some(dev) = wifi_device(c).await {
            s.networks = read_networks(c, dev.as_str()).await;
        }
    }

    if let Ok(objs) = managed(c, "org.bluez", "/").await {
        for (path, ifaces) in &objs {
            if let Some(a) = ifaces.get("org.bluez.Adapter1") {
                s.bt_available = true;
                s.bt_enabled = prop(a, "Powered").unwrap_or(false);
            }
            if let Some(d) = ifaces.get("org.bluez.Device1") {
                let paired: bool = prop(d, "Paired").unwrap_or(false);
                if !paired {
                    continue;
                }
                s.bt_devices.push(BtDevice {
                    name: prop::<String>(d, "Alias").or_else(|| prop(d, "Name")).unwrap_or_default(),
                    paired,
                    connected: prop(d, "Connected").unwrap_or(false),
                    icon: prop(d, "Icon").unwrap_or_default(),
                    path: path.to_string(),
                });
            }
        }
        s.bt_devices.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    }

    if let Ok(p) = proxy(c, "org.freedesktop.UPower", "/org/freedesktop/UPower/devices/DisplayDevice",
                         "org.freedesktop.UPower.Device").await
        && p.get_property::<bool>("IsPresent").await.unwrap_or(false)
    {
        s.battery = p.get_property::<f64>("Percentage").await.map(|v| v.round() as i32).unwrap_or(-1);
        let state: u32 = p.get_property("State").await.unwrap_or(0);
        s.charging = matches!(state, 1 | 4 | 5);
        s.battery_time = if state == 1 {
            p.get_property("TimeToFull").await.unwrap_or(0)
        } else {
            p.get_property("TimeToEmpty").await.unwrap_or(0)
        };
    }

    if let Ok(t) = proxy(c, "org.freedesktop.timedate1", "/org/freedesktop/timedate1", "org.freedesktop.timedate1").await {
        s.ntp = t.get_property("NTP").await.unwrap_or(false);
        s.timezone = t.get_property("Timezone").await.unwrap_or_default();
    }
    s
}

async fn wifi_device(c: &Connection) -> Option<OwnedObjectPath> {
    let nm = proxy(c, NM, "/org/freedesktop/NetworkManager", NM).await.ok()?;
    let devices: Vec<OwnedObjectPath> = nm.get_property("Devices").await.ok()?;
    for dev in devices {
        let d = proxy(c, NM, dev.as_str(), "org.freedesktop.NetworkManager.Device").await.ok()?;
        if d.get_property::<u32>("DeviceType").await.unwrap_or(0) == 2 {
            return Some(dev);
        }
    }
    None
}

async fn saved_ssids(c: &Connection) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    let Ok(settings) = proxy(c, NM, "/org/freedesktop/NetworkManager/Settings", "org.freedesktop.NetworkManager.Settings").await
    else {
        return out;
    };
    let conns: Vec<OwnedObjectPath> = settings.call("ListConnections", &()).await.unwrap_or_default();
    for path in conns {
        let Ok(p) = proxy(c, NM, path.as_str(), "org.freedesktop.NetworkManager.Settings.Connection").await else { continue };
        let cfg: HashMap<String, HashMap<String, OwnedVariant>> = match p.call("GetSettings", &()).await {
            Ok(v) => v,
            Err(_) => continue,
        };
        if let Some(ssid) = cfg.get("802-11-wireless").and_then(|w| prop::<Vec<u8>>(w, "ssid")) {
            out.push(ssid);
        }
    }
    out
}

async fn read_networks(c: &Connection, dev: &str) -> Vec<WifiNetwork> {
    let Ok(w) = proxy(c, NM, dev, "org.freedesktop.NetworkManager.Device.Wireless").await else { return vec![] };
    let active: OwnedObjectPath = match w.get_property("ActiveAccessPoint").await {
        Ok(p) => p,
        Err(_) => return vec![],
    };
    let aps: Vec<OwnedObjectPath> = w.call("GetAllAccessPoints", &()).await.unwrap_or_default();
    let saved = saved_ssids(c).await;

    let mut by_ssid: HashMap<String, WifiNetwork> = HashMap::new();
    for ap in aps {
        let Ok(a) = proxy(c, NM, ap.as_str(), "org.freedesktop.NetworkManager.AccessPoint").await else { continue };
        let raw: Vec<u8> = a.get_property("Ssid").await.unwrap_or_default();
        if raw.is_empty() {
            continue; // hidden network
        }
        let ssid = String::from_utf8_lossy(&raw).into_owned();
        let strength: u8 = a.get_property("Strength").await.unwrap_or(0);
        let flags: u32 = a.get_property("Flags").await.unwrap_or(0);
        let wpa: u32 = a.get_property("WpaFlags").await.unwrap_or(0);
        let rsn: u32 = a.get_property("RsnFlags").await.unwrap_or(0);
        let net = WifiNetwork {
            secured: flags & 1 != 0 || wpa != 0 || rsn != 0,
            active: ap.as_str() == active.as_str(),
            saved: saved.contains(&raw),
            strength,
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

fn backlight() -> Option<(u32, u32, String)> {
    let dir = fs::read_dir("/sys/class/backlight").ok()?.flatten().next()?.path();
    let read = |f: &str| fs::read_to_string(dir.join(f)).ok()?.trim().parse::<u32>().ok();
    let max = read("max_brightness")?.max(1);
    Some((read("brightness")?, max, dir.file_name()?.to_string_lossy().into_owned()))
}

fn read_volume() -> Option<(i32, bool)> {
    let out = std::process::Command::new("wpctl").args(["get-volume", "@DEFAULT_AUDIO_SINK@"]).output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let v: f64 = text.split_whitespace().nth(1)?.parse().ok()?;
    Some(((v * 100.0).round() as i32, text.contains("MUTED")))
}

fn read_about() -> About {
    let read = |p: &str| fs::read_to_string(p).unwrap_or_default();
    let os = read("/etc/os-release")
        .lines()
        .find_map(|l| l.strip_prefix("PRETTY_NAME="))
        .map(|v| v.trim_matches('"').to_string())
        .unwrap_or_default();
    let model = read("/sys/firmware/devicetree/base/model").trim_end_matches('\0').trim().to_string();
    let model = if model.is_empty() {
        let vendor = read("/sys/class/dmi/id/sys_vendor");
        let product = read("/sys/class/dmi/id/product_name");
        format!("{} {}", vendor.trim(), product.trim()).trim().to_string()
    } else {
        model
    };
    let cpuinfo = read("/proc/cpuinfo");
    let cpu = cpuinfo
        .lines()
        .find_map(|l| l.strip_prefix("model name").or_else(|| l.strip_prefix("Hardware")))
        .and_then(|l| l.split_once(':'))
        .map(|(_, v)| v.trim().to_string())
        .unwrap_or_else(|| {
            let cores = cpuinfo.lines().filter(|l| l.starts_with("processor")).count();
            format!("{cores} núcleos")
        });
    let mem_kb: f64 = read("/proc/meminfo")
        .lines()
        .find_map(|l| l.strip_prefix("MemTotal:"))
        .and_then(|v| v.split_whitespace().next()?.parse().ok())
        .unwrap_or(0.0);
    let (total, free) = disk_usage().unwrap_or((0.0, 0.0));
    About {
        hostname: read("/etc/hostname").trim().to_string(),
        os,
        kernel: read("/proc/sys/kernel/osrelease").trim().to_string(),
        model,
        cpu,
        memory_gb: (mem_kb / 1024.0 / 1024.0 * 10.0).round() / 10.0,
        storage_total_gb: total,
        storage_free_gb: free,
    }
}

/// (total, free) of / in GB, from `df`.
fn disk_usage() -> Option<(f64, f64)> {
    let out = std::process::Command::new("df").args(["-B1", "--output=size,avail", "/"]).output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let mut nums = text.lines().nth(1)?.split_whitespace().map(|n| n.parse::<f64>().ok());
    let gb = |b: f64| (b / 1e9 * 10.0).round() / 10.0;
    Some((gb(nums.next()??), gb(nums.next()??)))
}

// ---------------------------------------------------------------------------
// Changing

/// Returns an error message for the UI when something it asked for failed.
pub async fn apply(c: Option<&Connection>, cmd: Command) -> Option<String> {
    if std::env::var("MOSAIC_SETTINGS_DEMO").as_deref() == Ok("1") {
        return None;
    }
    let wpctl = |args: &[&str]| {
        let _ = std::process::Command::new("wpctl").args(args).status();
    };
    match &cmd {
        Command::Volume(v) => {
            wpctl(&["set-volume", "@DEFAULT_AUDIO_SINK@", &format!("{:.2}", v.clamp(0.0, 1.0))]);
            return None;
        }
        Command::Mute(m) => {
            wpctl(&["set-mute", "@DEFAULT_AUDIO_SINK@", if *m { "1" } else { "0" }]);
            return None;
        }
        _ => {}
    }
    let c = c?;
    let r: zbus::Result<()> = async {
        match cmd {
            Command::Wifi(on) => set_nm(c, "WirelessEnabled", on).await,
            Command::Airplane(on) => {
                set_nm(c, "WirelessEnabled", !on).await?;
                let _ = set_nm(c, "WwanEnabled", !on).await;
                let _ = set_bt(c, !on).await;
                Ok(())
            }
            Command::Scan => {
                if let Some(dev) = wifi_device(c).await {
                    let opts: HashMap<&str, Variant> = HashMap::new();
                    proxy(c, NM, dev.as_str(), "org.freedesktop.NetworkManager.Device.Wireless").await?
                        .call::<_, _, ()>("RequestScan", &(opts,))
                        .await?;
                }
                Ok(())
            }
            Command::Connect { ssid, password, ap } => connect(c, &ssid, &password, &ap).await,
            Command::Bluetooth(on) => set_bt(c, on).await,
            Command::BtConnect { path, connect } => {
                proxy(c, "org.bluez", path.as_str(), "org.bluez.Device1").await?
                    .call::<_, _, ()>(if connect { "Connect" } else { "Disconnect" }, &())
                    .await
            }
            Command::Brightness(v) => {
                let Some((_, max, name)) = backlight() else { return Ok(()) };
                let value = ((v.clamp(0.0, 1.0) * max as f64).round() as u32).max(1);
                proxy(c, "org.freedesktop.login1", "/org/freedesktop/login1/session/auto", "org.freedesktop.login1.Session")
                    .await?
                    .call::<_, _, ()>("SetBrightness", &("backlight", name.as_str(), value))
                    .await
            }
            Command::Ntp(on) => {
                proxy(c, "org.freedesktop.timedate1", "/org/freedesktop/timedate1", "org.freedesktop.timedate1")
                    .await?
                    .call::<_, _, ()>("SetNTP", &(on, true))
                    .await
            }
            Command::Volume(_) | Command::Mute(_) => Ok(()),
        }
    }
    .await;
    r.err().map(|e| e.to_string())
}

async fn set_nm(c: &Connection, prop: &str, on: bool) -> zbus::Result<()> {
    proxy(c, NM, "/org/freedesktop/NetworkManager", NM).await?.set_property(prop, on).await.map_err(Into::into)
}

async fn set_bt(c: &Connection, on: bool) -> zbus::Result<()> {
    let objs = managed(c, "org.bluez", "/").await?;
    for (path, ifaces) in objs {
        if ifaces.contains_key("org.bluez.Adapter1") {
            proxy(c, "org.bluez", path.as_str(), "org.bluez.Adapter1").await?.set_property("Powered", on).await?;
        }
    }
    Ok(())
}

/// Connect to `ssid`: reuse a saved connection when there is one,
/// otherwise create one (with the password for a secured network).
async fn connect(c: &Connection, ssid: &str, password: &str, ap: &str) -> zbus::Result<()> {
    let dev = wifi_device(c).await.ok_or_else(|| zbus::Error::Failure("sem Wi-Fi".into()))?;
    let nm = proxy(c, NM, "/org/freedesktop/NetworkManager", NM).await?;

    // A saved connection for this SSID?
    let settings = proxy(c, NM, "/org/freedesktop/NetworkManager/Settings", "org.freedesktop.NetworkManager.Settings").await?;
    let conns: Vec<OwnedObjectPath> = settings.call("ListConnections", &()).await.unwrap_or_default();
    for path in conns {
        let Ok(p) = proxy(c, NM, path.as_str(), "org.freedesktop.NetworkManager.Settings.Connection").await else { continue };
        let cfg: HashMap<String, HashMap<String, OwnedVariant>> = match p.call("GetSettings", &()).await {
            Ok(v) => v,
            Err(_) => continue,
        };
        if cfg.get("802-11-wireless").and_then(|w| prop::<Vec<u8>>(w, "ssid")).as_deref() == Some(ssid.as_bytes()) {
            let _: OwnedObjectPath = nm.call("ActivateConnection", &(path, dev.clone(), OwnedObjectPath::try_from("/")?)).await?;
            return Ok(());
        }
    }

    // New connection; NM fills in the SSID from the access point.
    let mut cfg: HashMap<&str, HashMap<&str, Variant>> = HashMap::new();
    if !password.is_empty() {
        let mut sec = HashMap::new();
        sec.insert("key-mgmt", Variant::from("wpa-psk"));
        sec.insert("psk", Variant::from(password));
        cfg.insert("802-11-wireless-security", sec);
    }
    let ap = OwnedObjectPath::try_from(ap.to_string())?;
    let _: (OwnedObjectPath, OwnedObjectPath) = nm.call("AddAndActivateConnection", &(cfg, dev, ap)).await?;
    Ok(())
}
