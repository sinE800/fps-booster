//! Fonctions d'optimisation système (Windows uniquement).

pub mod diagnostic;
pub mod memory;
pub mod power;
pub mod process;
pub mod session;

use std::fmt;
use std::io;

use windows::core::Error as WindowsError;
use windows::Win32::Foundation::{CloseHandle, HANDLE};

use crate::i18n::{mf, msg as tmsg, Language, MsgKey};

/// Erreurs remontées par la couche d'optimisation jusqu'à l'interface.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OptimizerError {
    ProcessNotFound(String),
    AntiCheatDenied {
        process: String,
        anti_cheat: &'static str,
    },
    AccessDenied {
        process: String,
    },
    Windows {
        function: &'static str,
        code: u32,
        message: String,
    },
    MemoryAccessDenied {
        denied: usize,
    },
    PowerPlanUnavailable,
    EmptyProcessName,
    InvalidProcessName {
        input: String,
    },
    ProcessNameHasControlChars,
    ProcessNameTooLong {
        max: usize,
    },
    AntiCheatComponent {
        name: String,
    },
    PowerPlanLookupFailed,
    UnexpectedGuidSize {
        size: u32,
    },
    TooManyPowerSchemes {
        limit: u32,
    },
}

impl OptimizerError {
    /// Message d'erreur dans la langue choisie par l'utilisateur.
    pub fn localized(&self, lang: Language) -> String {
        match self {
            Self::ProcessNotFound(process) => {
                mf(lang, MsgKey::ErrProcessNotFound, &[("process", process)])
            }
            Self::AntiCheatDenied {
                process,
                anti_cheat,
            } => mf(
                lang,
                MsgKey::ErrAntiCheatDenied,
                &[("process", process), ("anti_cheat", anti_cheat)],
            ),
            Self::AccessDenied { process } => {
                mf(lang, MsgKey::ErrAccessDenied, &[("process", process)])
            }
            Self::Windows {
                function,
                code,
                message,
            } => {
                let code = code.to_string();
                mf(
                    lang,
                    MsgKey::ErrWindows,
                    &[
                        ("function", function),
                        ("message", message),
                        ("code", &code),
                    ],
                )
            }
            Self::MemoryAccessDenied { denied } => {
                let denied = denied.to_string();
                mf(lang, MsgKey::ErrMemoryAccessDenied, &[("denied", &denied)])
            }
            Self::PowerPlanUnavailable => tmsg(lang, MsgKey::ErrPowerUnavailable).to_owned(),
            Self::EmptyProcessName => tmsg(lang, MsgKey::ErrEmptyName).to_owned(),
            Self::InvalidProcessName { input } => {
                mf(lang, MsgKey::ErrInvalidName, &[("input", input)])
            }
            Self::ProcessNameHasControlChars => tmsg(lang, MsgKey::ErrControlChars).to_owned(),
            Self::ProcessNameTooLong { max } => {
                let max = max.to_string();
                mf(lang, MsgKey::ErrNameTooLong, &[("max", &max)])
            }
            Self::AntiCheatComponent { name } => {
                mf(lang, MsgKey::ErrAntiCheatComponent, &[("name", name)])
            }
            Self::PowerPlanLookupFailed => tmsg(lang, MsgKey::ErrPowerLookup).to_owned(),
            Self::UnexpectedGuidSize { size } => {
                let size = size.to_string();
                mf(lang, MsgKey::ErrGuidSize, &[("size", &size)])
            }
            Self::TooManyPowerSchemes { limit } => {
                let limit = limit.to_string();
                mf(lang, MsgKey::ErrTooManySchemes, &[("limit", &limit)])
            }
        }
    }
}

impl fmt::Display for OptimizerError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.localized(Language::En))
    }
}

impl std::error::Error for OptimizerError {}

pub type Result<T> = std::result::Result<T, OptimizerError>;

/// Poignée Win32 fermée automatiquement (RAII).
pub(crate) struct OwnedHandle(HANDLE);

impl OwnedHandle {
    pub(crate) fn new(handle: HANDLE) -> Self {
        Self(handle)
    }

    pub(crate) fn raw(&self) -> HANDLE {
        self.0
    }
}

impl Drop for OwnedHandle {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            // Fermeture au mieux : un échec ici ne peut pas être traité utilement.
            // SAFETY: la poignée vient d'un appel Win32 réussi et n'est fermée qu'ici.
            let _ = unsafe { CloseHandle(self.0) };
        }
    }
}

/// Indique si une erreur `windows-rs` correspond à `ERROR_ACCESS_DENIED` (5).
pub(crate) fn is_access_denied(error: &WindowsError) -> bool {
    error.code().0 as u32 == 0x8007_0005
}

/// Indique si une erreur `windows-rs` transporte le code Win32 attendu.
///
/// Seules les erreurs encapsulées `HRESULT_FROM_WIN32` (0x8007xxxx) sont
/// reconnues : un code brut ou un autre HRESULT ne peut pas produire de faux positif.
pub(crate) fn is_win32_error(error: &WindowsError, expected_code: u32) -> bool {
    let raw = error.code().0 as u32;
    raw & 0xFFFF_0000 == 0x8007_0000 && raw & 0xFFFF == expected_code
}

/// Convertit une erreur `windows-rs` en erreur lisible par l'interface.
pub(crate) fn windows_error(function: &'static str, error: &WindowsError) -> OptimizerError {
    let raw = error.code().0 as u32;
    // Les erreurs Win32 encapsulées ont la forme 0x8007xxxx : on garde le code court.
    let code = if raw & 0xFFFF_0000 == 0x8007_0000 {
        raw & 0xFFFF
    } else {
        raw
    };

    OptimizerError::Windows {
        function,
        code,
        message: error.message(),
    }
}

/// Construit une erreur à partir d'un code d'erreur Win32 brut.
pub(crate) fn win32_error(function: &'static str, code: u32) -> OptimizerError {
    OptimizerError::Windows {
        function,
        code,
        message: io::Error::from_raw_os_error(code as i32).to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Foundation::ERROR_NO_MORE_FILES;

    #[test]
    fn win32_error_check_requires_the_hresult_prefix() {
        let wrapped = WindowsError::from(ERROR_NO_MORE_FILES.to_hresult());
        assert!(is_win32_error(&wrapped, ERROR_NO_MORE_FILES.0));

        let raw = WindowsError::from_hresult(windows::core::HRESULT(0x0012));
        assert!(!is_win32_error(&raw, ERROR_NO_MORE_FILES.0));
    }
}
