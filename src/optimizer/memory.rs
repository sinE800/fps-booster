//! Étape 4 : réduction du working set des processus en arrière-plan.
//!
//! Le gain affiché est une estimation : les pages partagées peuvent être
//! comptées dans plusieurs processus et Windows peut recharger les pages depuis
//! le fichier d'échange. La mémoire physique disponible avant/après est mesurée
//! en plus pour donner une valeur contrôlable dans le Gestionnaire des tâches.

use std::mem::size_of;
use std::sync::atomic::{AtomicBool, Ordering};

use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::ProcessStatus::{
    EmptyWorkingSet, GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS,
};
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_QUERY_INFORMATION, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SET_QUOTA,
};

use super::{is_access_denied, process, OptimizerError, OwnedHandle, Result};

/// En dessous de cette taille de working set, réduire n'apporte rien de mesurable.
const MIN_WORKING_SET_BYTES: usize = 64 * 1024 * 1024;

/// Bilan d'un nettoyage mémoire.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MemoryReport {
    /// Nombre de processus examinés.
    pub scanned: usize,
    /// Nombre de processus dont le working set a été réduit avec succès.
    pub trimmed: usize,
    /// Processus ignorés (système, shells, anti-cheat, jeu cible, FPS Booster lui-même).
    pub skipped_critical: usize,
    /// Processus trop petits pour valoir une réduction (moins de 64 Mio).
    pub skipped_small: usize,
    /// Processus accessibles uniquement avec des droits supérieurs.
    pub access_denied: usize,
    /// Somme des baisses de working set mesurées avant/après (estimation).
    pub working_set_trimmed: usize,
    /// Mémoire physique disponible avant le nettoyage, en octets.
    pub available_before: u64,
    /// Mémoire physique disponible après le nettoyage, en octets.
    pub available_after: u64,
}

/// Processus système critiques et shells interactifs : jamais éligibles au nettoyage.
/// Les shells sont exclus car Windows recharge leurs pages immédiatement.
const PROTECTED_PROCESSES: &[&str] = &[
    "system",
    "system idle process",
    "registry",
    "memory compression",
    "secure system",
    "smss.exe",
    "csrss.exe",
    "wininit.exe",
    "services.exe",
    "lsass.exe",
    "winlogon.exe",
    "fontdrvhost.exe",
    "dwm.exe",
    "audiodg.exe",
    "sihost.exe",
    "lsaiso.exe",
    "securityhealthservice.exe",
    "msmpeng.exe",
    "nissrv.exe",
    "explorer.exe",
    "startmenuexperiencehost.exe",
    "shellexperiencehost.exe",
    "searchhost.exe",
    "applicationframehost.exe",
];

/// Réduit le working set des processus en arrière-plan sans les fermer.
///
/// `exclude_exe` permet d'exclure le jeu ciblé (nom ou chemin d'exécutable).
/// Les processus système critiques, les shells, les composants anti-cheat et
/// FPS Booster lui-même sont toujours ignorés. Un refus d'accès n'interrompt
/// pas le nettoyage : il est comptabilisé et les autres processus accessibles
/// sont traités. `cancel`, s'il est fourni, interrompt la boucle entre deux
/// processus (fermeture de l'application).
pub fn clean_background_memory(
    exclude_exe: Option<&str>,
    cancel: Option<&AtomicBool>,
) -> Result<MemoryReport> {
    let target_key = exclude_exe
        .and_then(|name| process::normalize_exe_name(name).ok())
        .map(|name| name.to_lowercase());
    let own_pid = std::process::id();
    let processes = process::list_processes()?;
    let available_before = available_physical_bytes();

    let mut report = MemoryReport {
        scanned: processes.len(),
        available_before,
        ..Default::default()
    };

    for item in &processes {
        if cancel.is_some_and(|flag| flag.load(Ordering::Relaxed)) {
            break;
        }
        let key = item.name.to_lowercase();
        let is_target = target_key.as_deref() == Some(key.as_str());

        if item.pid == 0
            || item.pid == 4
            || item.pid == own_pid
            || is_target
            || is_protected_process(&key)
            || process::is_anti_cheat_component(&key)
        {
            report.skipped_critical += 1;
            continue;
        }

        let access =
            PROCESS_QUERY_INFORMATION | PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SET_QUOTA;

        // SAFETY: `OpenProcess` ne déréférence aucun pointeur; la poignée est possédée.
        let handle = match unsafe { OpenProcess(access, false, item.pid) } {
            Ok(handle) => OwnedHandle::new(handle),
            Err(error) if is_access_denied(&error) => {
                report.access_denied += 1;
                continue;
            }
            Err(_) => {
                // Processus terminé entre-temps ou erreur transitoire : on l'ignore.
                continue;
            }
        };

        if !process::process_image_matches(handle.raw(), &item.name) {
            continue;
        }

        let Some(before) = working_set_bytes(handle.raw()) else {
            continue;
        };
        if before < MIN_WORKING_SET_BYTES {
            report.skipped_small += 1;
            continue;
        }

        // SAFETY: la poignée possède PROCESS_QUERY_INFORMATION | PROCESS_SET_QUOTA.
        match unsafe { EmptyWorkingSet(handle.raw()) } {
            Ok(()) => {
                let after = working_set_bytes(handle.raw()).unwrap_or(before);
                report.working_set_trimmed = report
                    .working_set_trimmed
                    .saturating_add(before.saturating_sub(after));
                report.trimmed += 1;
            }
            Err(error) if is_access_denied(&error) => {
                report.access_denied += 1;
            }
            Err(_) => {
                // Le processus a pu se terminer pendant l'opération.
            }
        }
    }

    report.available_after = available_physical_bytes();

    if report.trimmed == 0 && report.skipped_small == 0 && report.access_denied > 0 {
        return Err(OptimizerError::MemoryAccessDenied {
            denied: report.access_denied,
        });
    }

    Ok(report)
}

fn is_protected_process(lowercase_name: &str) -> bool {
    PROTECTED_PROCESSES.contains(&lowercase_name)
}

/// Lit la taille du working set d'un processus, en octets.
fn working_set_bytes(handle: HANDLE) -> Option<usize> {
    let mut counters = PROCESS_MEMORY_COUNTERS {
        cb: size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
        ..Default::default()
    };

    // SAFETY: `counters` est valide, sa taille est fournie via `cb`.
    unsafe { GetProcessMemoryInfo(handle, &mut counters, counters.cb) }.ok()?;
    Some(counters.WorkingSetSize)
}

/// Mémoire physique disponible, en octets (0 si l'appel échoue).
fn available_physical_bytes() -> u64 {
    let mut status = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };

    // SAFETY: la structure est correctement initialisée avec sa taille.
    if unsafe { GlobalMemoryStatusEx(&mut status) }.is_ok() {
        status.ullAvailPhys
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_processes_and_interactive_shells_are_protected() {
        assert!(is_protected_process("lsass.exe"));
        assert!(is_protected_process("explorer.exe"));
        assert!(is_protected_process("searchhost.exe"));
        assert!(is_protected_process("shellexperiencehost.exe"));
        assert!(!is_protected_process("game.exe"));
        assert!(!is_protected_process("chrome.exe"));
    }
}
