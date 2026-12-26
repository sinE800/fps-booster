//! Journal de session persistant pour la reprise après arrêt forcé.
//!
//! Lorsqu'une optimisation reste active (priorité CPU ou mode d'alimentation),
//! l'état minimal est écrit dans `%LOCALAPPDATA%\FPSBooster\session.txt`.
//! Si FPS Booster est tué ou plante avant la restauration normale, le prochain
//! lancement lit ce fichier et remet le système dans son état d'origine.
//! Le fichier est supprimé après une restauration complète.

use std::path::{Path, PathBuf};

use super::process;
use crate::i18n::{mf, msg as tmsg, Language, MsgKey};
use crate::storage;

/// Nom du journal dans le dossier de données de l'application.
pub const SESSION_FILE: &str = "session.txt";
const MAX_SESSION_BYTES: u64 = 4096;
const SESSION_VERSION: u32 = 2;

/// État minimal à restaurer au prochain lancement.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SavedSession {
    /// Jeu dont la priorité CPU a été changée.
    pub cpu_target: Option<String>,
    /// Classe de priorité d'origine du jeu (avant le boost).
    pub cpu_previous_class: Option<u32>,
    /// Vrai si FPS Booster a activé un mode d'alimentation.
    pub power_active: bool,
    /// GUID du mode d'alimentation actif avant le boost (mode d'origine).
    pub previous_power_guid: Option<u128>,
}

impl SavedSession {
    pub fn is_empty(&self) -> bool {
        self.cpu_target.is_none() && !self.power_active
    }
}

/// Résultat de la lecture du journal de session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionLoad {
    /// Aucun journal (ou dossier de données introuvable).
    Absent,
    /// Journal présent mais vide : rien à restaurer.
    Empty,
    /// Journal valide avec un état actif.
    Active(SavedSession),
    /// Journal illisible, trop gros ou d'une version inconnue.
    Invalid(String),
}

/// Chemin du journal de session dans le dossier de données de l'application.
pub fn session_path() -> Option<PathBuf> {
    storage::app_data_dir().map(|dir| dir.join(SESSION_FILE))
}

/// Enregistre l'état actif. Un état vide efface le journal de session.
pub fn save(session: &SavedSession, lang: Language) -> Result<(), String> {
    if session.is_empty() {
        return clear(lang);
    }

    let Some(path) = session_path() else {
        return Err(tmsg(lang, MsgKey::ErrDataPathMissing).to_owned());
    };
    save_to(&path, session).map_err(|error| {
        mf(
            lang,
            MsgKey::ErrSessionWrite,
            &[
                ("path", &path.display().to_string()),
                ("error", &error.to_string()),
            ],
        )
    })
}

fn save_to(path: &Path, session: &SavedSession) -> std::io::Result<()> {
    storage::write_atomic(path, &serialize(session))
}

/// Efface le journal de session après une restauration complète.
pub fn clear(lang: Language) -> Result<(), String> {
    let Some(path) = session_path() else {
        return Ok(());
    };
    storage::remove_file_safe(&path).map_err(|error| {
        mf(
            lang,
            MsgKey::ErrSessionRemove,
            &[
                ("path", &path.display().to_string()),
                ("error", &error.to_string()),
            ],
        )
    })
}

/// Charge le journal de session et distingue absence, fichier vide et fichier illisible.
pub fn load() -> SessionLoad {
    let Some(path) = session_path() else {
        return SessionLoad::Absent;
    };
    load_from(&path)
}

fn load_from(path: &Path) -> SessionLoad {
    let data = match storage::read_bounded(path, MAX_SESSION_BYTES) {
        Ok(Some(data)) => data,
        Ok(None) => return SessionLoad::Absent,
        Err(error) => return SessionLoad::Invalid(error.to_string()),
    };
    let Ok(content) = String::from_utf8(data) else {
        return SessionLoad::Invalid("invalid UTF-8".to_owned());
    };
    if content.trim().is_empty() {
        return SessionLoad::Empty;
    }
    match parse(&content) {
        Ok(session) if session.is_empty() => SessionLoad::Empty,
        Ok(session) => SessionLoad::Active(session),
        Err(reason) => SessionLoad::Invalid(reason.to_owned()),
    }
}

/// Met de côté un journal illisible en le renommant `session.bad` dans le
/// dossier de données. Le journal n'est jamais supprimé silencieusement.
pub fn quarantine_default() -> Option<PathBuf> {
    let path = session_path()?;
    quarantine(&path).ok()
}

fn quarantine(path: &Path) -> std::io::Result<PathBuf> {
    let mut target = path.with_file_name("session.bad");
    if target.exists() {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_secs())
            .unwrap_or(0);
        target = path.with_file_name(format!("session.bad.{stamp}"));
    }
    storage::rename_safe(path, &target)?;
    Ok(target)
}

fn is_safe_target(value: &str) -> bool {
    !value.is_empty()
        && value.chars().count() <= process::MAX_EXE_NAME_LEN
        && !value.chars().any(char::is_control)
        && !value.contains(['\\', '/', ':'])
}

fn serialize(session: &SavedSession) -> String {
    let mut content = format!("version={SESSION_VERSION}\n");
    if session.power_active {
        content.push_str("power_active=1\n");
        if let Some(guid) = session.previous_power_guid {
            content.push_str(&format!("previous_power_guid={guid:032x}\n"));
        }
    }
    if let Some(target) = &session.cpu_target {
        let clean = target.trim();
        if is_safe_target(clean) {
            content.push_str(&format!("cpu_target={clean}\n"));
            if let Some(class) = session.cpu_previous_class {
                if process::is_restorable_class(class) {
                    content.push_str(&format!("cpu_previous_class={class}\n"));
                }
            }
        }
    }
    content
}

fn parse(content: &str) -> Result<SavedSession, &'static str> {
    let mut version: Option<u32> = None;
    let mut session = SavedSession::default();

    for line in content.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let value = value.trim();
        match key {
            "version" => version = value.parse::<u32>().ok(),
            "power_active" => session.power_active = value == "1",
            "previous_power_guid" if value.len() == 32 => {
                session.previous_power_guid = u128::from_str_radix(value, 16).ok();
            }
            "cpu_target" if is_safe_target(value) => {
                session.cpu_target = Some(value.to_owned());
            }
            "cpu_previous_class" => {
                if let Ok(class) = value.parse::<u32>() {
                    if process::is_restorable_class(class) {
                        session.cpu_previous_class = Some(class);
                    }
                }
            }
            _ => {}
        }
    }

    match version {
        Some(SESSION_VERSION) | Some(1) => Ok(session),
        Some(_) => Err("unsupported version"),
        None => Err("missing version"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::atomic::{AtomicU32, Ordering};

    static COUNTER: AtomicU32 = AtomicU32::new(0);

    fn temp_file(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "fps-booster-session-{name}-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&dir).expect("create test dir");
        dir.join(SESSION_FILE)
    }

    const GUID_HEX: &str = "381b4222f69441f09685ff5bb260df2e";

    #[test]
    fn round_trip_keeps_every_field() {
        let session = SavedSession {
            cpu_target: Some("cs2.exe".to_owned()),
            cpu_previous_class: Some(32768), // ABOVE_NORMAL_PRIORITY_CLASS
            power_active: true,
            previous_power_guid: Some(0x381b4222_f694_41f0_9685_ff5bb260df2e),
        };
        let text = serialize(&session);
        assert!(text.starts_with("version=2\n"));
        assert_eq!(parse(&text), Ok(session));
    }

    #[test]
    fn version_1_session_is_still_accepted() {
        let text = format!(
            "version=1\npower_active=1\nprevious_power_guid={GUID_HEX}\ncpu_target=game.exe\n"
        );
        let parsed = parse(&text).unwrap();
        assert_eq!(parsed.cpu_target.as_deref(), Some("game.exe"));
        assert_eq!(parsed.cpu_previous_class, None);
        assert!(parsed.power_active);
        assert_eq!(
            parsed.previous_power_guid,
            Some(0x381b4222_f694_41f0_9685_ff5bb260df2e)
        );
    }

    #[test]
    fn missing_or_unknown_version_is_rejected() {
        assert!(parse("cpu_target=game.exe\n").is_err());
        assert!(parse("version=3\ncpu_target=game.exe\n").is_err());
        assert!(parse("version=abc\n").is_err());
        assert!(parse("").is_err());
    }

    #[test]
    fn unsafe_targets_are_ignored() {
        assert_eq!(
            parse("version=2\ncpu_target=game.exe\n")
                .unwrap()
                .cpu_target
                .as_deref(),
            Some("game.exe")
        );
        assert_eq!(
            parse("version=2\ncpu_target=..\\evil.exe\n")
                .unwrap()
                .cpu_target,
            None
        );
        assert_eq!(
            parse("version=2\ncpu_target=C:\\evil.exe\n")
                .unwrap()
                .cpu_target,
            None
        );
        assert_eq!(
            parse("version=2\ncpu_target=bad\u{0007}name.exe\n")
                .unwrap()
                .cpu_target,
            None
        );
        assert_eq!(parse("version=2\ncpu_target=\n").unwrap().cpu_target, None);
    }

    #[test]
    fn only_restorable_priority_classes_are_accepted() {
        let below = parse("version=2\ncpu_target=game.exe\ncpu_previous_class=16384\n").unwrap();
        assert_eq!(below.cpu_previous_class, Some(16384)); // BELOW_NORMAL
        let normal = parse("version=2\ncpu_target=game.exe\ncpu_previous_class=32\n").unwrap();
        assert_eq!(normal.cpu_previous_class, Some(32));
        let idle = parse("version=2\ncpu_target=game.exe\ncpu_previous_class=64\n").unwrap();
        assert_eq!(idle.cpu_previous_class, Some(64));
        let high = parse("version=2\ncpu_target=game.exe\ncpu_previous_class=128\n").unwrap();
        assert_eq!(high.cpu_previous_class, None);
        let realtime = parse("version=2\ncpu_target=game.exe\ncpu_previous_class=256\n").unwrap();
        assert_eq!(realtime.cpu_previous_class, None);
        let unknown = parse("version=2\ncpu_target=game.exe\ncpu_previous_class=7\n").unwrap();
        assert_eq!(unknown.cpu_previous_class, None);
    }

    #[test]
    fn malformed_guid_is_ignored() {
        let short = parse("version=2\npower_active=1\nprevious_power_guid=1234\n").unwrap();
        assert_eq!(short.previous_power_guid, None);
        let long = parse(
            "version=2\npower_active=1\nprevious_power_guid=381b4222f69441f09685ff5bb260df2e00\n",
        )
        .unwrap();
        assert_eq!(long.previous_power_guid, None);
    }

    #[test]
    fn load_from_distinguishes_missing_empty_invalid_and_active() {
        let path = temp_file("load");
        assert_eq!(load_from(&path), SessionLoad::Absent);

        fs::write(&path, "  \n").unwrap();
        assert_eq!(load_from(&path), SessionLoad::Empty);

        fs::write(&path, "garbage without version\n").unwrap();
        assert!(matches!(load_from(&path), SessionLoad::Invalid(_)));

        fs::write(&path, "version=2\ncpu_target=game.exe\n").unwrap();
        let active = load_from(&path);
        assert!(matches!(active, SessionLoad::Active(_)));
        if let SessionLoad::Active(session) = active {
            assert_eq!(session.cpu_target.as_deref(), Some("game.exe"));
        }

        fs::write(&path, "version=2\n").unwrap();
        assert_eq!(load_from(&path), SessionLoad::Empty);

        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn oversized_session_is_invalid() {
        let path = temp_file("oversized");
        let mut text = String::from("version=2\ncpu_target=game.exe\n");
        text.push_str(&"#".repeat(MAX_SESSION_BYTES as usize));
        fs::write(&path, text).unwrap();
        assert!(matches!(load_from(&path), SessionLoad::Invalid(_)));
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn quarantine_renames_without_deleting() {
        let path = temp_file("quarantine");
        fs::write(&path, "broken").unwrap();
        let moved = quarantine(&path).unwrap();
        assert_eq!(moved.file_name().unwrap(), "session.bad");
        assert!(!path.exists());
        assert_eq!(fs::read_to_string(&moved).unwrap(), "broken");
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }
}
