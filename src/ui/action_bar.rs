use eframe::egui::{
    self, Align2, Context, CornerRadius, Frame, Id, Margin, Painter, Rect, Sense, Stroke,
    StrokeKind, Ui, Vec2,
};

use super::cards::CardTarget;
use super::icons;
use super::theme::Theme;
use crate::i18n::{I18n, Lang, UiString};

pub enum ActionBarAction {
    None,
    Primary,
    Chevron,
    CancelCountdown,
}

pub struct CountdownView {
    pub text: String,
    /// Elapsed fraction in 0..=1; fills left to right.
    pub progress: f32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PopupItem {
    SetNextOnly,
    Countdown,
    DryRun,
}

pub enum PopupAction {
    None,
    Item(PopupItem),
}

pub struct PopoverResult {
    pub rect: Rect,
    pub action: PopupAction,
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
    lang: Lang,
    selected: CardTarget,
    running: Option<CardTarget>,
    countdown: Option<&CountdownView>,
) -> ActionBarAction {
    if let Some(view) = countdown {
        let resp = ui
            .interact(rect, ui.scope_id().with("action_main"), Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        painter.rect_filled(rect, 8.0, Theme::COUNTDOWN_TRACK);
        let p = view.progress.clamp(0.0, 1.0);
        if p > 0.0 {
            let fill = Rect::from_min_size(rect.min, egui::vec2(rect.width() * p, rect.height()));
            let radius = CornerRadius {
                nw: 8,
                sw: 8,
                ne: if p > 0.999 { 8 } else { 0 },
                se: if p > 0.999 { 8 } else { 0 },
            };
            painter.rect_filled(fill, radius, Theme::COUNTDOWN_FILL);
        }
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            &view.text,
            Theme::font(13.0),
            Theme::TEXT_BTN,
        );
        let chip = Rect::from_min_size(
            egui::pos2(rect.right() - 44.0, rect.center().y - 8.0),
            egui::vec2(30.0, 16.0),
        );
        painter.rect(
            chip,
            4.0,
            egui::Color32::TRANSPARENT,
            Stroke::new(1.0, egui::Color32::from_white_alpha(60)),
            StrokeKind::Inside,
        );
        painter.text(
            chip.center(),
            Align2::CENTER_CENTER,
            "Esc",
            Theme::mono(9.0),
            egui::Color32::from_white_alpha(190),
        );
        return if resp.clicked() {
            ActionBarAction::CancelCountdown
        } else {
            ActionBarAction::None
        };
    }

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

    let cy = main_rect.center().y;
    let label = primary_label(lang, selected, running);
    let font = Theme::font(13.0);
    let label_w = painter
        .layout_no_wrap(label.to_owned(), font.clone(), Theme::TEXT_BTN)
        .size()
        .x;
    let icon_w = 13.0;
    let gap = 8.0;
    let content_w = icon_w + gap + label_w;
    let start_x = main_rect.center().x - content_w * 0.5;
    let power_x = start_x + 6.5;
    icons::draw_power_restart(painter, egui::pos2(power_x, cy), 6.5, Theme::TEXT_BTN);
    painter.text(
        egui::pos2(start_x + icon_w + gap, cy),
        Align2::LEFT_CENTER,
        label,
        font,
        Theme::TEXT_BTN,
    );

    // Enter hint chip, right-aligned before the divider.
    let chip_rect = Rect::from_min_size(
        egui::pos2(chev_rect.left() - 12.0 - 36.0, cy - 8.0),
        egui::vec2(36.0, 16.0),
    );
    if chip_rect.left() > start_x + content_w + 10.0 {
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

/// Foreground popover anchored above the split button, measured from the
/// window's bottom-right corner.
pub fn draw_popover(
    ctx: &Context,
    offset_from_bottom_right: Vec2,
    lang: Lang,
    countdown_secs: u8,
) -> PopoverResult {
    let width = 238.0;
    let items: Vec<(PopupItem, &str, &'static str)> = vec![
        (
            PopupItem::SetNextOnly,
            "pin",
            I18n::get(lang, UiString::SetBootNextOnly),
        ),
        (
            PopupItem::Countdown,
            "clock",
            I18n::get(lang, UiString::CountdownMenuFmt),
        ),
        (
            PopupItem::DryRun,
            "terminal",
            I18n::get(lang, UiString::DryRunMenuLabel),
        ),
    ];
    let mut selected = PopupAction::None;
    let response = egui::Area::new(Id::unique("bootswitch_split_popover"))
        .order(egui::Order::Foreground)
        .anchor(Align2::RIGHT_BOTTOM, offset_from_bottom_right)
        .show(ctx, |ui| {
            Frame::new()
                .fill(Theme::BG_POPOVER)
                .stroke(Stroke::new(1.0, Theme::POPOVER_BORDER))
                .corner_radius(CornerRadius::same(8))
                .inner_margin(Margin::same(6))
                .show(ui, |ui| {
                    ui.set_width(width);
                    for (item, icon, label) in items {
                        let (rect, resp) =
                            ui.allocate_exact_size(egui::vec2(width, 30.0), Sense::click());
                        if resp.hovered() {
                            ui.painter().rect_filled(rect, 5.0, Theme::BG_CARD_HOVER);
                        }
                        let cy = rect.center().y;
                        let ic = if resp.hovered() {
                            Theme::ACCENT_TEXT
                        } else {
                            Theme::TEXT_SECONDARY
                        };
                        let center = egui::pos2(rect.left() + 14.0, cy);
                        match icon {
                            "pin" => icons::draw_pin(ui.painter(), center, 11.0, ic),
                            "clock" => icons::draw_clock(ui.painter(), center, 6.2, ic),
                            _ => icons::draw_terminal(ui.painter(), center, 9.0, ic),
                        }
                        let text = if item == PopupItem::Countdown {
                            label.replace("{}", &countdown_secs.to_string())
                        } else {
                            label.to_string()
                        };
                        ui.painter().text(
                            egui::pos2(rect.left() + 30.0, cy),
                            Align2::LEFT_CENTER,
                            text,
                            Theme::font(11.5),
                            if resp.hovered() {
                                Theme::TEXT_PRIMARY
                            } else {
                                Theme::TEXT_SECONDARY
                            },
                        );
                        if resp.clicked() {
                            selected = PopupAction::Item(item);
                        }
                    }
                });
        });
    PopoverResult {
        rect: response.response.rect,
        action: selected,
    }
}
