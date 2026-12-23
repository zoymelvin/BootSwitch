use eframe::egui::{self, Align2, CornerRadius, Painter, Rect, Sense, Stroke, StrokeKind, Ui};

use super::cards::CardTarget;
use super::icons;
use super::theme::Theme;
use crate::i18n::{I18n, Lang, UiString};

pub enum ActionBarAction {
    None,
    Primary,
    Chevron,
}

pub fn primary_label(
    lang: Lang,
    selected: CardTarget,
    running: Option<CardTarget>,
) -> &'static str {
    match selected {
        CardTarget::CachyOs => {
            if running == Some(CardTarget::CachyOs) {
                I18n::get(lang, UiString::RebootToGrub)
            } else {
                I18n::get(lang, UiString::RestartToCachyOs)
            }
        }
        CardTarget::Windows => I18n::get(lang, UiString::RestartToWindows),
    }
}

pub fn draw(
    ui: &Ui,
    painter: &Painter,
    rect: Rect,
    compact: bool,
    lang: Lang,
    selected: CardTarget,
    running: Option<CardTarget>,
) -> ActionBarAction {
    let chev_w = 42.0;
    let chev_rect = Rect::from_min_max(egui::pos2(rect.right() - chev_w, rect.top()), rect.max);
    let main_rect = Rect::from_min_max(rect.min, egui::pos2(chev_rect.left(), rect.bottom()));

    let main_resp = ui.interact(main_rect, ui.scope_id().with("action_main"), Sense::click());
    let chev_resp = ui.interact(
        chev_rect,
        ui.scope_id().with("action_chevron"),
        Sense::click(),
    );

    let radius = 8.0;
    painter.rect_filled(rect, radius, Theme::ACCENT_PRIMARY);

    let left_radius = CornerRadius {
        nw: 8,
        sw: 8,
        ne: 0,
        se: 0,
    };
    let right_radius = CornerRadius {
        nw: 0,
        sw: 0,
        ne: 8,
        se: 8,
    };
    if main_resp.hovered() || main_resp.is_pointer_button_down_on() {
        let fill = if main_resp.is_pointer_button_down_on() {
            Theme::ACCENT_PRESSED
        } else {
            Theme::ACCENT_HOVER
        };
        painter.rect_filled(main_rect, left_radius, fill);
    }
    if chev_resp.hovered() || chev_resp.is_pointer_button_down_on() {
        let fill = if chev_resp.is_pointer_button_down_on() {
            Theme::ACCENT_PRESSED
        } else {
            Theme::ACCENT_HOVER
        };
        painter.rect_filled(chev_rect, right_radius, fill);
    }

    // Divider
    painter.vline(
        chev_rect.left(),
        (rect.top() + 8.0)..=(rect.bottom() - 8.0),
        Stroke::new(1.0, egui::Color32::from_white_alpha(38)),
    );

    let cy = rect.center().y;
    let power_x = rect.left() + if compact { 22.0 } else { 26.0 };
    icons::draw_power_restart(painter, egui::pos2(power_x, cy), 6.5, Theme::TEXT_BTN);

    let label = primary_label(lang, selected, running);
    let label_rect = painter.text(
        egui::pos2(rect.left() + if compact { 38.0 } else { 44.0 }, cy),
        Align2::LEFT_CENTER,
        label,
        Theme::font(13.0),
        Theme::TEXT_BTN,
    );

    // Enter hint chip
    let chip_rect = Rect::from_min_size(
        egui::pos2(label_rect.right() + 10.0, cy - 8.0),
        egui::vec2(36.0, 16.0),
    );
    if chip_rect.right() < chev_rect.left() - 10.0 {
        painter.rect(
            chip_rect,
            4.0,
            egui::Color32::TRANSPARENT,
            Stroke::new(1.0, egui::Color32::from_white_alpha(60)),
            StrokeKind::Inside,
        );
        painter.text(
            chip_rect.center(),
            Align2::CENTER_CENTER,
            "Enter",
            Theme::mono(9.0),
            egui::Color32::from_white_alpha(170),
        );
    }

    icons::draw_chevron_down(painter, chev_rect.center(), 12.0, Theme::TEXT_BTN);

    if main_resp.clicked() {
        ActionBarAction::Primary
    } else if chev_resp.clicked() {
        ActionBarAction::Chevron
    } else {
        ActionBarAction::None
    }
}
