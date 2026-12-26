//! Thread de travail : priorité CPU, alimentation, RAM, restauration et session.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex, MutexGuard};

use eframe::egui;
use windows::core::GUID;

use crate::i18n::{mf, msg as tmsg, Language, MsgKey};
use crate::optimizer::{memory, power, process, session, OptimizerError};

use super::model::*;

pub(super) fn run_worker(
    action: Action,
    options: &BoostOptions,
    shared: &Arc<Mutex<RuntimeState>>,
    tx: &mpsc::Sender<WorkerMessage>,
    ctx: &egui::Context,
    cancel: &AtomicBool,
) {
    let lang = options.lang;
    let outcome = match action {
        Action::Boost => Some(run_boost(options, shared, tx, ctx, cancel)),
        Action::Restore => {
            run_restore(shared, tx, ctx, lang, cancel);
            None
        }
    };

    let _ = tx.send(WorkerMessage::Finished { outcome });
    ctx.request_repaint();
}

fn run_boost(
    options: &BoostOptions,
    shared: &Arc<Mutex<RuntimeState>>,
    tx: &mpsc::Sender<WorkerMessage>,
    ctx: &egui::Context,
    cancel: &AtomicBool,
) -> BoostOutcome {
    let lang = options.lang;
    send_log(tx, ctx, LogLevel::Info, tmsg(lang, MsgKey::LogBoostStarted));
    let mut applied_count = 0usize;
    let mut outcome = BoostOutcome {
        target_exe: options.target_exe.clone(),
        score_before: options.score_before,
        ..Default::default()
    };

    // 1. Priorité CPU (HIGH_PRIORITY_CLASS uniquement).
    if options.cpu_priority && !cancelled(cancel) {
        match options.target_exe.as_deref() {
            Some(target) => match process::normalize_exe_name(target) {
                Err(error) => send_log(
                    tx,
                    ctx,
                    LogLevel::Error,
                    mf(
                        lang,
                        MsgKey::LogCpuError,
                        &[("error", &error.localized(lang))],
                    ),
                ),
                Ok(normalized) => {
                    // Classe d'origine lue avant le changement : le point de restauration
                    // contient la vraie classe même si l'application est tuée juste après
                    // le changement de priorité.
                    let probed_class = process::current_priority_class(&normalized);
                    // Journal d'écriture : la cible est enregistrée avant toute modification.
                    {
                        let mut state = lock_state(shared);
                        state.cpu_target = Some(normalized.clone());
                        state.cpu_previous_class = probed_class;
                    }
                    if !persist_session(shared, tx, ctx, lang) {
                        let mut state = lock_state(shared);
                        state.cpu_target = None;
                        state.cpu_previous_class = None;
                        drop(state);
                        send_log(
                            tx,
                            ctx,
                            LogLevel::Error,
                            tmsg(lang, MsgKey::LogBoostSkippedNoSession),
                        );
                    } else {
                        match process::set_high_priority(&normalized) {
                            Ok(report) if report.updated > 0 => {
                                let previous_class = report.previous_class.or(probed_class);
                                {
                                    let mut state = lock_state(shared);
                                    state.cpu_target = Some(report.exe_name.clone());
                                    state.cpu_previous_class = previous_class;
                                }
                                persist_session(shared, tx, ctx, lang);

                                applied_count += 1;
                                outcome.target_exe = Some(report.exe_name.clone());
                                let cpu_outcome = CpuOutcome::Applied {
                                    updated: report.updated,
                                    denied: report.denied,
                                    previous_class,
                                };
                                let summary = cpu_summary(&cpu_outcome, lang);
                                outcome.cpu = Some(cpu_outcome);

                                send_log(
                                    tx,
                                    ctx,
                                    LogLevel::Success,
                                    mf(
                                        lang,
                                        MsgKey::LogCpuApplied,
                                        &[("exe", &report.exe_name), ("summary", &summary)],
                                    ),
                                );
                                if let Some(previous) = previous_class {
                                    send_log(
                                        tx,
                                        ctx,
                                        LogLevel::Info,
                                        mf(
                                            lang,
                                            MsgKey::LogCpuTransition,
                                            &[
                                                ("before", process::priority_class_name(previous)),
                                                (
                                                    "after",
                                                    process::priority_class_name(
                                                        process::HIGH_CLASS,
                                                    ),
                                                ),
                                            ],
                                        ),
                                    );
                                }
                            }
                            Ok(report) => {
                                // Déjà en priorité haute : aucune modification, rien à restaurer.
                                {
                                    let mut state = lock_state(shared);
                                    state.cpu_target = None;
                                    state.cpu_previous_class = None;
                                }
                                persist_session(shared, tx, ctx, lang);

                                let cpu_outcome = if report.already_set > 0 {
                                    CpuOutcome::AlreadyHigh {
                                        count: report.already_set,
                                    }
                                } else {
                                    CpuOutcome::AlreadyRealtime {
                                        count: report.realtime,
                                    }
                                };
                                let summary = cpu_summary(&cpu_outcome, lang);
                                outcome.cpu = Some(cpu_outcome);
                                send_log(
                                    tx,
                                    ctx,
                                    LogLevel::Info,
                                    mf(
                                        lang,
                                        MsgKey::LogCpuAlreadyHigh,
                                        &[("exe", &report.exe_name), ("summary", &summary)],
                                    ),
                                );
                            }
                            Err(error) => {
                                {
                                    let mut state = lock_state(shared);
                                    state.cpu_target = None;
                                    state.cpu_previous_class = None;
                                }
                                persist_session(shared, tx, ctx, lang);
                                send_log(
                                    tx,
                                    ctx,
                                    LogLevel::Error,
                                    mf(
                                        lang,
                                        MsgKey::LogCpuError,
                                        &[("error", &error.localized(lang))],
                                    ),
                                );
                            }
                        }
                    }
                }
            },
            None => send_log(
                tx,
                ctx,
                LogLevel::Warning,
                tmsg(lang, MsgKey::LogCpuSkippedNoTarget),
            ),
        }
    }

    // 2. Mode d'alimentation via PowrProf (mode d'origine mémorisé avant le changement).
    if options.power_plan && !cancelled(cancel) {
        match power::best_performance_plan() {
            Err(error) => log_power_error(tx, ctx, lang, &error),
            Ok(plan) => match power::active_power_scheme() {
                Err(error) => log_power_error(tx, ctx, lang, &error),
                Ok(previous) => {
                    if previous == plan.guid {
                        outcome.power = Some(PowerOutcome {
                            plan_guid: plan.guid.to_u128(),
                            previous_guid: Some(previous.to_u128()),
                            already_active: true,
                        });
                        let plan_name = power::localized_name(&plan, lang);
                        send_log(
                            tx,
                            ctx,
                            LogLevel::Info,
                            mf(lang, MsgKey::LogPowerAlreadyActive, &[("plan", plan_name)]),
                        );
                    } else {
                        // Journal d'écriture avant le changement de plan.
                        {
                            let mut state = lock_state(shared);
                            state.power_plan = Some(plan.guid.to_u128());
                            state.previous_power_guid = Some(previous.to_u128());
                        }
                        if !persist_session(shared, tx, ctx, lang) {
                            let mut state = lock_state(shared);
                            state.power_plan = None;
                            state.previous_power_guid = None;
                            drop(state);
                            send_log(
                                tx,
                                ctx,
                                LogLevel::Error,
                                tmsg(lang, MsgKey::LogBoostSkippedNoSession),
                            );
                        } else {
                            match power::activate_plan(&plan.guid) {
                                Ok(()) => {
                                    applied_count += 1;
                                    outcome.power = Some(PowerOutcome {
                                        plan_guid: plan.guid.to_u128(),
                                        previous_guid: Some(previous.to_u128()),
                                        already_active: false,
                                    });
                                    let plan_name = power::localized_name(&plan, lang);
                                    let before_name = power::describe_plan(&previous, lang).0;
                                    send_log(
                                        tx,
                                        ctx,
                                        LogLevel::Success,
                                        mf(
                                            lang,
                                            MsgKey::LogPowerEnabled,
                                            &[("plan", plan_name), ("before", before_name)],
                                        ),
                                    );
                                }
                                Err(error) => {
                                    {
                                        let mut state = lock_state(shared);
                                        state.power_plan = None;
                                        state.previous_power_guid = None;
                                    }
                                    persist_session(shared, tx, ctx, lang);
                                    log_power_error(tx, ctx, lang, &error);
                                }
                            }
                        }
                    }
                }
            },
        }
    }

    // 3. Réduction du working set des processus en arrière-plan.
    if options.ram_cleanup && !cancelled(cancel) {
        match memory::clean_background_memory(options.target_exe.as_deref(), Some(cancel)) {
            Ok(report) if report.trimmed == 0 => {
                let ram = RamOutcome::NoneEligible {
                    skipped: report.skipped_critical,
                };
                let summary = ram_summary(&ram, lang);
                outcome.ram = Some(ram);
                send_log(
                    tx,
                    ctx,
                    LogLevel::Warning,
                    mf(lang, MsgKey::LogRamNone, &[("summary", &summary)]),
                );
            }
            Ok(report) => {
                applied_count += 1;
                let ram = RamOutcome::Trimmed {
                    working_set_trimmed: report.working_set_trimmed,
                    trimmed: report.trimmed,
                    skipped: report.skipped_critical,
                    denied: report.access_denied,
                    available_before: report.available_before,
                    available_after: report.available_after,
                };
                let summary = ram_summary(&ram, lang);
                outcome.ram = Some(ram);
                send_log(
                    tx,
                    ctx,
                    LogLevel::Success,
                    mf(lang, MsgKey::LogRamDone, &[("summary", &summary)]),
                );
            }
            Err(error) => send_log(
                tx,
                ctx,
                LogLevel::Error,
                mf(
                    lang,
                    MsgKey::LogRamError,
                    &[("error", &error.localized(lang))],
                ),
            ),
        }
    }

    outcome.applied_count = applied_count;

    let active = lock_state(shared).has_active_boost();
    if active {
        send_log(
            tx,
            ctx,
            LogLevel::Info,
            tmsg(lang, MsgKey::LogBoostDoneActive),
        );
    } else if applied_count > 0 {
        send_log(
            tx,
            ctx,
            LogLevel::Success,
            tmsg(lang, MsgKey::LogBoostDonePunctual),
        );
    } else {
        send_log(
            tx,
            ctx,
            LogLevel::Error,
            tmsg(lang, MsgKey::LogBoostDoneNothing),
        );
    }

    outcome
}

fn log_power_error(
    tx: &mpsc::Sender<WorkerMessage>,
    ctx: &egui::Context,
    lang: Language,
    error: &OptimizerError,
) {
    let suffix = if matches!(error, OptimizerError::PowerPlanUnavailable) {
        tmsg(lang, MsgKey::PowerUnavailableHint)
    } else {
        ""
    };
    send_log(
        tx,
        ctx,
        LogLevel::Error,
        mf(
            lang,
            MsgKey::LogPowerError,
            &[("error", &error.localized(lang)), ("suffix", suffix)],
        ),
    );
}

fn run_restore(
    shared: &Arc<Mutex<RuntimeState>>,
    tx: &mpsc::Sender<WorkerMessage>,
    ctx: &egui::Context,
    lang: Language,
    cancel: &AtomicBool,
) {
    if cancelled(cancel) {
        // Fermeture en cours : cleanup_on_exit fait la restauration finale.
        return;
    }
    let (has_power, previous_guid, cpu_target, previous_class) = {
        let state = lock_state(shared);
        (
            state.power_plan.is_some(),
            state.previous_power_guid,
            state.cpu_target.clone(),
            state.cpu_previous_class,
        )
    };

    if !has_power && cpu_target.is_none() {
        send_log(tx, ctx, LogLevel::Info, tmsg(lang, MsgKey::LogRestoreNone));
        return;
    }

    send_log(
        tx,
        ctx,
        LogLevel::Info,
        tmsg(lang, MsgKey::LogRestoreStarted),
    );

    // 1. Retour exact au mode d'alimentation d'origine.
    if has_power {
        let previous = previous_guid.map(GUID::from_u128);
        match power::restore_power_scheme(previous) {
            Ok(()) => {
                let label = previous
                    .map(|guid| power::describe_plan(&guid, lang).0)
                    .unwrap_or_else(|| power::localized_name(&power::BALANCED, lang));
                {
                    let mut state = lock_state(shared);
                    state.power_plan = None;
                    state.previous_power_guid = None;
                }
                persist_session(shared, tx, ctx, lang);
                send_log(
                    tx,
                    ctx,
                    LogLevel::Success,
                    mf(lang, MsgKey::LogPowerRestored, &[("label", label)]),
                );
            }
            Err(error) => send_log(
                tx,
                ctx,
                LogLevel::Error,
                mf(
                    lang,
                    MsgKey::LogPowerRestoreError,
                    &[("error", &error.localized(lang))],
                ),
            ),
        }
    }

    // 2. Retour à la classe de priorité d'origine pour le jeu ciblé.
    if let Some(target) = cpu_target {
        let class = process::restore_class(previous_class);
        match process::restore_priority(&target, previous_class) {
            Ok(report) => {
                {
                    let mut state = lock_state(shared);
                    state.cpu_target = None;
                    state.cpu_previous_class = None;
                }
                persist_session(shared, tx, ctx, lang);
                send_log(
                    tx,
                    ctx,
                    LogLevel::Success,
                    mf(
                        lang,
                        MsgKey::LogCpuRestored,
                        &[
                            ("exe", &report.exe_name),
                            ("class", process::priority_class_name(class)),
                        ],
                    ),
                );
            }
            Err(OptimizerError::ProcessNotFound(_)) => {
                // Le jeu est fermé : sa priorité n'a plus d'effet.
                {
                    let mut state = lock_state(shared);
                    state.cpu_target = None;
                    state.cpu_previous_class = None;
                }
                persist_session(shared, tx, ctx, lang);
                send_log(
                    tx,
                    ctx,
                    LogLevel::Warning,
                    mf(lang, MsgKey::LogCpuGoneRestore, &[("target", &target)]),
                );
            }
            Err(
                error @ (OptimizerError::AccessDenied { .. }
                | OptimizerError::AntiCheatDenied { .. }),
            ) => {
                // Refus persistant : on cesse de suivre la cible pour ne pas bloquer RESTORE.
                {
                    let mut state = lock_state(shared);
                    state.cpu_target = None;
                    state.cpu_previous_class = None;
                }
                persist_session(shared, tx, ctx, lang);
                send_log(
                    tx,
                    ctx,
                    LogLevel::Warning,
                    mf(
                        lang,
                        MsgKey::LogCpuRestoreAbandoned,
                        &[("error", &error.localized(lang))],
                    ),
                );
            }
            Err(error) => send_log(
                tx,
                ctx,
                LogLevel::Error,
                mf(
                    lang,
                    MsgKey::LogCpuRestoreError,
                    &[("error", &error.localized(lang))],
                ),
            ),
        }
    }

    if lock_state(shared).has_active_boost() {
        send_log(
            tx,
            ctx,
            LogLevel::Warning,
            tmsg(lang, MsgKey::LogRestorePartial),
        );
    } else {
        send_log(
            tx,
            ctx,
            LogLevel::Success,
            tmsg(lang, MsgKey::LogRestoreDone),
        );
    }
}

/// Enregistre (ou efface) le journal de reprise d'après l'état partagé.
/// Retourne `false` si le journal n'a pas pu être écrit.
fn persist_session(
    shared: &Arc<Mutex<RuntimeState>>,
    tx: &mpsc::Sender<WorkerMessage>,
    ctx: &egui::Context,
    lang: Language,
) -> bool {
    let saved = lock_state(shared).to_saved();
    match session::save(&saved, lang) {
        Ok(()) => true,
        Err(error) => {
            send_log(
                tx,
                ctx,
                LogLevel::Warning,
                mf(lang, MsgKey::LogSessionSaveError, &[("error", &error)]),
            );
            false
        }
    }
}

fn cancelled(cancel: &AtomicBool) -> bool {
    cancel.load(Ordering::Relaxed)
}

fn send_log(
    tx: &mpsc::Sender<WorkerMessage>,
    ctx: &egui::Context,
    level: LogLevel,
    message: impl Into<String>,
) {
    let _ = tx.send(WorkerMessage::Log(LogEntry {
        level,
        message: message.into(),
    }));
    ctx.request_repaint();
}

pub(super) fn lock_state(shared: &Arc<Mutex<RuntimeState>>) -> MutexGuard<'_, RuntimeState> {
    // Un thread de travail ne panique pas en cours de mise à jour ; en cas de
    // poison, on récupère quand même l'état pour pouvoir restaurer le système.
    shared
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}
