//! Tudo o que o Configurações lê e muda no sistema. Cada módulo cuida de
//! uma área; aqui ficam o estado que a tela mostra, os comandos que ela
//! manda e as tarefas demoradas que rodam fora da tela.

pub mod apps;
pub mod config;
mod dbus;
pub mod desktop;
pub mod pin;
pub mod backup;
mod demo;
pub mod devices;
pub mod format;
pub mod locale;
pub mod network;
pub mod power;
pub mod storage;
pub mod system;

use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

use zbus::Connection;

use apps::AppEntry;
use devices::BtDevice;
use locale::LocaleInfo;
use network::{Cellular, DataUsage, Hotspot, VpnConnection, WifiNetwork};
use power::Power;
use storage::Storage;
use system::{About, Account, Developer, Updates};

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
    /// Segundos até esvaziar (descarregando) ou encher (carregando), 0 se não se sabe.
    pub battery_time: i64,
    pub volume: i32,
    pub muted: bool,
    pub ntp: bool,
    pub timezone: String,
    pub about: About,
    pub power: Power,
    pub cellular: Cellular,
    pub data_usage: Vec<DataUsage>,
    pub vpns: Vec<VpnConnection>,
    pub hotspot: Hotspot,
    pub storage: Storage,
    pub account: Account,
    pub locale: LocaleInfo,
    pub developer: Developer,
    pub updates: Updates,
    pub apps: Vec<AppEntry>,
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
            power: Power::default(),
            cellular: Cellular::default(),
            data_usage: vec![],
            vpns: vec![],
            hotspot: Hotspot::default(),
            storage: Storage::default(),
            account: Account::default(),
            locale: LocaleInfo::default(),
            developer: Developer::default(),
            updates: Updates::default(),
            apps: vec![],
        }
    }
}

pub enum Command {
    /// Só reler o estado (uma tarefa em segundo plano terminou).
    Refresh,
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
    Timezone(String),
    MobileData(bool),
    Roaming(bool),
    /// Geração mais alta do celular: 2 a 5.
    NetworkMode(u8),
    Vpn { uuid: String, on: bool },
    Hotspot { on: bool, ssid: String, password: String },
    LoadHotspotPassword,
    PowerSaver(bool),
    ScanStorage,
    CheckUpdates,
    DeviceName(String),
    RealName(String),
    AccountPicture(String),
    Language(String),
    Formats(String),
    Ssh(bool),
    LaunchApp(String),
    Proxy(desktop::Proxy),
    HighContrast(bool),
    ScreenReader(bool),
}

impl Command {
    /// O que a tela diz quando o comando falha: o que aconteceu e o que fazer.
    pub fn failure_message(&self) -> &'static str {
        match self {
            Command::Connect { .. } => "Não foi possível conectar. Verifique a senha e tente novamente.",
            Command::Wifi(_) | Command::Scan => "Não foi possível alterar o Wi-Fi. Tente novamente.",
            Command::Bluetooth(_) | Command::BtConnect { .. } => "Não foi possível alterar o Bluetooth. Tente novamente.",
            Command::Airplane(_) => "Não foi possível alterar o modo avião. Tente novamente.",
            Command::MobileData(_) | Command::Roaming(_) | Command::NetworkMode(_) => {
                "Não foi possível alterar a conexão celular. Tente novamente."
            }
            Command::Vpn { .. } => "Não foi possível conectar à VPN. Tente novamente.",
            Command::Hotspot { .. } | Command::LoadHotspotPassword => {
                "Não foi possível compartilhar a conexão. Verifique o Wi-Fi e tente novamente."
            }
            Command::DeviceName(_) => "Não foi possível renomear o telefone. Tente outro nome.",
            Command::RealName(_) | Command::AccountPicture(_) => "Não foi possível alterar a sua conta. Tente novamente.",
            Command::Ntp(_) | Command::Timezone(_) => "Não foi possível alterar a data e a hora. Tente novamente.",
            Command::Language(_) | Command::Formats(_) => "Não foi possível alterar o idioma. Tente novamente.",
            Command::LaunchApp(_) => "Não foi possível abrir o app.",
            Command::Proxy(_) => "Não foi possível usar este proxy. Verifique o servidor e a porta.",
            Command::ScreenReader(_) => "Não foi possível ligar o Narrador. Verifique se o Orca está instalado.",
            _ => "Não foi possível alterar esta configuração. Tente novamente.",
        }
    }
}

pub fn is_demo() -> bool {
    std::env::var("MOSAIC_SETTINGS_DEMO").as_deref() == Ok("1")
}

// ---------------------------------------------------------------------------
// Tarefas demoradas (medir pastas, procurar atualizações) e dados lidos uma
// vez só (apps instalados). Rodam em threads próprias e, ao terminar, pedem
// para o estado ser relido.

#[derive(Debug, Clone, Default)]
pub struct OnDemand {
    pub folders: Vec<(String, u64)>,
    pub scanning: bool,
    pub updates: Updates,
    pub hotspot_password: String,
    pub apps: Vec<AppEntry>,
}

#[derive(Clone)]
pub struct Jobs {
    cache: Arc<Mutex<OnDemand>>,
    wake: Sender<Command>,
}

impl Jobs {
    pub fn new(wake: Sender<Command>) -> Self {
        Self { cache: Arc::default(), wake }
    }

    pub fn snapshot(&self) -> OnDemand {
        self.cache.lock().map(|g| g.clone()).unwrap_or_default()
    }

    fn update(&self, change: impl FnOnce(&mut OnDemand)) {
        if let Ok(mut guard) = self.cache.lock() {
            change(&mut guard);
        }
    }

    /// Roda `work` numa thread e relê o estado quando ela termina.
    fn spawn(&self, work: impl FnOnce(&Jobs) + Send + 'static) {
        let jobs = self.clone();
        std::thread::spawn(move || {
            work(&jobs);
            let _ = jobs.wake.send(Command::Refresh);
        });
    }

    pub fn load_apps(&self) {
        let apps = if is_demo() { demo::apps() } else { apps::find_apps() };
        self.update(|d| d.apps = apps);
    }

    fn scan_storage(&self) {
        self.update(|d| d.scanning = true);
        self.spawn(|jobs| {
            let folders = storage::measure_folders();
            jobs.update(|d| {
                d.folders = folders;
                d.scanning = false;
            });
        });
    }

    fn check_updates(&self) {
        self.update(|d| d.updates.checking = true);
        self.spawn(|jobs| {
            let result = system::check_updates();
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
            jobs.update(|d| {
                d.updates = Updates {
                    checking: false,
                    checked: true,
                    checked_at: now,
                    failed: result.is_err(),
                    packages: result.unwrap_or_default(),
                };
            });
        });
    }
}

// ---------------------------------------------------------------------------
// Leitura

fn home_dir() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
}

pub async fn read(c: Option<&Connection>, jobs: &Jobs) -> State {
    let cached = jobs.snapshot();
    if is_demo() {
        return demo::state(cached.apps);
    }
    let mut phone_storage = storage::build_storage(storage::disk_usage(&home_dir()).unwrap_or_default(), &cached.folders);
    phone_storage.scanning = cached.scanning;
    let mut s = State {
        about: system::read_about(c).await,
        brightness: power::read_brightness(),
        power: power::read_power(c).await,
        data_usage: network::read_data_usage(),
        storage: phone_storage,
        account: system::read_account(c).await,
        locale: locale::read_locale(c).await,
        developer: system::read_developer(c).await,
        updates: cached.updates,
        apps: cached.apps,
        ..Default::default()
    };
    if let Some((volume, muted)) = devices::read_volume() {
        s.volume = volume;
        s.muted = muted;
    }
    let Some(c) = c else { return s };
    read_network(&mut s, c, &cached.hotspot_password).await;
    read_devices(&mut s, c).await;
    s
}

async fn read_network(s: &mut State, c: &Connection, hotspot_password: &str) {
    let Ok(nm) = dbus::proxy(c, dbus::NM, dbus::NM_PATH, dbus::NM).await else { return };
    s.wifi_enabled = nm.get_property("WirelessEnabled").await.unwrap_or(false);
    s.wwan_enabled = nm.get_property("WwanEnabled").await.unwrap_or(false);
    let saved = network::read_saved(c).await;
    let active = network::read_active(c).await;
    let wifi = network::wifi_device(c).await;
    if let Some(dev) = &wifi {
        s.networks = network::read_networks(c, dev.as_str(), &saved).await;
    }
    s.vpns = network::build_vpns(&saved, &active);
    s.hotspot = network::build_hotspot(&saved, &active, wifi.is_some(), hotspot_password);
    s.cellular = network::read_cellular(c, &saved).await;
}

async fn read_devices(s: &mut State, c: &Connection) {
    let bt = devices::read_bluetooth(c).await;
    s.bt_available = bt.available;
    s.bt_enabled = bt.enabled;
    s.bt_devices = bt.devices;
    if let Some(b) = power::read_battery(c).await {
        s.battery = b.percent;
        s.charging = b.charging;
        s.battery_time = b.seconds;
    }
    (s.ntp, s.timezone) = locale::read_time(c).await;
}

// ---------------------------------------------------------------------------
// Ações

/// Faz o que a tela pediu. Devolve a mensagem para a tela quando falha.
pub async fn apply(c: Option<&Connection>, cmd: Command, jobs: &Jobs) -> Option<String> {
    if is_demo() {
        return None;
    }
    let message = cmd.failure_message();
    let result = match cmd {
        Command::Refresh => Ok(()),
        Command::Volume(v) => {
            devices::set_volume(v);
            Ok(())
        }
        Command::Mute(on) => {
            devices::set_mute(on);
            Ok(())
        }
        Command::ScanStorage => {
            jobs.scan_storage();
            Ok(())
        }
        Command::CheckUpdates => {
            jobs.check_updates();
            Ok(())
        }
        Command::LaunchApp(id) => apps::launch_app(&jobs.snapshot().apps, &id),
        Command::Proxy(proxy) => desktop::set_proxy(&proxy),
        Command::HighContrast(on) => desktop::apply(&desktop::high_contrast_settings(on)),
        Command::ScreenReader(on) => desktop::set_screen_reader(on),
        other => apply_on_bus(c, other, jobs).await,
    };
    let error = result.err()?;
    eprintln!("mosaic-settings: {error}");
    Some(message.to_string())
}

async fn apply_on_bus(c: Option<&Connection>, cmd: Command, jobs: &Jobs) -> Result<(), String> {
    let c = c.ok_or_else(|| "sem barramento do sistema".to_string())?;
    let result: zbus::Result<()> = match cmd {
        Command::Wifi(on) => network::set_nm(c, "WirelessEnabled", on).await,
        Command::MobileData(on) => network::set_nm(c, "WwanEnabled", on).await,
        Command::Airplane(on) => set_airplane(c, on).await,
        Command::Scan => network::scan(c).await,
        Command::Connect { ssid, password, ap } => network::connect_wifi(c, &ssid, &password, &ap).await,
        Command::Roaming(allow) => network::set_roaming(c, allow).await,
        Command::NetworkMode(generation) => network::set_network_mode(c, generation).await,
        Command::Vpn { uuid, on } => network::set_vpn(c, &uuid, on).await,
        Command::Hotspot { on, ssid, password } => network::set_hotspot(c, on, &ssid, &password).await,
        Command::LoadHotspotPassword => {
            let password = network::read_hotspot_password(c).await;
            jobs.update(|d| d.hotspot_password = password);
            Ok(())
        }
        Command::Bluetooth(on) => devices::set_bluetooth(c, on).await,
        Command::BtConnect { path, connect } => devices::connect_device(c, &path, connect).await,
        Command::Brightness(v) => power::set_brightness(c, v).await,
        Command::PowerSaver(on) => power::set_power_saver(c, on).await,
        Command::Ntp(on) => locale::set_ntp(c, on).await,
        Command::Timezone(id) => locale::set_timezone(c, &id).await,
        Command::Language(code) => locale::set_locale(c, Some(&code), None).await,
        Command::Formats(code) => locale::set_locale(c, None, Some(&code)).await,
        Command::DeviceName(name) => system::set_device_name(c, &name).await,
        Command::RealName(name) => system::set_real_name(c, &name).await,
        Command::AccountPicture(path) => system::set_account_picture(c, &path).await,
        Command::Ssh(on) => system::set_ssh(c, on).await,
        Command::Refresh
        | Command::Volume(_)
        | Command::Mute(_)
        | Command::ScanStorage
        | Command::CheckUpdates
        | Command::LaunchApp(_)
        | Command::Proxy(_)
        | Command::HighContrast(_)
        | Command::ScreenReader(_) => Ok(()),
    };
    result.map_err(|e| e.to_string())
}

/// Desliga (ou religa) todos os rádios: Wi-Fi, celular e Bluetooth.
async fn set_airplane(c: &Connection, on: bool) -> zbus::Result<()> {
    network::set_nm(c, "WirelessEnabled", !on).await?;
    let _ = network::set_nm(c, "WwanEnabled", !on).await;
    let _ = devices::set_bluetooth(c, !on).await;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failure_messages_are_short_and_say_what_to_do() {
        let connect = Command::Connect { ssid: "x".into(), password: "y".into(), ap: "/".into() };
        assert_eq!(connect.failure_message(), "Não foi possível conectar. Verifique a senha e tente novamente.");
        assert_eq!(Command::DeviceName("x".into()).failure_message(), "Não foi possível renomear o telefone. Tente outro nome.");
        assert_eq!(Command::Bluetooth(true).failure_message(), "Não foi possível alterar o Bluetooth. Tente novamente.");
    }

    #[test]
    fn failure_messages_never_use_a_dash() {
        let commands = [
            Command::Refresh,
            Command::Wifi(true),
            Command::Scan,
            Command::Hotspot { on: true, ssid: String::new(), password: String::new() },
            Command::NetworkMode(4),
            Command::Ssh(true),
            Command::LaunchApp("x".into()),
            Command::Language("pt_BR.UTF-8".into()),
        ];
        assert!(commands.iter().all(|c| !c.failure_message().contains('—')));
    }

    #[test]
    fn default_state_has_unknown_readings() {
        let s = State::default();
        assert_eq!(s.battery, -1);
        assert_eq!(s.volume, -1);
        assert!(s.brightness < 0.0);
    }
}
