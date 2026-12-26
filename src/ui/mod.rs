//! Interface graphique egui : modules d'état, de rendu, de style et de travail.
//!
//! Fonctionnalités : indice de préparation transparent, auto-boost
//! (sentinelle), restauration exacte du mode d'alimentation et de la priorité
//! d'origine, reprise après arrêt forcé et rapport de session copiable.

mod app;
mod cards;
mod controls;
mod model;
mod options;
mod style;
mod worker;

pub use app::FpsBoosterApp;

use std::time::Duration;

use eframe::egui::{self, Stroke};

use model::{BG, BORDER, LOG_BG};

impl eframe::App for FpsBoosterApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();

        self.poll_worker();
        self.auto_tick(&ctx);
        self.handle_shortcuts(&ctx);

        if self.busy.is_some() {
            ctx.request_repaint_after(Duration::from_millis(80));
        } else if self.auto_boost {
            ctx.request_repaint_after(Duration::from_millis(700));
        }

        let locked = self.busy.is_some() || self.has_active_boost();

        egui::Panel::bottom("journal_panel")
            .resizable(true)
            .default_size(210.0)
            .min_size(140.0)
            .max_size(360.0)
            .frame(
                egui::Frame::new()
                    .fill(LOG_BG)
                    .inner_margin(egui::Margin::same(16))
                    .stroke(Stroke::new(1.0, BORDER)),
            )
            .show(ui, |ui| self.logs_panel(ui));

        egui::Panel::bottom("action_panel")
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(BG)
                    .inner_margin(egui::Margin::symmetric(20, 12))
                    .stroke(Stroke::new(1.0, BORDER)),
            )
            .show(ui, |ui| self.action_bar(ui, &ctx));

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(BG)
                    .inner_margin(egui::Margin::same(20)),
            )
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());

                        self.header(ui);
                        ui.add_space(10.0);
                        self.recovery_banner(ui);
                        if self.recovery.is_some() {
                            ui.add_space(10.0);
                        }

                        if ui.available_width() >= 860.0 {
                            ui.columns(2, |columns| {
                                self.target_card(&mut columns[0], locked);
                                self.diagnostic_card(&mut columns[1]);
                            });
                        } else {
                            self.target_card(ui, locked);
                            ui.add_space(12.0);
                            self.diagnostic_card(ui);
                        }

                        ui.add_space(12.0);
                        self.options_card(ui, locked);
                        ui.add_space(12.0);
                        self.report_card(ui);
                        ui.add_space(4.0);
                    });
            });

        self.sync_settings();
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.cleanup_on_exit();
    }
}

impl Drop for FpsBoosterApp {
    fn drop(&mut self) {
        // Filet de sécurité si `on_exit` n'est pas appelé par la plateforme.
        self.cleanup_on_exit();
    }
}
