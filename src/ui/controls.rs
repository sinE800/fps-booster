//! Contrôles : bouton d'action, état actif, rapport de session et journal.

use eframe::egui::{self, Color32, RichText, Stroke};
use windows::core::GUID;

use crate::i18n::{mf, tf, tr, MsgKey, UiKey};
use crate::optimizer::{diagnostic, power};

use super::app::FpsBoosterApp;
use super::model::*;
use super::style::*;

impl FpsBoosterApp {
    /// Barre d'action collante : état, conseil, score projeté et bouton principal.
    pub(super) fn action_bar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let wide = ui.available_width() >= 860.0;
        if wide {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    self.status_summary(ui);
                    self.action_hint(ui);
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    self.action_button(ui, ctx, 280.0);
                });
            });
        } else {
            self.status_summary(ui);
            self.action_hint(ui);
            ui.add_space(6.0);
            self.action_button(ui, ctx, ui.available_width());
        }
    }

    fn action_button(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, width: f32) {
        let lang = self.language;
        let active = self.has_active_boost();
        let busy = self.busy.is_some();
        let any_selected = self.use_cpu_priority || self.use_power_plan || self.use_ram_cleanup;
        let needs_target = self.use_cpu_priority || self.use_ram_cleanup;
        let missing_target = !active && !busy && needs_target && self.target_exe.is_none();
        let can_boost = any_selected && !missing_target;

        let (label, fill, text_color, enabled) = if let Some(action) = self.busy {
            let text = match action {
                Action::Boost => tr(lang, UiKey::BusyOptimizing),
                Action::Restore => tr(lang, UiKey::BusyRestoring),
            };
            (
                text.to_owned(),
                Color32::from_rgb(48, 61, 80),
                Color32::from_rgb(170, 184, 204),
                false,
            )
        } else if active {
            (
                tr(lang, UiKey::ButtonRestore).to_owned(),
                RESTORE_COLOR,
                Color32::WHITE,
                true,
            )
        } else if can_boost {
            (
                tr(lang, UiKey::ButtonBoost).to_owned(),
                BOOST_COLOR,
                Color32::WHITE,
                true,
            )
        } else {
            (
                tr(lang, UiKey::ButtonBoost).to_owned(),
                BOOST_DISABLED,
                Color32::from_rgb(203, 213, 225),
                false,
            )
        };

        let button = egui::Button::new(RichText::new(label).size(17.0).strong().color(text_color))
            .fill(fill)
            .stroke(Stroke::NONE)
            .corner_radius(egui::CornerRadius::same(12))
            .min_size(egui::vec2(width.max(220.0), 54.0));

        let response = ui.add_enabled(enabled, button);
        let response = if !enabled && !busy {
            let tip = if !any_selected {
                tr(lang, UiKey::DisabledNoOptionTip)
            } else {
                tr(lang, UiKey::DisabledNoTargetTip)
            };
            response.on_disabled_hover_text(tip)
        } else if enabled {
            let tip = if active {
                tr(lang, UiKey::RestoreShortcutTip)
            } else {
                tr(lang, UiKey::BoostShortcutTip)
            };
            response.on_hover_text(tip)
        } else {
            response
        };

        if response.clicked() {
            if active {
                self.start_action(ctx, Action::Restore);
            } else {
                self.start_action(ctx, Action::Boost);
            }
        }
    }

    fn action_hint(&self, ui: &mut egui::Ui) {
        let lang = self.language;
        let active = self.has_active_boost();
        let busy = self.busy.is_some();
        let any_selected = self.use_cpu_priority || self.use_power_plan || self.use_ram_cleanup;
        let needs_target = self.use_cpu_priority || self.use_ram_cleanup;
        let missing_target = !active && !busy && needs_target && self.target_exe.is_none();

        if busy {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.add(
                    egui::Label::new(
                        RichText::new(tr(lang, UiKey::BusyHint))
                            .size(13.0)
                            .color(MUTED),
                    )
                    .wrap(),
                );
            });
        } else if active {
            let message = if self.auto_boost && self.target_exe.is_some() {
                tr(lang, UiKey::ActiveWithAuto)
            } else {
                tr(lang, UiKey::ActiveManual)
            };
            ui.add(egui::Label::new(RichText::new(message).size(13.0).color(MUTED)).wrap());
        } else if !any_selected {
            hint_line(ui, tr(lang, UiKey::HintCheckOne), WARNING);
        } else if missing_target {
            let message = if self.use_cpu_priority && self.use_ram_cleanup {
                tr(lang, UiKey::HintNeedBoth)
            } else if self.use_cpu_priority {
                tr(lang, UiKey::HintNeedCpu)
            } else {
                tr(lang, UiKey::HintNeedRam)
            };
            hint_line(ui, message, WARNING);
        } else {
            if self.auto_boost {
                hint_line(ui, tr(lang, UiKey::HintAutoArmed), ACCENT);
            } else if self.use_cpu_priority {
                hint_line(ui, tr(lang, UiKey::HintReadyCpu), MUTED);
            } else {
                hint_line(ui, tr(lang, UiKey::HintReadyGeneric), MUTED);
            }

            // Score projeté : uniquement les critères déterministes (priorité, alimentation).
            if let Some(diag) = &self.diagnostic {
                let gain = diagnostic::projected_gain(
                    diag.target_running,
                    diag.target_high_priority,
                    diag.target_anticheat.is_some(),
                    diag.power_plan_optimized,
                    diag.power_plan_available,
                    self.use_cpu_priority,
                    self.use_power_plan,
                );
                if gain > 0 {
                    let after = diagnostic::projected_score(diag.score, gain).to_string();
                    let max = diagnostic::SCORE_MAX.to_string();
                    let gain_text = gain.to_string();
                    let text = tf(
                        lang,
                        UiKey::ProjectedScoreAfter,
                        &[("after", &after), ("max", &max), ("gain", &gain_text)],
                    );
                    ui.label(RichText::new(text).size(13.0).strong().color(ACCENT));
                }
            }
        }
    }

    pub(super) fn status_summary(&self, ui: &mut egui::Ui) {
        let state = self.state_snapshot();

        if !state.has_active_boost() {
            return;
        }
        let lang = self.language;

        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(tr(lang, UiKey::ActiveLabel))
                    .size(13.0)
                    .color(MUTED),
            );

            if let Some(target) = &state.cpu_target {
                let text = tf(lang, UiKey::ChipCpuActive, &[("target", target)]);
                status_chip(ui, &text, ACCENT);
            }
            if let Some(plan_guid) = state.power_plan {
                let plan = power::describe_plan(&GUID::from_u128(plan_guid), lang).0;
                let text = tf(lang, UiKey::ChipPowerActive, &[("plan", plan)]);
                status_chip(ui, &text, SUCCESS);
            }
        });
    }

    pub(super) fn report_card(&mut self, ui: &mut egui::Ui) {
        let Some(report) = self.report.clone() else {
            return;
        };
        let lang = self.language;

        if !self.report_visible {
            let mut show_clicked = false;
            card(ui, |ui| {
                ui.horizontal(|ui| {
                    section_title(ui, "4", tr(lang, UiKey::CardReport));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let show = egui::Button::new(
                            RichText::new(tr(lang, UiKey::ShowReport))
                                .size(13.0)
                                .color(TEXT),
                        )
                        .fill(INPUT_BG)
                        .stroke(Stroke::new(1.0, BORDER))
                        .corner_radius(egui::CornerRadius::same(8));
                        if ui.add(show).clicked() {
                            show_clicked = true;
                        }
                    });
                });
            });
            if show_clicked {
                self.report_visible = true;
            }
            return;
        }

        let copied = self.report_copied;
        let mut copy_clicked = false;
        let mut hide_clicked = false;

        card(ui, |ui| {
            ui.horizontal(|ui| {
                section_title(ui, "4", tr(lang, UiKey::CardReport));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let hide = egui::Button::new(
                        RichText::new(tr(lang, UiKey::Hide)).size(13.0).color(TEXT),
                    )
                    .fill(INPUT_BG)
                    .stroke(Stroke::new(1.0, BORDER))
                    .corner_radius(egui::CornerRadius::same(8));
                    if ui.add(hide).clicked() {
                        hide_clicked = true;
                    }

                    let copy_label = if copied {
                        tr(lang, UiKey::Copied)
                    } else {
                        tr(lang, UiKey::CopyReport)
                    };
                    let copy = egui::Button::new(RichText::new(copy_label).size(13.0).color(TEXT))
                        .fill(INPUT_BG)
                        .stroke(Stroke::new(1.0, if copied { SUCCESS } else { BORDER }))
                        .corner_radius(egui::CornerRadius::same(8));
                    if ui.add(copy).clicked() {
                        copy_clicked = true;
                    }
                });
            });

            ui.add_space(8.0);
            ui.label(
                RichText::new(tf(
                    lang,
                    UiKey::SessionOf,
                    &[("timestamp", &format_timestamp(lang, &report.timestamp))],
                ))
                .size(13.0)
                .color(MUTED),
            );
            ui.add_space(4.0);

            for (label, value) in report.summary_rows(lang) {
                ui.horizontal_wrapped(|ui| {
                    let label_text = tf(lang, UiKey::LabelColon, &[("label", label)]);
                    ui.label(RichText::new(label_text).size(13.0).color(MUTED));
                    ui.label(RichText::new(value).size(13.0).strong().color(TEXT));
                });
                ui.add_space(2.0);
            }

            ui.add_space(4.0);
            ui.label(
                RichText::new(tr(lang, UiKey::ReportSafety))
                    .size(13.0)
                    .color(MUTED),
            );
        });

        if copy_clicked {
            ui.ctx().copy_text(report.to_text(lang));
            self.report_copied = true;
            self.push_log(LogLevel::Success, mf(lang, MsgKey::LogReportCopied, &[]));
        }
        if hide_clicked {
            self.report_visible = false;
            self.report_copied = false;
        }
    }

    pub(super) fn logs_panel(&mut self, ui: &mut egui::Ui) {
        let lang = self.language;
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(tr(lang, UiKey::LogsTitle))
                    .size(13.0)
                    .strong()
                    .color(MUTED),
            );

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let clear_button =
                    egui::Button::new(RichText::new(tr(lang, UiKey::Clear)).size(13.0).color(TEXT))
                        .fill(INPUT_BG)
                        .stroke(Stroke::new(1.0, BORDER))
                        .corner_radius(egui::CornerRadius::same(8));

                if ui
                    .add_enabled(!self.logs.is_empty(), clear_button)
                    .clicked()
                {
                    self.logs.clear();
                }

                let count = self.logs.len().to_string();
                ui.label(
                    RichText::new(tf(lang, UiKey::LogEntries, &[("count", &count)]))
                        .size(13.0)
                        .color(MUTED),
                );
            });
        });

        ui.add_space(6.0);
        ui.separator();

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .stick_to_bottom(true)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());

                if self.logs.is_empty() {
                    ui.label(
                        RichText::new(tr(lang, UiKey::LogsEmpty))
                            .size(13.0)
                            .italics()
                            .color(MUTED),
                    );
                    return;
                }

                for entry in &self.logs {
                    let (tag, color) = entry.level.tag(lang);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        ui.label(
                            RichText::new(tag)
                                .monospace()
                                .size(13.0)
                                .strong()
                                .color(color),
                        );
                        ui.label(RichText::new(&entry.message).size(13.0).color(TEXT));
                    });
                    ui.add_space(2.0);
                }
            });
    }
}
