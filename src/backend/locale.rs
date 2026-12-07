//! Hora e idioma: idioma e formato regional (localed), fusos horários
//! (timedated).

use serde::Serialize;
use zbus::Connection;

use super::dbus::proxy;

/// Nome de cada idioma na própria língua.
const LANGUAGE_NAMES: [(&str, &str); 17] = [
    ("pt_BR", "Português (Brasil)"),
    ("pt_PT", "Português (Portugal)"),
    ("en_US", "English (United States)"),
    ("en_GB", "English (United Kingdom)"),
    ("es_ES", "Español (España)"),
    ("es_MX", "Español (México)"),
    ("fr_FR", "Français (France)"),
    ("de_DE", "Deutsch (Deutschland)"),
    ("it_IT", "Italiano (Italia)"),
    ("nl_NL", "Nederlands (Nederland)"),
    ("pl_PL", "Polski (Polska)"),
    ("ru_RU", "Русский (Россия)"),
    ("uk_UA", "Українська (Україна)"),
    ("tr_TR", "Türkçe (Türkiye)"),
    ("ja_JP", "日本語 (日本)"),
    ("ko_KR", "한국어 (대한민국)"),
    ("zh_CN", "中文 (中国)"),
];

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct LocaleInfo {
    /// `LANG`, por exemplo "pt_BR.UTF-8".
    pub language: String,
    pub language_name: String,
    /// O locale das datas e números (`LC_TIME`), ou o próprio idioma.
    pub formats: String,
    pub formats_name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Choice {
    pub code: String,
    pub name: String,
}

/// Variáveis que o "formato regional" muda.
pub const FORMAT_VARS: [&str; 5] = ["LC_TIME", "LC_NUMERIC", "LC_MONETARY", "LC_MEASUREMENT", "LC_PAPER"];

/// "pt_BR.utf8" → "pt_BR.UTF-8". Só locales UTF-8 de um idioma de verdade.
pub fn normalize_locale(raw: &str) -> Option<String> {
    let (language, codeset) = raw.trim().split_once('.')?;
    let is_utf8 = codeset.to_lowercase().replace('-', "") == "utf8";
    let is_language = language.contains('_');
    (is_utf8 && is_language).then(|| format!("{language}.UTF-8"))
}

/// Saída de `locale -a`, normalizada, sem repetir, em ordem.
pub fn parse_locales(output: &str) -> Vec<String> {
    let mut list: Vec<String> = output.lines().filter_map(normalize_locale).collect();
    list.sort();
    list.dedup();
    list
}

/// Nome do idioma na própria língua, como na lista do telefone.
pub fn language_name(locale: &str) -> String {
    let base = locale.split('.').next().unwrap_or_default();
    LANGUAGE_NAMES.iter().find(|(code, _)| *code == base).map_or(base, |(_, name)| *name).to_string()
}

/// O que interessa da propriedade `Locale` do localed.
pub fn parse_locale_vars(vars: &[String]) -> LocaleInfo {
    let value_of = |name: &str| vars.iter().find_map(|v| v.strip_prefix(name)?.strip_prefix('=')).map(String::from);
    let language = value_of("LANG").unwrap_or_default();
    let formats = value_of("LC_TIME").unwrap_or_else(|| language.clone());
    LocaleInfo { language_name: language_name(&language), formats_name: language_name(&formats), language, formats }
}

/// A nova lista para `SetLocale`, mantendo o que não muda.
pub fn build_locale_vars(current: &[String], language: Option<&str>, formats: Option<&str>) -> Vec<String> {
    let var_name = |entry: &str| entry.split_once('=').map_or(entry.to_string(), |(n, _)| n.to_string());
    let is_replaced = |name: &str| name == "LANG" || (formats.is_some() && FORMAT_VARS.contains(&name));
    let lang = language
        .map(|l| format!("LANG={l}"))
        .or_else(|| current.iter().find(|v| var_name(v) == "LANG").cloned());
    let kept = current.iter().filter(|v| !is_replaced(&var_name(v))).cloned();
    let format_entries = formats.into_iter().flat_map(|f| FORMAT_VARS.map(|n| format!("{n}={f}")));
    lang.into_iter().chain(kept).chain(format_entries).collect()
}

/// "America/Campo_Grande" → "America/Campo Grande".
pub fn timezone_label(id: &str) -> String {
    id.replace('_', " ")
}

// ---------------------------------------------------------------------------
// Leitura e ações

const LOCALED: (&str, &str, &str) = ("org.freedesktop.locale1", "/org/freedesktop/locale1", "org.freedesktop.locale1");
const TIMEDATED: (&str, &str, &str) = ("org.freedesktop.timedate1", "/org/freedesktop/timedate1", "org.freedesktop.timedate1");

async fn read_locale_vars(c: &Connection) -> Vec<String> {
    let Ok(l) = proxy(c, LOCALED.0, LOCALED.1, LOCALED.2).await else { return vec![] };
    l.get_property("Locale").await.unwrap_or_default()
}

pub async fn read_locale(c: Option<&Connection>) -> LocaleInfo {
    let fallback = || vec![format!("LANG={}", std::env::var("LANG").unwrap_or_default())];
    let vars = match c {
        Some(c) => read_locale_vars(c).await,
        None => fallback(),
    };
    parse_locale_vars(&vars)
}

pub async fn set_locale(c: &Connection, language: Option<&str>, formats: Option<&str>) -> zbus::Result<()> {
    let vars = build_locale_vars(&read_locale_vars(c).await, language, formats);
    proxy(c, LOCALED.0, LOCALED.1, LOCALED.2).await?.call::<_, _, ()>("SetLocale", &(vars, true)).await
}

/// (automático, fuso) do timedated.
pub async fn read_time(c: &Connection) -> (bool, String) {
    let Ok(t) = proxy(c, TIMEDATED.0, TIMEDATED.1, TIMEDATED.2).await else { return (false, String::new()) };
    (t.get_property("NTP").await.unwrap_or(false), t.get_property("Timezone").await.unwrap_or_default())
}

pub async fn set_ntp(c: &Connection, on: bool) -> zbus::Result<()> {
    proxy(c, TIMEDATED.0, TIMEDATED.1, TIMEDATED.2).await?.call::<_, _, ()>("SetNTP", &(on, true)).await
}

pub async fn set_timezone(c: &Connection, id: &str) -> zbus::Result<()> {
    proxy(c, TIMEDATED.0, TIMEDATED.1, TIMEDATED.2).await?.call::<_, _, ()>("SetTimezone", &(id, true)).await
}

fn command_lines(program: &str, args: &[&str]) -> String {
    std::process::Command::new(program)
        .args(args)
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default()
}

/// Idiomas instalados no sistema, com o nome de cada um.
pub fn list_locales() -> Vec<Choice> {
    parse_locales(&command_lines("locale", &["-a"]))
        .into_iter()
        .map(|code| Choice { name: language_name(&code), code })
        .collect()
}

pub fn list_timezones() -> Vec<Choice> {
    command_lines("timedatectl", &["list-timezones"])
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|id| Choice { code: id.to_string(), name: timezone_label(id) })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn normalize_locale_keeps_only_utf8_languages() {
        assert_eq!(normalize_locale("pt_BR.utf8").as_deref(), Some("pt_BR.UTF-8"));
        assert_eq!(normalize_locale("en_US.UTF-8").as_deref(), Some("en_US.UTF-8"));
        assert_eq!(normalize_locale("C.utf8"), None);
        assert_eq!(normalize_locale("POSIX"), None);
        assert_eq!(normalize_locale("en_US"), None);
        assert_eq!(normalize_locale("en_US.iso88591"), None);
        assert_eq!(normalize_locale(""), None);
    }

    #[test]
    fn parse_locales_dedups_and_sorts() {
        let out = "C\nC.utf8\nPOSIX\nen_US.utf8\npt_BR.utf8\npt_BR.UTF-8\n";
        assert_eq!(parse_locales(out), ["en_US.UTF-8", "pt_BR.UTF-8"]);
    }

    #[test]
    fn language_name_in_its_own_language() {
        assert_eq!(language_name("pt_BR.UTF-8"), "Português (Brasil)");
        assert_eq!(language_name("en_US.UTF-8"), "English (United States)");
        assert_eq!(language_name("xx_YY.UTF-8"), "xx_YY");
        assert_eq!(language_name(""), "");
    }

    #[test]
    fn parse_locale_vars_reads_lang_and_lc_time() {
        let info = parse_locale_vars(&strings(&["LANG=pt_BR.UTF-8", "LC_TIME=en_US.UTF-8"]));
        assert_eq!(info.language, "pt_BR.UTF-8");
        assert_eq!(info.language_name, "Português (Brasil)");
        assert_eq!(info.formats, "en_US.UTF-8");
        assert_eq!(info.formats_name, "English (United States)");
    }

    #[test]
    fn parse_locale_vars_formats_default_to_the_language() {
        let info = parse_locale_vars(&strings(&["LANG=pt_BR.UTF-8"]));
        assert_eq!(info.formats, "pt_BR.UTF-8");
        assert_eq!(parse_locale_vars(&[]).language, "");
    }

    #[test]
    fn build_locale_vars_changes_the_language() {
        let current = strings(&["LANG=pt_BR.UTF-8", "LC_TIME=pt_BR.UTF-8", "LC_CTYPE=pt_BR.UTF-8"]);
        assert_eq!(
            build_locale_vars(&current, Some("en_US.UTF-8"), None),
            ["LANG=en_US.UTF-8", "LC_TIME=pt_BR.UTF-8", "LC_CTYPE=pt_BR.UTF-8"]
        );
    }

    #[test]
    fn build_locale_vars_sets_every_format_variable() {
        let current = strings(&["LANG=pt_BR.UTF-8", "LC_CTYPE=pt_BR.UTF-8", "LC_TIME=x"]);
        assert_eq!(
            build_locale_vars(&current, None, Some("en_US.UTF-8")),
            [
                "LANG=pt_BR.UTF-8",
                "LC_CTYPE=pt_BR.UTF-8",
                "LC_TIME=en_US.UTF-8",
                "LC_NUMERIC=en_US.UTF-8",
                "LC_MONETARY=en_US.UTF-8",
                "LC_MEASUREMENT=en_US.UTF-8",
                "LC_PAPER=en_US.UTF-8",
            ]
        );
    }

    #[test]
    fn build_locale_vars_adds_lang_when_missing() {
        assert_eq!(build_locale_vars(&[], Some("pt_BR.UTF-8"), None), ["LANG=pt_BR.UTF-8"]);
    }

    #[test]
    fn timezone_label_replaces_underscores() {
        assert_eq!(timezone_label("America/Campo_Grande"), "America/Campo Grande");
        assert_eq!(timezone_label("UTC"), "UTC");
    }
}
