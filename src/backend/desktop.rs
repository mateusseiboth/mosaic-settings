//! Configurações que valem para os apps de desktop (GTK, Firefox…) além dos
//! do Mosaic, gravadas com gsettings: proxy, alto contraste e o leitor de
//! tela (Narrador, com o Orca).

use serde::Serialize;

/// Um servidor proxy para HTTP e HTTPS (como no telefone: um só).
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Proxy {
    pub on: bool,
    pub host: String,
    pub port: u16,
}

/// Uma chave do gsettings: esquema, chave e o valor já no formato GVariant.
pub type Setting = (&'static str, &'static str, String);

const PROXY: &str = "org.gnome.system.proxy";
const PROXY_HTTP: &str = "org.gnome.system.proxy.http";
const PROXY_HTTPS: &str = "org.gnome.system.proxy.https";
const A11Y_INTERFACE: &str = "org.gnome.desktop.a11y.interface";
const A11Y_APPLICATIONS: &str = "org.gnome.desktop.a11y.applications";

fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\\', "\\\\").replace('\'', "\\'"))
}

/// O que gravar para ligar (com servidor e porta) ou desligar o proxy.
pub fn proxy_settings(proxy: &Proxy) -> Vec<Setting> {
    if !proxy.on {
        return vec![(PROXY, "mode", quoted("none"))];
    }
    vec![
        (PROXY, "mode", quoted("manual")),
        (PROXY_HTTP, "host", quoted(&proxy.host)),
        (PROXY_HTTP, "port", proxy.port.to_string()),
        (PROXY_HTTPS, "host", quoted(&proxy.host)),
        (PROXY_HTTPS, "port", proxy.port.to_string()),
    ]
}

/// Um valor como o `gsettings get` imprime, sem as aspas.
pub fn unquote(value: &str) -> String {
    value.trim().trim_matches('\'').to_string()
}

/// O proxy a partir do que o gsettings guarda.
pub fn parse_proxy(mode: &str, host: &str, port: &str) -> Proxy {
    Proxy {
        on: unquote(mode) == "manual",
        host: unquote(host),
        port: unquote(port).parse().unwrap_or(0),
    }
}

/// Servidor e porta que dá para usar.
pub fn is_valid_proxy(host: &str, port: u16) -> bool {
    let host = host.trim();
    port > 0 && !host.is_empty() && !host.contains(char::is_whitespace)
}

pub fn high_contrast_settings(on: bool) -> Vec<Setting> {
    vec![(A11Y_INTERFACE, "high-contrast", on.to_string())]
}

pub fn screen_reader_settings(on: bool) -> Vec<Setting> {
    vec![(A11Y_APPLICATIONS, "screen-reader-enabled", on.to_string())]
}

// ---------------------------------------------------------------------------
// gsettings e Orca

fn gsettings_get(schema: &str, key: &str) -> String {
    std::process::Command::new("gsettings")
        .args(["get", schema, key])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}

pub fn apply(settings: &[Setting]) -> Result<(), String> {
    for (schema, key, value) in settings {
        let status = std::process::Command::new("gsettings")
            .args(["set", schema, key, value])
            .status()
            .map_err(|e| format!("gsettings: {e}"))?;
        if !status.success() {
            return Err(format!("gsettings set {schema} {key} falhou"));
        }
    }
    Ok(())
}

pub fn read_proxy() -> Proxy {
    parse_proxy(&gsettings_get(PROXY, "mode"), &gsettings_get(PROXY_HTTP, "host"), &gsettings_get(PROXY_HTTP, "port"))
}

pub fn set_proxy(proxy: &Proxy) -> Result<(), String> {
    if proxy.on && !is_valid_proxy(&proxy.host, proxy.port) {
        return Err("proxy inválido".into());
    }
    apply(&proxy_settings(proxy))
}

/// O Orca está instalado (sem ele não há Narrador)?
pub fn has_screen_reader() -> bool {
    std::env::var_os("PATH")
        .map(|paths| std::env::split_paths(&paths).any(|dir| dir.join("orca").is_file()))
        .unwrap_or(false)
}

/// Liga o Narrador (o Orca, que fala o que a tela mostra) ou o desliga.
pub fn set_screen_reader(on: bool) -> Result<(), String> {
    apply(&screen_reader_settings(on))?;
    let args: &[&str] = if on { &["--replace"] } else { &["--quit"] };
    std::process::Command::new("orca")
        .args(args)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("orca: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn proxy(on: bool, host: &str, port: u16) -> Proxy {
        Proxy { on, host: host.into(), port }
    }

    #[test]
    fn proxy_off_only_turns_the_mode_off() {
        assert_eq!(proxy_settings(&proxy(false, "x", 1)), vec![(PROXY, "mode", "'none'".to_string())]);
    }

    #[test]
    fn proxy_on_sets_the_same_server_for_http_and_https() {
        let settings = proxy_settings(&proxy(true, "10.0.0.1", 3128));
        assert_eq!(settings[0], (PROXY, "mode", "'manual'".to_string()));
        assert!(settings.contains(&(PROXY_HTTP, "host", "'10.0.0.1'".to_string())));
        assert!(settings.contains(&(PROXY_HTTP, "port", "3128".to_string())));
        assert!(settings.contains(&(PROXY_HTTPS, "host", "'10.0.0.1'".to_string())));
        assert!(settings.contains(&(PROXY_HTTPS, "port", "3128".to_string())));
    }

    #[test]
    fn quotes_in_a_host_are_escaped() {
        assert_eq!(quoted("a'b"), "'a\\'b'");
    }

    #[test]
    fn parse_proxy_reads_gsettings_output() {
        assert_eq!(parse_proxy("'manual'", "'proxy.lan'", "8080"), proxy(true, "proxy.lan", 8080));
        assert_eq!(parse_proxy("'none'", "''", "0"), proxy(false, "", 0));
        assert_eq!(parse_proxy("", "", ""), proxy(false, "", 0));
    }

    #[test]
    fn a_proxy_needs_a_server_and_a_port() {
        assert!(is_valid_proxy("proxy.lan", 8080));
        assert!(!is_valid_proxy("", 8080));
        assert!(!is_valid_proxy("proxy lan", 8080));
        assert!(!is_valid_proxy("proxy.lan", 0));
    }

    #[test]
    fn high_contrast_and_screen_reader_keys() {
        assert_eq!(high_contrast_settings(true), vec![(A11Y_INTERFACE, "high-contrast", "true".to_string())]);
        assert_eq!(
            screen_reader_settings(false),
            vec![(A11Y_APPLICATIONS, "screen-reader-enabled", "false".to_string())]
        );
    }
}
