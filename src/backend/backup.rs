//! Backup: as configurações do Mosaic e os dados dos apps (contatos,
//! chamadas, notas, alarmes, agenda…), e as fotos se o usuário quiser, num
//! arquivo .tar.gz numa pasta do telefone ou num cartão/pendrive. Guarda os
//! três mais recentes; restaurar devolve tudo para a pasta pessoal.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Serialize;

/// Pastas (relativas à pasta pessoal) que todo backup leva.
const ALWAYS: [&str; 2] = [".config/mosaic", ".local/share/mosaic"];
/// O que fica de fora: senhas e o que se baixa de novo (correio, mapas, loja).
const EXCLUDED: [&str; 4] = [
    ".local/share/mosaic/mail/passwords.json",
    ".local/share/mosaic/mail/*/*",
    ".cache",
    ".local/share/mosaic/store",
];
/// Quantos backups ficam em cada destino.
pub const KEEP: usize = 3;
const PREFIX: &str = "mosaic-backup-";
const SUFFIX: &str = ".tar.gz";

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Destination {
    pub path: String,
    pub name: String,
}

/// "mosaic-backup-20261208-0300.tar.gz" para 8/12/2026 03:00.
pub fn backup_name(date: (i32, u32, u32), time: (u32, u32)) -> String {
    let ((y, mo, d), (h, mi)) = (date, time);
    format!("{PREFIX}{y:04}{mo:02}{d:02}-{h:02}{mi:02}{SUFFIX}")
}

pub fn is_backup_name(name: &str) -> bool {
    name.starts_with(PREFIX) && name.ends_with(SUFFIX)
}

/// Os backups de uma pasta, do mais novo para o mais velho (o nome tem a data).
pub fn sorted_backups(names: &[String]) -> Vec<String> {
    let mut list: Vec<String> = names.iter().filter(|n| is_backup_name(n)).cloned().collect();
    list.sort_by(|a, b| b.cmp(a));
    list
}

/// Os que sobram além dos `keep` mais novos.
pub fn backups_to_remove(names: &[String], keep: usize) -> Vec<String> {
    sorted_backups(names).into_iter().skip(keep).collect()
}

/// O que levar, relativo à pasta pessoal: só o que existe.
pub fn items(home: &Path, pictures: Option<&str>) -> Vec<String> {
    ALWAYS
        .iter()
        .map(|s| s.to_string())
        .chain(pictures.map(String::from))
        .filter(|rel| home.join(rel).exists())
        .collect()
}

/// A pasta do telefone e cada cartão ou pendrive montado.
pub fn destinations(home: &Path, media: &Path) -> Vec<Destination> {
    let mut list = vec![Destination { path: home.join("Backup").display().to_string(), name: "Este telefone".into() }];
    let mut drives: Vec<Destination> = std::fs::read_dir(media)
        .map(|entries| {
            entries
                .flatten()
                .filter(|e| e.path().is_dir())
                .map(|e| Destination {
                    path: e.path().join("Backup Mosaic").display().to_string(),
                    name: e.file_name().to_string_lossy().into_owned(),
                })
                .collect()
        })
        .unwrap_or_default();
    drives.sort_by(|a, b| a.name.cmp(&b.name));
    list.extend(drives);
    list
}

fn list_names(dir: &Path) -> Vec<String> {
    std::fs::read_dir(dir)
        .map(|entries| entries.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect())
        .unwrap_or_default()
}

/// O backup mais novo de `dir`.
pub fn latest(dir: &Path) -> Option<PathBuf> {
    sorted_backups(&list_names(dir)).first().map(|n| dir.join(n))
}

/// Cria `name` em `dest` e apaga os mais velhos além de KEEP.
pub fn create(home: &Path, dest: &Path, name: &str, pictures: Option<&str>) -> Result<PathBuf, String> {
    let what = items(home, pictures);
    if what.is_empty() {
        return Err("nada para copiar".into());
    }
    std::fs::create_dir_all(dest).map_err(|e| format!("{}: {e}", dest.display()))?;
    let archive = dest.join(name);
    let partial = dest.join(format!("{name}.part"));
    let mut tar = Command::new("tar");
    tar.arg("-czf").arg(&partial).arg("-C").arg(home);
    for pattern in EXCLUDED {
        tar.arg(format!("--exclude={pattern}"));
    }
    let status = tar.args(&what).status().map_err(|e| format!("tar: {e}"))?;
    if !status.success() {
        let _ = std::fs::remove_file(&partial);
        return Err("tar falhou".into());
    }
    std::fs::rename(&partial, &archive).map_err(|e| e.to_string())?;
    for old in backups_to_remove(&list_names(dest), KEEP) {
        let _ = std::fs::remove_file(dest.join(old));
    }
    Ok(archive)
}

/// Devolve o conteúdo de `archive` para a pasta pessoal.
pub fn restore(home: &Path, archive: &Path) -> Result<(), String> {
    let status = Command::new("tar")
        .arg("-xzf")
        .arg(archive)
        .arg("-C")
        .arg(home)
        .status()
        .map_err(|e| format!("tar: {e}"))?;
    status.success().then_some(()).ok_or_else(|| "tar falhou".into())
}

/// "08/12/2026 03:00" a partir do nome do arquivo.
pub fn describe(name: &str) -> String {
    let stamp = name.trim_start_matches(PREFIX).trim_end_matches(SUFFIX);
    let digits: String = stamp.chars().filter(char::is_ascii_digit).collect();
    if digits.len() != 12 {
        return String::new();
    }
    format!("{}/{}/{} {}:{}", &digits[6..8], &digits[4..6], &digits[0..4], &digits[8..10], &digits[10..12])
}

fn now_local() -> ((i32, u32, u32), (u32, u32)) {
    // SAFETY: localtime_r fills `tm` from the current time.
    let tm = unsafe {
        let t = libc::time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        libc::localtime_r(&t, &mut tm);
        tm
    };
    ((tm.tm_year + 1900, (tm.tm_mon + 1) as u32, tm.tm_mday as u32), (tm.tm_hour as u32, tm.tm_min as u32))
}

fn home() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
}

/// A pasta de fotos, relativa à pasta pessoal.
fn pictures_rel(home: &Path) -> Option<String> {
    super::storage::user_folders()
        .into_iter()
        .find(|(label, _)| *label == "Imagens")
        .and_then(|(_, dir)| dir.strip_prefix(home).ok().map(|p| p.display().to_string()))
}

/// Os destinos deste usuário: o telefone e o que estiver em /run/media/<usuário>.
pub fn list_destinations() -> Vec<Destination> {
    let user = std::env::var("USER").unwrap_or_default();
    destinations(&home(), &Path::new("/run/media").join(user))
}

/// Faz o backup agora em `dest` (vazio: a pasta do telefone).
pub fn run_now(dest: &str, photos: bool) -> Result<PathBuf, String> {
    let home = home();
    let dest = if dest.is_empty() { home.join("Backup") } else { PathBuf::from(dest) };
    let (date, time) = now_local();
    let pictures = photos.then(|| pictures_rel(&home)).flatten();
    create(&home, &dest, &backup_name(date, time), pictures.as_deref())
}

/// Restaura o backup mais novo de `dest`.
pub fn restore_latest(dest: &str) -> Result<(), String> {
    let home = home();
    let dest = if dest.is_empty() { home.join("Backup") } else { PathBuf::from(dest) };
    let archive = latest(&dest).ok_or_else(|| "nenhum backup".to_string())?;
    restore(&home, &archive)
}

/// "08/12/2026 03:00" do backup mais novo de `dest`, ou "".
pub fn latest_description(dest: &str) -> String {
    let dest = if dest.is_empty() { home().join("Backup") } else { PathBuf::from(dest) };
    latest(&dest)
        .and_then(|p| p.file_name().map(|n| describe(&n.to_string_lossy())))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("mosaic-backup-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write(path: &Path, text: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    #[test]
    fn names_carry_the_date_and_time() {
        assert_eq!(backup_name((2026, 12, 8), (3, 0)), "mosaic-backup-20261208-0300.tar.gz");
        assert!(is_backup_name("mosaic-backup-20261208-0300.tar.gz"));
        assert!(!is_backup_name("fotos.tar.gz"));
        assert!(!is_backup_name("mosaic-backup-20261208-0300.tar.gz.part"));
    }

    #[test]
    fn newest_first_and_only_three_kept() {
        let names: Vec<String> = ["mosaic-backup-20261201-0300.tar.gz", "x.txt", "mosaic-backup-20261208-0300.tar.gz",
            "mosaic-backup-20261205-0300.tar.gz", "mosaic-backup-20261130-0300.tar.gz"]
            .map(String::from)
            .to_vec();
        assert_eq!(sorted_backups(&names)[0], "mosaic-backup-20261208-0300.tar.gz");
        assert_eq!(backups_to_remove(&names, 3), vec!["mosaic-backup-20261130-0300.tar.gz".to_string()]);
    }

    #[test]
    fn items_skip_what_does_not_exist() {
        let home = scratch("items");
        write(&home.join(".config/mosaic/shell.ini"), "[shell]\n");
        assert_eq!(items(&home, None), vec![".config/mosaic".to_string()]);
        std::fs::create_dir_all(home.join("Imagens")).unwrap();
        assert_eq!(items(&home, Some("Imagens")), vec![".config/mosaic".to_string(), "Imagens".to_string()]);
    }

    #[test]
    fn destinations_are_the_phone_then_each_drive() {
        let home = scratch("dest");
        let media = home.join("media");
        std::fs::create_dir_all(media.join("SD")).unwrap();
        std::fs::create_dir_all(media.join("PENDRIVE")).unwrap();
        let list = destinations(&home, &media);
        assert_eq!(list[0].name, "Este telefone");
        assert_eq!(list[0].path, home.join("Backup").display().to_string());
        assert_eq!(list.iter().map(|d| d.name.as_str()).collect::<Vec<_>>(), vec!["Este telefone", "PENDRIVE", "SD"]);
        assert!(list[2].path.ends_with("SD/Backup Mosaic"));
    }

    #[test]
    fn backup_and_restore_round_trip_without_passwords() {
        let home = scratch("roundtrip");
        write(&home.join(".config/mosaic/shell.ini"), "[shell]\nquiet=true\n");
        write(&home.join(".local/share/mosaic/contacts.json"), "[\"Ana\"]");
        write(&home.join(".local/share/mosaic/mail/accounts.json"), "[]");
        write(&home.join(".local/share/mosaic/mail/passwords.json"), "{\"segredo\":1}");
        write(&home.join(".local/share/mosaic/mail/conta/INBOX.json"), "[]");
        let dest = home.join("Backup");
        let archive = create(&home, &dest, &backup_name((2026, 12, 8), (3, 0)), None).unwrap();
        assert!(archive.exists());
        assert!(!dest.join("mosaic-backup-20261208-0300.tar.gz.part").exists());

        let other = scratch("restored");
        restore(&other, &archive).unwrap();
        assert_eq!(std::fs::read_to_string(other.join(".config/mosaic/shell.ini")).unwrap(), "[shell]\nquiet=true\n");
        assert_eq!(std::fs::read_to_string(other.join(".local/share/mosaic/contacts.json")).unwrap(), "[\"Ana\"]");
        assert!(other.join(".local/share/mosaic/mail/accounts.json").exists());
        assert!(!other.join(".local/share/mosaic/mail/passwords.json").exists());
        assert!(!other.join(".local/share/mosaic/mail/conta/INBOX.json").exists());
    }

    #[test]
    fn old_backups_go_away() {
        let home = scratch("rotate");
        write(&home.join(".config/mosaic/shell.ini"), "x");
        let dest = home.join("Backup");
        for day in 1..=5 {
            create(&home, &dest, &backup_name((2026, 12, day), (3, 0)), None).unwrap();
        }
        let left = sorted_backups(&list_names(&dest));
        assert_eq!(left.len(), KEEP);
        assert_eq!(left[0], "mosaic-backup-20261205-0300.tar.gz");
        assert_eq!(latest(&dest), Some(dest.join("mosaic-backup-20261205-0300.tar.gz")));
    }

    #[test]
    fn describe_reads_the_date_back() {
        assert_eq!(describe("mosaic-backup-20261208-0305.tar.gz"), "08/12/2026 03:05");
        assert_eq!(describe("outra-coisa"), "");
    }

    #[test]
    fn nothing_to_copy_is_an_error() {
        let home = scratch("empty");
        assert!(create(&home, &home.join("Backup"), "mosaic-backup-20261208-0300.tar.gz", None).is_err());
    }
}
