use std::collections::HashMap;
use std::time::Duration;

use eframe::egui::{self, Align2, Rect, Stroke, StrokeKind};

use crate::config::AppConfig;
use crate::i18n::{I18n, UiString};
use crate::uefi::{BootEntry, BootState};
use crate::ui::action_bar::{self, ActionBarAction};
use crate::ui::cards::{self, CardTarget};
use crate::ui::status_bar;
use crate::ui::theme::Theme;
use crate::ui::titlebar::{self, TitlebarAction};

#[cfg(target_os = "linux")]
use crate::platform::linux as backend;
#[cfg(target_os = "windows")]
use crate::platform::windows as backend;

pub const FULL_WIDTH: f32 = 620.0;
pub const FULL_HEIGHT: f32 = 336.0;
pub const COMPACT_WIDTH: f32 = 420.0;
pub const COMPACT_HEIGHT: f32 = 284.0;
const TOAST_SECS: f64 = 2.5;

#[derive(Debug, Clone, Copy, Default)]
pub struct PreviewFlags {
    pub mock: bool,
    pub mock_windows: bool,
    pub compact: bool,
}

impl PreviewFlags {
    pub fn parse<I: IntoIterator<Item = String>>(args: I) -> Self {
        let mut flags = Self::default();
        for arg in args {
            match arg.as_str() {
                "--mock" => flags.mock = true,
                "--mock-windows" => {
                    flags.mock = true;
                    flags.mock_windows = true;
                }
                "--compact" => flags.compact = true,
                _ => {}
            }
        }
        flags
    }
}

struct Toast {
    text: String,
    expires_at: f64,
}

pub struct BootSwitchApp {
    config: AppConfig,
    compact: bool,
    flags: PreviewFlags,
    state: Option<BootState>,
    selected: CardTarget,
    has_priv: bool,
    toast: Option<Toast>,
    pending_error: Option<String>,
}

impl BootSwitchApp {
    pub fn new(cc: &eframe::CreationContext<'_>, flags: PreviewFlags) -> Self {
        Theme::load_fonts(&cc.egui_ctx);
        Theme::apply(&cc.egui_ctx);

        let config = AppConfig::load();
        let compact = flags.compact || config.compact_mode;
        let mut app = Self {
            config,
            compact,
            flags,
            state: None,
            selected: CardTarget::Windows,
            has_priv: false,
            toast: None,
            pending_error: None,
        };
        app.reload();
        if let Some(err) = app.pending_error.take() {
            let now = cc.egui_ctx.input(|i| i.time);
            app.toast = Some(Toast {
                text: err,
                expires_at: now + TOAST_SECS,
            });
        }
        app.selected = app.initial_selection();
        app
    }

    fn initial_selection(&self) -> CardTarget {
        match self.running_target() {
            Some(CardTarget::CachyOs) => CardTarget::Windows,
            Some(CardTarget::Windows) => CardTarget::CachyOs,
            None => CardTarget::Windows,
        }
    }

    fn running_target(&self) -> Option<CardTarget> {
        let state = self.state.as_ref()?;
        let current = state.current.as_deref()?;
        if state.linux_id.as_deref() == Some(current) {
            Some(CardTarget::CachyOs)
        } else if state.windows_id.as_deref() == Some(current) {
            Some(CardTarget::Windows)
        } else {
            None
        }
    }

    fn reload(&mut self) {
        if self.flags.mock {
            self.state = Some(mock_state(self.flags.mock_windows));
            self.has_priv = true;
            return;
        }
        match backend::read_state() {
            Ok(state) => {
                self.state = Some(state);
                self.has_priv = backend::has_privilege();
            }
            Err(err) => {
                self.state = None;
                self.has_priv = backend::has_privilege();
                self.pending_error = Some(err);
            }
        }
    }

    fn show_toast(&mut self, ctx: &egui::Context, text: impl Into<String>) {
        let now = ctx.input(|i| i.time);
        self.toast = Some(Toast {
            text: text.into(),
            expires_at: now + TOAST_SECS,
        });
    }

    fn handle_primary(&mut self, ctx: &egui::Context) {
        let label =
            action_bar::primary_label(self.config.language, self.selected, self.running_target());
        let msg = if self.flags.mock {
            format!("[Mock] {label}")
        } else {
            I18n::get(self.config.language, UiString::ComingInPhase3).to_string()
        };
        self.show_toast(ctx, msg);
    }

    fn toggle_compact(&mut self, ctx: &egui::Context) {
        self.compact = !self.compact;
        self.config.compact_mode = self.compact;
        if let Err(err) = self.config.save() {
            self.show_toast(ctx, err);
        }
        let (w, h) = if self.compact {
            (COMPACT_WIDTH, COMPACT_HEIGHT)
        } else {
            (FULL_WIDTH, FULL_HEIGHT)
        };
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(w, h)));
    }

    fn handle_keys(&mut self, ctx: &egui::Context) {
        let (left, right, tab, esc, enter, f5, ctrl_r, ctrl_m) = ctx.input(|i| {
            let ctrl = i.modifiers.ctrl;
            (
                i.key_pressed(egui::Key::ArrowLeft),
                i.key_pressed(egui::Key::ArrowRight),
                i.key_pressed(egui::Key::Tab),
                i.key_pressed(egui::Key::Escape),
                i.key_pressed(egui::Key::Enter),
                i.key_pressed(egui::Key::F5),
                ctrl && i.key_pressed(egui::Key::R),
                ctrl && i.key_pressed(egui::Key::M),
            )
        });

        if left {
            self.selected = CardTarget::CachyOs;
        } else if right {
            self.selected = CardTarget::Windows;
        } else if tab {
            self.selected = self.selected.toggled();
        }

        if f5 || ctrl_r {
            self.pending_error = None;
            self.reload();
            if let Some(err) = self.pending_error.take() {
                self.show_toast(ctx, err);
            }
        }
        if ctrl_m {
            self.toggle_compact(ctx);
        }
        if enter {
            self.handle_primary(ctx);
        }
        if esc {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

fn mock_state(windows_running: bool) -> BootState {
    let mk = |id: &str, label: &str| BootEntry {
        id: id.to_string(),
        label: label.to_string(),
        description: String::new(),
        is_active: true,
    };
    let mut entries = HashMap::new();
    entries.insert("0000".to_string(), mk("0000", "Windows Boot Manager"));
    entries.insert("0004".to_string(), mk("0004", "cachyos"));
    entries.insert("0005".to_string(), mk("0005", "UEFI OS"));
    let (current, order) = if windows_running {
        ("0000", vec!["0000", "0004", "0005"])
    } else {
        ("0004", vec!["0004", "0000", "0005"])
    };
    BootState {
        current: Some(current.to_string()),
        next: None,
        timeout_secs: Some(1),
        order: order.into_iter().map(String::from).collect(),
        entries,
        linux_id: Some("0004".to_string()),
        windows_id: Some("0000".to_string()),
    }
}

impl eframe::App for BootSwitchApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.handle_keys(&ctx);

        let now = ctx.input(|i| i.time);
        if let Some(toast) = &self.toast {
            if now >= toast.expires_at {
                self.toast = None;
            } else {
                ctx.request_repaint_after(Duration::from_millis(100));
            }
        }

        let full = ui.max_rect();
        let painter = ui.painter().clone();
        painter.rect_filled(full, 0.0, Theme::BG_WINDOW);

        let compact = self.compact;
        let pad = if compact { 14.0 } else { 18.0 };
        let card_h = if compact { 132.0 } else { 168.0 };
        let action_h = if compact { 40.0 } else { 44.0 };

        let title_rect = Rect::from_min_size(full.min, egui::vec2(full.width(), titlebar::HEIGHT));
        let status_rect = Rect::from_min_size(
            egui::pos2(full.left(), full.bottom() - status_bar::HEIGHT),
            egui::vec2(full.width(), status_bar::HEIGHT),
        );
        let action_rect = Rect::from_min_size(
            egui::pos2(full.left() + pad, status_rect.top() - pad - action_h),
            egui::vec2(full.width() - 2.0 * pad, action_h),
        );
        let cards_rect = Rect::from_min_size(
            egui::pos2(full.left() + pad, title_rect.bottom() + pad),
            egui::vec2(full.width() - 2.0 * pad, card_h),
        );

        let tb_action = titlebar::draw(ui, &painter, title_rect, self.config.language, compact);
        match tb_action {
            TitlebarAction::None => {}
            TitlebarAction::SetLang(lang) => {
                self.config.language = lang;
                if let Err(err) = self.config.save() {
                    self.show_toast(&ctx, err);
                }
            }
            TitlebarAction::ToggleCompact => self.toggle_compact(&ctx),
            TitlebarAction::Refresh => {
                self.pending_error = None;
                self.reload();
                if let Some(err) = self.pending_error.take() {
                    self.show_toast(&ctx, err);
                }
            }
            TitlebarAction::Settings => {
                let msg = I18n::get(self.config.language, UiString::ComingInPhase3).to_string();
                self.show_toast(&ctx, msg);
            }
            TitlebarAction::Close => {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }

        if let Some(clicked) = cards::draw(
            ui,
            &painter,
            cards_rect,
            compact,
            self.config.language,
            self.state.as_ref(),
            self.selected,
        ) {
            self.selected = clicked;
        }

        let running = self.running_target();
        let ab_action = action_bar::draw(
            ui,
            &painter,
            action_rect,
            compact,
            self.config.language,
            self.selected,
            running,
        );
        match ab_action {
            ActionBarAction::None => {}
            ActionBarAction::Primary => self.handle_primary(&ctx),
            ActionBarAction::Chevron => {
                let msg = if self.flags.mock {
                    "[Mock] Boot options".to_string()
                } else {
                    I18n::get(self.config.language, UiString::ComingInPhase3).to_string()
                };
                self.show_toast(&ctx, msg);
            }
        }

        status_bar::draw(
            &painter,
            status_rect,
            compact,
            self.config.language,
            self.state.as_ref(),
            self.flags.mock,
            self.has_priv,
        );

        painter.rect_stroke(
            full,
            0.0,
            Stroke::new(1.0, Theme::BORDER_CARD),
            StrokeKind::Inside,
        );

        if let Some(toast) = &self.toast {
            let text = toast.text.clone();
            egui::Area::new(egui::Id::unique("bootswitch_toast"))
                .order(egui::Order::Foreground)
                .anchor(
                    Align2::CENTER_BOTTOM,
                    egui::vec2(0.0, -(status_bar::HEIGHT + 14.0)),
                )
                .interactable(false)
                .show(&ctx, |ui| {
                    egui::Frame::new()
                        .fill(Theme::BG_POPOVER)
                        .stroke(Stroke::new(1.0, Theme::BORDER_CARD))
                        .corner_radius(6)
                        .inner_margin(egui::Margin::symmetric(12, 7))
                        .show(ui, |ui| {
                            ui.label(
                                egui::RichText::new(text)
                                    .color(Theme::TEXT_PRIMARY)
                                    .size(11.5),
                            );
                        });
                });
        }
    }
}
