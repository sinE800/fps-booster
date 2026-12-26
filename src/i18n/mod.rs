//! Internationalisation : 5 langues (anglais, français, espagnol, allemand, portugais).
//!
//! La langue est détectée depuis Windows au premier lancement, puis mémorisée
//! dans `%LOCALAPPDATA%\FPSBooster\language.txt` (dossier découvert par l'API
//! Windows, sans repli vers `%TEMP%`).

mod de_msg;
mod de_ui;
mod en_msg;
mod en_ui;
mod es_msg;
mod es_ui;
mod fr_msg;
mod fr_ui;
mod keys;
mod pt_msg;
mod pt_ui;

use std::path::PathBuf;

use windows::Win32::Globalization::GetUserDefaultUILanguage;

use crate::storage;
pub use keys::{MsgKey, UiKey};

/// Taille maximale lue dans `language.txt` (un code à deux lettres et un retour ligne).
const MAX_LANGUAGE_FILE_BYTES: u64 = 16;

/// Nom du fichier de préférence de langue.
pub const LANGUAGE_FILE: &str = "language.txt";

/// Langues prises en charge par le logiciel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    En,
    Fr,
    Es,
    De,
    Pt,
}

impl Language {
    pub const ALL: [Language; 5] = [
        Language::En,
        Language::Fr,
        Language::Es,
        Language::De,
        Language::Pt,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Fr => "fr",
            Self::Es => "es",
            Self::De => "de",
            Self::Pt => "pt",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        match code.trim().to_ascii_lowercase().as_str() {
            "en" => Some(Self::En),
            "fr" => Some(Self::Fr),
            "es" => Some(Self::Es),
            "de" => Some(Self::De),
            "pt" => Some(Self::Pt),
            _ => None,
        }
    }

    /// Nom de la langue dans sa propre langue (pour le sélecteur).
    pub fn native_name(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Fr => "Français",
            Self::Es => "Español",
            Self::De => "Deutsch",
            Self::Pt => "Português",
        }
    }
}

/// Traduit un texte d'interface.
pub fn tr(lang: Language, key: UiKey) -> &'static str {
    match lang {
        Language::En => en_ui::t(key),
        Language::Fr => fr_ui::t(key),
        Language::Es => es_ui::t(key),
        Language::De => de_ui::t(key),
        Language::Pt => pt_ui::t(key),
    }
}

/// Traduit un message dynamique (journal, diagnostic, erreurs).
pub fn msg(lang: Language, key: MsgKey) -> &'static str {
    match lang {
        Language::En => en_msg::t(key),
        Language::Fr => fr_msg::t(key),
        Language::Es => es_msg::t(key),
        Language::De => de_msg::t(key),
        Language::Pt => pt_msg::t(key),
    }
}

fn fill(template: &str, args: &[(&str, &str)]) -> String {
    let mut text = template.to_owned();
    for (name, value) in args {
        text = text.replace(&format!("{{{name}}}"), value);
    }
    text
}

/// Traduit un texte d'interface et remplace les jetons `{nom}`.
pub fn tf(lang: Language, key: UiKey, args: &[(&str, &str)]) -> String {
    fill(tr(lang, key), args)
}

/// Traduit un message dynamique et remplace les jetons `{nom}`.
pub fn mf(lang: Language, key: MsgKey, args: &[(&str, &str)]) -> String {
    fill(msg(lang, key), args)
}

/// « 1 processus » / « 3 processus » dans la langue choisie.
pub fn process_count(lang: Language, count: usize) -> String {
    let value = count.to_string();
    let key = if count == 1 {
        UiKey::ProcessCountOne
    } else {
        UiKey::ProcessCountMany
    };
    tf(lang, key, &[("count", &value)])
}

/// « (1 processus) » / « (3 processus) » dans la langue choisie.
pub fn process_paren(lang: Language, count: usize) -> String {
    let value = count.to_string();
    let key = if count == 1 {
        UiKey::ProcessParenOne
    } else {
        UiKey::ProcessParenMany
    };
    tf(lang, key, &[("count", &value)])
}

fn language_path() -> Option<PathBuf> {
    storage::app_data_dir().map(|dir| dir.join(LANGUAGE_FILE))
}

/// Charge la langue mémorisée, sinon détecte celle de Windows (anglais par défaut).
pub fn load_language() -> Language {
    language_path()
        .and_then(|path| {
            storage::read_bounded(&path, MAX_LANGUAGE_FILE_BYTES)
                .ok()
                .flatten()
        })
        .and_then(|data| String::from_utf8(data).ok())
        .and_then(|content| Language::from_code(&content))
        .unwrap_or_else(detect_os_language)
}

/// Mémorise le choix de langue pour les lancements suivants.
///
/// Retourne un détail d'erreur si le fichier n'a pas pu être écrit ; l'interface
/// l'affiche en avertissement au lieu d'ignorer l'échec.
pub fn save_language(lang: Language) -> Result<(), String> {
    let Some(path) = language_path() else {
        return Err(msg(lang, MsgKey::ErrDataPathMissing).to_owned());
    };
    storage::write_atomic(&path, lang.code()).map_err(|error| error.to_string())
}

fn detect_os_language() -> Language {
    // SAFETY: GetUserDefaultUILanguage ne prend aucun paramètre et ne déréférence aucun pointeur.
    let lang_id = unsafe { GetUserDefaultUILanguage() } & 0x03FF;
    match lang_id {
        0x0C => Language::Fr,
        0x0A => Language::Es,
        0x07 => Language::De,
        0x16 => Language::Pt,
        _ => Language::En,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn placeholders(text: &str) -> BTreeSet<&str> {
        let mut found = BTreeSet::new();
        let mut rest = text;
        while let Some(start) = rest.find('{') {
            rest = &rest[start + 1..];
            let Some(end) = rest.find('}') else {
                break;
            };
            found.insert(&rest[..end]);
            rest = &rest[end + 1..];
        }
        found
    }

    #[test]
    fn fill_replaces_every_named_token() {
        assert_eq!(
            fill("a {x} b {y} c {x}", &[("x", "1"), ("y", "2")]),
            "a 1 b 2 c 1"
        );
        assert_eq!(fill("no tokens", &[("x", "1")]), "no tokens");
        assert_eq!(fill("{missing}", &[("x", "1")]), "{missing}");
    }

    #[test]
    fn language_codes_round_trip() {
        for lang in Language::ALL {
            assert_eq!(Language::from_code(lang.code()), Some(lang));
            assert_eq!(
                Language::from_code(&format!("  {}  ", lang.code().to_uppercase())),
                Some(lang)
            );
            assert!(!lang.native_name().is_empty());
        }
        assert_eq!(Language::from_code("xx"), None);
        assert_eq!(Language::from_code(""), None);
    }

    #[test]
    fn every_ui_key_has_text_in_every_language() {
        assert_eq!(UiKey::ALL.len(), 123);
        for lang in Language::ALL {
            for &key in UiKey::ALL {
                assert!(
                    !tr(lang, key).trim().is_empty(),
                    "empty UI text: {lang:?} {key:?}"
                );
            }
        }
    }

    #[test]
    fn every_message_key_has_text_in_every_language() {
        assert_eq!(MsgKey::ALL.len(), 100);
        for lang in Language::ALL {
            for &key in MsgKey::ALL {
                assert!(
                    !msg(lang, key).trim().is_empty(),
                    "empty message text: {lang:?} {key:?}"
                );
            }
        }
    }

    #[test]
    fn ui_placeholders_match_english_in_every_language() {
        for &key in UiKey::ALL {
            let reference = placeholders(tr(Language::En, key));
            for lang in Language::ALL {
                let found = placeholders(tr(lang, key));
                assert_eq!(found, reference, "placeholder mismatch: {lang:?} {key:?}");
            }
        }
    }

    #[test]
    fn message_placeholders_match_english_in_every_language() {
        for &key in MsgKey::ALL {
            let reference = placeholders(msg(Language::En, key));
            for lang in Language::ALL {
                let found = placeholders(msg(lang, key));
                assert_eq!(found, reference, "placeholder mismatch: {lang:?} {key:?}");
            }
        }
    }

    #[test]
    fn plural_keys_differ_in_english() {
        // Le français garde « processus » invariable : seul l'anglais distingue les formes.
        let lang = Language::En;
        assert_ne!(
            tr(lang, UiKey::ProcessCountOne),
            tr(lang, UiKey::ProcessCountMany)
        );
        assert_ne!(
            tr(lang, UiKey::ProcessParenOne),
            tr(lang, UiKey::ProcessParenMany)
        );
        assert_ne!(
            msg(lang, MsgKey::CpuAppliedOne),
            msg(lang, MsgKey::CpuAppliedMany)
        );
        assert_ne!(
            msg(lang, MsgKey::CpuAlreadyHighOne),
            msg(lang, MsgKey::CpuAlreadyHighMany)
        );
        assert_ne!(
            msg(lang, MsgKey::CpuDeniedNoteOne),
            msg(lang, MsgKey::CpuDeniedNoteMany)
        );
        assert_ne!(
            msg(lang, MsgKey::RamSummaryOne),
            msg(lang, MsgKey::RamSummaryMany)
        );
    }

    #[test]
    fn process_count_helpers_use_singular_and_plural() {
        for lang in Language::ALL {
            let one = process_count(lang, 1);
            let many = process_count(lang, 3);
            assert!(one.contains('1'), "{one}");
            assert!(many.contains('3'), "{many}");
            assert!(process_paren(lang, 2).contains('2'));
            assert!(process_paren(lang, 1).contains('1'));
        }
        assert_ne!(
            process_count(Language::En, 1).replace('1', "3"),
            process_count(Language::En, 3)
        );
    }

    #[test]
    fn tf_and_mf_replace_tokens() {
        let text = tf(
            Language::En,
            UiKey::LabelValue,
            &[("label", "A"), ("value", "B")],
        );
        assert_eq!(text, "A: B");
        let message = mf(
            Language::En,
            MsgKey::LogCpuApplied,
            &[("exe", "game.exe"), ("summary", "ok")],
        );
        assert_eq!(message, "CPU priority applied: “game.exe” — ok.");
    }
}
