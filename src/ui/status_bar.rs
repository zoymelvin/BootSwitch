use eframe::egui::{self, Align2, Painter, Rect, Stroke};

use super::icons;
use super::theme::Theme;
use crate::i18n::{I18n, Lang, UiString};
use crate::uefi::{BootState, short_boot_id};

pub const HEIGHT: f32 = 32.0;

pub fn draw(
    painter: &Painter,
    rect: Rect,
    compact: bool,
    lang: Lang,
    state: Option<&BootState>,
    mock: bool,
    has_priv: bool,
) {
    painter.rect_filled(rect, 0.0, Theme::BG_FOOTER);
    painter.hline(
        rect.x_range(),
        rect.top() + 0.5,
        Stroke::new(1.0, Theme::BORDER_SUBTLE),
    );
    let cy = rect.center().y;
    let mut x = rect.left() + 14.0;

    // System state: dot + label
    let dot_color = if mock {
        Theme::ACCENT_TEXT
    } else {
        Theme::STATUS_GREEN
    };
    painter.circle_filled(egui::pos2(x + 3.0, cy), 3.0, dot_color);
    x += 11.0;
    let label = if mock {
        I18n::get(lang, UiString::MockMode)
    } else {
        I18n::get(lang, UiString::UefiReady)
    };
    let r = painter.text(
        egui::pos2(x, cy),
        Align2::LEFT_CENTER,
        label,
        Theme::font(11.0),
        if mock {
            Theme::ACCENT_TEXT
        } else {
            Theme::TEXT_SECONDARY
        },
    );
    x = r.right() + 8.0;

    // Separator
    let sep = painter.text(
        egui::pos2(x, cy),
        Align2::LEFT_CENTER,
        "·",
        Theme::font(11.0),
        Theme::TEXT_MUTED,
    );
    x = sep.right() + 8.0;

    // Lock + GRUB Safe
    let lock_rect = Rect::from_center_size(egui::pos2(x + 5.0, cy), egui::vec2(11.0, 11.0));
    icons::draw_lock(painter, lock_rect, Theme::TEXT_SECONDARY);
    x += 15.0;
    let r = painter.text(
        egui::pos2(x, cy),
        Align2::LEFT_CENTER,
        I18n::get(lang, UiString::GrubSafe),
        Theme::font(11.0),
        Theme::TEXT_SECONDARY,
    );
    x = r.right() + 8.0;

    let sep = painter.text(
        egui::pos2(x, cy),
        Align2::LEFT_CENTER,
        "·",
        Theme::font(11.0),
        Theme::TEXT_MUTED,
    );
    x = sep.right() + 8.0;

    // Shield + privilege state
    let shield_rect = Rect::from_center_size(egui::pos2(x + 5.0, cy), egui::vec2(11.0, 12.0));
    let (priv_label, priv_color) = if has_priv {
        (
            I18n::get(
                lang,
                if cfg!(target_os = "windows") {
                    UiString::Admin
                } else {
                    UiString::NoPasswd
                },
            ),
            Theme::STATUS_GREEN,
        )
    } else {
        (
            I18n::get(
                lang,
                if cfg!(target_os = "windows") {
                    UiString::AdminNeeded
                } else {
                    UiString::HelperNeeded
                },
            ),
            Theme::STATUS_AMBER,
        )
    };
    icons::draw_shield(painter, shield_rect, priv_color);
    x += 15.0;
    let _ = x; // left side fits any width; right-aligned items below
    painter.text(
        egui::pos2(x, cy),
        Align2::LEFT_CENTER,
        priv_label,
        Theme::font(11.0),
        priv_color,
    );

    // Right side, right-aligned
    let mut rx = rect.right() - 12.0;
    let (next_text, next_color) = match state.and_then(|s| s.next.as_deref()) {
        Some(id) => (
            format!(
                "BootNext: {}",
                if cfg!(target_os = "windows") {
                    short_boot_id(id)
                } else {
                    id.to_string()
                }
            ),
            Theme::ACCENT_TEXT,
        ),
        None => (
            I18n::get(lang, UiString::BootNextEmpty).to_string(),
            Theme::TEXT_MUTED,
        ),
    };
    let r = painter.text(
        egui::pos2(rx, cy),
        Align2::RIGHT_CENTER,
        next_text,
        Theme::mono(10.5),
        next_color,
    );
    rx = r.left() - 12.0;

    if !compact {
        let order_text = match state {
            Some(s) if !s.order.is_empty() => {
                format!(
                    "{} {}",
                    I18n::get(lang, UiString::OrderPrefix),
                    if cfg!(target_os = "windows") {
                        s.order
                            .iter()
                            .map(|id| short_boot_id(id))
                            .collect::<Vec<_>>()
                            .join(",")
                    } else {
                        s.order.join(",")
                    }
                )
            }
            _ => format!("{} —", I18n::get(lang, UiString::OrderPrefix)),
        };
        painter.text(
            egui::pos2(rx, cy),
            Align2::RIGHT_CENTER,
            order_text,
            Theme::mono(10.5),
            Theme::TEXT_MUTED,
        );
    }
}
