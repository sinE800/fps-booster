//! Styles, couleurs et composants visuels egui.

use eframe::egui::{self, Color32, RichText, Stroke};
use windows::Win32::System::SystemInformation::GetLocalTime;

use super::model::*;
use crate::i18n::{tr, Language, UiKey};

/// Heure locale courante, stockée sans format pour un affichage par langue.
pub(super) fn local_timestamp() -> Timestamp {
    // SAFETY: GetLocalTime ne prend aucun pointeur et remplit une structure SYSTEMTIME.
    let time = unsafe { GetLocalTime() };
    Timestamp {
        day: time.wDay,
        month: time.wMonth,
        year: time.wYear,
        hour: time.wHour,
        minute: time.wMinute,
        second: time.wSecond,
    }
}

pub(super) fn score_label(score: u8, lang: Language) -> &'static str {
    if score >= 85 {
        tr(lang, UiKey::ScoreReady)
    } else if score >= 60 {
        tr(lang, UiKey::ScoreGood)
    } else if score >= 40 {
        tr(lang, UiKey::ScorePrepare)
    } else {
        tr(lang, UiKey::ScoreOptimize)
    }
}

pub(super) fn score_color(score: u8) -> Color32 {
    if score >= 80 {
        SUCCESS
    } else if score >= 60 {
        ACCENT
    } else if score >= 40 {
        WARNING
    } else {
        DANGER
    }
}

/// Jauge en arc du score de préparation (240° ouverts vers le bas).
/// Le nombre du score reste un libellé réel à côté : la jauge est décorative.
pub(super) fn score_gauge(ui: &mut egui::Ui, score: u8, color: Color32) {
    let size = egui::vec2(124.0, 82.0);
    let (rect, _response) = ui.allocate_exact_size(size, egui::Sense::hover());
    let center = egui::pos2(rect.center().x, rect.center().y + 12.0);
    let radius = 44.0_f32;
    let start_deg = 150.0_f32;
    let sweep_deg = 240.0_f32;
    let fraction =
        (f32::from(score) / f32::from(crate::optimizer::diagnostic::SCORE_MAX)).clamp(0.0, 1.0);
    let painter = ui.painter();

    let draw_arc = |from: f32, to: f32, stroke: egui::Stroke| {
        let mut points = Vec::with_capacity(33);
        for step in 0..=32 {
            let t = step as f32 / 32.0;
            let angle = (from + (to - from) * t).to_radians();
            points.push(egui::pos2(
                center.x + radius * angle.cos(),
                center.y - radius * angle.sin(),
            ));
        }
        let first = points[0];
        let last = points[points.len() - 1];
        painter.add(egui::Shape::line(points, stroke));
        painter.circle_filled(first, stroke.width / 2.0, stroke.color);
        painter.circle_filled(last, stroke.width / 2.0, stroke.color);
    };

    draw_arc(
        start_deg,
        start_deg + sweep_deg,
        egui::Stroke::new(9.0, BORDER),
    );
    if fraction > 0.0 {
        draw_arc(
            start_deg,
            start_deg + sweep_deg * fraction,
            egui::Stroke::new(9.0, color),
        );
    }
}

pub(super) fn configure_style(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = BG;
    visuals.window_fill = BG;
    visuals.extreme_bg_color = INPUT_BG;
    visuals.faint_bg_color = CARD;

    visuals.widgets.noninteractive.bg_fill = CARD;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT);

    visuals.widgets.inactive.bg_fill = INPUT_BG;
    visuals.widgets.inactive.weak_bg_fill = Color32::from_rgb(25, 35, 53);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT);

    visuals.widgets.hovered.bg_fill = Color32::from_rgb(32, 46, 70);
    visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(32, 46, 70);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, Color32::WHITE);

    visuals.widgets.active.bg_fill = Color32::from_rgb(40, 57, 86);
    visuals.widgets.active.weak_bg_fill = Color32::from_rgb(40, 57, 86);
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, ACCENT);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);

    // Widget désactivé : gris neutre, lisible et clairement inactif.
    visuals.widgets.open.bg_fill = Color32::from_rgb(25, 35, 53);
    visuals.widgets.open.weak_bg_fill = Color32::from_rgb(25, 35, 53);
    visuals.widgets.open.bg_stroke = Stroke::new(1.0, BORDER);
    visuals.widgets.open.fg_stroke = Stroke::new(1.0, TEXT);

    visuals.selection.bg_fill = Color32::from_rgb(26, 58, 86);
    visuals.selection.stroke = Stroke::new(1.0, ACCENT);
    visuals.hyperlink_color = ACCENT;

    ctx.set_theme(egui::ThemePreference::Dark);
    ctx.set_visuals(visuals);

    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = egui::vec2(10.0, 8.0);
        style.spacing.button_padding = egui::vec2(12.0, 7.0);
        style.spacing.interact_size.y = 30.0;
        style.text_styles.insert(
            egui::TextStyle::Heading,
            egui::FontId::new(22.0, egui::FontFamily::Proportional),
        );
        style.text_styles.insert(
            egui::TextStyle::Body,
            egui::FontId::new(14.5, egui::FontFamily::Proportional),
        );
        style.text_styles.insert(
            egui::TextStyle::Button,
            egui::FontId::new(14.5, egui::FontFamily::Proportional),
        );
        style.text_styles.insert(
            egui::TextStyle::Monospace,
            egui::FontId::new(13.0, egui::FontFamily::Monospace),
        );
    });
}

pub(super) fn card<R>(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(egui::CornerRadius::same(14))
        .inner_margin(egui::Margin::same(16))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add_contents(ui)
        })
        .inner
}

pub(super) fn section_title(ui: &mut egui::Ui, number: &str, title: &str) {
    ui.horizontal(|ui| {
        egui::Frame::new()
            .fill(Color32::from_rgb(20, 41, 61))
            .corner_radius(egui::CornerRadius::same(7))
            .inner_margin(egui::Margin::symmetric(8, 3))
            .show(ui, |ui| {
                ui.label(RichText::new(number).size(13.0).strong().color(ACCENT));
            });
        ui.label(RichText::new(title).size(16.5).strong().color(TEXT));
    });
}

pub(super) fn option_row(ui: &mut egui::Ui, checked: &mut bool, title: &str, description: &str) {
    let is_checked = *checked;
    let fill = if is_checked {
        Color32::from_rgb(16, 29, 43)
    } else {
        INPUT_BG
    };
    let border = if is_checked {
        Color32::from_rgb(36, 74, 102)
    } else {
        BORDER
    };

    egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0, border))
        .corner_radius(egui::CornerRadius::same(10))
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.checkbox(
                checked,
                RichText::new(title).size(14.5).strong().color(TEXT),
            );
            ui.add_space(2.0);
            ui.indent(title, |ui| {
                ui.label(RichText::new(description).size(13.0).color(MUTED));
            });
        });
}

/// Ligne de l'option Auto-boost. Retourne vrai si la case a été modifiée.
pub(super) fn auto_boost_row(
    ui: &mut egui::Ui,
    checked: &mut bool,
    has_target: bool,
    lang: Language,
) -> bool {
    let is_checked = *checked;
    let fill = if is_checked {
        Color32::from_rgb(14, 34, 52)
    } else {
        INPUT_BG
    };
    let border = if is_checked { ACCENT } else { BORDER };
    let mut changed = false;

    egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0, border))
        .corner_radius(egui::CornerRadius::same(10))
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let response = ui.checkbox(
                    checked,
                    RichText::new(tr(lang, UiKey::AutoTitle))
                        .size(14.5)
                        .strong()
                        .color(TEXT),
                );
                if response.changed() {
                    changed = true;
                }
                let active = *checked;
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    badge(
                        ui,
                        tr(lang, UiKey::AutoBadge),
                        if active { ACCENT } else { MUTED },
                    );
                });
            });
            ui.add_space(2.0);
            ui.indent("auto_boost", |ui| {
                ui.label(
                    RichText::new(tr(lang, UiKey::AutoDesc))
                        .size(13.0)
                        .color(MUTED),
                );
                if *checked && !has_target {
                    ui.label(
                        RichText::new(tr(lang, UiKey::AutoNeedsTarget))
                            .size(13.0)
                            .color(WARNING),
                    );
                }
            });
        });

    changed
}

pub(super) fn preset_button(ui: &mut egui::Ui, label: &str, tooltip: &str) -> bool {
    let button = egui::Button::new(RichText::new(label).size(13.0).color(TEXT))
        .fill(INPUT_BG)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(egui::CornerRadius::same(8));

    ui.add(button).on_hover_text(tooltip).clicked()
}

pub(super) fn badge(ui: &mut egui::Ui, text: &str, color: Color32) {
    egui::Frame::new()
        .fill(Color32::from_rgb(16, 24, 37))
        .stroke(Stroke::new(1.0, color))
        .corner_radius(egui::CornerRadius::same(20))
        .inner_margin(egui::Margin::symmetric(12, 5))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(13.0).strong().color(color));
        });
}

pub(super) fn status_chip(ui: &mut egui::Ui, text: &str, color: Color32) {
    egui::Frame::new()
        .fill(Color32::from_rgb(15, 26, 40))
        .stroke(Stroke::new(1.0, color))
        .corner_radius(egui::CornerRadius::same(9))
        .inner_margin(egui::Margin::symmetric(10, 4))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(13.0).strong().color(color));
        });
}

pub(super) fn score_chip(ui: &mut egui::Ui, label: &str, points: u8, max: u8) {
    let complete = points == max;
    let color = if complete {
        SUCCESS
    } else if points > 0 {
        WARNING
    } else {
        MUTED
    };
    egui::Frame::new()
        .fill(Color32::from_rgb(13, 22, 35))
        .stroke(Stroke::new(1.0, color))
        .corner_radius(egui::CornerRadius::same(9))
        .inner_margin(egui::Margin::symmetric(9, 4))
        .show(ui, |ui| {
            ui.label(
                RichText::new(format!("{label} · {points}/{max}"))
                    .size(13.0)
                    .strong()
                    .color(color),
            );
        });
}

pub(super) fn hint_line(ui: &mut egui::Ui, text: &str, color: Color32) {
    ui.add(egui::Label::new(RichText::new(text).size(13.0).color(color)).wrap());
}
