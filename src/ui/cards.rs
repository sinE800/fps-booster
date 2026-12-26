//! Cartes de l'interface : en-tête, jeu cible, indice de préparation et optimisations.

use std::time::Instant;

use eframe::egui::{self, Color32, RichText, Stroke};

use crate::i18n::{self, tf, tr, Language, UiKey};
use crate::optimizer::diagnostic;

use super::app::FpsBoosterApp;
use super::model::*;
use super::style::*;

impl FpsBoosterApp {
    pub(super) fn header(&mut self, ui: &mut egui::Ui) {
        let lang = self.language;
        let busy = self.busy.is_some();
        let active = self.has_active_boost();
        let auto = self.auto_boost;
        let mut new_language: Option<Language> = None;
        // Sous 900 px, les badges passent sur une ligne dédiée pour éviter tout débordement.
        let narrow = ui.available_width() < 900.0;
        let (status_label, status_color) = if busy {
            (tr(lang, UiKey::StatusProcessing), WARNING)
        } else if active {
            (tr(lang, UiKey::StatusBoostActive), SUCCESS)
        } else {
            (tr(lang, UiKey::StatusIdle), MUTED)
        };

        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui.add(egui::Image::new((self.logo.id(), egui::vec2(34.0, 34.0))));
                    ui.label(RichText::new("FPS BOOSTER").size(28.0).strong().color(TEXT));
                    ui.label(
                        RichText::new(format!("v{}", env!("CARGO_PKG_VERSION")))
                            .size(13.0)
                            .color(MUTED),
                    );
                    ui.add_space(4.0);
                    let combo = egui::ComboBox::from_id_salt("language_combo")
                        .width(110.0)
                        .selected_text(RichText::new(lang.native_name()).size(13.0).color(TEXT))
                        .show_ui(ui, |ui| {
                            for option in Language::ALL {
                                if ui
                                    .selectable_label(option == lang, option.native_name())
                                    .clicked()
                                {
                                    new_language = Some(option);
                                }
                            }
                        });
                    combo
                        .response
                        .on_hover_text(tr(lang, UiKey::LanguageTooltip));
                });
                let subtitle = egui::Label::new(
                    RichText::new(tr(lang, UiKey::Subtitle))
                        .size(13.5)
                        .color(MUTED),
                );
                if narrow {
                    ui.add(subtitle.wrap());
                } else {
                    ui.add(subtitle);
                }
            });

            if !narrow {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    badge(ui, status_label, status_color);
                    if auto {
                        badge(ui, tr(lang, UiKey::BadgeAutoActive), ACCENT);
                    }
                });
            }
        });

        if narrow {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                badge(ui, status_label, status_color);
                if auto {
                    badge(ui, tr(lang, UiKey::BadgeAutoActive), ACCENT);
                }
            });
        }

        if let Some(option) = new_language {
            self.set_language(option);
        }
    }

    pub(super) fn recovery_banner(&mut self, ui: &mut egui::Ui) {
        let Some(info) = self.recovery.clone() else {
            return;
        };
        let lang = self.language;
        let Some(message) = info.message(lang) else {
            self.recovery = None;
            return;
        };
        let (title, color, fill) = if info.success() {
            (
                tr(lang, UiKey::RecoveryTitle),
                SUCCESS,
                Color32::from_rgb(12, 34, 28),
            )
        } else {
            (
                tr(lang, UiKey::RecoveryWarningTitle),
                WARNING,
                Color32::from_rgb(40, 30, 12),
            )
        };
        let mut dismiss = false;

        egui::Frame::new()
            .fill(fill)
            .stroke(Stroke::new(1.0, color))
            .corner_radius(egui::CornerRadius::same(10))
            .inner_margin(egui::Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(RichText::new(title).size(13.0).strong().color(color));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let button = egui::Button::new(
                            RichText::new(tr(lang, UiKey::Close)).size(13.0).color(TEXT),
                        )
                        .fill(INPUT_BG)
                        .stroke(Stroke::new(1.0, BORDER))
                        .corner_radius(egui::CornerRadius::same(8));

                        if ui.add(button).clicked() {
                            dismiss = true;
                        }
                    });
                });
                ui.label(RichText::new(message).size(13.0).color(TEXT));
            });

        if dismiss {
            self.recovery = None;
        }
    }

    pub(super) fn target_card(&mut self, ui: &mut egui::Ui, locked: bool) {
        let lang = self.language;
        let mut refresh_clicked = false;
        let mut target_changed = false;

        let list_error_text = self.list_error.as_ref().map(|error| {
            tf(
                lang,
                UiKey::ListErrorInline,
                &[("error", &error.localized(lang))],
            )
        });
        let empty_label = if list_error_text.is_some() {
            None
        } else if self.process_groups.is_empty() {
            Some(tr(lang, UiKey::NoProcessesListed))
        } else {
            Some(tr(lang, UiKey::NoProcessMatch))
        };

        card(ui, |ui| {
            ui.horizontal(|ui| {
                section_title(ui, "1", tr(lang, UiKey::CardTarget));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let refresh_button = egui::Button::new(
                        RichText::new(tr(lang, UiKey::Refresh))
                            .size(13.0)
                            .color(TEXT),
                    )
                    .fill(INPUT_BG)
                    .stroke(Stroke::new(1.0, BORDER))
                    .corner_radius(egui::CornerRadius::same(8));

                    if ui
                        .add_enabled(!locked, refresh_button)
                        .on_hover_text(tr(lang, UiKey::RefreshTooltip))
                        .clicked()
                    {
                        refresh_clicked = true;
                    }

                    ui.label(
                        RichText::new(i18n::process_count(lang, self.processes.len()))
                            .size(13.0)
                            .color(MUTED),
                    );
                });
            });

            ui.add_space(8.0);

            ui.add_enabled(
                !locked,
                egui::TextEdit::singleline(&mut self.search)
                    .hint_text(tr(lang, UiKey::SearchHint))
                    .desired_width(f32::INFINITY)
                    .margin(egui::Margin::symmetric(8, 7)),
            );

            if let Some(error_text) = &list_error_text {
                ui.add_space(6.0);
                ui.label(RichText::new(error_text.as_str()).size(13.0).color(DANGER));
            }

            ui.add_space(6.0);

            let entries = self.filtered_groups(lang);
            let selected_text = self
                .target_exe
                .clone()
                .unwrap_or_else(|| tr(lang, UiKey::NoProcessSelected).to_owned());
            let selected_color = if self.target_exe.is_some() {
                TEXT
            } else {
                MUTED
            };

            ui.add_enabled_ui(!locked, |ui| {
                let mut selected = self.target_exe.clone();

                egui::ComboBox::from_id_salt("game_combo")
                    .width(ui.available_width())
                    .selected_text(
                        RichText::new(selected_text)
                            .size(14.0)
                            .color(selected_color),
                    )
                    .show_ui(ui, |ui| {
                        egui::ScrollArea::vertical()
                            .max_height(240.0)
                            .auto_shrink([false, true])
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width());

                                ui.selectable_value(
                                    &mut selected,
                                    None,
                                    RichText::new(tr(lang, UiKey::NoTarget)).size(13.0),
                                );
                                ui.separator();

                                if entries.is_empty() {
                                    if let Some(label) = empty_label {
                                        ui.label(RichText::new(label).size(13.0).color(MUTED));
                                    }
                                }

                                for (exe_name, count_label) in &entries {
                                    let label = format!("{exe_name}   —   {count_label}");
                                    ui.selectable_value(
                                        &mut selected,
                                        Some(exe_name.clone()),
                                        label,
                                    );
                                }
                            });
                    });

                if selected != self.target_exe {
                    self.target_exe = selected;
                    target_changed = true;
                }
            });

            ui.add_space(6.0);

            match &self.target_exe {
                Some(name) => {
                    let count = self
                        .process_groups
                        .iter()
                        .find(|group| group.exe_name.eq_ignore_ascii_case(name))
                        .map(|group| group.pids.len())
                        .unwrap_or(0);

                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new(tr(lang, UiKey::TargetSelected))
                                .size(13.0)
                                .color(MUTED),
                        );
                        ui.label(RichText::new(name).size(13.0).strong().color(ACCENT));
                        if count > 0 {
                            ui.label(
                                RichText::new(i18n::process_paren(lang, count))
                                    .size(13.0)
                                    .color(MUTED),
                            );
                        } else if self.auto_boost {
                            ui.label(
                                RichText::new(tr(lang, UiKey::ClosedWaiting))
                                    .size(13.0)
                                    .color(WARNING),
                            );
                        } else {
                            ui.label(
                                RichText::new(tr(lang, UiKey::NotDetected))
                                    .size(13.0)
                                    .color(WARNING),
                            );
                        }
                    });
                }
                None => {
                    ui.label(
                        RichText::new(tr(lang, UiKey::TargetHelp))
                            .size(13.0)
                            .color(MUTED),
                    );
                }
            }
        });

        if target_changed {
            self.auto_attempted = false;
            self.last_auto_poll = Instant::now()
                .checked_sub(AUTO_POLL_INTERVAL)
                .unwrap_or_else(Instant::now);
        }
        if refresh_clicked {
            self.refresh_processes(true);
            self.refresh_diagnostic();
        } else if target_changed {
            self.refresh_diagnostic();
        }
    }

    pub(super) fn diagnostic_card(&self, ui: &mut egui::Ui) {
        let lang = self.language;
        let Some(diag) = &self.diagnostic else {
            return;
        };
        let color = score_color(diag.score);

        card(ui, |ui| {
            ui.horizontal(|ui| {
                section_title(ui, "2", tr(lang, UiKey::CardScore));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    badge(ui, score_label(diag.score, lang), color);
                });
            });

            ui.add_space(8.0);

            ui.horizontal(|ui| {
                score_gauge(ui, diag.score, color);
                ui.add_space(6.0);
                ui.vertical(|ui| {
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new(format!("{}", diag.score))
                            .size(38.0)
                            .strong()
                            .color(color),
                    );
                    let max = diagnostic::SCORE_MAX.to_string();
                    ui.label(
                        RichText::new(tf(lang, UiKey::ScoreOutOf, &[("max", &max)]))
                            .size(13.0)
                            .color(MUTED),
                    );
                    let memory_text = if diag.memory_total_bytes > 0 {
                        let free = format_gib(diag.memory_available_bytes, lang);
                        let total = format_gib(diag.memory_total_bytes, lang);
                        tf(
                            lang,
                            UiKey::MemoryFree,
                            &[("free", &free), ("total", &total)],
                        )
                    } else {
                        tr(lang, UiKey::MemoryFreeUnknown).to_owned()
                    };
                    ui.label(RichText::new(memory_text).size(13.0).color(MUTED));
                });
            });

            ui.add_space(10.0);

            ui.horizontal_wrapped(|ui| {
                score_chip(
                    ui,
                    tr(lang, UiKey::ChipGameRunning),
                    diag.target_points,
                    diagnostic::TARGET_MAX,
                );
                score_chip(
                    ui,
                    tr(lang, UiKey::ChipCpu),
                    diag.priority_points,
                    diagnostic::PRIORITY_MAX,
                );
                score_chip(
                    ui,
                    tr(lang, UiKey::ChipPower),
                    diag.power_points,
                    diagnostic::POWER_MAX,
                );
                let percent = diag.memory_percent.to_string();
                let memory_label = tf(lang, UiKey::ChipMemory, &[("percent", &percent)]);
                score_chip(
                    ui,
                    &memory_label,
                    diag.memory_points,
                    diagnostic::MEMORY_MAX,
                );
                let processes_label = i18n::process_count(lang, diag.process_count);
                score_chip(
                    ui,
                    &processes_label,
                    diag.process_points,
                    diagnostic::PROCESS_MAX,
                );
            });

            if let (Some(target), Some(anti_cheat)) = (&diag.target_exe, diag.target_anticheat) {
                ui.add_space(8.0);
                let note = tf(
                    lang,
                    UiKey::AntiCheatNote,
                    &[("target", target), ("anti_cheat", anti_cheat)],
                );
                ui.label(RichText::new(note).size(13.0).color(WARNING));
            }

            if !diag.tips.is_empty() {
                ui.add_space(8.0);
                let tip_color = if diag.score >= diagnostic::SCORE_MAX {
                    SUCCESS
                } else {
                    MUTED
                };
                for tip in &diag.tips {
                    ui.label(
                        RichText::new(format!("→ {tip}"))
                            .size(13.0)
                            .color(tip_color),
                    );
                    ui.add_space(2.0);
                }
            }

            ui.add_space(2.0);
            ui.label(
                RichText::new(tf(
                    lang,
                    UiKey::PowerFooter,
                    &[("plan", diag.power_plan_name)],
                ))
                .size(13.0)
                .color(MUTED),
            );
        });
    }
}
