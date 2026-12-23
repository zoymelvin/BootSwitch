use eframe::egui::{self, Align2, Color32, Painter, Rect, Sense, Stroke, StrokeKind, Ui};

use super::icons;
use super::theme::Theme;
use crate::i18n::Lang;

pub const HEIGHT: f32 = 42.0;
const BTN_HOVER: Color32 = egui::Color32::from_rgb(0x1D, 0x1D, 0x1D);
const CLOSE_HOVER: Color32 = egui::Color32::from_rgb(0x3A, 0x1F, 0x1F);

pub enum TitlebarAction {
    None,
    SetLang(Lang),
    ToggleCompact,
    Refresh,
    Settings,
    Close,
}

pub fn draw(ui: &Ui, painter: &Painter, rect: Rect, lang: Lang, compact: bool) -> TitlebarAction {
    painter.rect_filled(rect, 0.0, Theme::BG_WINDOW);
    painter.hline(
        rect.x_range(),
        rect.bottom() - 0.5,
        Stroke::new(1.0, Theme::BORDER_SUBTLE),
    );
    let cy = rect.center().y;

    // Left: logo + name + UEFI pill
    icons::draw_app_logo(
        painter,
        egui::pos2(rect.left() + 22.0, cy),
        18.0,
        Color32::from_rgb(0xED, 0xED, 0xED),
        Color32::from_rgb(0x3A, 0x73, 0xAE),
        Color32::from_rgb(0x6F, 0xA0, 0xD0),
    );
    let title_rect = painter.text(
        egui::pos2(rect.left() + 40.0, cy),
        Align2::LEFT_CENTER,
        "BootSwitch",
        Theme::font(13.5),
        Theme::TEXT_PRIMARY,
    );
    let pill = Rect::from_min_size(
        egui::pos2(title_rect.right() + 8.0, cy - 8.0),
        egui::vec2(34.0, 16.0),
    );
    painter.rect(
        pill,
        4.0,
        Theme::BG_WINDOW,
        Stroke::new(1.0, Theme::BORDER_SUBTLE),
        StrokeKind::Inside,
    );
    painter.text(
        pill.center(),
        Align2::CENTER_CENTER,
        "UEFI",
        Theme::mono(9.0),
        Theme::ACCENT_TEXT,
    );

    // Right controls, right-to-left.
    let btn_h = 26.0;
    let y0 = cy - btn_h * 0.5;
    let mut x = rect.right() - 8.0;
    let close_rect = Rect::from_min_size(egui::pos2(x - 28.0, y0), egui::vec2(28.0, btn_h));
    x -= 32.0;
    let gear_rect = Rect::from_min_size(egui::pos2(x - 28.0, y0), egui::vec2(28.0, btn_h));
    x -= 32.0;
    let refresh_rect = Rect::from_min_size(egui::pos2(x - 28.0, y0), egui::vec2(28.0, btn_h));
    x -= 32.0;
    let compact_rect = Rect::from_min_size(egui::pos2(x - 28.0, y0), egui::vec2(28.0, btn_h));
    x -= 34.0;
    let lang_rect = Rect::from_min_size(egui::pos2(x - 62.0, cy - 12.0), egui::vec2(62.0, 24.0));

    // Drag region left of controls.
    let drag_rect = Rect::from_min_max(rect.min, egui::pos2(lang_rect.left() - 6.0, rect.bottom()));
    let drag = ui.interact(
        drag_rect,
        ui.scope_id().with("titlebar_drag"),
        Sense::click_and_drag(),
    );
    if drag.drag_started() {
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
    }

    let mut action = TitlebarAction::None;

    // Language segmented pill
    let seg_w = lang_rect.width() * 0.5;
    let en_rect = Rect::from_min_size(lang_rect.min, egui::vec2(seg_w, lang_rect.height()));
    let id_rect = Rect::from_min_size(
        egui::pos2(lang_rect.left() + seg_w, lang_rect.top()),
        egui::vec2(seg_w, lang_rect.height()),
    );
    let en_resp = ui.interact(en_rect, ui.scope_id().with("lang_en"), Sense::click());
    let id_resp = ui.interact(id_rect, ui.scope_id().with("lang_id"), Sense::click());
    if en_resp.clicked() {
        action = TitlebarAction::SetLang(Lang::En);
    } else if id_resp.clicked() {
        action = TitlebarAction::SetLang(Lang::Id);
    }
    painter.rect(
        lang_rect,
        6.0,
        Theme::BG_BACKDROP,
        Stroke::new(1.0, Theme::BORDER_SUBTLE),
        StrokeKind::Inside,
    );
    for (seg, active, label, resp) in [
        (en_rect, lang == Lang::En, "EN", &en_resp),
        (id_rect, lang == Lang::Id, "ID", &id_resp),
    ] {
        if active {
            painter.rect_filled(seg.shrink(2.0), 4.0, Theme::BORDER_CARD);
        } else if resp.hovered() {
            painter.rect_filled(seg.shrink(2.0), 4.0, Theme::BG_CARD);
        }
        let color = if active {
            Theme::TEXT_PRIMARY
        } else {
            Theme::TEXT_MUTED
        };
        painter.text(
            seg.center(),
            Align2::CENTER_CENTER,
            label,
            Theme::mono(10.0),
            color,
        );
    }
    painter.vline(
        lang_rect.center().x,
        (lang_rect.top() + 5.0)..=(lang_rect.bottom() - 5.0),
        Stroke::new(1.0, Theme::BORDER_SUBTLE),
    );

    // Icon buttons
    let icon_color = |hovered: bool| {
        if hovered {
            Theme::TEXT_PRIMARY
        } else {
            Theme::TEXT_SECONDARY
        }
    };

    let resp = ui
        .interact(
            compact_rect,
            ui.scope_id().with("tb_compact"),
            Sense::click(),
        )
        .on_hover_text("Compact mode (Ctrl+M)");
    if resp.hovered() {
        painter.rect_filled(compact_rect, 6.0, BTN_HOVER);
    }
    icons::draw_resize_toggle(painter, compact_rect, icon_color(resp.hovered()));
    let _ = compact;
    if resp.clicked() {
        action = TitlebarAction::ToggleCompact;
    }

    let resp = ui
        .interact(
            refresh_rect,
            ui.scope_id().with("tb_refresh"),
            Sense::click(),
        )
        .on_hover_text("Refresh (F5)");
    if resp.hovered() {
        painter.rect_filled(refresh_rect, 6.0, BTN_HOVER);
    }
    icons::draw_refresh(
        painter,
        refresh_rect.center(),
        6.2,
        icon_color(resp.hovered()),
    );
    if resp.clicked() {
        action = TitlebarAction::Refresh;
    }

    let resp = ui
        .interact(gear_rect, ui.scope_id().with("tb_gear"), Sense::click())
        .on_hover_text("Settings");
    if resp.hovered() {
        painter.rect_filled(gear_rect, 6.0, BTN_HOVER);
    }
    icons::draw_gear(painter, gear_rect.center(), 6.6, icon_color(resp.hovered()));
    if resp.clicked() {
        action = TitlebarAction::Settings;
    }

    let resp = ui
        .interact(close_rect, ui.scope_id().with("tb_close"), Sense::click())
        .on_hover_text("Close (Esc)");
    if resp.hovered() {
        painter.rect_filled(close_rect, 6.0, CLOSE_HOVER);
    }
    let close_color = if resp.hovered() {
        Color32::from_rgb(0xE0, 0x8A, 0x8A)
    } else {
        Theme::TEXT_SECONDARY
    };
    icons::draw_close(painter, close_rect.center(), 10.0, close_color);
    if resp.clicked() {
        action = TitlebarAction::Close;
    }

    action
}
