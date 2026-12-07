//! Dispositivos: Bluetooth (BlueZ) e a saída de áudio (wpctl).

use serde::Serialize;
use zbus::Connection;

use super::dbus::{managed, prop, proxy};

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct BtDevice {
    pub name: String,
    pub paired: bool,
    pub connected: bool,
    pub icon: String,
    pub path: String,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Bluetooth {
    pub available: bool,
    pub enabled: bool,
    pub devices: Vec<BtDevice>,
}

const BLUEZ: &str = "org.bluez";

pub async fn read_bluetooth(c: &Connection) -> Bluetooth {
    let Ok(objs) = managed(c, BLUEZ, "/").await else { return Bluetooth::default() };
    let mut bt = Bluetooth::default();
    for (path, ifaces) in &objs {
        if let Some(a) = ifaces.get("org.bluez.Adapter1") {
            bt.available = true;
            bt.enabled = prop(a, "Powered").unwrap_or(false);
        }
        let Some(d) = ifaces.get("org.bluez.Device1") else { continue };
        if !prop::<bool>(d, "Paired").unwrap_or(false) {
            continue;
        }
        bt.devices.push(BtDevice {
            name: prop::<String>(d, "Alias").or_else(|| prop(d, "Name")).unwrap_or_default(),
            paired: true,
            connected: prop(d, "Connected").unwrap_or(false),
            icon: prop(d, "Icon").unwrap_or_default(),
            path: path.to_string(),
        });
    }
    bt.devices.sort_by_key(|d| d.name.to_lowercase());
    bt
}

pub async fn set_bluetooth(c: &Connection, on: bool) -> zbus::Result<()> {
    let objs = managed(c, BLUEZ, "/").await?;
    for (path, _) in objs.iter().filter(|(_, i)| i.contains_key("org.bluez.Adapter1")) {
        proxy(c, BLUEZ, path.as_str(), "org.bluez.Adapter1").await?.set_property("Powered", on).await?;
    }
    Ok(())
}

pub async fn connect_device(c: &Connection, path: &str, connect: bool) -> zbus::Result<()> {
    let method = if connect { "Connect" } else { "Disconnect" };
    proxy(c, BLUEZ, path, "org.bluez.Device1").await?.call::<_, _, ()>(method, &()).await
}

/// (volume de 0 a 100, mudo) da saída padrão.
pub fn read_volume() -> Option<(i32, bool)> {
    let out = std::process::Command::new("wpctl").args(["get-volume", "@DEFAULT_AUDIO_SINK@"]).output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let v: f64 = text.split_whitespace().nth(1)?.parse().ok()?;
    Some(((v * 100.0).round() as i32, text.contains("MUTED")))
}

fn wpctl(args: &[&str]) {
    let _ = std::process::Command::new("wpctl").args(args).status();
}

pub fn set_volume(value: f64) {
    wpctl(&["set-volume", "@DEFAULT_AUDIO_SINK@", &format!("{:.2}", value.clamp(0.0, 1.0))]);
}

pub fn set_mute(on: bool) {
    wpctl(&["set-mute", "@DEFAULT_AUDIO_SINK@", if on { "1" } else { "0" }]);
}
