//! Types partagés de l'interface : journal, options, état de session et rapport.

use std::time::Duration;

use eframe::egui::Color32;
use windows::core::GUID;

use crate::i18n::{mf, msg as tmsg, tf, tr, Language, MsgKey, UiKey};
use crate::optimizer::{diagnostic, power, process, session, OptimizerError};

pub(super) const BG: Color32 = Color32::from_rgb(10, 14, 22);
pub(super) const LOG_BG: Color32 = Color32::from_rgb(8, 12, 20);
pub(super) const CARD: Color32 = Color32::from_rgb(19, 25, 38);
pub(super) const INPUT_BG: Color32 = Color32::from_rgb(13, 19, 30);
pub(super) const BORDER: Color32 = Color32::from_rgb(38, 49, 70);
pub(super) const TEXT: Color32 = Color32::from_rgb(231, 236, 245);
pub(super) const MUTED: Color32 = Color32::from_rgb(139, 152, 175);
pub(super) const ACCENT: Color32 = Color32::from_rgb(56, 189, 248);
pub(super) const SUCCESS: Color32 = Color32::from_rgb(52, 211, 153);
pub(super) const WARNING: Color32 = Color32::from_rgb(251, 191, 36);
pub(super) const DANGER: Color32 = Color32::from_rgb(248, 113, 113);
// Vert et orange assombris : texte blanc à contraste ≈ 5:1 (WCAG AA).
pub(super) const BOOST_COLOR: Color32 = Color32::from_rgb(21, 128, 61);
pub(super) const BOOST_DISABLED: Color32 = Color32::from_rgb(51, 65, 85);
pub(super) const RESTORE_COLOR: Color32 = Color32::from_rgb(180, 83, 9);

pub(super) const MAX_LOG_ENTRIES: usize = 500;
pub(super) const AUTO_POLL_INTERVAL: Duration = Duration::from_millis(1200);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum LogLevel {
    Info,
    Success,
    Warning,
    Error,
}

impl LogLevel {
    pub(super) fn tag(self, lang: Language) -> (&'static str, Color32) {
        match self {
            Self::Info => ("INFO", ACCENT),
            Self::Success => ("OK", SUCCESS),
            Self::Warning => (tr(lang, UiKey::LevelWarn), WARNING),
            Self::Error => (tr(lang, UiKey::LevelError), DANGER),
        }
    }
}

#[derive(Debug, Clone)]
pub(super) struct LogEntry {
    pub(super) level: LogLevel,
    pub(super) message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Action {
    Boost,
    Restore,
}

pub(super) enum WorkerMessage {
    Log(LogEntry),
    Finished { outcome: Option<BoostOutcome> },
}

#[derive(Debug, Clone)]
pub(super) struct BoostOptions {
    pub(super) target_exe: Option<String>,
    pub(super) cpu_priority: bool,
    pub(super) power_plan: bool,
    pub(super) ram_cleanup: bool,
    pub(super) score_before: Option<u8>,
    pub(super) lang: Language,
}

/// Résultat neutre (non traduit) de l'étape de priorité CPU.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum CpuOutcome {
    Applied {
        updated: usize,
        denied: usize,
        previous_class: Option<u32>,
    },
    AlreadyHigh {
        count: usize,
    },
    AlreadyRealtime {
        count: usize,
    },
}

/// Résultat neutre de l'étape de mode d'alimentation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct PowerOutcome {
    pub(super) plan_guid: u128,
    pub(super) previous_guid: Option<u128>,
    pub(super) already_active: bool,
}

/// Résultat neutre du nettoyage mémoire.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum RamOutcome {
    NoneEligible {
        skipped: usize,
    },
    Trimmed {
        working_set_trimmed: usize,
        trimmed: usize,
        skipped: usize,
        denied: usize,
        available_before: u64,
        available_after: u64,
    },
}

/// Résultat d'un boost, conservé sans texte traduit pour suivre le changement de langue.
#[derive(Debug, Clone, Default)]
pub(super) struct BoostOutcome {
    pub(super) target_exe: Option<String>,
    pub(super) score_before: Option<u8>,
    pub(super) cpu: Option<CpuOutcome>,
    pub(super) power: Option<PowerOutcome>,
    pub(super) ram: Option<RamOutcome>,
    pub(super) applied_count: usize,
}

pub(super) fn format_gib(bytes: u64, lang: Language) -> String {
    format!(
        "{:.1} {}",
        bytes as f64 / (1024.0 * 1024.0 * 1024.0),
        tr(lang, UiKey::UnitGib)
    )
}

/// Résumé localisé de l'étape de priorité CPU.
pub(super) fn cpu_summary(outcome: &CpuOutcome, lang: Language) -> String {
    match outcome {
        CpuOutcome::Applied {
            updated, denied, ..
        } => {
            let key = if *updated == 1 {
                MsgKey::CpuAppliedOne
            } else {
                MsgKey::CpuAppliedMany
            };
            let value = updated.to_string();
            let mut text = mf(lang, key, &[("count", &value)]);
            if *denied > 0 {
                let note_key = if *denied == 1 {
                    MsgKey::CpuDeniedNoteOne
                } else {
                    MsgKey::CpuDeniedNoteMany
                };
                let denied_value = denied.to_string();
                text.push_str(&mf(lang, note_key, &[("count", &denied_value)]));
            }
            text
        }
        CpuOutcome::AlreadyHigh { count } => {
            let key = if *count == 1 {
                MsgKey::CpuAlreadyHighOne
            } else {
                MsgKey::CpuAlreadyHighMany
            };
            let value = count.to_string();
            mf(lang, key, &[("count", &value)])
        }
        CpuOutcome::AlreadyRealtime { count } => {
            let key = if *count == 1 {
                MsgKey::CpuAlreadyRealtimeOne
            } else {
                MsgKey::CpuAlreadyRealtimeMany
            };
            let value = count.to_string();
            mf(lang, key, &[("count", &value)])
        }
    }
}

/// Résumé localisé de l'étape de mode d'alimentation.
pub(super) fn power_summary(outcome: &PowerOutcome, lang: Language) -> String {
    let plan = power::describe_plan(&GUID::from_u128(outcome.plan_guid), lang).0;
    if outcome.already_active {
        mf(lang, MsgKey::PowerAlreadyActiveSummary, &[("plan", plan)])
    } else {
        let before = outcome
            .previous_guid
            .map(|guid| power::describe_plan(&GUID::from_u128(guid), lang).0)
            .unwrap_or_else(|| tmsg(lang, MsgKey::PlanUnknown));
        mf(
            lang,
            MsgKey::PowerSwitchedSummary,
            &[("plan", plan), ("before", before)],
        )
    }
}

/// Résumé localisé du nettoyage mémoire.
pub(super) fn ram_summary(outcome: &RamOutcome, lang: Language) -> String {
    match outcome {
        RamOutcome::NoneEligible { skipped } => {
            let skipped = skipped.to_string();
            mf(lang, MsgKey::RamNoneEligible, &[("skipped", &skipped)])
        }
        RamOutcome::Trimmed {
            working_set_trimmed,
            trimmed,
            skipped,
            denied,
            available_before,
            available_after,
        } => {
            let key = if *trimmed == 1 {
                MsgKey::RamSummaryOne
            } else {
                MsgKey::RamSummaryMany
            };
            let freed = format!("{:.1}", *working_set_trimmed as f64 / (1024.0 * 1024.0));
            let count = trimmed.to_string();
            let before = format_gib(*available_before, lang);
            let after = format_gib(*available_after, lang);
            let skipped = skipped.to_string();
            let denied = denied.to_string();
            mf(
                lang,
                key,
                &[
                    ("freed", &freed),
                    ("count", &count),
                    ("before", &before),
                    ("after", &after),
                    ("skipped", &skipped),
                    ("denied", &denied),
                ],
            )
        }
    }
}

/// État persistant des optimisations actives, partagé avec le thread de travail.
#[derive(Debug, Clone, Default)]
pub(super) struct RuntimeState {
    pub(super) cpu_target: Option<String>,
    /// Classe de priorité d'origine du jeu ciblé (restauration exacte).
    pub(super) cpu_previous_class: Option<u32>,
    /// GUID (u128) du mode d'alimentation activé par FPS Booster (None si inactif).
    pub(super) power_plan: Option<u128>,
    /// GUID du mode d'alimentation actif avant le boost (restauration exacte).
    pub(super) previous_power_guid: Option<u128>,
}

impl RuntimeState {
    pub(super) fn has_active_boost(&self) -> bool {
        self.cpu_target.is_some() || self.power_plan.is_some()
    }

    pub(super) fn to_saved(&self) -> session::SavedSession {
        session::SavedSession {
            cpu_target: self.cpu_target.clone(),
            cpu_previous_class: self.cpu_previous_class,
            power_active: self.power_plan.is_some(),
            previous_power_guid: self.previous_power_guid,
        }
    }
}

/// Date et heure locales, stockées sans format pour être affichées dans la langue courante.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Timestamp {
    pub(super) day: u16,
    pub(super) month: u16,
    pub(super) year: u16,
    pub(super) hour: u16,
    pub(super) minute: u16,
    pub(super) second: u16,
}

/// Format de date par langue : MM/JJ/AAAA en anglais, JJ.MM.AAAA en allemand, JJ/MM/AAAA ailleurs.
pub(super) fn format_timestamp(lang: Language, timestamp: &Timestamp) -> String {
    match lang {
        Language::En => format!(
            "{:02}/{:02}/{:04} {:02}:{:02}:{:02}",
            timestamp.month,
            timestamp.day,
            timestamp.year,
            timestamp.hour,
            timestamp.minute,
            timestamp.second
        ),
        Language::De => format!(
            "{:02}.{:02}.{:04} {:02}:{:02}:{:02}",
            timestamp.day,
            timestamp.month,
            timestamp.year,
            timestamp.hour,
            timestamp.minute,
            timestamp.second
        ),
        _ => format!(
            "{:02}/{:02}/{:04} {:02}:{:02}:{:02}",
            timestamp.day,
            timestamp.month,
            timestamp.year,
            timestamp.hour,
            timestamp.minute,
            timestamp.second
        ),
    }
}

/// Rapport du dernier boost, relocalisable après un changement de langue.
#[derive(Debug, Clone)]
pub(super) struct BoostReport {
    pub(super) timestamp: Timestamp,
    pub(super) outcome: BoostOutcome,
    pub(super) score_after: Option<u8>,
}

impl BoostReport {
    pub(super) fn summary_rows(&self, lang: Language) -> Vec<(&'static str, String)> {
        let mut rows = Vec::new();

        if let Some(target) = &self.outcome.target_exe {
            rows.push((tr(lang, UiKey::RowTarget), target.clone()));
        }
        match (self.outcome.score_before, self.score_after) {
            (Some(before), Some(after)) => {
                let before = before.to_string();
                let after = after.to_string();
                let max = diagnostic::SCORE_MAX.to_string();
                rows.push((
                    tr(lang, UiKey::RowScore),
                    tf(
                        lang,
                        UiKey::ScoreRowBoth,
                        &[("before", &before), ("after", &after), ("max", &max)],
                    ),
                ));
            }
            (None, Some(after)) => {
                let after = after.to_string();
                let max = diagnostic::SCORE_MAX.to_string();
                rows.push((
                    tr(lang, UiKey::RowScore),
                    tf(
                        lang,
                        UiKey::ScoreRowAfter,
                        &[("after", &after), ("max", &max)],
                    ),
                ));
            }
            _ => {}
        }
        if let Some(cpu) = &self.outcome.cpu {
            rows.push((tr(lang, UiKey::RowCpu), cpu_summary(cpu, lang)));
        }
        if let Some(power) = &self.outcome.power {
            rows.push((tr(lang, UiKey::RowPower), power_summary(power, lang)));
        }
        if let Some(ram) = &self.outcome.ram {
            rows.push((tr(lang, UiKey::RowMemory), ram_summary(ram, lang)));
        }
        if self.outcome.applied_count == 0 {
            rows.push((
                tr(lang, UiKey::RowResult),
                tr(lang, UiKey::NoOptimizationApplied).to_owned(),
            ));
        }

        rows
    }

    pub(super) fn to_text(&self, lang: Language) -> String {
        let mut text = String::from(tr(lang, UiKey::ReportTitle));
        text.push('\n');
        let date = tf(
            lang,
            UiKey::LabelValue,
            &[
                ("label", tr(lang, UiKey::RowDate)),
                ("value", &format_timestamp(lang, &self.timestamp)),
            ],
        );
        text.push_str(&date);
        text.push('\n');
        for (label, value) in self.summary_rows(lang) {
            let line = tf(
                lang,
                UiKey::LabelValue,
                &[("label", label), ("value", &value)],
            );
            text.push_str(&line);
            text.push('\n');
        }
        text.push('\n');
        text.push_str(tr(lang, UiKey::ReportSafetyLong));
        text.push('\n');
        text.push_str(tr(lang, UiKey::ReportRestoreLong));
        text.push('\n');
        text
    }
}

/// Élément restauré lors de la reprise après arrêt forcé.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum RecoveryEntry {
    /// `guid` est le mode d'origine ; `None` = repli sur « Balanced » (journal ancien).
    PowerRestored {
        guid: Option<u128>,
    },
    PriorityRestored {
        exe: String,
        class: u32,
    },
    TargetGone {
        target: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum RecoveryFailureKind {
    Power,
    Priority,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct RecoveryFailure {
    pub(super) kind: RecoveryFailureKind,
    pub(super) target: Option<String>,
    pub(super) error: OptimizerError,
}

/// Résultat de la reprise, conservé sans texte traduit pour suivre le changement de langue.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct RecoveryInfo {
    pub(super) restored: Vec<RecoveryEntry>,
    pub(super) failed: Vec<RecoveryFailure>,
    pub(super) invalid_session: bool,
    pub(super) quarantined: Option<String>,
}

impl RecoveryInfo {
    pub(super) fn success(&self) -> bool {
        self.failed.is_empty() && !self.invalid_session
    }

    pub(super) fn message(&self, lang: Language) -> Option<String> {
        if self.invalid_session {
            let path = self.quarantined.as_deref().unwrap_or(session::SESSION_FILE);
            return Some(mf(lang, MsgKey::LogSessionInvalid, &[("path", path)]));
        }
        if self.restored.is_empty() && self.failed.is_empty() {
            return None;
        }

        let restored: Vec<String> = self
            .restored
            .iter()
            .map(|entry| match entry {
                RecoveryEntry::PowerRestored { guid } => {
                    let label = guid
                        .map(|value| power::describe_plan(&GUID::from_u128(value), lang).0)
                        .unwrap_or_else(|| power::localized_name(&power::BALANCED, lang));
                    mf(lang, MsgKey::RecoveryPowerRestored, &[("label", label)])
                }
                RecoveryEntry::PriorityRestored { exe, class } => mf(
                    lang,
                    MsgKey::RecoveryPriorityRestored,
                    &[
                        ("exe", exe),
                        ("class", process::priority_class_name(*class)),
                    ],
                ),
                RecoveryEntry::TargetGone { target } => {
                    mf(lang, MsgKey::RecoveryTargetGone, &[("target", target)])
                }
            })
            .collect();

        if self.failed.is_empty() {
            return Some(mf(
                lang,
                MsgKey::RecoverySuccess,
                &[("detail", &restored.join(" · "))],
            ));
        }

        let failed: Vec<String> = self
            .failed
            .iter()
            .map(|failure| match failure.kind {
                RecoveryFailureKind::Power => mf(
                    lang,
                    MsgKey::RecoveryPowerFailed,
                    &[("error", &failure.error.localized(lang))],
                ),
                RecoveryFailureKind::Priority => mf(
                    lang,
                    MsgKey::RecoveryPriorityFailed,
                    &[
                        ("target", failure.target.as_deref().unwrap_or("")),
                        ("error", &failure.error.localized(lang)),
                    ],
                ),
            })
            .collect();

        Some(mf(
            lang,
            MsgKey::RecoveryPartial,
            &[
                ("restored", &restored.join(" · ")),
                ("failed", &failed.join(" · ")),
            ],
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_timestamp() -> Timestamp {
        Timestamp {
            day: 23,
            month: 12,
            year: 2026,
            hour: 9,
            minute: 5,
            second: 7,
        }
    }

    #[test]
    fn timestamp_format_follows_the_language() {
        let ts = sample_timestamp();
        assert_eq!(format_timestamp(Language::En, &ts), "12/23/2026 09:05:07");
        assert_eq!(format_timestamp(Language::Fr, &ts), "23/12/2026 09:05:07");
        assert_eq!(format_timestamp(Language::Es, &ts), "23/12/2026 09:05:07");
        assert_eq!(format_timestamp(Language::De, &ts), "23.12.2026 09:05:07");
        assert_eq!(format_timestamp(Language::Pt, &ts), "23/12/2026 09:05:07");
    }

    #[test]
    fn gib_unit_follows_the_language() {
        let bytes = 8 * 1024 * 1024 * 1024;
        assert_eq!(format_gib(bytes, Language::En), "8.0 GiB");
        assert_eq!(format_gib(bytes, Language::Fr), "8.0 Gio");
    }

    #[test]
    fn cpu_summary_uses_singular_and_plural() {
        let one = CpuOutcome::Applied {
            updated: 1,
            denied: 0,
            previous_class: Some(32),
        };
        let many = CpuOutcome::Applied {
            updated: 3,
            denied: 1,
            previous_class: Some(32),
        };
        assert_eq!(
            cpu_summary(&one, Language::En),
            "HIGH_PRIORITY_CLASS set on 1 process"
        );
        assert_eq!(
            cpu_summary(&many, Language::En),
            "HIGH_PRIORITY_CLASS set on 3 processes, 1 protected process skipped"
        );
        assert_eq!(
            cpu_summary(&CpuOutcome::AlreadyHigh { count: 2 }, Language::En),
            "already at high priority (2 processes)"
        );
    }

    #[test]
    fn report_follows_a_language_change() {
        let report = BoostReport {
            timestamp: sample_timestamp(),
            outcome: BoostOutcome {
                target_exe: Some("cs2.exe".to_owned()),
                score_before: Some(60),
                power: Some(PowerOutcome {
                    plan_guid: power::HIGH_PERFORMANCE.guid.to_u128(),
                    previous_guid: Some(power::BALANCED.guid.to_u128()),
                    already_active: false,
                }),
                applied_count: 1,
                ..Default::default()
            },
            score_after: Some(80),
        };
        let en = report.to_text(Language::En);
        let fr = report.to_text(Language::Fr);
        assert!(en.contains("High performance"));
        assert!(en.contains("12/23/2026"));
        assert!(fr.contains("Performances élevées"));
        assert!(fr.contains("23/12/2026"));
        assert!(!fr.contains("High performance"));
    }

    #[test]
    fn recovery_message_follows_a_language_change() {
        let info = RecoveryInfo {
            restored: vec![
                RecoveryEntry::PowerRestored {
                    guid: Some(power::BALANCED.guid.to_u128()),
                },
                RecoveryEntry::PriorityRestored {
                    exe: "cs2.exe".to_owned(),
                    class: process::restore_class(Some(32768)),
                },
            ],
            ..Default::default()
        };
        let en = info.message(Language::En).unwrap();
        let de = info.message(Language::De).unwrap();
        assert!(en.contains("Balanced"));
        assert!(en.contains("ABOVE_NORMAL_PRIORITY_CLASS"));
        assert!(de.contains("Ausgewogen"));
        assert_ne!(en, de);
        assert!(info.success());
    }

    #[test]
    fn invalid_session_is_a_warning() {
        let info = RecoveryInfo {
            invalid_session: true,
            quarantined: Some("session.bad".to_owned()),
            ..Default::default()
        };
        assert!(!info.success());
        let message = info.message(Language::En).unwrap();
        assert!(message.contains("session.bad"));
    }
}
