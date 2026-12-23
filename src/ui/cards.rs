use eframe::egui::{self, Align2, Painter, Rect, Sense, Stroke, StrokeKind, Ui};

use super::icons;
use super::theme::Theme;
use crate::i18n::{I18n, Lang, UiString};
use crate::uefi::BootState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardTarget {
    CachyOs,
    Windows,
}

impl CardTarget {
    pub fn toggled(self) -> Self {
        match self {
            Self::CachyOs => Self::Windows,
            Self::Windows => Self::CachyOs,
        }
    }
}

pub fn draw(
    ui: &Ui,
    painter: &Painter,
    area: Rect,
    compact: bool,
    lang: Lang,
    state: Option<&BootState>,
    selected: CardTarget,
) -> Option<CardTarget> {
    let gap = if compact { 10.0 } else { 14.0 };
    let w = (area.width() - gap) * 0.5;
    let h = area.height();
    let left = Rect::from_min_size(area.min, egui::vec2(w, h));
    let right = Rect::from_min_size(
        egui::pos2(area.left() + w + gap, area.top()),
        egui::vec2(w, h),
    );

    let mut clicked = None;
    if draw_card(
        ui,
        painter,
        left,
        compact,
        lang,
        state,
        CardTarget::CachyOs,
        selected,
    ) {
        clicked = Some(CardTarget::CachyOs);
    }
    if draw_card(
        ui,
        painter,
        right,
        compact,
        lang,
        state,
        CardTarget::Windows,
        selected,
    ) {
        clicked = Some(CardTarget::Windows);
    }
    clicked
}

#[allow(clippy::too_many_arguments)]
fn draw_card(
    ui: &Ui,
    painter: &Painter,
    rect: Rect,
    compact: bool,
    lang: Lang,
    state: Option<&BootState>,
    target: CardTarget,
    selected: CardTarget,
) -> bool {
    let resp = ui.interact(
        rect,
        ui.scope_id().with(("card", target as u8)),
        Sense::click(),
    );
    let is_selected = target == selected;
    let hovered = resp.hovered();

    let id = state.and_then(|s| match target {
        CardTarget::CachyOs => s.linux_id.as_deref(),
        CardTarget::Windows => s.windows_id.as_deref(),
    });
    let running = match (state.and_then(|s| s.current.as_deref()), id) {
        (Some(cur), Some(id)) => cur == id,
        _ => false,
    };

    let fill = if is_selected || hovered {
        Theme::BG_CARD_HOVER
    } else {
        Theme::BG_CARD
    };
    let border = if is_selected {
        Stroke::new(1.5, Theme::ACCENT_PRIMARY)
    } else if hovered {
        Stroke::new(1.0, Theme::BORDER_HOVER)
    } else {
        Stroke::new(1.0, Theme::BORDER_CARD)
    };
    painter.rect(rect, 10.0, fill, border, StrokeKind::Inside);

    // Running pill (top-left)
    if running {
        let pill = Rect::from_min_size(
            egui::pos2(rect.left() + 12.0, rect.top() + 12.0),
            egui::vec2(68.0, 18.0),
        );
        painter.rect(
            pill,
            4.0,
            Theme::BG_WINDOW,
            Stroke::new(1.0, Theme::BORDER_SUBTLE),
            StrokeKind::Inside,
        );
        painter.circle_filled(
            egui::pos2(pill.left() + 11.0, pill.center().y),
            3.0,
            Theme::STATUS_GREEN,
        );
        painter.text(
            egui::pos2(pill.left() + 19.0, pill.center().y),
            Align2::LEFT_CENTER,
            I18n::get(lang, UiString::CurrentBadge),
            Theme::mono(8.8),
            Theme::TEXT_SECONDARY,
        );
    }

    // Selected check badge (top-right)
    if is_selected {
        icons::draw_check_badge(
            painter,
            egui::pos2(rect.right() - 18.0, rect.top() + 18.0),
            7.5,
        );
    }

    let dense = rect.height() < 110.0;
    let ultra = rect.height() < 72.0;

    // Icon
    let icon_size = if ultra {
        16.0
    } else if dense {
        22.0
    } else if compact {
        30.0
    } else {
        42.0
    };
    let icon_top = rect.top()
        + if ultra {
            4.0
        } else if dense {
            8.0
        } else if compact {
            36.0
        } else {
            34.0
        };
    let icon_rect = Rect::from_center_size(
        egui::pos2(rect.center().x, icon_top + icon_size * 0.5),
        egui::vec2(icon_size, icon_size),
    );
    let icon_color = if is_selected {
        Theme::ACCENT_TEXT
    } else if running {
        Theme::TEXT_PRIMARY
    } else {
        Theme::ICON_IDLE
    };
    match target {
        CardTarget::CachyOs => icons::draw_cachyos_icon(painter, icon_rect, icon_color),
        CardTarget::Windows => {
            let c = if is_selected || running {
                Theme::TEXT_PRIMARY
            } else {
                Theme::ICON_IDLE
            };
            icons::draw_windows_icon(painter, icon_rect, c);
        }
    }

    // Title
    let title = match target {
        CardTarget::CachyOs => "CachyOS",
        CardTarget::Windows => "Windows 11",
    };
    let title_color = if is_selected || running {
        Theme::TEXT_PRIMARY
    } else {
        Theme::TEXT_SECONDARY
    };
    let title_gap = if ultra {
        1.5
    } else if dense {
        2.5
    } else if compact {
        5.0
    } else {
        8.0
    };
    let title_font = if ultra {
        Theme::font(11.0)
    } else if dense {
        Theme::font(12.5)
    } else {
        Theme::font(14.0)
    };
    let title_rect = painter.text(
        egui::pos2(rect.center().x, icon_rect.bottom() + title_gap),
        Align2::CENTER_TOP,
        title,
        title_font,
        title_color,
    );

    // Mono row
    let mono_text = match id {
        Some(id) => {
            let kind = match target {
                CardTarget::CachyOs => "GRUB",
                CardTarget::Windows => "BOOTMGFW",
            };
            format!("Boot{id} · {kind}")
        }
        None => I18n::get(lang, UiString::NotFound).to_string(),
    };
    let mono_font = if ultra {
        Theme::mono(8.5)
    } else if dense {
        Theme::mono(9.0)
    } else {
        Theme::mono(10.5)
    };
    let mono_rect = painter.text(
        egui::pos2(
            rect.center().x,
            title_rect.bottom() + if dense { 1.5 } else { 3.0 },
        ),
        Align2::CENTER_TOP,
        mono_text,
        mono_font,
        Theme::TEXT_MUTED,
    );

    // Short status text (Full mode only)
    if !compact && !dense {
        let (status, color) = if running {
            (I18n::get(lang, UiString::CurrentBoot), Theme::STATUS_GREEN)
        } else if is_selected {
            (
                I18n::get(lang, UiString::SelectedTarget),
                Theme::ACCENT_TEXT,
            )
        } else {
            (I18n::get(lang, UiString::Available), Theme::TEXT_MUTED)
        };
        painter.text(
            egui::pos2(rect.center().x, mono_rect.bottom() + 4.0),
            Align2::CENTER_TOP,
            status,
            Theme::font(11.0),
            color,
        );
    }

    resp.clicked()
}
