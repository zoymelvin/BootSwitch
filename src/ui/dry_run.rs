use eframe::egui::{self, Align2, CornerRadius, Frame, Margin, RichText, Sense, Stroke, UiBuilder};

use crate::i18n::{I18n, Lang, UiString as S};
use crate::ui::theme::Theme;

pub struct PreviewStrings {
    pub set_next: String,
    pub clear_next: String,
    pub reboot: String,
}

impl PreviewStrings {
    pub fn lines(&self) -> Vec<String> {
        vec![
            format!("$ {}", self.set_next),
            format!("$ {}", self.clear_next),
            format!("$ {}", self.reboot),
        ]
    }

    pub fn copy_text(&self) -> String {
        self.lines().join("\n")
    }
}

/// Exact commands shown in previews. Read-only: nothing here is executed.
pub fn preview_for(target_id: &str) -> PreviewStrings {
    #[cfg(target_os = "linux")]
    let p = crate::platform::linux::preview_commands(target_id);
    #[cfg(not(target_os = "linux"))]
    let p = crate::platform::CommandPreview {
        set_next: format!("bootswitch-helper set-next {target_id}"),
        clear_next: "bootswitch-helper clear-next".to_string(),
        reboot: "bootswitch-helper reboot".to_string(),
        fix_boot_order: String::new(),
    };
    PreviewStrings {
        set_next: p.set_next,
        clear_next: p.clear_next,
        reboot: p.reboot,
    }
}

pub enum DryRunAction {
    None,
    Back,
    Copy(String),
    Close,
}

pub fn draw(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    lang: Lang,
    target_name: &str,
    target_id: &str,
    boot_order: &str,
) -> DryRunAction {
    let preview = preview_for(target_id);
    let mut action = DryRunAction::None;
    ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
        ui.set_clip_rect(rect);
        let _ = egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
                ui.add_space(2.0);

                let back_label = format!(
                    "{} {}",
                    I18n::get(lang, S::BackLabel),
                    I18n::get(lang, S::DryRunPreviewTitle)
                );
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new(back_label)
                                .size(12.5)
                                .color(Theme::TEXT_PRIMARY),
                        )
                        .frame(false),
                    )
                    .clicked()
                {
                    action = DryRunAction::Back;
                }

                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(target_name)
                            .size(11.0)
                            .color(Theme::TEXT_SECONDARY),
                    );
                    ui.label(
                        RichText::new(format!("Boot{target_id}"))
                            .font(Theme::mono(10.0))
                            .color(Theme::ACCENT_TEXT),
                    );
                });

                Frame::new()
                    .fill(Theme::BG_FOOTER)
                    .stroke(Stroke::new(1.0, Theme::BORDER_CARD))
                    .corner_radius(CornerRadius::same(4))
                    .inner_margin(Margin::symmetric(10, 9))
                    .show(ui, |ui| {
                        ui.set_min_width((rect.width() - 24.0).max(200.0));
                        for line in preview.lines() {
                            ui.label(
                                RichText::new(line)
                                    .font(Theme::mono(10.5))
                                    .color(Theme::TEXT_PRIMARY),
                            );
                        }
                    });

                let guard_line = format!(
                    "! {}",
                    I18n::get(lang, S::BootOrderNotModifiedFmt).replace(
                        "{}",
                        if boot_order.is_empty() {
                            "—"
                        } else {
                            boot_order
                        }
                    )
                );
                ui.label(
                    RichText::new(guard_line)
                        .size(10.5)
                        .color(Theme::STATUS_GREEN),
                );

                ui.add_space(2.0);
                ui.horizontal(|ui| {
                    let copy_label = I18n::get(lang, S::CopyCommands);
                    let (r, resp) = ui.allocate_exact_size(egui::vec2(120.0, 28.0), Sense::click());
                    let painter = ui.painter();
                    painter.rect(
                        r,
                        5.0,
                        if resp.hovered() {
                            Theme::ACCENT_HOVER
                        } else {
                            Theme::ACCENT_PRIMARY
                        },
                        Stroke::new(1.0, Theme::BORDER_HOVER),
                        egui::StrokeKind::Inside,
                    );
                    painter.text(
                        r.center(),
                        Align2::CENTER_CENTER,
                        copy_label,
                        Theme::font(11.0),
                        Theme::TEXT_BTN,
                    );
                    if resp.clicked() {
                        action = DryRunAction::Copy(preview.copy_text());
                    }

                    let close_label = I18n::get(lang, S::DryRunClose);
                    let (r, resp) = ui.allocate_exact_size(egui::vec2(86.0, 28.0), Sense::click());
                    let painter = ui.painter();
                    painter.rect(
                        r,
                        5.0,
                        if resp.hovered() {
                            Theme::BG_CARD_HOVER
                        } else {
                            Theme::BG_CARD
                        },
                        Stroke::new(1.0, Theme::BORDER_CARD),
                        egui::StrokeKind::Inside,
                    );
                    painter.text(
                        r.center(),
                        Align2::CENTER_CENTER,
                        close_label,
                        Theme::font(11.0),
                        Theme::TEXT_PRIMARY,
                    );
                    if resp.clicked() {
                        action = DryRunAction::Close;
                    }
                });
            });
    });
    action
}
