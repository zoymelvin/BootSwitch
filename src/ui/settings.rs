use eframe::egui::{self, Align2, CornerRadius, Frame, Margin, RichText, Sense, Stroke, UiBuilder};

use crate::config::{AppConfig, DefaultAction};
use crate::i18n::{I18n, Lang, UiString as S};
use crate::uefi::{BootState, validate_boot_id, validate_windows_identifier};
use crate::ui::{dry_run, icons, theme::Theme};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SettingsTab {
    General,
    Uefi,
    Commands,
}

pub struct SettingsState {
    pub tab: SettingsTab,
    pub linux_input: String,
    pub windows_input: String,
    pub linux_err: bool,
    pub windows_err: bool,
    pub saved_until: f64,
}

impl SettingsState {
    pub fn new(config: &AppConfig) -> Self {
        Self {
            tab: SettingsTab::General,
            linux_input: config.linux_boot_id_override.clone().unwrap_or_default(),
            windows_input: config.windows_boot_id_override.clone().unwrap_or_default(),
            linux_err: false,
            windows_err: false,
            saved_until: 0.0,
        }
    }

    pub fn sync_from(&mut self, config: &AppConfig) {
        self.linux_input = config.linux_boot_id_override.clone().unwrap_or_default();
        self.windows_input = config.windows_boot_id_override.clone().unwrap_or_default();
        self.linux_err = false;
        self.windows_err = false;
    }
}

pub enum SettingsAction {
    None,
    Back,
    ConfigChanged,
    ClearOverrides,
    CopyText(String),
}

fn segmented(ui: &mut egui::Ui, options: &[(&str, bool)], seg_w: f32) -> Option<usize> {
    let mut clicked = None;
    ui.horizontal(|ui| {
        for (i, (label, active)) in options.iter().enumerate() {
            let (rect, resp) = ui.allocate_exact_size(egui::vec2(seg_w, 24.0), Sense::click());
            let painter = ui.painter();
            let fill = if *active {
                Theme::BORDER_CARD
            } else if resp.hovered() {
                Theme::BG_CARD_HOVER
            } else {
                Theme::BG_BACKDROP
            };
            painter.rect(
                rect,
                5.0,
                fill,
                Stroke::new(
                    1.0,
                    if *active {
                        Theme::ACCENT_TEXT
                    } else {
                        Theme::BORDER_SUBTLE
                    },
                ),
                egui::StrokeKind::Inside,
            );
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                *label,
                Theme::font(10.5),
                if *active {
                    Theme::TEXT_PRIMARY
                } else {
                    Theme::TEXT_MUTED
                },
            );
            if resp.clicked() && !*active {
                clicked = Some(i);
            }
        }
    });
    clicked
}

const LABEL_W: f32 = 190.0;
const CONTROL_W: f32 = 148.0;
const ROW_H: f32 = 24.0;

fn row_label(ui: &mut egui::Ui, label: &str, width: f32) {
    ui.allocate_ui_with_layout(
        egui::vec2(width, ROW_H),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.label(RichText::new(label).size(11.5).color(Theme::TEXT_SECONDARY));
        },
    );
}

fn setting_row<R>(ui: &mut egui::Ui, label: &str, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    ui.horizontal(|ui| {
        row_label(ui, label, LABEL_W);
        let gap = (ui.available_width() - CONTROL_W).max(0.0);
        ui.add_space(gap);
        ui.allocate_ui_with_layout(
            egui::vec2(CONTROL_W, ROW_H),
            egui::Layout::left_to_right(egui::Align::Center),
            add,
        )
        .inner
    })
    .inner
}

pub fn content_height(tab: SettingsTab, entry_count: usize) -> f32 {
    match tab {
        SettingsTab::General => 250.0,
        SettingsTab::Uefi => 285.0 + entry_count as f32 * 18.0,
        SettingsTab::Commands => 210.0,
    }
}

#[allow(clippy::too_many_arguments)]
pub fn draw(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    lang: Lang,
    config: &mut AppConfig,
    state: &mut SettingsState,
    boot: Option<&BootState>,
    selected_id: Option<&str>,
    has_priv: bool,
    mock: bool,
    now: f64,
) -> SettingsAction {
    let mut action = SettingsAction::None;
    ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
        ui.set_clip_rect(rect);
        let _ = egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = egui::vec2(8.0, 6.0);
                ui.add_space(2.0);

                // Back header
                let back_label = format!(
                    "{} {}",
                    I18n::get(lang, S::BackLabel),
                    I18n::get(lang, S::SettingsTitle)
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
                    action = SettingsAction::Back;
                }
                ui.add_space(2.0);

                // Underline tabs
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    for (tab, label) in [
                        (SettingsTab::General, I18n::get(lang, S::GeneralTab)),
                        (SettingsTab::Uefi, I18n::get(lang, S::UefiTab)),
                        (SettingsTab::Commands, I18n::get(lang, S::CommandsTab)),
                    ] {
                        let active = state.tab == tab;
                        let (r, resp) =
                            ui.allocate_exact_size(egui::vec2(86.0, 26.0), Sense::click());
                        if resp.hovered() && !active {
                            ui.painter().rect_filled(r, 4.0, Theme::BG_CARD);
                        }
                        ui.painter().text(
                            egui::pos2(r.left() + 4.0, r.center().y - 2.0),
                            Align2::LEFT_CENTER,
                            label,
                            Theme::font(11.5),
                            if active {
                                Theme::TEXT_PRIMARY
                            } else {
                                Theme::TEXT_MUTED
                            },
                        );
                        if active {
                            ui.painter().hline(
                                (r.left() + 2.0)..=(r.right() - 6.0),
                                r.bottom() - 1.0,
                                Stroke::new(2.0, Theme::ACCENT_TEXT),
                            );
                        }
                        if resp.clicked() {
                            state.tab = tab;
                        }
                    }
                });
                ui.add_space(2.0);
                ui.separator();

                match state.tab {
                    SettingsTab::General => {
                        // Language
                        if let Some(l) = setting_row(ui, I18n::get(lang, S::LanguageLabel), |ui| {
                            segmented(
                                ui,
                                &[
                                    ("EN", config.language == Lang::En),
                                    ("ID", config.language == Lang::Id),
                                ],
                                52.0,
                            )
                            .map(|i| if i == 0 { Lang::En } else { Lang::Id })
                        }) && config.language != l
                        {
                            config.language = l;
                            action = SettingsAction::ConfigChanged;
                        }

                        // Window Mode
                        if let Some(i) =
                            setting_row(ui, I18n::get(lang, S::WindowModeLabel), |ui| {
                                segmented(
                                    ui,
                                    &[
                                        (I18n::get(lang, S::FullLabel), !config.compact_mode),
                                        (I18n::get(lang, S::CompactLabel), config.compact_mode),
                                    ],
                                    66.0,
                                )
                            })
                        {
                            let compact = i == 1;
                            if config.compact_mode != compact {
                                config.compact_mode = compact;
                                action = SettingsAction::ConfigChanged;
                            }
                        }

                        // Default Action
                        if let Some(i) =
                            setting_row(ui, I18n::get(lang, S::DefaultActionLabel), |ui| {
                                segmented(
                                    ui,
                                    &[
                                        (
                                            I18n::get(lang, S::InstantLabel),
                                            config.default_action == DefaultAction::Direct,
                                        ),
                                        (
                                            I18n::get(lang, S::CountdownOptionLabel),
                                            config.default_action == DefaultAction::Countdown,
                                        ),
                                    ],
                                    72.0,
                                )
                            })
                        {
                            let next = if i == 0 {
                                DefaultAction::Direct
                            } else {
                                DefaultAction::Countdown
                            };
                            if config.default_action != next {
                                config.default_action = next;
                                action = SettingsAction::ConfigChanged;
                            }
                        }

                        // Countdown seconds stepper 3..=15
                        setting_row(ui, I18n::get(lang, S::CountdownLabel), |ui| {
                            let (minus, minus_resp) =
                                ui.allocate_exact_size(egui::vec2(26.0, 24.0), Sense::click());
                            let (val, _) =
                                ui.allocate_exact_size(egui::vec2(44.0, 24.0), Sense::hover());
                            let (plus, plus_resp) =
                                ui.allocate_exact_size(egui::vec2(26.0, 24.0), Sense::click());
                            for (r, sym, resp) in
                                [(minus, "−", &minus_resp), (plus, "+", &plus_resp)]
                            {
                                ui.painter().rect(
                                    r,
                                    5.0,
                                    if resp.hovered() {
                                        Theme::BG_CARD_HOVER
                                    } else {
                                        Theme::BG_BACKDROP
                                    },
                                    Stroke::new(1.0, Theme::BORDER_CARD),
                                    egui::StrokeKind::Inside,
                                );
                                ui.painter().text(
                                    r.center(),
                                    Align2::CENTER_CENTER,
                                    sym,
                                    Theme::font(13.0),
                                    Theme::TEXT_PRIMARY,
                                );
                            }
                            ui.painter().text(
                                val.center(),
                                Align2::CENTER_CENTER,
                                format!("{}s", config.countdown_secs),
                                Theme::mono(11.0),
                                Theme::TEXT_PRIMARY,
                            );
                            let mut changed = false;
                            if minus_resp.clicked() && config.countdown_secs > 3 {
                                config.countdown_secs -= 1;
                                changed = true;
                            }
                            if plus_resp.clicked() && config.countdown_secs < 15 {
                                config.countdown_secs += 1;
                                changed = true;
                            }
                            if changed {
                                action = SettingsAction::ConfigChanged;
                            }
                        });

                        // Window Frame
                        if let Some(i) =
                            setting_row(ui, I18n::get(lang, S::UseNativeDecorationsLabel), |ui| {
                                segmented(
                                    ui,
                                    &[
                                        (
                                            I18n::get(lang, S::FramelessLabel),
                                            !config.use_native_decorations,
                                        ),
                                        (
                                            I18n::get(lang, S::NativeLabel),
                                            config.use_native_decorations,
                                        ),
                                    ],
                                    72.0,
                                )
                            })
                        {
                            let native = i == 1;
                            if config.use_native_decorations != native {
                                config.use_native_decorations = native;
                                action = SettingsAction::ConfigChanged;
                            }
                        }
                        ui.horizontal(|ui| {
                            ui.add_space(LABEL_W);
                            ui.label(
                                RichText::new(I18n::get(lang, S::NativeFrameNote))
                                    .size(10.0)
                                    .color(Theme::TEXT_MUTED),
                            );
                        });

                        if now < state.saved_until {
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(I18n::get(lang, S::SavedLabel))
                                    .size(10.0)
                                    .color(Theme::STATUS_GREEN),
                            );
                        }
                    }
                    SettingsTab::Uefi => {
                        let current = boot.map_or_else(
                            || I18n::get(lang, S::NoneLabel).to_string(),
                            |b| b.current.clone().unwrap_or_default(),
                        );
                        let current_label = boot
                            .and_then(|b| b.current.as_ref())
                            .and_then(|id| boot.and_then(|b| b.entries.get(id)))
                            .map(|e| e.label.as_str());
                        let current_full = if validate_boot_id(&current) {
                            format!("Boot{current}")
                        } else {
                            current.clone()
                        };
                        let current_text = match current_label {
                            Some(l) if !current.is_empty() => format!("{current_full} · {l}"),
                            _ if current.is_empty() => I18n::get(lang, S::NoneLabel).to_string(),
                            _ => current_full,
                        };
                        info_row(
                            ui,
                            I18n::get(lang, S::BootCurrentLabel),
                            &current_text,
                            false,
                        );

                        let order = boot
                            .map(|b| b.order.join(","))
                            .filter(|s| !s.is_empty())
                            .unwrap_or_else(|| I18n::get(lang, S::NoneLabel).to_string());
                        info_row(ui, I18n::get(lang, S::BootOrderLabel), &order, true);

                        let next = boot
                            .and_then(|b| b.next.as_ref())
                            .map(|id| {
                                let l = boot
                                    .and_then(|b| b.entries.get(id))
                                    .map(|e| e.label.as_str())
                                    .unwrap_or("");
                                let full = if validate_boot_id(id) {
                                    format!("Boot{id}")
                                } else {
                                    id.clone()
                                };
                                if l.is_empty() {
                                    full
                                } else {
                                    format!("{full} · {l}")
                                }
                            })
                            .unwrap_or_else(|| I18n::get(lang, S::NoneLabel).to_string());
                        info_row(ui, I18n::get(lang, S::BootNextLabel), &next, false);

                        let timeout = boot
                            .and_then(|b| b.timeout_secs)
                            .map(|t| format!("{t}s"))
                            .unwrap_or_else(|| I18n::get(lang, S::NoneLabel).to_string());
                        info_row(ui, I18n::get(lang, S::TimeoutLabel), &timeout, false);

                        if let Some(b) = boot {
                            ui.add_space(2.0);
                            ui.label(
                                RichText::new(I18n::get(lang, S::DetectedEntriesLabel))
                                    .size(10.5)
                                    .color(Theme::TEXT_SECONDARY),
                            );
                            let mut ids: Vec<&String> = b.entries.keys().collect();
                            ids.sort();
                            for id in ids {
                                let e = &b.entries[id];
                                let marker = if e.is_active { "● " } else { "○ " };
                                let full = if validate_boot_id(id) {
                                    format!("Boot{id}")
                                } else {
                                    id.clone()
                                };
                                ui.label(
                                    RichText::new(format!("{}{} · {}", marker, full, e.label))
                                        .font(Theme::mono(10.0))
                                        .color(if e.is_active {
                                            Theme::ACCENT_TEXT
                                        } else {
                                            Theme::TEXT_SECONDARY
                                        }),
                                );
                            }
                        }

                        ui.add_space(4.0);
                        ui.separator();
                        ui.label(
                            RichText::new(I18n::get(lang, S::OverrideIdsLabel))
                                .size(11.0)
                                .color(Theme::TEXT_SECONDARY),
                        );

                        let linux_hint = boot.and_then(|b| b.linux_id.as_deref()).unwrap_or("Auto");
                        let win_hint = boot.and_then(|b| b.windows_id.as_deref()).unwrap_or("Auto");
                        let linux_changed = override_row(
                            ui,
                            lang,
                            I18n::get(lang, S::LinuxBootIdLabel),
                            &mut state.linux_input,
                            &mut state.linux_err,
                            linux_hint,
                        );
                        if linux_changed {
                            apply_override(
                                &state.linux_input,
                                state.linux_err,
                                &mut config.linux_boot_id_override,
                            );
                            action = SettingsAction::ConfigChanged;
                        }
                        let win_changed = override_row(
                            ui,
                            lang,
                            I18n::get(lang, S::WindowsBootIdLabel),
                            &mut state.windows_input,
                            &mut state.windows_err,
                            win_hint,
                        );
                        if win_changed {
                            apply_override(
                                &state.windows_input,
                                state.windows_err,
                                &mut config.windows_boot_id_override,
                            );
                            action = SettingsAction::ConfigChanged;
                        }
                        if ui
                            .button(RichText::new(I18n::get(lang, S::ClearOverrides)).size(10.5))
                            .clicked()
                        {
                            action = SettingsAction::ClearOverrides;
                        }
                    }
                    SettingsTab::Commands => {
                        let target_id = selected_id.unwrap_or("<XXXX>");
                        let preview = dry_run::preview_for(target_id);
                        ui.label(
                            RichText::new(I18n::get(
                                lang,
                                if cfg!(target_os = "windows") {
                                    S::WindowsBcdeditCommands
                                } else {
                                    S::LinuxHelperCommands
                                },
                            ))
                            .size(11.0)
                            .color(Theme::TEXT_SECONDARY),
                        );
                        Frame::new()
                            .fill(Theme::BG_FOOTER)
                            .stroke(Stroke::new(1.0, Theme::BORDER_CARD))
                            .corner_radius(CornerRadius::same(4))
                            .inner_margin(Margin::symmetric(8, 7))
                            .show(ui, |ui| {
                                for line in preview.lines() {
                                    ui.label(
                                        RichText::new(line)
                                            .font(Theme::mono(10.0))
                                            .color(Theme::TEXT_PRIMARY),
                                    );
                                }
                                if !cfg!(target_os = "windows") {
                                    let workaround =
                                        format!("# {}", I18n::get(lang, S::EvifarfsNote));
                                    ui.label(
                                        RichText::new(workaround)
                                            .font(Theme::mono(9.5))
                                            .color(Theme::TEXT_MUTED),
                                    );
                                }
                            });
                        ui.add_space(2.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(I18n::get(lang, S::HelperStatusLabel))
                                    .size(11.0)
                                    .color(Theme::TEXT_SECONDARY),
                            );
                            let (text, color) = if mock {
                                (I18n::get(lang, S::MockMode), Theme::ACCENT_TEXT)
                            } else if has_priv {
                                (
                                    I18n::get(
                                        lang,
                                        if cfg!(target_os = "windows") {
                                            S::Admin
                                        } else {
                                            S::HelperInstalled
                                        },
                                    ),
                                    Theme::STATUS_GREEN,
                                )
                            } else {
                                (
                                    I18n::get(
                                        lang,
                                        if cfg!(target_os = "windows") {
                                            S::AdminNeeded
                                        } else {
                                            S::HelperNotInstalled
                                        },
                                    ),
                                    Theme::STATUS_AMBER,
                                )
                            };
                            ui.label(RichText::new(text).size(11.0).color(color));
                        });
                        if cfg!(target_os = "windows") {
                            ui.label(
                                RichText::new(I18n::get(lang, S::UacNote))
                                    .size(10.5)
                                    .color(Theme::TEXT_MUTED),
                            );
                        } else if ui
                            .button(
                                RichText::new(I18n::get(lang, S::CopyInstallCommand)).size(10.5),
                            )
                            .clicked()
                        {
                            action = SettingsAction::CopyText(
                                "sudo sh scripts/install-helper.sh".to_string(),
                            );
                        }
                    }
                }
            });
    });
    action
}

fn align_rect_left(rect: egui::Rect) -> egui::Pos2 {
    egui::pos2(rect.left(), rect.center().y)
}

fn info_row(ui: &mut egui::Ui, label: &str, value: &str, lock: bool) {
    ui.horizontal(|ui| {
        ui.set_min_height(22.0);
        ui.allocate_ui_with_layout(
            egui::vec2(124.0, 22.0),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.label(RichText::new(label).size(10.5).color(Theme::TEXT_SECONDARY));
            },
        );
        if lock {
            let (r, _) = ui.allocate_exact_size(egui::vec2(14.0, 14.0), Sense::hover());
            icons::draw_lock(ui.painter(), r, Theme::TEXT_MUTED);
        }
        ui.label(
            RichText::new(value)
                .font(Theme::mono(10.0))
                .color(Theme::TEXT_PRIMARY),
        );
    });
}

fn override_row(
    ui: &mut egui::Ui,
    lang: Lang,
    label: &str,
    input: &mut String,
    err: &mut bool,
    hint: &str,
) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(
            egui::vec2(124.0, 22.0),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.label(RichText::new(label).size(10.5).color(Theme::TEXT_SECONDARY));
            },
        );
        let resp = ui.add(
            egui::TextEdit::singleline(input)
                .desired_width(68.0)
                .font(Theme::mono(10.5))
                .hint_text(hint),
        );
        if resp.changed() {
            changed = true;
            let trimmed = input.trim();
            let valid = if cfg!(target_os = "windows") {
                validate_windows_identifier(trimmed)
            } else {
                validate_boot_id(&trimmed.to_ascii_uppercase())
            };
            *err = !trimmed.is_empty() && !valid;
        }
        if *err {
            ui.label(
                RichText::new(I18n::get(
                    lang,
                    if cfg!(target_os = "windows") {
                        S::InvalidWindowsIdLabel
                    } else {
                        S::InvalidBootIdLabel
                    },
                ))
                .size(10.0)
                .color(Theme::STATUS_AMBER),
            );
        }
    });
    changed
}

fn apply_override(input: &str, err: bool, slot: &mut Option<String>) {
    if err {
        return;
    }
    let trimmed = if cfg!(target_os = "windows") {
        input.trim().to_string()
    } else {
        input.trim().to_ascii_uppercase()
    };
    *slot = if trimmed.is_empty() {
        None
    } else {
        Some(trimmed)
    };
}
