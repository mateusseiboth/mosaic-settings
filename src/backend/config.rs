//! Os arquivos de configuração do Mosaic em `~/.config/mosaic/*.ini`,
//! compartilhados com o shell. O formato é o do QSettings (seções `[nome]`,
//! linhas `chave=valor`), lido e escrito aqui sem desfazer o que o shell
//! grava no mesmo arquivo. Listas são valores separados por vírgula
//! (`a,b,c`); quem lê aceita espaços depois das vírgulas, que é como o
//! QSettings as regrava.

use std::path::PathBuf;

/// Arquivos que as páginas podem ler e escrever (o nome vem do QML).
const FILES: [(&str, &str); 4] = [
    ("shell", "shell.ini"),
    ("theme", "theme.ini"),
    ("privacy", "privacy.ini"),
    ("notifications", "notifications.ini"),
];

pub fn file_for(name: &str) -> Option<&'static str> {
    FILES.iter().find(|(n, _)| *n == name).map(|(_, f)| *f)
}

/// `$XDG_CONFIG_HOME/mosaic`, ou `~/.config/mosaic`.
pub fn config_dir() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config"))
        .join("mosaic")
}

fn path_for(name: &str) -> Option<PathBuf> {
    file_for(name).map(|f| config_dir().join(f))
}

/// O valor gravado, ou "" quando não existe.
pub fn read_setting(name: &str, section: &str, key: &str) -> String {
    path_for(name)
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|text| read_value(&text, section, key))
        .unwrap_or_default()
}

/// Grava num arquivo temporário e renomeia: o shell nunca lê meio arquivo.
pub fn write_setting(name: &str, section: &str, key: &str, value: &str) -> std::io::Result<()> {
    let path = path_for(name).ok_or_else(|| std::io::Error::other("arquivo desconhecido"))?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let tmp = path.with_extension("ini.tmp");
    std::fs::write(&tmp, set_value(&text, section, key, value))?;
    std::fs::rename(tmp, path)
}

fn is_section_header(line: &str) -> bool {
    let l = line.trim();
    l.starts_with('[') && l.ends_with(']')
}

fn is_comment(line: &str) -> bool {
    let l = line.trim_start();
    l.starts_with(';') || l.starts_with('#')
}

/// A chave de uma linha `chave=valor` (None para seção, comentário ou vazia).
fn key_of(line: &str) -> Option<&str> {
    if is_comment(line) || is_section_header(line) {
        return None;
    }
    line.split_once('=').map(|(k, _)| k.trim())
}

/// As linhas da seção: índice do cabeçalho e o fim (exclusivo).
fn find_section(lines: &[&str], section: &str) -> Option<(usize, usize)> {
    let header = format!("[{section}]");
    let start = lines.iter().position(|l| l.trim() == header)?;
    let end = lines[start + 1..]
        .iter()
        .position(|l| is_section_header(l))
        .map_or(lines.len(), |i| start + 1 + i);
    Some((start, end))
}

pub fn read_value(text: &str, section: &str, key: &str) -> Option<String> {
    let lines: Vec<&str> = text.lines().collect();
    let (start, end) = find_section(&lines, section)?;
    lines[start + 1..end]
        .iter()
        .find(|l| key_of(l) == Some(key))
        .and_then(|l| l.split_once('='))
        .map(|(_, v)| unquote(v.trim()))
}

fn unquote(raw: &str) -> String {
    let is_quoted = raw.len() >= 2 && raw.starts_with('"') && raw.ends_with('"');
    if !is_quoted {
        return raw.to_string();
    }
    let mut out = String::new();
    let mut chars = raw[1..raw.len() - 1].chars();
    while let Some(c) = chars.next() {
        let escaped = if c == '\\' { chars.next() } else { None };
        out.push(escaped.unwrap_or(c));
    }
    out
}

/// Aspas só quando o QSettings leria o valor de outro jeito.
fn quote_if_needed(value: &str) -> String {
    let needs_quotes = value.contains(['"', ';', '\\']) || value.trim() != value;
    if !needs_quotes {
        return value.to_string();
    }
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}

pub fn set_value(text: &str, section: &str, key: &str, value: &str) -> String {
    let line = format!("{key}={}", quote_if_needed(value));
    let mut lines: Vec<&str> = text.lines().collect();
    let Some((start, end)) = find_section(&lines, section) else {
        return append_section(text, section, &line);
    };
    let existing = (start + 1..end).find(|&i| key_of(lines[i]) == Some(key));
    match existing {
        Some(i) => lines[i] = &line,
        None => {
            let last = (start + 1..end).rev().find(|&i| !lines[i].trim().is_empty()).unwrap_or(start);
            lines.insert(last + 1, &line);
        }
    }
    let mut out = lines.join("\n");
    out.push('\n');
    out
}

fn append_section(text: &str, section: &str, line: &str) -> String {
    let body = text.trim_end();
    let separator = if body.is_empty() { "" } else { "\n\n" };
    format!("{body}{separator}[{section}]\n{line}\n")
}


#[cfg(test)]
mod tests {
    use super::*;

    const SHELL: &str = "[shell]\nquiet=false\nscreen_timeout=60\n";

    #[test]
    fn file_for_accepts_only_known_files() {
        assert_eq!(file_for("shell"), Some("shell.ini"));
        assert_eq!(file_for("privacy"), Some("privacy.ini"));
        assert_eq!(file_for("../../etc/passwd"), None);
        assert_eq!(file_for(""), None);
    }

    #[test]
    fn read_value_finds_key_in_its_section() {
        assert_eq!(read_value(SHELL, "shell", "screen_timeout").as_deref(), Some("60"));
        assert_eq!(read_value(SHELL, "shell", "quiet").as_deref(), Some("false"));
    }

    #[test]
    fn read_value_ignores_other_sections_and_comments() {
        let text = "; comentário\n[theme]\naccent=#0050ef\n[shell]\n# accent=#ffffff\nquiet=true\n";
        assert_eq!(read_value(text, "shell", "accent"), None);
        assert_eq!(read_value(text, "theme", "accent").as_deref(), Some("#0050ef"));
        assert_eq!(read_value(text, "shell", "missing"), None);
        assert_eq!(read_value("", "shell", "quiet"), None);
    }

    #[test]
    fn read_value_trims_spaces_and_removes_quotes() {
        let text = "[shell]\n start_background = \"/home/m/Imagens/a \\\"b\\\".jpg\" \nname = Mateus \n";
        assert_eq!(read_value(text, "shell", "start_background").as_deref(), Some("/home/m/Imagens/a \"b\".jpg"));
        assert_eq!(read_value(text, "shell", "name").as_deref(), Some("Mateus"));
    }

    #[test]
    fn read_value_keeps_equals_signs_inside_the_value() {
        assert_eq!(read_value("[a]\nk=x=y\n", "a", "k").as_deref(), Some("x=y"));
    }

    #[test]
    fn set_value_replaces_an_existing_key_and_keeps_the_rest() {
        let out = set_value(SHELL, "shell", "screen_timeout", "120");
        assert_eq!(out, "[shell]\nquiet=false\nscreen_timeout=120\n");
    }

    #[test]
    fn set_value_adds_a_key_to_its_section_before_the_next_one() {
        let text = "[shell]\nquiet=false\n\n[other]\nx=1\n";
        let out = set_value(text, "shell", "start_columns", "6");
        assert_eq!(out, "[shell]\nquiet=false\nstart_columns=6\n\n[other]\nx=1\n");
    }

    #[test]
    fn set_value_appends_a_missing_section() {
        assert_eq!(set_value("", "shell", "quiet", "true"), "[shell]\nquiet=true\n");
        assert_eq!(
            set_value("[theme]\naccent=#0050ef\n", "shell", "quiet", "true"),
            "[theme]\naccent=#0050ef\n\n[shell]\nquiet=true\n"
        );
    }

    #[test]
    fn set_value_quotes_values_that_would_be_misread() {
        let out = set_value("", "shell", "ringtone", "a;b");
        assert_eq!(out, "[shell]\nringtone=\"a;b\"\n");
        assert_eq!(read_value(&out, "shell", "ringtone").as_deref(), Some("a;b"));
        let out = set_value("", "shell", "x", " lead");
        assert_eq!(read_value(&out, "shell", "x").as_deref(), Some(" lead"));
    }

    #[test]
    fn set_value_then_read_value_round_trips() {
        let out = set_value(SHELL, "shell", "quick_actions", "wifi,bluetooth,airplane");
        assert_eq!(read_value(&out, "shell", "quick_actions").as_deref(), Some("wifi,bluetooth,airplane"));
        assert_eq!(read_value(&out, "shell", "screen_timeout").as_deref(), Some("60"));
    }
}
