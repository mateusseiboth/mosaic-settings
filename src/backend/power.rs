//! Energia: bateria (UPower), economia de bateria (power-profiles-daemon),
//! brilho da tela (sysfs + logind) e sensor de luz ambiente.

use serde::Serialize;
use zbus::{Connection, Proxy};

use super::dbus::proxy;

const SAVER_PROFILE: &str = "power-saver";
const BALANCED_PROFILE: &str = "balanced";

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Power {
    /// O sistema tem perfis de energia (dá para ligar a economia de verdade).
    pub saver_available: bool,
    pub saver: bool,
    pub light_sensor: bool,
}

pub fn is_power_saver(profile: &str) -> bool {
    profile == SAVER_PROFILE
}

pub fn profile_for(saver: bool) -> &'static str {
    if saver { SAVER_PROFILE } else { BALANCED_PROFILE }
}

/// `UPowerDeviceState`: carregando, cheia ou esperando para carregar.
pub fn is_charging(state: u32) -> bool {
    matches!(state, 1 | 4 | 5)
}

/// Um dispositivo IIO com leitura de luz (`in_illuminance_*`).
pub fn is_light_sensor(files: &[String]) -> bool {
    files.iter().any(|f| f.starts_with("in_illuminance"))
}

// ---------------------------------------------------------------------------
// Leitura e ações

/// Onde o power-profiles-daemon atende: o nome novo e o antigo.
const PROFILE_SERVICES: [(&str, &str, &str); 2] = [
    ("org.freedesktop.UPower.PowerProfiles", "/org/freedesktop/UPower/PowerProfiles", "org.freedesktop.UPower.PowerProfiles"),
    ("net.hadess.PowerProfiles", "/net/hadess/PowerProfiles", "net.hadess.PowerProfiles"),
];

async fn profiles_proxy(c: &Connection) -> Option<Proxy<'static>> {
    for (dest, path, iface) in PROFILE_SERVICES {
        let Ok(p) = proxy(c, dest, path, iface).await else { continue };
        if p.get_property::<String>("ActiveProfile").await.is_ok() {
            return Some(p);
        }
    }
    None
}

pub async fn read_power(c: Option<&Connection>) -> Power {
    let base = Power { light_sensor: has_light_sensor(), ..Default::default() };
    let Some(c) = c else { return base };
    let Some(p) = profiles_proxy(c).await else { return base };
    let profile: String = p.get_property("ActiveProfile").await.unwrap_or_default();
    Power { saver_available: true, saver: is_power_saver(&profile), ..base }
}

/// Liga ou desliga o perfil de economia, quando o sistema tem perfis.
pub async fn set_power_saver(c: &Connection, on: bool) -> zbus::Result<()> {
    let Some(p) = profiles_proxy(c).await else { return Ok(()) };
    p.set_property("ActiveProfile", profile_for(on)).await.map_err(Into::into)
}

fn has_light_sensor() -> bool {
    let Ok(dir) = std::fs::read_dir("/sys/bus/iio/devices") else { return false };
    dir.flatten().any(|dev| {
        let files: Vec<String> = std::fs::read_dir(dev.path())
            .map(|d| d.flatten().map(|f| f.file_name().to_string_lossy().into_owned()).collect())
            .unwrap_or_default();
        is_light_sensor(&files)
    })
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Battery {
    pub percent: i32,
    pub charging: bool,
    /// Segundos até esvaziar (descarregando) ou encher (carregando), 0 se não se sabe.
    pub seconds: i64,
}

pub async fn read_battery(c: &Connection) -> Option<Battery> {
    let p = proxy(c, "org.freedesktop.UPower", "/org/freedesktop/UPower/devices/DisplayDevice", "org.freedesktop.UPower.Device")
        .await
        .ok()?;
    if !p.get_property::<bool>("IsPresent").await.unwrap_or(false) {
        return None;
    }
    let state: u32 = p.get_property("State").await.unwrap_or(0);
    let time_property = if state == 1 { "TimeToFull" } else { "TimeToEmpty" };
    Some(Battery {
        percent: p.get_property::<f64>("Percentage").await.map(|v| v.round() as i32).unwrap_or(-1),
        charging: is_charging(state),
        seconds: p.get_property(time_property).await.unwrap_or(0),
    })
}

/// (atual, máximo, nome do dispositivo) do primeiro backlight.
pub fn backlight() -> Option<(u32, u32, String)> {
    let dir = std::fs::read_dir("/sys/class/backlight").ok()?.flatten().next()?.path();
    let read = |f: &str| std::fs::read_to_string(dir.join(f)).ok()?.trim().parse::<u32>().ok();
    let max = read("max_brightness")?.max(1);
    Some((read("brightness")?, max, dir.file_name()?.to_string_lossy().into_owned()))
}

/// Brilho de 0 a 1, ou -1 quando a tela não deixa ajustar.
pub fn read_brightness() -> f64 {
    backlight().map(|(cur, max, _)| cur as f64 / max as f64).unwrap_or(-1.0)
}

pub async fn set_brightness(c: &Connection, value: f64) -> zbus::Result<()> {
    let Some((_, max, name)) = backlight() else { return Ok(()) };
    let level = ((value.clamp(0.0, 1.0) * max as f64).round() as u32).max(1);
    proxy(c, "org.freedesktop.login1", "/org/freedesktop/login1/session/auto", "org.freedesktop.login1.Session")
        .await?
        .call::<_, _, ()>("SetBrightness", &("backlight", name.as_str(), level))
        .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn power_saver_is_the_power_saver_profile() {
        assert!(is_power_saver("power-saver"));
        assert!(!is_power_saver("balanced"));
        assert!(!is_power_saver("performance"));
        assert!(!is_power_saver(""));
    }

    #[test]
    fn profile_for_maps_back() {
        assert_eq!(profile_for(true), "power-saver");
        assert_eq!(profile_for(false), "balanced");
        assert!(is_power_saver(profile_for(true)));
    }

    #[test]
    fn charging_states() {
        assert!(is_charging(1)); // carregando
        assert!(is_charging(4)); // cheia
        assert!(is_charging(5)); // esperando para carregar
        assert!(!is_charging(2)); // descarregando
        assert!(!is_charging(0));
    }

    #[test]
    fn light_sensor_needs_an_illuminance_channel() {
        let files = |l: &[&str]| l.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert!(is_light_sensor(&files(&["name", "in_illuminance_raw"])));
        assert!(is_light_sensor(&files(&["in_illuminance_input"])));
        assert!(!is_light_sensor(&files(&["name", "in_accel_x_raw"])));
        assert!(!is_light_sensor(&[]));
    }
}
