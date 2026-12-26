//! Préférences locales : cible, options et auto-boost mémorisés entre deux lancements.
//!
//! Le fichier `%LOCALAPPDATA%\FPSBooster\settings.txt` est lu de façon bornée et
//! écrit atomiquement via `storage`. Il ne contient jamais l'état actif : celui-ci
//! reste dans le journal de session, qui sert à la restauration exacte.

use std::path::PathBuf;

use crate::optimizer::process;
use crate::storage;

/// Nom du fichier de préférences.
pub const SETTINGS_FILE: &str = "settings.txt";

/// Taille maximale lue dans `settings.txt`.
const MAX_SETTINGS_BYTES: u64 = 1024;

/// Format de fichier pris en charge.
const SETTINGS_VERSION: &str = "1";

/// Préférences mémorisées entre deux lancements.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    pub target_exe: Option<String>,
    pub use_cpu_priority: bool,
    pub use_power_plan: bool,
    pub use_ram_cleanup: bool,
    pub auto_boost: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            target_exe: None,
            use_cpu_priority: true,
            use_power_plan: true,
            use_ram_cleanup: true,
            auto_boost: false,
        }
    }
}

fn settings_path() -> Option<PathBuf> {
    storage::app_data_dir().map(|dir| dir.join(SETTINGS_FILE))
}

/// Charge les préférences ; un fichier absent, illisible ou invalide donne les valeurs par défaut.
pub fn load() -> Settings {
    settings_path()
        .and_then(|path| {
            storage::read_bounded(&path, MAX_SETTINGS_BYTES)
                .ok()
                .flatten()
        })
        .and_then(|data| String::from_utf8(data).ok())
        .map(|text| parse(&text))
        .unwrap_or_default()
}

/// Enregistre les préférences de façon atomique.
pub fn save(settings: &Settings) -> Result<(), String> {
    let Some(path) = settings_path() else {
        return Err("application data folder not found".to_owned());
    };
    storage::write_atomic(&path, &serialize(settings)).map_err(|error| error.to_string())
}

fn parse_bool(value: &str) -> Option<bool> {
    match value {
        "1" | "true" | "TRUE" => Some(true),
        "0" | "false" | "FALSE" => Some(false),
        _ => None,
    }
}

/// Lit les préférences. Les lignes inconnues ou invalides sont ignorées ; une
/// version absente ou non prise en charge donne les valeurs par défaut.
pub fn parse(text: &str) -> Settings {
    let mut version_ok = false;
    let mut target_exe: Option<String> = None;
    let mut parsed = Settings::default();

    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let value = value.trim();
        match key {
            "version" => {
                if value != SETTINGS_VERSION {
                    return Settings::default();
                }
                version_ok = true;
            }
            "target" => {
                target_exe = process::normalize_exe_name(value).ok();
            }
            "cpu" => {
                if let Some(flag) = parse_bool(value) {
                    parsed.use_cpu_priority = flag;
                }
            }
            "power" => {
                if let Some(flag) = parse_bool(value) {
                    parsed.use_power_plan = flag;
                }
            }
            "ram" => {
                if let Some(flag) = parse_bool(value) {
                    parsed.use_ram_cleanup = flag;
                }
            }
            "auto" => {
                if let Some(flag) = parse_bool(value) {
                    parsed.auto_boost = flag;
                }
            }
            _ => {}
        }
    }

    if !version_ok {
        return Settings::default();
    }
    parsed.target_exe = target_exe;
    parsed
}

/// Sérialise les préférences (format `key=value`, une ligne par réglage).
pub fn serialize(settings: &Settings) -> String {
    format!(
        "version={}\ntarget={}\ncpu={}\npower={}\nram={}\nauto={}\n",
        SETTINGS_VERSION,
        settings.target_exe.as_deref().unwrap_or(""),
        u8::from(settings.use_cpu_priority),
        u8::from(settings.use_power_plan),
        u8::from(settings.use_ram_cleanup),
        u8::from(settings.auto_boost)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_or_unsupported_version_gives_defaults() {
        assert_eq!(parse(""), Settings::default());
        assert_eq!(
            parse("version=2\ntarget=cs2.exe\ncpu=0\nauto=1\n"),
            Settings::default()
        );
        assert_eq!(parse("target=cs2.exe\ncpu=0\n"), Settings::default());
    }

    #[test]
    fn round_trip_keeps_every_preference() {
        let settings = Settings {
            target_exe: Some("cs2.exe".to_owned()),
            use_cpu_priority: true,
            use_power_plan: false,
            use_ram_cleanup: true,
            auto_boost: true,
        };
        assert_eq!(parse(&serialize(&settings)), settings);

        let defaults = Settings::default();
        assert_eq!(parse(&serialize(&defaults)), defaults);
    }

    #[test]
    fn invalid_values_are_ignored() {
        let settings = parse(
            "version=1\ntarget=..\ncpu=maybe\npower=0\nram=1\nauto=yes\nunknown=1\nnot a line\n",
        );
        assert_eq!(settings.target_exe, None);
        assert!(settings.use_cpu_priority);
        assert!(!settings.use_power_plan);
        assert!(settings.use_ram_cleanup);
        assert!(!settings.auto_boost);
    }

    #[test]
    fn target_is_normalized_and_limited_to_a_file_name() {
        let settings = parse("version=1\ntarget=C:\\Games\\CS2.exe\n");
        assert_eq!(settings.target_exe.as_deref(), Some("CS2.exe"));

        let long = format!("version=1\ntarget={}\n", "a".repeat(300));
        assert_eq!(parse(&long).target_exe, None);
    }
}
