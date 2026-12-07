//! Armazenamento: espaço do sistema de arquivos (statvfs) e quanto ocupa
//! cada pasta do usuário (Documentos, Imagens…).

use std::path::{Path, PathBuf};

use serde::Serialize;

use super::format::format_bytes;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct DiskUsage {
    pub total: u64,
    pub free: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct StorageCategory {
    pub name: String,
    pub bytes: u64,
    pub label: String,
    /// Parte do total, de 0 a 1.
    pub fraction: f64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Storage {
    pub total: u64,
    pub free: u64,
    pub used: u64,
    pub total_label: String,
    pub free_label: String,
    pub used_label: String,
    /// Pastas medidas; vazio até a primeira medição.
    pub categories: Vec<StorageCategory>,
    pub scanning: bool,
}

/// O que sobra do espaço usado depois das pastas do usuário.
pub const SYSTEM_CATEGORY: &str = "Sistema e aplicativos";

pub fn usage_from_statvfs(blocks: u64, available: u64, fragment_size: u64) -> DiskUsage {
    DiskUsage { total: blocks.saturating_mul(fragment_size), free: available.saturating_mul(fragment_size) }
}

/// Espaço do sistema de arquivos onde está `path`.
pub fn disk_usage(path: &Path) -> Option<DiskUsage> {
    use std::os::unix::ffi::OsStrExt;
    let c_path = std::ffi::CString::new(path.as_os_str().as_bytes()).ok()?;
    // SAFETY: c_path é uma string C válida e buf é escrito pela própria chamada.
    let mut buf: libc::statvfs = unsafe { std::mem::zeroed() };
    let rc = unsafe { libc::statvfs(c_path.as_ptr(), &mut buf) };
    if rc != 0 {
        return None;
    }
    Some(usage_from_statvfs(buf.f_blocks as u64, buf.f_bavail as u64, buf.f_frsize as u64))
}

const FOLDERS: [(&str, &str, &str); 5] = [
    ("XDG_DOCUMENTS_DIR", "Documentos", "Documents"),
    ("XDG_DOWNLOAD_DIR", "Downloads", "Downloads"),
    ("XDG_MUSIC_DIR", "Músicas", "Music"),
    ("XDG_PICTURES_DIR", "Imagens", "Pictures"),
    ("XDG_VIDEOS_DIR", "Vídeos", "Videos"),
];

/// Nome em português de cada pasta de `user-dirs.dirs`.
pub fn folder_label(xdg_key: &str) -> Option<&'static str> {
    FOLDERS.iter().find(|(k, _, _)| *k == xdg_key).map(|(_, label, _)| *label)
}

/// Linhas `XDG_*_DIR="..."` do arquivo, na ordem em que aparecem.
fn parse_entries(text: &str) -> Vec<(String, String)> {
    text.lines()
        .map(str::trim)
        .filter(|l| l.starts_with("XDG_"))
        .filter_map(|l| l.split_once('='))
        .map(|(k, v)| (k.trim().to_string(), v.trim().trim_matches('"').to_string()))
        .collect()
}

fn default_entries() -> Vec<(String, String)> {
    FOLDERS.iter().map(|(k, _, dir)| (k.to_string(), format!("$HOME/{dir}"))).collect()
}

fn expand_home(raw: &str, home: &Path) -> PathBuf {
    let Some(rest) = raw.strip_prefix("$HOME") else { return PathBuf::from(raw) };
    home.join(rest.trim_start_matches('/'))
}

/// As pastas de `~/.config/user-dirs.dirs` que entram na conta, já com
/// `$HOME` trocado. Pastas desligadas (iguais à home) ficam de fora.
pub fn parse_user_dirs(text: &str, home: &Path) -> Vec<(&'static str, PathBuf)> {
    let parsed = parse_entries(text);
    let entries = if parsed.is_empty() { default_entries() } else { parsed };
    entries
        .iter()
        .filter_map(|(key, raw)| Some((folder_label(key)?, expand_home(raw, home))))
        .filter(|(_, path)| path.components().ne(home.components()))
        .collect()
}

/// As pastas do usuário deste telefone.
pub fn user_folders() -> Vec<(&'static str, PathBuf)> {
    let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    let file = super::config::config_dir().with_file_name("user-dirs.dirs");
    parse_user_dirs(&std::fs::read_to_string(file).unwrap_or_default(), &home)
}

/// Soma do tamanho dos arquivos, sem seguir links simbólicos.
pub fn folder_size(path: &Path) -> u64 {
    let Ok(entries) = std::fs::read_dir(path) else { return 0 };
    entries.flatten().map(|e| entry_size(&e)).sum()
}

fn entry_size(entry: &std::fs::DirEntry) -> u64 {
    let Ok(meta) = entry.path().symlink_metadata() else { return 0 };
    if meta.is_dir() {
        return folder_size(&entry.path());
    }
    if meta.is_file() {
        return meta.len();
    }
    0
}

/// Mede todas as pastas do usuário (pode demorar: roda fora da tela).
pub fn measure_folders() -> Vec<(String, u64)> {
    user_folders().into_iter().map(|(label, path)| (label.to_string(), folder_size(&path))).collect()
}

fn build_category(name: &str, bytes: u64, total: u64) -> StorageCategory {
    let fraction = if total == 0 { 0.0 } else { bytes as f64 / total as f64 };
    StorageCategory { name: name.to_string(), bytes, label: format_bytes(bytes), fraction }
}

fn build_categories(total: u64, used: u64, folders: &[(String, u64)]) -> Vec<StorageCategory> {
    if folders.is_empty() {
        return vec![];
    }
    let in_folders: u64 = folders.iter().map(|(_, b)| b).sum();
    let system = used.saturating_sub(in_folders);
    let mut list: Vec<StorageCategory> = std::iter::once((SYSTEM_CATEGORY, system))
        .filter(|(_, b)| *b > 0)
        .chain(folders.iter().map(|(n, b)| (n.as_str(), *b)))
        .map(|(n, b)| build_category(n, b, total))
        .collect();
    list.sort_by(|a, b| b.bytes.cmp(&a.bytes));
    list
}

pub fn build_storage(disk: DiskUsage, folders: &[(String, u64)]) -> Storage {
    let used = disk.total.saturating_sub(disk.free);
    Storage {
        total: disk.total,
        free: disk.free,
        used,
        total_label: format_bytes(disk.total),
        free_label: format_bytes(disk.free),
        used_label: format_bytes(used),
        categories: build_categories(disk.total, used, folders),
        scanning: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usage_multiplies_blocks_by_fragment_size() {
        assert_eq!(usage_from_statvfs(1000, 250, 4096), DiskUsage { total: 4_096_000, free: 1_024_000 });
        assert_eq!(usage_from_statvfs(0, 0, 4096), DiskUsage::default());
    }

    #[test]
    fn folder_label_maps_known_keys() {
        assert_eq!(folder_label("XDG_PICTURES_DIR"), Some("Imagens"));
        assert_eq!(folder_label("XDG_MUSIC_DIR"), Some("Músicas"));
        assert_eq!(folder_label("XDG_DESKTOP_DIR"), None);
    }

    #[test]
    fn parse_user_dirs_expands_home_and_skips_disabled_ones() {
        let text = "# comentário\n\
                    XDG_DESKTOP_DIR=\"$HOME/Área de trabalho\"\n\
                    XDG_DOCUMENTS_DIR=\"$HOME/Documentos\"\n\
                    XDG_PICTURES_DIR=\"/dados/fotos\"\n\
                    XDG_MUSIC_DIR=\"$HOME/\"\n\
                    XDG_VIDEOS_DIR=\"$HOME\"\n";
        let home = Path::new("/home/m");
        assert_eq!(
            parse_user_dirs(text, home),
            vec![("Documentos", PathBuf::from("/home/m/Documentos")), ("Imagens", PathBuf::from("/dados/fotos"))]
        );
    }

    #[test]
    fn parse_user_dirs_falls_back_to_the_english_names() {
        let dirs = parse_user_dirs("", Path::new("/home/m"));
        assert_eq!(dirs.len(), 5);
        assert!(dirs.contains(&("Downloads", PathBuf::from("/home/m/Downloads"))));
        assert!(dirs.contains(&("Imagens", PathBuf::from("/home/m/Pictures"))));
    }

    #[test]
    fn folder_size_sums_nested_files() {
        let dir = std::env::temp_dir().join(format!("mosaic-settings-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        std::fs::write(dir.join("a.txt"), b"abc").unwrap();
        std::fs::write(dir.join("sub/b.txt"), b"12345").unwrap();
        let size = folder_size(&dir);
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(size, 8);
    }

    #[test]
    fn folder_size_of_a_missing_folder_is_zero() {
        assert_eq!(folder_size(Path::new("/caminho/que/nao/existe")), 0);
    }

    #[test]
    fn build_storage_puts_the_rest_in_system_and_sorts_by_size() {
        let s = build_storage(DiskUsage { total: 100, free: 40 }, &[("Imagens".into(), 10), ("Músicas".into(), 25)]);
        assert_eq!(s.used, 60);
        let names: Vec<&str> = s.categories.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, [SYSTEM_CATEGORY, "Músicas", "Imagens"]);
        assert_eq!(s.categories[0].bytes, 25);
        assert!((s.categories[1].fraction - 0.25).abs() < 1e-9);
        assert_eq!(s.free_label, "40 bytes");
    }

    #[test]
    fn build_storage_without_folders_has_no_categories() {
        let s = build_storage(DiskUsage { total: 100, free: 40 }, &[]);
        assert!(s.categories.is_empty());
    }

    #[test]
    fn build_storage_never_goes_negative() {
        let s = build_storage(DiskUsage { total: 100, free: 90 }, &[("Vídeos".into(), 50)]);
        assert_eq!(s.used, 10);
        let names: Vec<&str> = s.categories.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, ["Vídeos"]);
        let s = build_storage(DiskUsage { total: 0, free: 0 }, &[("Vídeos".into(), 0)]);
        assert_eq!(s.categories[0].fraction, 0.0);
    }
}
