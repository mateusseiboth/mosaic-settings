//! Sistema: informações do telefone (Sobre), nome do dispositivo
//! (hostname1), conta do usuário (AccountsService), atualizações de
//! pacotes e acesso remoto (SSH pelo systemd).

use std::path::Path;

use serde::Serialize;
use zbus::{Connection, OwnedObjectPath, Proxy};

use super::dbus::{failure, proxy, proxy_at};
use super::format::format_bytes;
use super::storage::disk_usage;

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct About {
    pub hostname: String,
    pub os: String,
    pub kernel: String,
    pub model: String,
    pub cpu: String,
    pub memory: String,
    pub storage: String,
    pub version: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct PackageUpdate {
    pub name: String,
    pub version: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Updates {
    pub checking: bool,
    pub checked: bool,
    /// Quando foi a última verificação (segundos desde 1970), 0 se nunca.
    pub checked_at: u64,
    pub failed: bool,
    pub packages: Vec<PackageUpdate>,
}

/// `PRETTY_NAME` do os-release.
pub fn parse_os_release(text: &str) -> String {
    text.lines()
        .find_map(|l| l.strip_prefix("PRETTY_NAME="))
        .map(|v| v.trim().trim_matches('"').to_string())
        .unwrap_or_default()
}

/// Nome do processador em `/proc/cpuinfo`, ou "N núcleos".
pub fn parse_cpu(cpuinfo: &str) -> String {
    let named = cpuinfo
        .lines()
        .find_map(|l| l.strip_prefix("model name").or_else(|| l.strip_prefix("Hardware")))
        .and_then(|l| l.split_once(':'))
        .map(|(_, v)| v.trim().to_string())
        .filter(|v| !v.is_empty());
    named.unwrap_or_else(|| {
        let cores = cpuinfo.lines().filter(|l| l.starts_with("processor")).count();
        format!("{cores} núcleos")
    })
}

/// `MemTotal` de `/proc/meminfo`, em bytes.
pub fn parse_mem_total(meminfo: &str) -> u64 {
    meminfo
        .lines()
        .find_map(|l| l.strip_prefix("MemTotal:"))
        .and_then(|v| v.split_whitespace().next()?.parse::<u64>().ok())
        .map_or(0, |kb| kb * 1024)
}

/// Nome que o hostnamed aceita a partir do que a pessoa digitou:
/// minúsculas sem acento, espaços viram hífen, até 63 caracteres.
pub fn normalize_hostname(name: &str) -> Option<String> {
    let mapped: String = name.trim().to_lowercase().chars().filter_map(map_hostname_char).collect();
    let mut collapsed = String::new();
    for c in mapped.chars() {
        let is_repeated_hyphen = c == '-' && collapsed.ends_with('-');
        if !is_repeated_hyphen {
            collapsed.push(c);
        }
    }
    let cut: String = collapsed.trim_matches('-').chars().take(63).collect();
    let out = cut.trim_end_matches('-');
    (!out.is_empty()).then(|| out.to_string())
}

const ACCENTS: [(&str, char); 7] = [
    ("áàâãä", 'a'),
    ("éèêë", 'e'),
    ("íìîï", 'i'),
    ("óòôõö", 'o'),
    ("úùûü", 'u'),
    ("ç", 'c'),
    ("ñ", 'n'),
];

/// Um caractere minúsculo do nome digitado no que o hostname aceita
/// (None para descartar).
fn map_hostname_char(c: char) -> Option<char> {
    if c.is_ascii_alphanumeric() {
        return Some(c);
    }
    if c.is_whitespace() || matches!(c, '-' | '_' | '.') {
        return Some('-');
    }
    ACCENTS.iter().find(|(from, _)| from.contains(c)).map(|(_, to)| *to)
}

/// Nome completo (primeiro campo do GECOS) de `user` em `/etc/passwd`.
pub fn parse_gecos_name(passwd: &str, user: &str) -> Option<String> {
    passwd
        .lines()
        .map(|l| l.split(':').collect::<Vec<_>>())
        .find(|fields| fields.first() == Some(&user))
        .and_then(|fields| fields.get(4).map(|g| g.split(',').next().unwrap_or("").trim().to_string()))
        .filter(|name| !name.is_empty())
}

/// `checkupdates` e `pacman -Qu`: "nome antiga -> nova".
pub fn parse_pacman_updates(output: &str) -> Vec<PackageUpdate> {
    output
        .lines()
        .filter_map(|l| match l.split_whitespace().collect::<Vec<_>>()[..] {
            [name, _, "->", new] => Some(PackageUpdate { name: name.into(), version: new.into() }),
            _ => None,
        })
        .collect()
}

/// `dnf check-update`: "nome.arquitetura versão repositório".
pub fn parse_dnf_updates(output: &str) -> Vec<PackageUpdate> {
    output
        .lines()
        .take_while(|l| !l.starts_with("Obsoleting"))
        .filter_map(|l| match l.split_whitespace().collect::<Vec<_>>()[..] {
            [package, version, _repo] => {
                let name = package.rsplit_once('.').map_or(package, |(n, _)| n);
                Some(PackageUpdate { name: name.into(), version: version.into() })
            }
            _ => None,
        })
        .collect()
}

/// Estado do systemd em que o serviço está no ar (ou subindo).
pub fn is_unit_running(active_state: &str) -> bool {
    matches!(active_state, "active" | "activating" | "reloading")
}

// ---------------------------------------------------------------------------
// Sobre

fn read_file(path: &str) -> String {
    std::fs::read_to_string(path).unwrap_or_default()
}

fn read_model() -> String {
    let model = read_file("/sys/firmware/devicetree/base/model").trim_end_matches('\0').trim().to_string();
    if !model.is_empty() {
        return model;
    }
    let vendor = read_file("/sys/class/dmi/id/sys_vendor");
    let product = read_file("/sys/class/dmi/id/product_name");
    format!("{} {}", vendor.trim(), product.trim()).trim().to_string()
}

const HOSTNAMED: (&str, &str, &str) = ("org.freedesktop.hostname1", "/org/freedesktop/hostname1", "org.freedesktop.hostname1");

/// O nome que a pessoa deu ao telefone (o "bonito"), ou o hostname.
async fn read_device_name(c: Option<&Connection>) -> String {
    let fallback = read_file("/etc/hostname").trim().to_string();
    let Some(c) = c else { return fallback };
    let Ok(h) = proxy(c, HOSTNAMED.0, HOSTNAMED.1, HOSTNAMED.2).await else { return fallback };
    let pretty: String = h.get_property("PrettyHostname").await.unwrap_or_default();
    let hostname: String = h.get_property("StaticHostname").await.unwrap_or_default();
    [pretty, hostname, fallback].into_iter().find(|n| !n.trim().is_empty()).unwrap_or_default()
}

pub async fn read_about(c: Option<&Connection>) -> About {
    let disk = disk_usage(Path::new("/")).unwrap_or_default();
    About {
        hostname: read_device_name(c).await,
        os: parse_os_release(&read_file("/etc/os-release")),
        kernel: read_file("/proc/sys/kernel/osrelease").trim().to_string(),
        model: read_model(),
        cpu: parse_cpu(&read_file("/proc/cpuinfo")),
        memory: format_bytes(parse_mem_total(&read_file("/proc/meminfo"))),
        storage: format_bytes(disk.total),
        version: env!("CARGO_PKG_VERSION").to_string(),
    }
}

/// Grava o nome como a pessoa digitou e o hostname derivado dele.
pub async fn set_device_name(c: &Connection, name: &str) -> zbus::Result<()> {
    let hostname = normalize_hostname(name).ok_or_else(|| failure("nome inválido"))?;
    let h = proxy(c, HOSTNAMED.0, HOSTNAMED.1, HOSTNAMED.2).await?;
    h.call::<_, _, ()>("SetPrettyHostname", &(name.trim(), true)).await?;
    h.call::<_, _, ()>("SetStaticHostname", &(hostname.as_str(), true)).await
}

// ---------------------------------------------------------------------------
// Conta

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Account {
    pub user: String,
    pub name: String,
    /// Caminho da foto, "" sem foto.
    pub picture: String,
}

const ACCOUNTS: &str = "org.freedesktop.Accounts";

fn current_user() -> String {
    std::env::var("USER").unwrap_or_default()
}

async fn account_proxy(c: &Connection) -> zbus::Result<Proxy<'static>> {
    let accounts = proxy(c, ACCOUNTS, "/org/freedesktop/Accounts", ACCOUNTS).await?;
    let path: OwnedObjectPath = accounts.call("FindUserByName", &(current_user(),)).await?;
    proxy_at(c, ACCOUNTS, path, "org.freedesktop.Accounts.User").await
}

pub async fn read_account(c: Option<&Connection>) -> Account {
    let user = current_user();
    let base = Account { name: parse_gecos_name(&read_file("/etc/passwd"), &user).unwrap_or_default(), user, picture: String::new() };
    let Some(c) = c else { return base };
    let Ok(u) = account_proxy(c).await else { return base };
    let name: String = u.get_property("RealName").await.unwrap_or_default();
    let picture: String = u.get_property("IconFile").await.unwrap_or_default();
    Account {
        name: if name.trim().is_empty() { base.name } else { name },
        picture: if Path::new(&picture).is_file() { picture } else { String::new() },
        user: base.user,
    }
}

pub async fn set_real_name(c: &Connection, name: &str) -> zbus::Result<()> {
    account_proxy(c).await?.call::<_, _, ()>("SetRealName", &(name.trim(),)).await
}

pub async fn set_account_picture(c: &Connection, path: &str) -> zbus::Result<()> {
    account_proxy(c).await?.call::<_, _, ()>("SetIconFile", &(path,)).await
}

// ---------------------------------------------------------------------------
// Atualizações

struct UpdateTool {
    program: &'static str,
    args: &'static [&'static str],
    /// Códigos de saída que não são erro (com e sem atualizações).
    ok_codes: &'static [i32],
    parse: fn(&str) -> Vec<PackageUpdate>,
}

/// Na ordem de preferência; nenhuma precisa de administrador e nenhuma instala nada.
const UPDATE_TOOLS: [UpdateTool; 3] = [
    UpdateTool { program: "checkupdates", args: &[], ok_codes: &[0, 2], parse: parse_pacman_updates },
    UpdateTool { program: "dnf", args: &["-q", "check-update"], ok_codes: &[0, 100], parse: parse_dnf_updates },
    UpdateTool { program: "pacman", args: &["-Qu"], ok_codes: &[0, 1], parse: parse_pacman_updates },
];

/// Pacotes com versão nova, pela primeira ferramenta que existir.
pub fn check_updates() -> Result<Vec<PackageUpdate>, String> {
    for tool in &UPDATE_TOOLS {
        let Ok(out) = std::process::Command::new(tool.program).args(tool.args).output() else { continue };
        let code = out.status.code().unwrap_or(-1);
        if !tool.ok_codes.contains(&code) {
            return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
        }
        return Ok((tool.parse)(&String::from_utf8_lossy(&out.stdout)));
    }
    Err("nenhuma ferramenta de pacotes".into())
}

// ---------------------------------------------------------------------------
// Para desenvolvedores

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Developer {
    pub ssh_available: bool,
    pub ssh_active: bool,
    pub addresses: Vec<String>,
}

const SYSTEMD: (&str, &str, &str) = ("org.freedesktop.systemd1", "/org/freedesktop/systemd1", "org.freedesktop.systemd1.Manager");
/// O nome do serviço muda entre distribuições.
const SSH_UNITS: [&str; 2] = ["sshd.service", "ssh.service"];

/// O serviço de SSH instalado: nome e estado (`ActiveState`).
async fn find_ssh(c: &Connection) -> Option<(&'static str, String)> {
    let manager = proxy(c, SYSTEMD.0, SYSTEMD.1, SYSTEMD.2).await.ok()?;
    for name in SSH_UNITS {
        let Ok(path) = manager.call::<_, _, OwnedObjectPath>("LoadUnit", &(name,)).await else { continue };
        let Ok(unit) = proxy(c, SYSTEMD.0, path.as_str(), "org.freedesktop.systemd1.Unit").await else { continue };
        let load_state: String = unit.get_property("LoadState").await.unwrap_or_default();
        if load_state != "loaded" {
            continue;
        }
        return Some((name, unit.get_property("ActiveState").await.unwrap_or_default()));
    }
    None
}

pub async fn read_developer(c: Option<&Connection>) -> Developer {
    let base = Developer { addresses: super::network::read_addresses(), ..Default::default() };
    let Some(c) = c else { return base };
    let Some((_, state)) = find_ssh(c).await else { return base };
    Developer { ssh_available: true, ssh_active: is_unit_running(&state), ..base }
}

pub async fn set_ssh(c: &Connection, on: bool) -> zbus::Result<()> {
    let (name, _) = find_ssh(c).await.ok_or_else(|| failure("sem SSH"))?;
    let method = if on { "StartUnit" } else { "StopUnit" };
    let manager = proxy(c, SYSTEMD.0, SYSTEMD.1, SYSTEMD.2).await?;
    let _: OwnedObjectPath = manager.call(method, &(name, "replace")).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_running_states() {
        assert!(is_unit_running("active"));
        assert!(is_unit_running("activating"));
        assert!(!is_unit_running("inactive"));
        assert!(!is_unit_running("failed"));
    }

    #[test]
    fn os_release_pretty_name_without_quotes() {
        let text = "NAME=\"Arch Linux ARM\"\nPRETTY_NAME=\"Arch Linux ARM\"\nID=archarm\n";
        assert_eq!(parse_os_release(text), "Arch Linux ARM");
        assert_eq!(parse_os_release("PRETTY_NAME=Fedora\n"), "Fedora");
        assert_eq!(parse_os_release(""), "");
    }

    #[test]
    fn cpu_uses_model_name_or_hardware() {
        assert_eq!(parse_cpu("processor\t: 0\nmodel name\t: AMD Ryzen 7\n"), "AMD Ryzen 7");
        assert_eq!(parse_cpu("processor\t: 0\nHardware\t: Qualcomm SM7325\n"), "Qualcomm SM7325");
    }

    #[test]
    fn cpu_falls_back_to_the_core_count() {
        let text = "processor\t: 0\nBogoMIPS\t: 38.40\n\nprocessor\t: 1\n";
        assert_eq!(parse_cpu(text), "2 núcleos");
    }

    #[test]
    fn mem_total_in_bytes() {
        assert_eq!(parse_mem_total("MemTotal:        7864320 kB\nMemFree: 1 kB\n"), 7_864_320 * 1024);
        assert_eq!(parse_mem_total(""), 0);
    }

    #[test]
    fn hostname_is_normalized() {
        assert_eq!(normalize_hostname("Celular do Mateus").as_deref(), Some("celular-do-mateus"));
        assert_eq!(normalize_hostname("João's Phone!").as_deref(), Some("joaos-phone"));
        assert_eq!(normalize_hostname("  lisa  ").as_deref(), Some("lisa"));
        assert_eq!(normalize_hostname("a  b").as_deref(), Some("a-b"));
        assert_eq!(normalize_hostname("Ação").as_deref(), Some("acao"));
    }

    #[test]
    fn hostname_rejects_empty_results() {
        assert_eq!(normalize_hostname(""), None);
        assert_eq!(normalize_hostname("---"), None);
        assert_eq!(normalize_hostname("!!!"), None);
    }

    #[test]
    fn hostname_is_cut_at_63_without_a_trailing_hyphen() {
        let long = format!("{}-b", "a".repeat(62));
        let out = normalize_hostname(&long).unwrap();
        assert_eq!(out, "a".repeat(62));
        assert_eq!(normalize_hostname(&"x".repeat(80)).unwrap().len(), 63);
    }

    #[test]
    fn gecos_name_is_the_first_field() {
        let passwd = "root:x:0:0::/root:/bin/bash\nmateus:x:1000:1000:Mateus Seiboth,,,:/home/mateus:/bin/zsh\n";
        assert_eq!(parse_gecos_name(passwd, "mateus").as_deref(), Some("Mateus Seiboth"));
        assert_eq!(parse_gecos_name(passwd, "root"), None);
        assert_eq!(parse_gecos_name(passwd, "ninguem"), None);
    }

    #[test]
    fn pacman_updates_keep_the_new_version() {
        let out = "linux 7.2.8-1 -> 7.2.9-1\nqt6-base 6.9.0-1 -> 6.9.1-1\n\n";
        assert_eq!(
            parse_pacman_updates(out),
            vec![
                PackageUpdate { name: "linux".into(), version: "7.2.9-1".into() },
                PackageUpdate { name: "qt6-base".into(), version: "6.9.1-1".into() },
            ]
        );
        assert!(parse_pacman_updates("").is_empty());
    }

    #[test]
    fn dnf_updates_drop_the_architecture_and_the_noise() {
        let out = "Last metadata expiration check: 0:10:00 ago.\n\n\
                   kernel.x86_64        7.2.9-300.fc45        updates\n\
                   qt6-qtbase.aarch64   6.9.1-1.fc45          updates\n\
                   Obsoleting Packages\n\
                   old.noarch           1.0-1                 updates\n";
        assert_eq!(
            parse_dnf_updates(out),
            vec![
                PackageUpdate { name: "kernel".into(), version: "7.2.9-300.fc45".into() },
                PackageUpdate { name: "qt6-qtbase".into(), version: "6.9.1-1.fc45".into() },
            ]
        );
    }
}
