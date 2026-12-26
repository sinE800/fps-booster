//! État de l'application et logique d'orchestration (hors rendu).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use eframe::egui;
use windows::core::GUID;

use crate::i18n::{self, mf, msg as tmsg, Language, MsgKey};
use crate::optimizer::session::SessionLoad;
use crate::optimizer::{
    diagnostic::{self, GameDiagnostic},
    power, process, session, OptimizerError,
};
use crate::settings::{self, Settings};

use super::model::*;
use super::style::{configure_style, local_timestamp};
use super::worker::{lock_state, run_worker};

/// Résultat d'une surveillance de la sentinelle, collecté hors du fil d'interface.
pub(super) struct PollResult {
    pub(super) target_exe: Option<String>,
    pub(super) lang: Language,
    pub(super) processes: Vec<process::ProcessInfo>,
    pub(super) groups: Vec<process::ProcessGroup>,
    pub(super) list_error: Option<OptimizerError>,
    pub(super) diagnostic: GameDiagnostic,
}

pub struct FpsBoosterApp {
    // Langue de l'interface
    pub(super) language: Language,

    // Sélection du jeu
    pub(super) target_exe: Option<String>,
    pub(super) search: String,
    pub(super) processes: Vec<process::ProcessInfo>,
    pub(super) process_groups: Vec<process::ProcessGroup>,
    pub(super) list_error: Option<OptimizerError>,

    // Options
    pub(super) use_cpu_priority: bool,
    pub(super) use_power_plan: bool,
    pub(super) use_ram_cleanup: bool,
    pub(super) auto_boost: bool,

    // Journal
    pub(super) logs: Vec<LogEntry>,

    // Travail en arrière-plan
    pub(super) rx: Receiver<WorkerMessage>,
    pub(super) worker: Option<JoinHandle<()>>,
    pub(super) busy: Option<Action>,
    pub(super) shared: Arc<Mutex<RuntimeState>>,
    pub(super) cancel: Arc<AtomicBool>,

    // Surveillance de la sentinelle exécutée hors du fil d'interface
    pub(super) poll_tx: mpsc::Sender<PollResult>,
    pub(super) poll_rx: Receiver<PollResult>,
    pub(super) polling: bool,

    pub(super) cleanup_done: bool,

    // Indice de préparation et auto-boost
    pub(super) diagnostic: Option<GameDiagnostic>,
    pub(super) last_auto_poll: Instant,
    pub(super) auto_attempted: bool,

    // Rapport de session et reprise après arrêt forcé
    pub(super) report: Option<BoostReport>,
    pub(super) report_visible: bool,
    pub(super) report_copied: bool,
    pub(super) recovery: Option<RecoveryInfo>,

    // Identité visuelle et préférences mémorisées
    pub(super) logo: egui::TextureHandle,
    pub(super) saved_settings: Settings,
}

impl FpsBoosterApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        configure_style(&cc.egui_ctx);

        // Canal initial vide. Un nouveau canal est créé à chaque action.
        let (_tx, rx) = mpsc::channel();
        let (poll_tx, poll_rx) = mpsc::channel();
        let language = i18n::load_language();
        let saved_settings = settings::load();
        let restored_auto = saved_settings.auto_boost && saved_settings.target_exe.is_some();
        let logo = cc.egui_ctx.load_texture(
            "app-logo",
            egui::ColorImage::from_rgba_unmultiplied(
                [64, 64],
                include_bytes!("../../assets/icon_64.rgba"),
            ),
            egui::TextureOptions::LINEAR,
        );

        let mut app = Self {
            language,
            target_exe: saved_settings.target_exe.clone(),
            search: String::new(),
            processes: Vec::new(),
            process_groups: Vec::new(),
            list_error: None,
            use_cpu_priority: saved_settings.use_cpu_priority,
            use_power_plan: saved_settings.use_power_plan,
            use_ram_cleanup: saved_settings.use_ram_cleanup,
            auto_boost: saved_settings.auto_boost,
            logs: Vec::new(),
            rx,
            worker: None,
            busy: None,
            shared: Arc::new(Mutex::new(RuntimeState::default())),
            cancel: Arc::new(AtomicBool::new(false)),
            poll_tx,
            poll_rx,
            polling: false,
            cleanup_done: false,
            diagnostic: None,
            last_auto_poll: if restored_auto {
                Instant::now()
                    .checked_sub(AUTO_POLL_INTERVAL + Duration::from_millis(50))
                    .unwrap_or_else(Instant::now)
            } else {
                Instant::now()
            },
            auto_attempted: false,
            report: None,
            report_visible: true,
            report_copied: false,
            recovery: None,
            logo,
            saved_settings,
        };

        let startup = mf(
            language,
            MsgKey::AppReady,
            &[("version", env!("CARGO_PKG_VERSION"))],
        );
        app.push_log(LogLevel::Info, startup);
        app.recover_interrupted_session();
        app.refresh_processes(true);
        app.refresh_diagnostic();
        if app.auto_boost {
            if let Some(name) = app.target_exe.clone() {
                app.push_log(
                    LogLevel::Info,
                    mf(app.language, MsgKey::LogAutoEnabled, &[("name", &name)]),
                );
            }
        }
        app
    }

    /// Enregistre les préférences dès qu'elles changent (cible, options, auto-boost).
    pub(super) fn sync_settings(&mut self) {
        let current = Settings {
            target_exe: self.target_exe.clone(),
            use_cpu_priority: self.use_cpu_priority,
            use_power_plan: self.use_power_plan,
            use_ram_cleanup: self.use_ram_cleanup,
            auto_boost: self.auto_boost,
        };
        if current == self.saved_settings {
            return;
        }
        self.saved_settings = current.clone();
        if let Err(error) = settings::save(&current) {
            let message = mf(
                self.language,
                MsgKey::LogSettingsSaveError,
                &[("error", &error)],
            );
            self.push_log(LogLevel::Warning, message);
        }
    }

    /// Raccourcis clavier : Ctrl+B (boost), Ctrl+R (restaurer), F5 (actualiser).
    pub(super) fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        if self.busy.is_some() || ctx.egui_wants_keyboard_input() {
            return;
        }
        let mut boost = false;
        let mut restore = false;
        let mut refresh = false;
        ctx.input(|input| {
            if input.modifiers.command && !input.modifiers.alt {
                boost = input.key_pressed(egui::Key::B);
                restore = input.key_pressed(egui::Key::R);
            }
            refresh = input.key_pressed(egui::Key::F5);
        });
        if self.has_active_boost() {
            if restore {
                self.start_action(ctx, Action::Restore);
            }
            return;
        }
        if boost {
            let any_selected = self.use_cpu_priority || self.use_power_plan || self.use_ram_cleanup;
            let needs_target = self.use_cpu_priority || self.use_ram_cleanup;
            if any_selected && !(needs_target && self.target_exe.is_none()) {
                self.start_action(ctx, Action::Boost);
            }
        }
        if refresh {
            self.refresh_processes(true);
            self.refresh_diagnostic();
        }
    }

    // ------------------------------------------------------------------
    // Langue
    // ------------------------------------------------------------------

    pub(super) fn set_language(&mut self, lang: Language) {
        if self.language == lang {
            return;
        }
        self.language = lang;
        if let Err(error) = i18n::save_language(lang) {
            self.push_log(
                LogLevel::Warning,
                mf(lang, MsgKey::LogLanguageSaveError, &[("error", &error)]),
            );
        }
        self.refresh_diagnostic();
        self.report_copied = false;
        let message = mf(
            lang,
            MsgKey::LanguageSet,
            &[("language", lang.native_name())],
        );
        self.push_log(LogLevel::Info, message);
    }

    // ------------------------------------------------------------------
    // État, reprise après arrêt forcé et journal
    // ------------------------------------------------------------------

    pub(super) fn state_snapshot(&self) -> RuntimeState {
        lock_state(&self.shared).clone()
    }

    pub(super) fn has_active_boost(&self) -> bool {
        lock_state(&self.shared).has_active_boost()
    }

    pub(super) fn target_running(&self) -> bool {
        self.target_exe.as_ref().is_some_and(|selected| {
            self.process_groups
                .iter()
                .any(|group| group.exe_name.eq_ignore_ascii_case(selected))
        })
    }

    pub(super) fn refresh_diagnostic(&mut self) {
        self.diagnostic = Some(diagnostic::evaluate(
            self.target_exe.as_deref(),
            &self.processes,
            self.language,
        ));
    }

    /// Restaure les optimisations laissées actives par une session interrompue
    /// (arrêt forcé, crash ou coupure de courant).
    pub(super) fn recover_interrupted_session(&mut self) {
        let lang = self.language;
        match session::load() {
            SessionLoad::Absent => {}
            SessionLoad::Empty => {
                let _ = session::clear(lang);
            }
            SessionLoad::Invalid(_) => {
                // Le journal n'est jamais supprimé silencieusement : il est mis de côté.
                let kept_path = session::quarantine_default()
                    .or_else(session::session_path)
                    .map(|path| path.display().to_string())
                    .unwrap_or_else(|| session::SESSION_FILE.to_owned());
                let info = RecoveryInfo {
                    invalid_session: true,
                    quarantined: Some(kept_path),
                    ..Default::default()
                };
                if let Some(message) = info.message(lang) {
                    self.push_log(LogLevel::Warning, message);
                }
                self.recovery = Some(info);
            }
            SessionLoad::Active(saved) => {
                let mut info = RecoveryInfo::default();

                if saved.power_active {
                    let previous = saved.previous_power_guid.map(GUID::from_u128);
                    match power::restore_power_scheme(previous) {
                        Ok(()) => info.restored.push(RecoveryEntry::PowerRestored {
                            guid: previous.map(|guid| guid.to_u128()),
                        }),
                        Err(error) => info.failed.push(RecoveryFailure {
                            kind: RecoveryFailureKind::Power,
                            target: None,
                            error,
                        }),
                    }
                }

                if let Some(target) = &saved.cpu_target {
                    match process::restore_priority(target, saved.cpu_previous_class) {
                        Ok(report) => info.restored.push(RecoveryEntry::PriorityRestored {
                            exe: report.exe_name,
                            class: process::restore_class(saved.cpu_previous_class),
                        }),
                        Err(OptimizerError::ProcessNotFound(_)) => {
                            info.restored.push(RecoveryEntry::TargetGone {
                                target: target.clone(),
                            });
                        }
                        Err(error) => info.failed.push(RecoveryFailure {
                            kind: RecoveryFailureKind::Priority,
                            target: Some(target.clone()),
                            error,
                        }),
                    }
                }

                if info.restored.is_empty() && info.failed.is_empty() {
                    let _ = session::clear(lang);
                    return;
                }

                let message = info.message(lang).unwrap_or_default();
                if info.failed.is_empty() {
                    let _ = session::clear(lang);
                    self.push_log(LogLevel::Success, message);
                } else {
                    // Le journal reste en place pour réessayer au prochain lancement.
                    self.push_log(LogLevel::Warning, message);
                }
                self.recovery = Some(info);
            }
        }
    }

    pub(super) fn push_log(&mut self, level: LogLevel, message: impl Into<String>) {
        self.push_log_entry(LogEntry {
            level,
            message: message.into(),
        });
    }

    pub(super) fn push_log_entry(&mut self, entry: LogEntry) {
        if self.logs.len() >= MAX_LOG_ENTRIES {
            let overflow = self.logs.len() + 1 - MAX_LOG_ENTRIES;
            self.logs.drain(0..overflow);
        }
        self.logs.push(entry);
    }

    pub(super) fn refresh_processes(&mut self, write_log: bool) {
        let lang = self.language;
        match process::list_processes() {
            Ok(list) => {
                self.list_error = None;
                self.processes = list;
                self.process_groups = process::group_processes(&self.processes);

                if write_log {
                    let count = self.processes.len().to_string();
                    let exes = self.process_groups.len().to_string();
                    self.push_log(
                        LogLevel::Info,
                        mf(
                            lang,
                            MsgKey::LogProcessesDetected,
                            &[("count", &count), ("exes", &exes)],
                        ),
                    );

                    if let Some(selected) = &self.target_exe {
                        if !self.target_running() && !self.auto_boost {
                            self.push_log(
                                LogLevel::Warning,
                                mf(lang, MsgKey::LogTargetNotRunning, &[("selected", selected)]),
                            );
                        }
                    }
                }
            }
            Err(error) => {
                self.list_error = Some(error.clone());
                if write_log {
                    self.push_log(
                        LogLevel::Error,
                        mf(
                            lang,
                            MsgKey::LogListError,
                            &[("error", &error.localized(lang))],
                        ),
                    );
                }
            }
        }
    }

    pub(super) fn filtered_groups(&self, lang: Language) -> Vec<(String, String)> {
        let query = self.search.trim().to_lowercase();

        self.process_groups
            .iter()
            .filter(|group| query.is_empty() || group.exe_name.to_lowercase().contains(&query))
            .map(|group| {
                let count = group.pids.len();
                (group.exe_name.clone(), i18n::process_paren(lang, count))
            })
            .collect()
    }

    // ------------------------------------------------------------------
    // Auto-boost (sentinelle)
    // ------------------------------------------------------------------

    /// Surveille le jeu cible quand l'auto-boost est actif : la collecte (liste des
    /// processus, diagnostic) tourne dans un thread court pour ne pas bloquer le fil
    /// d'interface ; la décision est prise quand le résultat arrive.
    pub(super) fn auto_tick(&mut self, ctx: &egui::Context) {
        loop {
            match self.poll_rx.try_recv() {
                Ok(result) => {
                    self.polling = false;
                    if result.lang != self.language || result.target_exe != self.target_exe {
                        // Cible ou langue modifiée pendant la collecte : résultat ignoré.
                        continue;
                    }
                    self.list_error = result.list_error;
                    self.processes = result.processes;
                    self.process_groups = result.groups;
                    self.diagnostic = Some(result.diagnostic);
                    self.after_poll(ctx);
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    self.polling = false;
                    break;
                }
            }
        }

        if !self.auto_boost || self.busy.is_some() || self.worker.is_some() || self.polling {
            return;
        }

        let now = Instant::now();
        if now.duration_since(self.last_auto_poll) < AUTO_POLL_INTERVAL {
            return;
        }
        self.last_auto_poll = now;

        let target = self.target_exe.clone();
        let lang = self.language;
        let tx = self.poll_tx.clone();
        let ctx_clone = ctx.clone();
        self.polling = true;
        let spawned = thread::Builder::new()
            .name("fps-booster-monitor".to_owned())
            .spawn(move || {
                let result = collect_poll(target, lang);
                let _ = tx.send(result);
                ctx_clone.request_repaint();
            });
        if spawned.is_err() {
            self.polling = false;
        }
    }

    /// Décide, après une collecte, d'appliquer ou de restaurer le boost.
    fn after_poll(&mut self, ctx: &egui::Context) {
        if !self.auto_boost || self.busy.is_some() || self.worker.is_some() {
            return;
        }
        let Some(target) = self.target_exe.clone() else {
            self.auto_attempted = false;
            return;
        };
        let running = self.target_running();
        let lang = self.language;

        if self.has_active_boost() {
            if !running {
                self.push_log(
                    LogLevel::Info,
                    mf(lang, MsgKey::LogAutoClosed, &[("target", &target)]),
                );
                self.start_action(ctx, Action::Restore);
            }
        } else if running && !self.auto_attempted {
            self.auto_attempted = true;
            self.push_log(
                LogLevel::Info,
                mf(lang, MsgKey::LogAutoDetected, &[("target", &target)]),
            );
            self.start_action(ctx, Action::Boost);
        } else if !running {
            self.auto_attempted = false;
        }
    }

    // ------------------------------------------------------------------
    // Thread de travail
    // ------------------------------------------------------------------

    pub(super) fn poll_worker(&mut self) {
        loop {
            match self.rx.try_recv() {
                Ok(WorkerMessage::Log(entry)) => self.push_log_entry(entry),
                Ok(WorkerMessage::Finished { outcome }) => {
                    if let Some(handle) = self.worker.take() {
                        let _ = handle.join();
                    }
                    self.busy = None;

                    self.refresh_processes(false);
                    self.refresh_diagnostic();

                    if let Some(outcome) = outcome {
                        let score_after = self.diagnostic.as_ref().map(|diag| diag.score);
                        self.report = Some(BoostReport {
                            timestamp: local_timestamp(),
                            outcome,
                            score_after,
                        });
                        self.report_copied = false;
                        self.report_visible = true;
                    }
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    let was_busy = self.busy.is_some();
                    if let Some(handle) = self.worker.take() {
                        let _ = handle.join();
                    }
                    self.busy = None;
                    if was_busy {
                        self.push_log(
                            LogLevel::Error,
                            tmsg(self.language, MsgKey::LogWorkerStopped),
                        );
                    }
                    break;
                }
            }
        }
    }

    pub(super) fn start_action(&mut self, ctx: &egui::Context, action: Action) {
        if self.busy.is_some() || self.worker.is_some() {
            return;
        }
        let lang = self.language;

        if action == Action::Boost {
            let any_selected = self.use_cpu_priority || self.use_power_plan || self.use_ram_cleanup;
            if !any_selected {
                self.push_log(LogLevel::Warning, tmsg(lang, MsgKey::LogNoOptSelected));
                return;
            }
            // La cible est obligatoire dès que la priorité CPU ou le nettoyage RAM
            // est coché : le jeu doit être exclu du nettoyage mémoire.
            if (self.use_cpu_priority || self.use_ram_cleanup) && self.target_exe.is_none() {
                self.push_log(LogLevel::Warning, tmsg(lang, MsgKey::LogSelectTargetFirst));
                return;
            }
            if self.auto_boost {
                self.auto_attempted = true;
            }
        } else if self.auto_boost && self.target_running() {
            // Un clic manuel sur RESTAURER ne doit pas être immédiatement annulé
            // par la sentinelle tant que le jeu reste ouvert.
            self.auto_attempted = true;
        }

        let options = BoostOptions {
            target_exe: self.target_exe.clone(),
            cpu_priority: self.use_cpu_priority,
            power_plan: self.use_power_plan,
            ram_cleanup: self.use_ram_cleanup,
            score_before: self.diagnostic.as_ref().map(|diag| diag.score),
            lang,
        };

        let (tx, rx) = mpsc::channel();
        self.rx = rx;

        let shared = Arc::clone(&self.shared);
        self.cancel.store(false, Ordering::SeqCst);
        let cancel = Arc::clone(&self.cancel);
        let ctx_clone = ctx.clone();
        let spawned = thread::Builder::new()
            .name("fps-booster-worker".to_owned())
            .spawn(move || run_worker(action, &options, &shared, &tx, &ctx_clone, &cancel));

        match spawned {
            Ok(handle) => {
                self.worker = Some(handle);
                self.busy = Some(action);
            }
            Err(error) => {
                self.push_log(
                    LogLevel::Error,
                    mf(
                        lang,
                        MsgKey::LogWorkerStartError,
                        &[("error", &error.to_string())],
                    ),
                );
            }
        }
    }

    /// Restaure les optimisations encore actives. Appelé à la fermeture.
    pub(super) fn cleanup_on_exit(&mut self) {
        if self.cleanup_done {
            return;
        }
        self.cleanup_done = true;

        // Demande l'arrêt du travail en cours et attend le thread un temps borné :
        // la fermeture de la fenêtre ne doit pas rester bloquée sur un nettoyage RAM.
        self.cancel.store(true, Ordering::SeqCst);
        if let Some(handle) = self.worker.take() {
            let deadline = Instant::now() + Duration::from_secs(3);
            while !handle.is_finished() && Instant::now() < deadline {
                thread::sleep(Duration::from_millis(10));
            }
            if handle.is_finished() {
                let _ = handle.join();
            }
            // Sinon le thread est détaché ; le journal de session garde l'état à restaurer.
        }
        self.busy = None;

        let snapshot = self.state_snapshot();
        let mut remaining = snapshot.clone();

        // Rien de plus ne peut être fait lors de la fermeture : on tente les deux
        // restaurations indépendamment l'une de l'autre. Ce qui échoue reste dans
        // le journal de session pour être restauré au prochain lancement.
        if snapshot.power_plan.is_some() {
            let previous = snapshot.previous_power_guid.map(GUID::from_u128);
            if power::restore_power_scheme(previous).is_ok() {
                remaining.power_plan = None;
                remaining.previous_power_guid = None;
            }
        }

        if let Some(target) = snapshot.cpu_target.as_deref() {
            match process::restore_priority(target, snapshot.cpu_previous_class) {
                Ok(_) | Err(OptimizerError::ProcessNotFound(_)) => {
                    remaining.cpu_target = None;
                    remaining.cpu_previous_class = None;
                }
                Err(_) => {}
            }
        }

        *lock_state(&self.shared) = remaining.clone();
        let lang = self.language;
        if let Err(error) = session::save(&remaining.to_saved(), lang) {
            self.push_log(
                LogLevel::Warning,
                mf(lang, MsgKey::LogSessionSaveError, &[("error", &error)]),
            );
        }
    }
}

/// Collecte hors du fil d'interface : liste des processus et diagnostic complet.
fn collect_poll(target_exe: Option<String>, lang: Language) -> PollResult {
    match process::list_processes() {
        Ok(processes) => {
            let groups = process::group_processes(&processes);
            let diagnostic = diagnostic::evaluate(target_exe.as_deref(), &processes, lang);
            PollResult {
                target_exe,
                lang,
                processes,
                groups,
                list_error: None,
                diagnostic,
            }
        }
        Err(error) => {
            let processes = Vec::new();
            let diagnostic = diagnostic::evaluate(target_exe.as_deref(), &processes, lang);
            PollResult {
                target_exe,
                lang,
                processes,
                groups: Vec::new(),
                list_error: Some(error),
                diagnostic,
            }
        }
    }
}
