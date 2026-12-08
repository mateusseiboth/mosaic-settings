//! Dados inventados para as capturas de tela (MOSAIC_SETTINGS_DEMO=1): a
//! documentação nunca mostra as redes, os aparelhos ou o telefone de verdade.

use super::apps::AppEntry;
use super::devices::BtDevice;
use super::format::format_bytes;
use super::locale::LocaleInfo;
use super::network::{Cellular, DataUsage, Hotspot, VpnConnection, WifiNetwork};
use super::power::Power;
use super::storage::{build_storage, DiskUsage};
use super::system::{About, Account, Developer, PackageUpdate, Updates};
use super::State;

const GIB: u64 = 1024 * 1024 * 1024;
const MIB: u64 = 1024 * 1024;

pub fn apps() -> Vec<AppEntry> {
    let app = |id: &str, name: &str| AppEntry { id: id.into(), name: name.into(), exec: String::new() };
    vec![
        app("org.mosaic.Camera", "Câmera"),
        app("org.mosaic.Settings", "Configurações"),
        app("org.mosaic.Photos", "Fotos"),
        app("org.mosaic.Messaging", "Mensagens"),
        app("org.mosaic.Music", "Música"),
        app("org.mosaic.Video", "Vídeos"),
    ]
}

fn networks() -> Vec<WifiNetwork> {
    let net = |ssid: &str, strength: u8, secured: bool, active: bool, saved: bool| WifiNetwork {
        ssid: ssid.into(),
        strength,
        secured,
        active,
        saved,
        path: "/".into(),
    };
    vec![
        net("Casa", 92, true, true, true),
        net("Cafeteria Central", 70, false, false, false),
        net("Escritório", 55, true, false, true),
        net("Vizinho 5G", 31, true, false, false),
    ]
}

fn bt_devices() -> Vec<BtDevice> {
    let device = |name: &str, connected: bool, icon: &str| BtDevice {
        name: name.into(),
        paired: true,
        connected,
        icon: icon.into(),
        path: "/".into(),
    };
    vec![device("Fones de ouvido", true, "audio-headphones"), device("Carro", false, "audio-card")]
}

fn usage(name: &str, bytes: u64) -> DataUsage {
    DataUsage { name: name.into(), bytes, label: format_bytes(bytes) }
}

pub fn state(apps: Vec<AppEntry>) -> State {
    let folders = [("Imagens", 9 * GIB), ("Músicas", 6 * GIB), ("Vídeos", 4 * GIB), ("Downloads", 800 * MIB), ("Documentos", 120 * MIB)]
        .map(|(n, b)| (n.to_string(), b));
    State {
        wifi_enabled: true,
        wwan_enabled: true,
        networks: networks(),
        bt_available: true,
        bt_enabled: true,
        bt_devices: bt_devices(),
        brightness: 0.6,
        battery: 78,
        charging: false,
        battery_time: 6 * 3600 + 40 * 60,
        volume: 60,
        muted: false,
        ntp: true,
        timezone: "America/Campo_Grande".into(),
        about: About {
            hostname: "Lumia do Mateus".into(),
            os: "Arch Linux ARM".into(),
            kernel: "7.2.9".into(),
            model: "Xiaomi 11 Lite 5G NE".into(),
            cpu: "Qualcomm SM7325 (8 núcleos)".into(),
            memory: "7,4 GB".into(),
            storage: "112 GB".into(),
            version: env!("CARGO_PKG_VERSION").into(),
        },
        power: Power { saver_available: true, saver: false, light_sensor: true },
        cellular: Cellular {
            available: true,
            status: "Conectado".into(),
            operator: "Operadora".into(),
            number: String::new(),
            has_connection: true,
            roaming_allowed: false,
            generation: 4,
            generations: vec![4, 3, 2],
        },
        data_usage: vec![usage("Celular", 412 * MIB), usage("Wi-Fi", 3 * GIB + 300 * MIB)],
        vpns: vec![VpnConnection { name: "Trabalho".into(), uuid: "demo".into(), active: false }],
        hotspot: Hotspot { available: true, active: false, ssid: "Lumia do Mateus".into(), password: "senha1234".into() },
        storage: build_storage(DiskUsage { total: 112 * GIB, free: 74 * GIB }, &folders),
        account: Account { user: "mateus".into(), name: "Mateus".into(), picture: String::new() },
        locale: LocaleInfo {
            language: "pt_BR.UTF-8".into(),
            language_name: "Português (Brasil)".into(),
            formats: "pt_BR.UTF-8".into(),
            formats_name: "Português (Brasil)".into(),
        },
        developer: Developer { ssh_available: true, ssh_active: false, addresses: vec!["192.168.0.20".into()] },
        updates: Updates {
            checked: true,
            packages: vec![PackageUpdate { name: "linux".into(), version: "7.2.10-1".into() }],
            ..Default::default()
        },
        apps,
    }
}
