//! Carte des optimisations : préréglages, options et auto-boost.

use std::time::{Duration, Instant};

use eframe::egui::{self, RichText};

use crate::i18n::{mf, msg as tmsg, tf, tr, Language, MsgKey, UiKey};

use super::app::FpsBoosterApp;
use super::model::*;
use super::style::*;

impl FpsBoosterApp {
    pub(super) fn options_card(&mut self, ui: &mut egui::Ui, locked: bool) {
        let lang = self.language;
        let has_target = self.target_exe.is_some();
        let target_name = self.target_exe.clone();
        let mut auto_value = self.auto_boost;
        let mut auto_changed = false;
        let plan_rows = if locked {
            Vec::new()
        } else {
            self.plan_rows(lang)
        };

        card(ui, |ui| {
            section_title(ui, "3", tr(lang, UiKey::CardOptions));
            ui.add_space(8.0);

            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(tr(lang, UiKey::PresetsLabel))
                        .size(13.0)
                        .color(MUTED),
                );
                ui.add_enabled_ui(!locked, |ui| {
                    if preset_button(
                        ui,
                        tr(lang, UiKey::PresetCompetitive),
                        tr(lang, UiKey::PresetCompetitiveTip),
                    ) {
                        self.use_cpu_priority = true;
                        self.use_power_plan = true;
                        self.use_ram_cleanup = true;
                    }
                    if preset_button(
                        ui,
                        tr(lang, UiKey::PresetCpuRam),
                        tr(lang, UiKey::PresetCpuRamTip),
                    ) {
                        self.use_cpu_priority = true;
                        self.use_power_plan = false;
                        self.use_ram_cleanup = true;
                    }
                    if preset_button(
                        ui,
                        tr(lang, UiKey::PresetPowerOnly),
                        tr(lang, UiKey::PresetPowerOnlyTip),
                    ) {
                        self.use_cpu_priority = false;
                        self.use_power_plan = true;
                        self.use_ram_cleanup = false;
                    }
                    if preset_button(
                        ui,
                        tr(lang, UiKey::PresetRamOnly),
                        tr(lang, UiKey::PresetRamOnlyTip),
                    ) {
                        self.use_cpu_priority = false;
                        self.use_power_plan = false;
                        self.use_ram_cleanup = true;
                    }
                });
            });

            ui.add_space(8.0);

            let cpu = &mut self.use_cpu_priority;
            let power_plan = &mut self.use_power_plan;
            let ram = &mut self.use_ram_cleanup;

            ui.add_enabled_ui(!locked, |ui| {
                option_row(
                    ui,
                    cpu,
                    tr(lang, UiKey::OptCpuTitle),
                    tr(lang, UiKey::OptCpuDesc),
                );
                ui.add_space(8.0);
                option_row(
                    ui,
                    power_plan,
                    tr(lang, UiKey::OptPowerTitle),
                    tr(lang, UiKey::OptPowerDesc),
                );
                ui.add_space(8.0);
                option_row(
                    ui,
                    ram,
                    tr(lang, UiKey::OptRamTitle),
                    tr(lang, UiKey::OptRamDesc),
                );
                ui.add_space(8.0);
                if auto_boost_row(ui, &mut auto_value, has_target, lang) {
                    auto_changed = true;
                }
            });

            if !plan_rows.is_empty() {
                ui.add_space(10.0);
                egui::Frame::new()
                    .fill(INPUT_BG)
                    .stroke(egui::Stroke::new(1.0, BORDER))
                    .corner_radius(egui::CornerRadius::same(10))
                    .inner_margin(egui::Margin::same(12))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(
                            RichText::new(tr(lang, UiKey::PlanTitle))
                                .size(13.0)
                                .strong()
                                .color(MUTED),
                        );
                        ui.add_space(4.0);
                        for row in &plan_rows {
                            ui.label(RichText::new(format!("→ {row}")).size(13.0).color(TEXT));
                            ui.add_space(2.0);
                        }
                    });
            }

            if locked {
                ui.add_space(8.0);
                let message = if self.busy.is_some() {
                    tr(lang, UiKey::OptionsLockedBusy)
                } else {
                    tr(lang, UiKey::OptionsLockedActive)
                };
                ui.label(RichText::new(message).size(13.0).italics().color(MUTED));
            } else if auto_value {
                let message = match &target_name {
                    Some(name) => tf(lang, UiKey::AutoSentinelActive, &[("name", name)]),
                    None => tr(lang, UiKey::AutoEnabledPickTarget).to_owned(),
                };
                ui.add_space(8.0);
                ui.label(RichText::new(message).size(13.0).color(ACCENT));
            }
        });

        if auto_changed {
            self.auto_boost = auto_value;
            if self.auto_boost {
                self.auto_attempted = false;
                self.last_auto_poll = Instant::now()
                    .checked_sub(AUTO_POLL_INTERVAL + Duration::from_millis(50))
                    .unwrap_or_else(Instant::now);
                let message = match &self.target_exe {
                    Some(name) => mf(lang, MsgKey::LogAutoEnabled, &[("name", name)]),
                    None => tmsg(lang, MsgKey::LogAutoPickTarget).to_owned(),
                };
                self.push_log(LogLevel::Info, message);
            } else {
                self.push_log(LogLevel::Info, tmsg(lang, MsgKey::LogAutoDisabled));
            }
        }
    }

    /// Lignes neutres décrivant ce que le boost va changer avant le clic.
    fn plan_rows(&self, lang: Language) -> Vec<String> {
        let mut rows = Vec::new();
        let diag = self.diagnostic.as_ref();

        if self.use_cpu_priority {
            if let Some(target) = &self.target_exe {
                match diag {
                    Some(d) if d.target_anticheat.is_some() => {
                        let anti_cheat = d.target_anticheat.unwrap_or("anti-cheat");
                        rows.push(tf(
                            lang,
                            UiKey::PlanCpuBlocked,
                            &[("target", target), ("anti_cheat", anti_cheat)],
                        ));
                    }
                    Some(d) if d.target_high_priority => {
                        rows.push(tf(lang, UiKey::PlanCpuAlready, &[("target", target)]));
                    }
                    _ => rows.push(tf(lang, UiKey::PlanCpuSet, &[("target", target)])),
                }
            }
        }
        if self.use_power_plan {
            match diag {
                Some(d) if d.power_plan_optimized => {
                    rows.push(tf(
                        lang,
                        UiKey::PlanPowerAlready,
                        &[("plan", d.power_plan_name)],
                    ));
                }
                Some(d) if !d.power_plan_available => {
                    rows.push(tr(lang, UiKey::PlanPowerUnavailable).to_owned());
                }
                _ => rows.push(tr(lang, UiKey::PlanPowerSwitch).to_owned()),
            }
        }
        if self.use_ram_cleanup {
            rows.push(tr(lang, UiKey::PlanRamTrim).to_owned());
        }
        rows
    }
}
