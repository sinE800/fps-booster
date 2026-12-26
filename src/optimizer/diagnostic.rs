//! Indice de préparation : diagnostic transparent de l'état système.
//!
//! Chaque point correspond à un critère mesurable (jeu lancé, priorité CPU,
//! mode d'alimentation, mémoire disponible, nombre de processus). Aucun FPS
//! n'est simulé ou promis : l'indice sert à montrer ce qui est déjà prêt et ce
//! qui peut encore être gagné.

use std::mem::size_of;

use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

use super::{power, process};
use crate::i18n::{mf, msg as tmsg, Language, MsgKey};

pub const TARGET_MAX: u8 = 25;
pub const PRIORITY_MAX: u8 = 15;
pub const POWER_MAX: u8 = 20;
pub const MEMORY_MAX: u8 = 25;
pub const PROCESS_MAX: u8 = 15;
pub const SCORE_MAX: u8 = TARGET_MAX + PRIORITY_MAX + POWER_MAX + MEMORY_MAX + PROCESS_MAX;

/// Résultat détaillé du diagnostic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameDiagnostic {
    pub score: u8,
    pub target_exe: Option<String>,
    pub target_running: bool,
    pub game_count: usize,
    pub target_high_priority: bool,
    pub target_anticheat: Option<&'static str>,
    pub target_points: u8,
    pub priority_points: u8,
    pub power_plan_name: &'static str,
    pub power_plan_optimized: bool,
    /// Vrai si un mode « Performances élevées » ou « Performances optimales » est installé.
    pub power_plan_available: bool,
    pub power_points: u8,
    pub memory_total_bytes: u64,
    pub memory_available_bytes: u64,
    pub memory_percent: u8,
    pub memory_points: u8,
    pub process_count: usize,
    pub process_points: u8,
    pub tips: Vec<String>,
}

/// Points calculés pour chaque critère, sans aucun appel système.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ScoreParts {
    pub target_points: u8,
    pub priority_points: u8,
    pub power_points: u8,
    pub memory_total_bytes: u64,
    pub memory_available_bytes: u64,
    pub memory_percent: u8,
    pub memory_points: u8,
    pub process_count: usize,
    pub process_points: u8,
    pub score: u8,
}

/// Pourcentage de mémoire disponible et points correspondants.
pub fn memory_points(total_bytes: u64, available_bytes: u64) -> (u8, u8) {
    if total_bytes == 0 {
        return (0, 0);
    }
    let percent = ((available_bytes as u128 * 100) / total_bytes as u128).min(100) as u8;
    let points = if percent >= 50 {
        MEMORY_MAX
    } else if percent >= 35 {
        18
    } else if percent >= 20 {
        10
    } else {
        3
    };
    (percent, points)
}

/// Points accordés selon le nombre de processus actifs.
pub fn process_points(count: usize) -> u8 {
    if count == 0 {
        0
    } else if count <= 120 {
        PROCESS_MAX
    } else if count <= 180 {
        10
    } else if count <= 260 {
        5
    } else {
        2
    }
}

/// Calcule l'indice de préparation à partir de critères déjà mesurés.
pub fn compute_score(
    target_running: bool,
    target_high_priority: bool,
    power_optimized: bool,
    memory_total_bytes: u64,
    memory_available_bytes: u64,
    process_count: usize,
) -> ScoreParts {
    let target_points = if target_running { TARGET_MAX } else { 0 };
    let priority_points = if target_running && target_high_priority {
        PRIORITY_MAX
    } else {
        0
    };
    let power_points = if power_optimized { POWER_MAX } else { 0 };
    let (memory_percent, memory_points) = memory_points(memory_total_bytes, memory_available_bytes);
    let process_points = process_points(process_count);
    let score = target_points + priority_points + power_points + memory_points + process_points;

    ScoreParts {
        target_points,
        priority_points,
        power_points,
        memory_total_bytes,
        memory_available_bytes,
        memory_percent,
        memory_points,
        process_count,
        process_points,
        score,
    }
}

/// Évalue l'état de préparation du système pour le jeu ciblé.
pub fn evaluate(
    target_exe: Option<&str>,
    processes: &[process::ProcessInfo],
    lang: Language,
) -> GameDiagnostic {
    let normalized = target_exe.and_then(|name| process::normalize_exe_name(name).ok());
    let game_count = normalized
        .as_ref()
        .map(|name| {
            processes
                .iter()
                .filter(|item| item.name.eq_ignore_ascii_case(name))
                .count()
        })
        .unwrap_or(0);
    let target_running = game_count > 0;
    let target_anticheat = normalized
        .as_deref()
        .and_then(process::anticheat_protection_for);
    let target_high_priority = match (&normalized, target_running, target_anticheat) {
        (Some(name), true, None) => process::is_high_priority_in(processes, name),
        _ => false,
    };

    let (power_plan_name, power_plan_optimized) = match power::active_power_plan(lang) {
        Ok(plan) => (plan.name, plan.optimized),
        Err(_) => (tmsg(lang, MsgKey::PlanUnavailable), false),
    };
    let power_plan_available = power::best_performance_plan().is_ok();

    let (memory_total_bytes, memory_available_bytes) = memory_status();
    let parts = compute_score(
        target_running,
        target_high_priority,
        power_plan_optimized,
        memory_total_bytes,
        memory_available_bytes,
        processes.len(),
    );

    let mut tips_with_gain: Vec<(u8, String)> = Vec::new();
    let game = normalized
        .as_deref()
        .unwrap_or_else(|| tmsg(lang, MsgKey::TipYourGame));

    if normalized.is_none() {
        tips_with_gain.push((TARGET_MAX, mf(lang, MsgKey::TipSelectTarget, &[])));
    } else if !target_running {
        tips_with_gain.push((
            TARGET_MAX,
            mf(lang, MsgKey::TipLaunchGame, &[("game", game)]),
        ));
    }

    if target_running && !target_high_priority && target_anticheat.is_none() {
        tips_with_gain.push((
            PRIORITY_MAX,
            mf(lang, MsgKey::TipEnableCpu, &[("game", game)]),
        ));
    }

    if !power_plan_optimized {
        tips_with_gain.push((
            POWER_MAX,
            mf(lang, MsgKey::TipPower, &[("plan", power_plan_name)]),
        ));
    }

    if parts.memory_total_bytes > 0 && parts.memory_points < MEMORY_MAX {
        let percent = parts.memory_percent.to_string();
        let gain = (MEMORY_MAX - parts.memory_points).to_string();
        tips_with_gain.push((
            MEMORY_MAX - parts.memory_points,
            mf(
                lang,
                MsgKey::TipMemory,
                &[("percent", &percent), ("gain", &gain)],
            ),
        ));
    }

    if parts.process_points < PROCESS_MAX {
        let count = parts.process_count.to_string();
        let gain = (PROCESS_MAX - parts.process_points).to_string();
        tips_with_gain.push((
            PROCESS_MAX - parts.process_points,
            mf(
                lang,
                MsgKey::TipProcesses,
                &[("count", &count), ("gain", &gain)],
            ),
        ));
    }

    let tips = order_tips(tips_with_gain, lang);

    GameDiagnostic {
        score: parts.score,
        target_exe: normalized,
        target_running,
        game_count,
        target_high_priority,
        target_anticheat,
        target_points: parts.target_points,
        priority_points: parts.priority_points,
        power_plan_name,
        power_plan_optimized,
        power_plan_available,
        power_points: parts.power_points,
        memory_total_bytes: parts.memory_total_bytes,
        memory_available_bytes: parts.memory_available_bytes,
        memory_percent: parts.memory_percent,
        memory_points: parts.memory_points,
        process_count: parts.process_count,
        process_points: parts.process_points,
        tips,
    }
}

/// Gain de score prévisible avant le boost, limité aux critères déterministes :
/// priorité CPU (si le jeu cible tourne, n'est pas protégé et n'est pas déjà en
/// priorité haute) et mode d'alimentation (si un mode performant est installé et
/// pas déjà actif). Les points mémoire et processus ne sont jamais projetés.
pub fn projected_gain(
    target_running: bool,
    target_high_priority: bool,
    target_anticheat: bool,
    power_plan_optimized: bool,
    power_plan_available: bool,
    use_cpu_priority: bool,
    use_power_plan: bool,
) -> u8 {
    let mut gain = 0;
    if use_cpu_priority && target_running && !target_high_priority && !target_anticheat {
        gain += PRIORITY_MAX;
    }
    if use_power_plan && power_plan_available && !power_plan_optimized {
        gain += POWER_MAX;
    }
    gain
}

/// Score projeté après le boost, plafonné à 100.
pub fn projected_score(score: u8, gain: u8) -> u8 {
    score.saturating_add(gain).min(SCORE_MAX)
}

/// Trie les conseils par gain décroissant, garde les quatre meilleurs et
/// retourne le message « tout est prêt » quand la liste est vide.
fn order_tips(mut tips: Vec<(u8, String)>, lang: Language) -> Vec<String> {
    tips.sort_by_key(|tip| std::cmp::Reverse(tip.0));
    tips.truncate(4);
    let mut ordered: Vec<String> = tips.into_iter().map(|(_, tip)| tip).collect();
    if ordered.is_empty() {
        ordered.push(tmsg(lang, MsgKey::TipAllGood).to_owned());
    }
    ordered
}

fn memory_status() -> (u64, u64) {
    let mut status = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };

    // SAFETY: la structure est correctement initialisée avec sa taille.
    if unsafe { GlobalMemoryStatusEx(&mut status) }.is_ok() {
        (status.ullTotalPhys, status.ullAvailPhys)
    } else {
        (0, 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GIB: u64 = 1024 * 1024 * 1024;

    #[test]
    fn memory_thresholds_match_the_documentation() {
        // 50 % -> 25, 49 % -> 18, 35 % -> 18, 34 % -> 10, 20 % -> 10, 19 % -> 3.
        assert_eq!(memory_points(100, 50), (50, 25));
        assert_eq!(memory_points(100, 49), (49, 18));
        assert_eq!(memory_points(100, 35), (35, 18));
        assert_eq!(memory_points(100, 34), (34, 10));
        assert_eq!(memory_points(100, 20), (20, 10));
        assert_eq!(memory_points(100, 19), (19, 3));
        assert_eq!(memory_points(0, 0), (0, 0));
    }

    #[test]
    fn memory_points_are_capped_at_full_when_more_than_total() {
        assert_eq!(memory_points(100, 150), (100, 25));
    }

    #[test]
    fn process_thresholds_match_the_documentation() {
        // 0 -> 0, 1..=120 -> 15, 121..=180 -> 10, 181..=260 -> 5, >260 -> 2.
        assert_eq!(process_points(0), 0);
        assert_eq!(process_points(1), 15);
        assert_eq!(process_points(120), 15);
        assert_eq!(process_points(121), 10);
        assert_eq!(process_points(180), 10);
        assert_eq!(process_points(181), 5);
        assert_eq!(process_points(260), 5);
        assert_eq!(process_points(261), 2);
    }

    #[test]
    fn score_adds_every_criterion() {
        let parts = compute_score(true, true, true, 16 * GIB, 10 * GIB, 90);
        assert_eq!(parts.target_points, 25);
        assert_eq!(parts.priority_points, 15);
        assert_eq!(parts.power_points, 20);
        assert_eq!(parts.memory_points, 25);
        assert_eq!(parts.process_points, 15);
        assert_eq!(parts.score, 100);
        assert_eq!(SCORE_MAX, 100);
    }

    #[test]
    fn score_without_running_target_has_no_priority_points() {
        let parts = compute_score(false, true, false, 16 * GIB, 4 * GIB, 300);
        assert_eq!(parts.target_points, 0);
        assert_eq!(parts.priority_points, 0);
        assert_eq!(parts.power_points, 0);
        assert_eq!(parts.memory_points, 10);
        assert_eq!(parts.process_points, 2);
        assert_eq!(parts.score, 12);
        assert_eq!(parts.memory_percent, 25);
    }

    #[test]
    fn tips_are_sorted_best_gain_first_and_capped_at_four() {
        let tips = vec![
            (5, "five".to_owned()),
            (20, "twenty".to_owned()),
            (10, "ten".to_owned()),
            (15, "fifteen".to_owned()),
            (25, "twenty-five".to_owned()),
        ];
        let ordered = order_tips(tips, Language::En);
        assert_eq!(ordered, vec!["twenty-five", "twenty", "fifteen", "ten"]);
    }

    #[test]
    fn projected_gain_only_counts_deterministic_criteria() {
        // Cible en cours, priorité normale, plan à changer, options CPU + alimentation.
        assert_eq!(
            projected_gain(true, false, false, false, true, true, true),
            PRIORITY_MAX + POWER_MAX
        );
        // Rien coché : aucun gain.
        assert_eq!(
            projected_gain(true, false, false, false, true, false, false),
            0
        );
        // Cible absente : seuls les points d'alimentation sont projetés.
        assert_eq!(
            projected_gain(false, false, false, false, true, true, true),
            POWER_MAX
        );
        // Déjà en priorité haute : pas de gain de priorité.
        assert_eq!(
            projected_gain(true, true, false, false, true, true, true),
            POWER_MAX
        );
        // Jeu protégé par un anti-triche : la priorité n'est pas projetée.
        assert_eq!(
            projected_gain(true, false, true, false, true, true, false),
            0
        );
        // Plan déjà optimisé : pas de gain d'alimentation.
        assert_eq!(
            projected_gain(true, false, false, true, true, true, true),
            PRIORITY_MAX
        );
        // Aucun plan performant installé : pas de gain d'alimentation.
        assert_eq!(
            projected_gain(true, false, false, false, false, true, true),
            PRIORITY_MAX
        );
    }

    #[test]
    fn projected_score_is_capped_at_one_hundred() {
        assert_eq!(projected_score(70, 15), 85);
        assert_eq!(projected_score(95, 20), 100);
        assert_eq!(projected_score(100, 15), 100);
    }

    #[test]
    fn empty_tips_return_the_all_good_message() {
        let ordered = order_tips(Vec::new(), Language::En);
        assert_eq!(
            ordered,
            vec!["All criteria are green: the system is ready for the game."]
        );
    }
}
