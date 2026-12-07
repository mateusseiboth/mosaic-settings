//! Arquivos do usuário e do sistema que as páginas listam: apps instalados
//! (arquivos .desktop), fotos para plano de fundo e sons para toques.

use std::path::{Path, PathBuf};

use serde::Serialize;

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct AppEntry {
    /// Nome do arquivo .desktop sem a extensão ("org.mosaic.Camera").
    pub id: String,
    pub name: String,
    #[serde(skip)]
    pub exec: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct SoundEntry {
    pub path: String,
    pub name: String,
}

/// O app de um arquivo .desktop, ou None se ele não aparece na lista de apps.
pub fn parse_desktop_entry(text: &str, id: &str) -> Option<AppEntry> {
    let group = desktop_group(text);
    let get = |k: &str| group.iter().find(|(key, _)| *key == k).map(|(_, v)| *v);
    let is_hidden = get("NoDisplay") == Some("true") || get("Hidden") == Some("true");
    if get("Type") != Some("Application") || is_hidden {
        return None;
    }
    let name = NAME_KEYS.iter().find_map(|k| get(k)).filter(|n| !n.is_empty())?;
    Some(AppEntry { id: id.to_string(), name: name.to_string(), exec: get("Exec").unwrap_or_default().to_string() })
}

/// Nome traduzido primeiro.
const NAME_KEYS: [&str; 3] = ["Name[pt_BR]", "Name[pt]", "Name"];

/// Pares chave/valor do grupo `[Desktop Entry]`, na ordem do arquivo.
fn desktop_group(text: &str) -> Vec<(&str, &str)> {
    let mut in_group = false;
    let mut pairs = Vec::new();
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            in_group = line == "[Desktop Entry]";
            continue;
        }
        let pair = line.split_once('=').filter(|_| in_group);
        pairs.extend(pair.map(|(k, v)| (k.trim(), v.trim())));
    }
    pairs
}

/// A linha `Exec` sem os códigos de campo (%f, %U…), já separada em argumentos.
pub fn parse_exec(exec: &str) -> Vec<String> {
    split_exec(exec).into_iter().filter(|t| !is_field_code(t)).map(|t| t.replace("%%", "%")).collect()
}

fn is_field_code(token: &str) -> bool {
    let mut chars = token.chars();
    let is_code = chars.next() == Some('%') && chars.next().is_some_and(|c| "fFuUdDnNickvm".contains(c));
    is_code && chars.next().is_none()
}

fn split_exec(exec: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let mut chars = exec.chars();
    while let Some(c) = chars.next() {
        match (c, in_quotes) {
            ('"', _) => in_quotes = !in_quotes,
            ('\\', true) => current.extend(chars.next()),
            (c, false) if c.is_whitespace() => push_token(&mut tokens, &mut current),
            (c, _) => current.push(c),
        }
    }
    push_token(&mut tokens, &mut current);
    tokens
}

fn push_token(tokens: &mut Vec<String>, current: &mut String) {
    if !current.is_empty() {
        tokens.push(std::mem::take(current));
    }
}

pub fn is_image(path: &Path) -> bool {
    has_extension(path, &["jpg", "jpeg", "png", "webp", "bmp"])
}

fn has_extension(path: &Path, extensions: &[&str]) -> bool {
    path.extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .is_some_and(|e| extensions.contains(&e.as_str()))
}

pub fn is_sound(path: &Path) -> bool {
    has_extension(path, &["oga", "ogg", "opus", "wav", "flac", "mp3"])
}

/// "phone-incoming-call.oga" → "Phone incoming call".
pub fn sound_label(path: &Path) -> String {
    let stem = path.file_stem().map(|s| s.to_string_lossy().replace(['-', '_'], " ")).unwrap_or_default();
    let mut chars = stem.chars();
    chars.next().map(|first| first.to_uppercase().chain(chars).collect()).unwrap_or_default()
}

// ---------------------------------------------------------------------------
// Leitura do sistema

fn data_dirs() -> Vec<PathBuf> {
    let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    let user = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).unwrap_or_else(|| home.join(".local/share"));
    let system = std::env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/local/share:/usr/share".into());
    std::iter::once(user).chain(system.split(':').filter(|d| !d.is_empty()).map(PathBuf::from)).collect()
}

/// Os apps da lista de apps, em ordem alfabética. O .desktop do usuário
/// vale mais que o do sistema com o mesmo nome.
pub fn find_apps() -> Vec<AppEntry> {
    let mut seen = std::collections::HashSet::new();
    let mut apps = Vec::new();
    for dir in data_dirs() {
        let Ok(entries) = std::fs::read_dir(dir.join("applications")) else { continue };
        for path in entries.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "desktop")) {
            let id = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
            if !seen.insert(id.clone()) {
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            apps.extend(parse_desktop_entry(&text, &id));
        }
    }
    apps.sort_by_key(|a| a.name.to_lowercase());
    apps
}

pub fn launch_app(apps: &[AppEntry], id: &str) -> Result<(), String> {
    let app = apps.iter().find(|a| a.id == id).ok_or_else(|| "app não instalado".to_string())?;
    let args = parse_exec(&app.exec);
    let (program, rest) = args.split_first().ok_or_else(|| "app sem comando".to_string())?;
    let child = std::process::Command::new(program).args(rest).spawn().map_err(|e| e.to_string())?;
    reap(child);
    Ok(())
}

/// Espera o processo numa thread para ele não virar zumbi.
fn reap(mut child: std::process::Child) {
    std::thread::spawn(move || {
        let _ = child.wait();
    });
}

/// Arquivos de `dir` (até `depth` níveis abaixo) que passam em `keep`.
fn collect_files(dir: &Path, depth: u32, keep: fn(&Path) -> bool, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for path in entries.flatten().map(|e| e.path()) {
        let is_hidden = path.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.'));
        match (path.is_dir(), is_hidden) {
            (_, true) => {}
            (true, false) if depth > 0 => collect_files(&path, depth - 1, keep, out),
            (false, false) if keep(&path) => out.push(path),
            _ => {}
        }
    }
}

const MAX_LISTED: usize = 300;

/// Fotos da pasta Imagens, as mais novas primeiro.
pub fn list_pictures() -> Vec<String> {
    let mut files = Vec::new();
    for (_, dir) in super::storage::user_folders().into_iter().filter(|(label, _)| *label == "Imagens") {
        collect_files(&dir, 3, is_image, &mut files);
    }
    let modified = |p: &PathBuf| p.metadata().and_then(|m| m.modified()).ok();
    files.sort_by_key(|p| std::cmp::Reverse(modified(p)));
    files.into_iter().take(MAX_LISTED).map(|p| p.to_string_lossy().into_owned()).collect()
}

/// Sons instalados (tema de sons do sistema e do usuário), por nome.
pub fn list_sounds() -> Vec<SoundEntry> {
    let mut files = Vec::new();
    for dir in data_dirs() {
        collect_files(&dir.join("sounds"), 4, is_sound, &mut files);
    }
    let mut list: Vec<SoundEntry> = files
        .into_iter()
        .map(|p| SoundEntry { name: sound_label(&p), path: p.to_string_lossy().into_owned() })
        .collect();
    list.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    list.dedup_by(|a, b| a.name == b.name);
    list.truncate(MAX_LISTED);
    list
}

/// Toca um som uma vez, sem esperar (PipeWire, ou PulseAudio).
pub fn play_sound(path: &str) {
    let child = ["pw-play", "paplay"].into_iter().find_map(|p| std::process::Command::new(p).arg(path).spawn().ok());
    child.into_iter().for_each(reap);
}

#[cfg(test)]
mod tests {
    use super::*;

    const CAMERA: &str = "[Desktop Entry]\nType=Application\nName=Câmera\nName[en]=Camera\nExec=mosaic-camera %U\n";

    #[test]
    fn desktop_entry_reads_name_and_exec() {
        let app = parse_desktop_entry(CAMERA, "org.mosaic.Camera").unwrap();
        assert_eq!(app, AppEntry { id: "org.mosaic.Camera".into(), name: "Câmera".into(), exec: "mosaic-camera %U".into() });
    }

    #[test]
    fn desktop_entry_prefers_the_brazilian_name() {
        let text = "[Desktop Entry]\nType=Application\nName=Settings\nName[pt]=Definições\nName[pt_BR]=Configurações\nExec=x\n";
        assert_eq!(parse_desktop_entry(text, "x").unwrap().name, "Configurações");
        let text = "[Desktop Entry]\nType=Application\nName=Settings\nName[pt]=Definições\nExec=x\n";
        assert_eq!(parse_desktop_entry(text, "x").unwrap().name, "Definições");
    }

    #[test]
    fn desktop_entry_skips_hidden_and_non_apps() {
        let hidden = "[Desktop Entry]\nType=Application\nName=X\nExec=x\nNoDisplay=true\n";
        assert_eq!(parse_desktop_entry(hidden, "x"), None);
        let link = "[Desktop Entry]\nType=Link\nName=X\nURL=http://x\n";
        assert_eq!(parse_desktop_entry(link, "x"), None);
        assert_eq!(parse_desktop_entry("[Desktop Entry]\nType=Application\nExec=x\n", "x"), None);
    }

    #[test]
    fn desktop_entry_ignores_other_groups() {
        let text = "[Desktop Entry]\nType=Application\nName=Música\nExec=mosaic-music\n\n[Desktop Action Play]\nName=Tocar\nExec=mosaic-music --play\n";
        let app = parse_desktop_entry(text, "m").unwrap();
        assert_eq!(app.name, "Música");
        assert_eq!(app.exec, "mosaic-music");
    }

    #[test]
    fn parse_exec_drops_field_codes_and_keeps_quotes_together() {
        assert_eq!(parse_exec("mosaic-video %f"), ["mosaic-video"]);
        assert_eq!(parse_exec("\"/opt/My App/run\" --flag %U"), ["/opt/My App/run", "--flag"]);
        assert_eq!(parse_exec("app --percent=100%%"), ["app", "--percent=100%"]);
        assert!(parse_exec("").is_empty());
    }

    #[test]
    fn image_and_sound_extensions() {
        assert!(is_image(Path::new("/a/Foto.JPG")));
        assert!(is_image(Path::new("b.webp")));
        assert!(!is_image(Path::new("c.txt")));
        assert!(!is_image(Path::new("semextensao")));
        assert!(is_sound(Path::new("/usr/share/sounds/x.oga")));
        assert!(is_sound(Path::new("y.WAV")));
        assert!(!is_sound(Path::new("z.png")));
    }

    #[test]
    fn sound_label_is_readable() {
        assert_eq!(sound_label(Path::new("/s/phone-incoming-call.oga")), "Phone incoming call");
        assert_eq!(sound_label(Path::new("bell_soft.ogg")), "Bell soft");
        assert_eq!(sound_label(Path::new("")), "");
    }
}
