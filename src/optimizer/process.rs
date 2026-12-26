//! Étape 2 : liste des processus et priorité CPU.

use std::collections::BTreeMap;
use std::mem::size_of;

use windows::core::PWSTR;
use windows::Win32::Foundation::{ERROR_NO_MORE_FILES, HANDLE};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Threading::{
    GetPriorityClass, OpenProcess, QueryFullProcessImageNameW, SetPriorityClass,
    ABOVE_NORMAL_PRIORITY_CLASS, BELOW_NORMAL_PRIORITY_CLASS, HIGH_PRIORITY_CLASS,
    IDLE_PRIORITY_CLASS, NORMAL_PRIORITY_CLASS, PROCESS_CREATION_FLAGS, PROCESS_NAME_WIN32,
    PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SET_INFORMATION, REALTIME_PRIORITY_CLASS,
};

use super::{is_access_denied, is_win32_error, windows_error, OptimizerError, OwnedHandle, Result};

/// Longueur maximale acceptée pour un nom d'exécutable.
pub const MAX_EXE_NAME_LEN: usize = 260;

/// Valeur Win32 de `HIGH_PRIORITY_CLASS`.
pub const HIGH_CLASS: u32 = HIGH_PRIORITY_CLASS.0;

/// Taille maximale d'un chemin interrogé auprès de Windows (chemin étendu compris).
const IMAGE_NAME_BUFFER: usize = 32_768;

/// Processus actif retourné par l'énumération ToolHelp.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
}

/// Regroupement des processus qui partagent le même nom d'exécutable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessGroup {
    pub exe_name: String,
    pub pids: Vec<u32>,
}

/// Résultat d'un changement de priorité (un jeu peut avoir plusieurs processus).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PriorityReport {
    /// Nom d'exécutable tel qu'il apparaît dans la liste des processus.
    pub exe_name: String,
    /// Nombre de processus effectivement modifiés.
    pub updated: usize,
    /// Nombre de processus déjà dans la priorité demandée.
    pub already_set: usize,
    /// Nombre de processus laissés en priorité temps réel (jamais rétrogradés).
    pub realtime: usize,
    /// Nombre de processus refusés (protection anti-cheat ou droits insuffisants).
    pub denied: usize,
    /// Classe de priorité d'origine du premier processus modifié (pour une restauration exacte).
    pub previous_class: Option<u32>,
}

/// Composants anti-cheat connus : ils ne doivent jamais être ciblés ni nettoyés.
const ANTI_CHEAT_COMPONENTS: &[&str] = &[
    "vgc.exe",
    "vgtray.exe",
    "easyanticheat.exe",
    "easyanticheat_eos.exe",
    "easyanticheat_eac.exe",
    "eaanticheat.gameservicelauncher.exe",
    "eaanticheat.gameserviceelevated.exe",
    "start_protected_game.exe",
    "beservice.exe",
    "beservice_x64.exe",
    "faceitclient.exe",
    "faceitservice.exe",
    "pnkbstra.exe",
    "pnkbstrab.exe",
    "pnkbstrb.exe",
    "gameguard.des",
    "xhunter1.exe",
];

/// Jeux connus dont le processus est protégé par Vanguard (Riot Games).
/// Liste non exhaustive : elle sert uniquement à produire un message d'erreur précis.
const VANGUARD_PROTECTED_GAMES: &[&str] = &[
    "valorant.exe",
    "valorant-win64-shipping.exe",
    "league of legends.exe",
    "leagueoflegends.exe",
];

/// Jeux connus dont le processus est protégé par Easy Anti-Cheat.
/// Liste non exhaustive : elle sert uniquement à produire un message d'erreur précis.
const EASY_ANTICHEAT_PROTECTED_GAMES: &[&str] = &[
    "fortniteclient-win64-shipping.exe",
    "r5apex.exe",
    "r5apex_dx12.exe",
    "rustclient.exe",
    "deadbydaylight-win64-shipping.exe",
    "thefinals.exe",
    "newworld.exe",
    "haloinfinite.exe",
];

/// Retourne vrai si le nom correspond à un composant anti-cheat connu.
pub fn is_anti_cheat_component(name: &str) -> bool {
    let key = name.to_lowercase();
    ANTI_CHEAT_COMPONENTS.contains(&key.as_str())
}

/// Normalise une saisie utilisateur en nom d'exécutable.
///
/// Accepte un nom simple (`cs2`), un nom complet (`cs2.exe`) ou un chemin
/// (`C:\Jeux\cs2.exe`). Les guillemets englobants sont retirés. Les noms trop
/// longs, les caractères de contrôle, les points finaux et les caractères
/// réservés par Windows (`: * ? " < > |`) sont refusés.
pub fn normalize_exe_name(input: &str) -> Result<String> {
    let trimmed = input.trim().trim_matches('"').trim();
    if trimmed.is_empty() {
        return Err(OptimizerError::EmptyProcessName);
    }

    let file_name = trimmed.rsplit(['\\', '/']).next().unwrap_or(trimmed).trim();
    if file_name.is_empty() || file_name == "." || file_name == ".." || file_name.ends_with('.') {
        return Err(OptimizerError::InvalidProcessName {
            input: input.to_owned(),
        });
    }
    if file_name.chars().any(char::is_control) {
        return Err(OptimizerError::ProcessNameHasControlChars);
    }
    if file_name
        .chars()
        .any(|ch| matches!(ch, ':' | '*' | '?' | '"' | '<' | '>' | '|'))
    {
        return Err(OptimizerError::InvalidProcessName {
            input: input.to_owned(),
        });
    }

    let name = if file_name.to_lowercase().ends_with(".exe") {
        file_name.to_owned()
    } else {
        format!("{file_name}.exe")
    };
    if name.chars().count() > MAX_EXE_NAME_LEN {
        return Err(OptimizerError::ProcessNameTooLong {
            max: MAX_EXE_NAME_LEN,
        });
    }
    Ok(name)
}

/// Indique si une classe de priorité peut être restaurée par le logiciel.
///
/// `REALTIME_PRIORITY_CLASS` et `HIGH_PRIORITY_CLASS` sont exclus : la
/// restauration ne doit jamais élever une priorité au-delà de l'état d'origine.
pub fn is_restorable_class(class: u32) -> bool {
    class == IDLE_PRIORITY_CLASS.0
        || class == BELOW_NORMAL_PRIORITY_CLASS.0
        || class == NORMAL_PRIORITY_CLASS.0
        || class == ABOVE_NORMAL_PRIORITY_CLASS.0
}

/// Classe de priorité à restaurer : la classe d'origine connue, sinon Normal.
pub fn restore_class(original: Option<u32>) -> u32 {
    original
        .filter(|class| is_restorable_class(*class))
        .unwrap_or(NORMAL_PRIORITY_CLASS.0)
}

/// Nom technique d'une classe de priorité Win32.
pub fn priority_class_name(class: u32) -> &'static str {
    if class == IDLE_PRIORITY_CLASS.0 {
        "IDLE_PRIORITY_CLASS"
    } else if class == BELOW_NORMAL_PRIORITY_CLASS.0 {
        "BELOW_NORMAL_PRIORITY_CLASS"
    } else if class == NORMAL_PRIORITY_CLASS.0 {
        "NORMAL_PRIORITY_CLASS"
    } else if class == ABOVE_NORMAL_PRIORITY_CLASS.0 {
        "ABOVE_NORMAL_PRIORITY_CLASS"
    } else if class == HIGH_PRIORITY_CLASS.0 {
        "HIGH_PRIORITY_CLASS"
    } else if class == REALTIME_PRIORITY_CLASS.0 {
        "REALTIME_PRIORITY_CLASS"
    } else {
        "UNKNOWN_PRIORITY_CLASS"
    }
}

/// Liste les processus actifs via un snapshot ToolHelp.
pub fn list_processes() -> Result<Vec<ProcessInfo>> {
    // SAFETY: appel Win32 sans pointeur; la poignée retournée est possédée par OwnedHandle.
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }
        .map(OwnedHandle::new)
        .map_err(|error| windows_error("CreateToolhelp32Snapshot", &error))?;

    let mut entry = PROCESSENTRY32W {
        dwSize: size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };

    // SAFETY: `entry` est valide et `dwSize` est correctement initialisé.
    unsafe { Process32FirstW(snapshot.raw(), &mut entry) }
        .map_err(|error| windows_error("Process32FirstW", &error))?;

    let mut processes = Vec::new();
    loop {
        let name = exe_name_from_entry(&entry);
        if entry.th32ProcessID != 0 && !name.is_empty() {
            processes.push(ProcessInfo {
                pid: entry.th32ProcessID,
                name,
            });
        }

        // SAFETY: mêmes garanties que pour Process32FirstW.
        match unsafe { Process32NextW(snapshot.raw(), &mut entry) } {
            Ok(()) => {}
            Err(error) if is_win32_error(&error, ERROR_NO_MORE_FILES.0) => break,
            Err(error) => return Err(windows_error("Process32NextW", &error)),
        }
    }

    processes.sort_by(|a, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then_with(|| a.pid.cmp(&b.pid))
    });

    Ok(processes)
}

/// Regroupe les processus par nom d'exécutable (comparaison insensible à la casse).
pub fn group_processes(processes: &[ProcessInfo]) -> Vec<ProcessGroup> {
    let mut groups: BTreeMap<String, ProcessGroup> = BTreeMap::new();

    for item in processes {
        let key = item.name.to_lowercase();
        let group = groups.entry(key).or_insert_with(|| ProcessGroup {
            exe_name: item.name.clone(),
            pids: Vec::new(),
        });
        group.pids.push(item.pid);
    }

    groups.into_values().collect()
}

/// Vérifie que le processus ouvert porte bien le nom attendu.
///
/// Entre le snapshot et `OpenProcess`, Windows peut réutiliser un PID pour un
/// autre processus. Cette vérification empêche de modifier un processus non ciblé.
pub(crate) fn process_image_matches(handle: HANDLE, expected_exe: &str) -> bool {
    let mut buffer = vec![0u16; IMAGE_NAME_BUFFER];
    let mut size = buffer.len() as u32;

    // SAFETY: la poignée possède PROCESS_QUERY_LIMITED_INFORMATION et le tampon
    // est valide pour `size` unités UTF-16 ; Windows écrit au plus `size` unités.
    if unsafe {
        QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(buffer.as_mut_ptr()),
            &mut size,
        )
    }
    .is_err()
    {
        return false;
    }

    let length = (size as usize).min(buffer.len());
    let full = String::from_utf16_lossy(&buffer[..length]);
    let base = full.rsplit(['\\', '/']).next().unwrap_or(full.as_str());
    base.eq_ignore_ascii_case(expected_exe)
}

/// Lit la classe de priorité d'origine du processus ciblé avant toute modification.
///
/// Retourne la première classe restaurable trouvée (Idle, Below normal, Normal ou
/// Above normal). Utilisé pour écrire le point de restauration dans le journal de
/// session avant le changement, afin qu'un arrêt forcé ne perde pas la classe.
pub fn current_priority_class(exe_name: &str) -> Option<u32> {
    let exe_name = normalize_exe_name(exe_name).ok()?;
    if is_anti_cheat_component(&exe_name) || anticheat_protection_for(&exe_name).is_some() {
        return None;
    }

    let processes = list_processes().ok()?;
    for item in processes
        .iter()
        .filter(|item| item.name.eq_ignore_ascii_case(&exe_name))
    {
        let access = PROCESS_QUERY_LIMITED_INFORMATION;
        // SAFETY: `OpenProcess` ne déréférence aucun pointeur; la poignée est possédée.
        let Ok(handle) = (unsafe { OpenProcess(access, false, item.pid) }) else {
            continue;
        };
        let handle = OwnedHandle::new(handle);
        if !process_image_matches(handle.raw(), &exe_name) {
            continue;
        }
        // SAFETY: la poignée possède PROCESS_QUERY_LIMITED_INFORMATION.
        let current = unsafe { GetPriorityClass(handle.raw()) };
        if is_restorable_class(current) {
            return Some(current);
        }
    }
    None
}

/// Indique si au moins un processus de ce nom tourne en priorité haute.
///
/// Utilise le snapshot déjà fourni par l'appelant : aucun appel supplémentaire
/// d'énumération n'est fait (diagnostic et sentinelle partagent la même liste).
pub fn is_high_priority_in(processes: &[ProcessInfo], exe_name: &str) -> bool {
    let Ok(exe_name) = normalize_exe_name(exe_name) else {
        return false;
    };
    if is_anti_cheat_component(&exe_name) || anticheat_protection_for(&exe_name).is_some() {
        return false;
    }

    processes
        .iter()
        .filter(|item| item.name.eq_ignore_ascii_case(&exe_name))
        .any(|item| {
            let access = PROCESS_QUERY_LIMITED_INFORMATION;
            // SAFETY: `OpenProcess` ne déréférence aucun pointeur; la poignée est possédée.
            let Ok(handle) = (unsafe { OpenProcess(access, false, item.pid) }) else {
                return false;
            };
            let handle = OwnedHandle::new(handle);
            if !process_image_matches(handle.raw(), &exe_name) {
                return false;
            }
            // SAFETY: la poignée possède PROCESS_QUERY_LIMITED_INFORMATION.
            (unsafe { GetPriorityClass(handle.raw()) }) == HIGH_PRIORITY_CLASS.0
        })
}

/// Passe tous les processus nommés `exe_name` en `HIGH_PRIORITY_CLASS`.
///
/// Les jeux connus protégés par un anti-cheat sont refusés avant toute tentative
/// d'ouverture. En cas de refus d'accès, aucun contournement n'est tenté :
/// l'erreur est classée et remontée à l'interface.
pub fn set_high_priority(exe_name: &str) -> Result<PriorityReport> {
    let exe_name = normalize_exe_name(exe_name)?;

    if is_anti_cheat_component(&exe_name) {
        return Err(OptimizerError::AntiCheatComponent { name: exe_name });
    }
    if let Some(anti_cheat) = anticheat_protection_for(&exe_name) {
        return Err(OptimizerError::AntiCheatDenied {
            process: exe_name,
            anti_cheat,
        });
    }

    apply_priority(&exe_name, None)
}

/// Restaure la classe de priorité d'origine (ou `NORMAL_PRIORITY_CLASS` si elle
/// est inconnue ou non restaurable) pour tous les processus nommés `exe_name`.
pub fn restore_priority(exe_name: &str, original_class: Option<u32>) -> Result<PriorityReport> {
    let exe_name = normalize_exe_name(exe_name)?;

    if is_anti_cheat_component(&exe_name) {
        return Err(OptimizerError::AntiCheatComponent { name: exe_name });
    }

    apply_priority(&exe_name, Some(restore_class(original_class)))
}

/// Applique `desired_class` (ou `HIGH_PRIORITY_CLASS` si `None`) aux processus ciblés.
fn apply_priority(exe_name: &str, desired_class: Option<u32>) -> Result<PriorityReport> {
    let processes = list_processes()?;
    let matches: Vec<&ProcessInfo> = processes
        .iter()
        .filter(|item| item.name.eq_ignore_ascii_case(exe_name))
        .collect();

    if matches.is_empty() {
        return Err(OptimizerError::ProcessNotFound(exe_name.to_owned()));
    }

    let mut report = PriorityReport {
        exe_name: matches[0].name.clone(),
        updated: 0,
        already_set: 0,
        realtime: 0,
        denied: 0,
        previous_class: None,
    };
    let mut first_error: Option<OptimizerError> = None;
    let mut identity_skipped = 0usize;

    for target in matches {
        let access = PROCESS_SET_INFORMATION | PROCESS_QUERY_LIMITED_INFORMATION;

        // SAFETY: `OpenProcess` ne déréférence aucun pointeur; la poignée est possédée.
        let handle = match unsafe { OpenProcess(access, false, target.pid) } {
            Ok(handle) => OwnedHandle::new(handle),
            Err(error) if is_access_denied(&error) => {
                report.denied += 1;
                if first_error.is_none() {
                    first_error = Some(access_denied_error(&report.exe_name));
                }
                continue;
            }
            Err(error) => {
                if first_error.is_none() {
                    first_error = Some(windows_error("OpenProcess", &error));
                }
                continue;
            }
        };

        if !process_image_matches(handle.raw(), &report.exe_name) {
            // PID réutilisé par un autre processus entre le snapshot et l'ouverture.
            identity_skipped += 1;
            continue;
        }

        // SAFETY: la poignée possède PROCESS_QUERY_LIMITED_INFORMATION.
        let current = unsafe { GetPriorityClass(handle.raw()) };
        if current == 0 {
            if first_error.is_none() {
                first_error = Some(last_os_error("GetPriorityClass"));
            }
            continue;
        }

        let desired = match desired_class {
            Some(class) => class,
            None => {
                // Ne jamais rétrograder un processus déjà en priorité haute ou temps réel.
                if current == HIGH_PRIORITY_CLASS.0 {
                    report.already_set += 1;
                    continue;
                }
                if current == REALTIME_PRIORITY_CLASS.0 {
                    report.realtime += 1;
                    continue;
                }
                HIGH_PRIORITY_CLASS.0
            }
        };

        if current == desired {
            report.already_set += 1;
            continue;
        }

        // SAFETY: la poignée possède PROCESS_SET_INFORMATION.
        match unsafe { SetPriorityClass(handle.raw(), PROCESS_CREATION_FLAGS(desired)) } {
            Ok(()) => {
                report.updated += 1;
                if report.previous_class.is_none() && is_restorable_class(current) {
                    report.previous_class = Some(current);
                }
            }
            Err(error) if is_access_denied(&error) => {
                report.denied += 1;
                if first_error.is_none() {
                    first_error = Some(access_denied_error(&report.exe_name));
                }
            }
            Err(error) => {
                if first_error.is_none() {
                    first_error = Some(windows_error("SetPriorityClass", &error));
                }
            }
        }
    }

    if report.updated == 0 && report.already_set == 0 && report.realtime == 0 {
        if let Some(error) = first_error {
            return Err(error);
        }
        if identity_skipped > 0 {
            // Tous les processus du nom ont été remplacés par d'autres PID entre-temps.
            return Err(OptimizerError::ProcessNotFound(report.exe_name));
        }
        return Err(OptimizerError::AccessDenied {
            process: report.exe_name,
        });
    }

    Ok(report)
}

fn exe_name_from_entry(entry: &PROCESSENTRY32W) -> String {
    let end = entry
        .szExeFile
        .iter()
        .position(|&unit| unit == 0)
        .unwrap_or(entry.szExeFile.len());
    String::from_utf16_lossy(&entry.szExeFile[..end])
}

/// Classe un refus d'accès en fonction du nom du processus cible.
fn access_denied_error(process_name: &str) -> OptimizerError {
    match anticheat_protection_for(process_name) {
        Some(anti_cheat) => OptimizerError::AntiCheatDenied {
            process: process_name.to_owned(),
            anti_cheat,
        },
        None => OptimizerError::AccessDenied {
            process: process_name.to_owned(),
        },
    }
}

/// Reconnaît quelques jeux protégés par un anti-cheat majeur.
pub fn anticheat_protection_for(process_name: &str) -> Option<&'static str> {
    let key = process_name.to_lowercase();

    if VANGUARD_PROTECTED_GAMES.contains(&key.as_str()) {
        return Some("Vanguard (Riot Games)");
    }
    if EASY_ANTICHEAT_PROTECTED_GAMES.contains(&key.as_str()) {
        return Some("Easy Anti-Cheat");
    }
    None
}

/// Récupère la dernière erreur système pour les API qui ne renvoient pas `Result`.
fn last_os_error(function: &'static str) -> OptimizerError {
    let error = std::io::Error::last_os_error();
    let code = error.raw_os_error().unwrap_or(0) as u32;
    OptimizerError::Windows {
        function,
        code,
        message: error.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_simple_names_extensions_and_paths() {
        assert_eq!(normalize_exe_name("cs2").unwrap(), "cs2.exe");
        assert_eq!(normalize_exe_name("CS2.EXE").unwrap(), "CS2.EXE");
        assert_eq!(normalize_exe_name("  \"cs2.exe\"  ").unwrap(), "cs2.exe");
        assert_eq!(
            normalize_exe_name("C:\\Jeux\\Steam\\cs2.exe").unwrap(),
            "cs2.exe"
        );
        assert_eq!(normalize_exe_name("/opt/game/run").unwrap(), "run.exe");
        assert_eq!(normalize_exe_name("my.game").unwrap(), "my.game.exe");
    }

    #[test]
    fn rejects_empty_and_invalid_names() {
        assert_eq!(
            normalize_exe_name(""),
            Err(OptimizerError::EmptyProcessName)
        );
        assert_eq!(
            normalize_exe_name("   "),
            Err(OptimizerError::EmptyProcessName)
        );
        assert_eq!(
            normalize_exe_name("\"\""),
            Err(OptimizerError::EmptyProcessName)
        );
        assert!(matches!(
            normalize_exe_name("."),
            Err(OptimizerError::InvalidProcessName { .. })
        ));
        assert!(matches!(
            normalize_exe_name("C:\\games\\.."),
            Err(OptimizerError::InvalidProcessName { .. })
        ));
        assert!(matches!(
            normalize_exe_name("game."),
            Err(OptimizerError::InvalidProcessName { .. })
        ));
        assert_eq!(
            normalize_exe_name("bad\u{0007}name"),
            Err(OptimizerError::ProcessNameHasControlChars)
        );
        assert_eq!(
            normalize_exe_name("bad\nname.exe"),
            Err(OptimizerError::ProcessNameHasControlChars)
        );
        for reserved in [
            "bad:name.exe",
            "a*b.exe",
            "a?b.exe",
            "a\"b.exe",
            "a<b.exe",
            "a>b.exe",
            "a|b.exe",
        ] {
            assert!(
                matches!(
                    normalize_exe_name(reserved),
                    Err(OptimizerError::InvalidProcessName { .. })
                ),
                "reserved name accepted: {reserved}"
            );
        }
    }

    #[test]
    fn rejects_names_longer_than_the_limit() {
        let ok = "a".repeat(MAX_EXE_NAME_LEN - 4);
        assert_eq!(
            normalize_exe_name(&ok).unwrap().chars().count(),
            MAX_EXE_NAME_LEN
        );

        let too_long = "a".repeat(MAX_EXE_NAME_LEN - 3);
        assert_eq!(
            normalize_exe_name(&too_long),
            Err(OptimizerError::ProcessNameTooLong {
                max: MAX_EXE_NAME_LEN
            })
        );
    }

    #[test]
    fn recognizes_known_anti_cheat_components() {
        assert!(is_anti_cheat_component("vgc.exe"));
        assert!(is_anti_cheat_component("VGC.EXE"));
        assert!(is_anti_cheat_component(
            "eaanticheat.gameservicelauncher.exe"
        ));
        assert!(is_anti_cheat_component("start_protected_game.exe"));
        assert!(!is_anti_cheat_component("cs2.exe"));
    }

    #[test]
    fn recognizes_known_protected_games() {
        assert_eq!(
            anticheat_protection_for("VALORANT.EXE"),
            Some("Vanguard (Riot Games)")
        );
        assert_eq!(
            anticheat_protection_for("r5apex.exe"),
            Some("Easy Anti-Cheat")
        );
        assert_eq!(anticheat_protection_for("cs2.exe"), None);
    }

    #[test]
    fn protected_games_are_refused_before_any_process_call() {
        assert_eq!(
            set_high_priority("valorant.exe"),
            Err(OptimizerError::AntiCheatDenied {
                process: "valorant.exe".to_owned(),
                anti_cheat: "Vanguard (Riot Games)",
            })
        );
        assert_eq!(
            set_high_priority("vgc.exe"),
            Err(OptimizerError::AntiCheatComponent {
                name: "vgc.exe".to_owned(),
            })
        );
    }

    #[test]
    fn priority_classes_are_mapped_and_restricted() {
        assert!(is_restorable_class(IDLE_PRIORITY_CLASS.0));
        assert!(is_restorable_class(BELOW_NORMAL_PRIORITY_CLASS.0));
        assert!(is_restorable_class(NORMAL_PRIORITY_CLASS.0));
        assert!(is_restorable_class(ABOVE_NORMAL_PRIORITY_CLASS.0));
        assert!(!is_restorable_class(HIGH_PRIORITY_CLASS.0));
        assert!(!is_restorable_class(REALTIME_PRIORITY_CLASS.0));
        assert!(!is_restorable_class(7));

        assert_eq!(restore_class(None), NORMAL_PRIORITY_CLASS.0);
        assert_eq!(
            restore_class(Some(HIGH_PRIORITY_CLASS.0)),
            NORMAL_PRIORITY_CLASS.0
        );
        assert_eq!(
            restore_class(Some(REALTIME_PRIORITY_CLASS.0)),
            NORMAL_PRIORITY_CLASS.0
        );
        assert_eq!(
            restore_class(Some(ABOVE_NORMAL_PRIORITY_CLASS.0)),
            ABOVE_NORMAL_PRIORITY_CLASS.0
        );

        assert_eq!(
            priority_class_name(NORMAL_PRIORITY_CLASS.0),
            "NORMAL_PRIORITY_CLASS"
        );
        assert_eq!(
            priority_class_name(HIGH_PRIORITY_CLASS.0),
            "HIGH_PRIORITY_CLASS"
        );
        assert_eq!(
            priority_class_name(ABOVE_NORMAL_PRIORITY_CLASS.0),
            "ABOVE_NORMAL_PRIORITY_CLASS"
        );
        assert_eq!(priority_class_name(7), "UNKNOWN_PRIORITY_CLASS");
    }
}
