use eframe::egui::{
    self, Align2, Color32, Id, Painter, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2,
};

use crate::i18n::{I18n, Lang, UiString as S};
use crate::uefi::short_boot_id;
use crate::ui::icons;
use crate::ui::theme::Theme;

pub const BANNER_H: f32 = 34.0;
pub const BANNER_GAP: f32 = 8.0;

pub fn height_for(count: usize) -> f32 {
    if count == 0 {
        0.0
    } else {
        count as f32 * BANNER_H + (count - 1) as f32 * BANNER_GAP
    }
}

pub struct BannerData<'a> {
    /// Restore-order command for the hijack banner. Copy-only; never executed.
    pub hijack_fix: Option<&'a str>,
    /// Active BootNext formatted as (boot id, entry label).
    pub next_locked: Option<(&'a str, &'a str)>,
    pub error: Option<&'a str>,
    pub helper_warning: bool,
}

impl BannerData<'_> {
    pub fn count(&self) -> usize {
        usize::from(self.hijack_fix.is_some())
            + usize::from(self.next_locked.is_some())
            + usize::from(self.error.is_some() || self.helper_warning)
    }

    pub fn height(&self) -> f32 {
        height_for(self.count())
    }
}

pub enum BannerAction {
    None,
    CopyFix(String),
    CopySetup,
    ResetNext,
    DismissError,
}

fn small_button(
    ui: &Ui,
    painter: &Painter,
    rect: Rect,
    label: &str,
    id_salt: (&'static str, usize),
    accent: Color32,
) -> bool {
    let resp = ui
        .interact(rect, Id::unique(id_salt.0), Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    let bg = if resp.hovered() {
        Theme::BORDER_CARD
    } else {
        Theme::BG_CARD
    };
    painter.rect(
        rect,
        4.0,
        bg,
        Stroke::new(
            1.0,
            if resp.hovered() {
                accent
            } else {
                Theme::BORDER_HOVER
            },
        ),
        StrokeKind::Inside,
    );
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        Theme::font(10.5),
        Theme::TEXT_PRIMARY,
    );
    resp.clicked()
}

pub fn draw(ui: &Ui, painter: &Painter, rect: Rect, lang: Lang, data: &BannerData) -> BannerAction {
    let mut y = rect.top();
    let mut idx = 0usize;
    let mut action = BannerAction::None;

    if let Some(fix) = data.hijack_fix {
        let row = Rect::from_min_size(pos2(rect.left(), y), vec2(rect.width(), BANNER_H));
        painter.rect(
            row,
            4.0,
            Theme::BANNER_WARN_BG,
            Stroke::new(1.0, Theme::STATUS_AMBER),
            StrokeKind::Inside,
        );
        let icon_rect =
            Rect::from_center_size(pos2(row.left() + 17.0, row.center().y), vec2(13.0, 13.0));
        icons::draw_warning_triangle(painter, icon_rect, Theme::STATUS_AMBER);
        let btn = Rect::from_min_size(
            pos2(row.right() - 90.0, row.center().y - 12.0),
            vec2(82.0, 24.0),
        );
        let clip = Rect::from_min_max(
            pos2(row.left() + 30.0, row.top()),
            pos2(btn.left() - 8.0, row.bottom()),
        );
        painter.with_clip_rect(clip).text(
            pos2(row.left() + 32.0, row.center().y),
            Align2::LEFT_CENTER,
            I18n::get(lang, S::HijackFixNotice),
            Theme::font(10.5),
            Theme::TEXT_PRIMARY,
        );
        if small_button(
            ui,
            painter,
            btn,
            I18n::get(lang, S::CopyFix),
            ("banner_fix", idx),
            Theme::STATUS_AMBER,
        ) {
            action = BannerAction::CopyFix(fix.to_string());
        }
        y += BANNER_H + BANNER_GAP;
        idx += 1;
    }

    if let Some((id, label)) = data.next_locked {
        let row = Rect::from_min_size(pos2(rect.left(), y), vec2(rect.width(), BANNER_H));
        painter.rect(
            row,
            4.0,
            Theme::BANNER_INFO_BG,
            Stroke::new(1.0, Theme::ACCENT_PRIMARY),
            StrokeKind::Inside,
        );
        icons::draw_lock(
            painter,
            Rect::from_center_size(pos2(row.left() + 17.0, row.center().y), vec2(12.0, 12.0)),
            Theme::ACCENT_TEXT,
        );
        let btn = Rect::from_min_size(
            pos2(row.right() - 74.0, row.center().y - 12.0),
            vec2(66.0, 24.0),
        );
        let clip = Rect::from_min_max(
            pos2(row.left() + 30.0, row.top()),
            pos2(btn.left() - 8.0, row.bottom()),
        );
        let msg = format!(
            "{}: {} · {}",
            I18n::get(lang, S::NextBoot),
            short_boot_id(id),
            label
        );
        painter.with_clip_rect(clip).text(
            pos2(row.left() + 32.0, row.center().y),
            Align2::LEFT_CENTER,
            msg,
            Theme::font(10.5),
            Theme::TEXT_PRIMARY,
        );
        if small_button(
            ui,
            painter,
            btn,
            I18n::get(lang, S::ResetLabel),
            ("banner_reset", idx),
            Theme::ACCENT_TEXT,
        ) {
            action = BannerAction::ResetNext;
        }
        y += BANNER_H + BANNER_GAP;
        idx += 1;
    }

    if data.helper_warning || data.error.is_some() {
        let row = Rect::from_min_size(pos2(rect.left(), y), vec2(rect.width(), BANNER_H));
        let bg = if data.helper_warning {
            Theme::BANNER_WARN_BG
        } else {
            Theme::BG_CARD
        };
        let border = if data.helper_warning {
            Theme::STATUS_AMBER
        } else {
            Theme::BORDER_CARD
        };
        painter.rect(row, 4.0, bg, Stroke::new(1.0, border), StrokeKind::Inside);
        let icon_rect =
            Rect::from_center_size(pos2(row.left() + 17.0, row.center().y), vec2(13.0, 13.0));
        if data.helper_warning {
            icons::draw_warning_triangle(painter, icon_rect, Theme::STATUS_AMBER);
        } else {
            icons::draw_warning_triangle(painter, icon_rect, Theme::TEXT_SECONDARY);
        }
        let close_rect =
            Rect::from_center_size(pos2(row.right() - 15.0, row.center().y), vec2(20.0, 20.0));
        let close_resp = ui
            .interact(close_rect, Id::unique("banner_close"), Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        if close_resp.hovered() {
            painter.rect_filled(close_rect, 4.0, Theme::BORDER_HOVER);
        }
        icons::draw_close(
            painter,
            close_rect.center(),
            8.0,
            if close_resp.hovered() {
                Theme::TEXT_PRIMARY
            } else {
                Theme::TEXT_SECONDARY
            },
        );
        if close_resp.clicked() {
            action = BannerAction::DismissError;
        }
        let mut text_right = close_rect.left() - 8.0;
        if data.helper_warning && !cfg!(target_os = "windows") {
            let btn = Rect::from_min_size(
                pos2(row.right() - 118.0, row.center().y - 12.0),
                vec2(82.0, 24.0),
            );
            text_right = btn.left() - 8.0;
            if small_button(
                ui,
                painter,
                btn,
                I18n::get(lang, S::CopySetup),
                ("banner_setup", idx),
                Theme::STATUS_AMBER,
            ) {
                action = BannerAction::CopySetup;
            }
        }
        let msg = if data.helper_warning {
            if cfg!(target_os = "windows") {
                I18n::get(lang, S::UacNote)
            } else {
                I18n::get(lang, S::HelperNeededNotice)
            }
        } else {
            data.error.unwrap_or("")
        };
        let clip = Rect::from_min_max(
            pos2(row.left() + 30.0, row.top()),
            pos2(text_right, row.bottom()),
        );
        painter.with_clip_rect(clip).text(
            pos2(row.left() + 32.0, row.center().y),
            Align2::LEFT_CENTER,
            msg,
            Theme::font(10.5),
            Theme::TEXT_PRIMARY,
        );
    }

    action
}
