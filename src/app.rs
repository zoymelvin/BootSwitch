use std::collections::HashMap;
use std::time::Duration;

use eframe::egui::{self, Align2, Rect, Stroke, StrokeKind};

use crate::config::{AppConfig, DefaultAction};
use crate::i18n::{I18n, UiString};
use crate::uefi::{self, BootEntry, BootState};
use crate::ui::action_bar::{self, ActionBarAction, CountdownView, PopupAction, PopupItem};
use crate::ui::banners::{self, BannerAction, BannerData};
use crate::ui::cards::{self, CardTarget};
use crate::ui::dry_run::{self, DryRunAction};
use crate::ui::settings::{self, SettingsAction, SettingsState};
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
pub const DRY_RUN_HEIGHT_FULL: f32 = 360.0;
pub const DRY_RUN_HEIGHT_COMPACT: f32 = 350.0;
const TOAST_SECS: f64 = 2.5;
const HELPER_INSTALL_CMD: &str = "sudo sh scripts/install-helper.sh";
const MAX_RESIZE_RETRIES: u8 = 5;
const RESIZE_TOLERANCE: f32 = 2.0;

pub fn banner_count_for(
    flags: PreviewFlags,
    state: Option<&BootState>,
    has_priv: bool,
    helper_dismissed: bool,
    has_error: bool,
) -> usize {
    let hijack = state.is_some_and(uefi::is_boot_order_hijacked);
    let next = state.is_some_and(|s| s.next.is_some());
    let helper = !flags.mock && !has_priv && !helper_dismissed;
    usize::from(hijack) + usize::from(next) + usize::from(has_error || helper)
}

pub fn compute_window_size(compact: bool, banner_count: usize) -> (f32, f32) {
    let (width, base_h) = if compact {
        (COMPACT_WIDTH, COMPACT_HEIGHT)
    } else {
        (FULL_WIDTH, FULL_HEIGHT)
    };
    let extra = if banner_count > 0 {
        banners::height_for(banner_count) + 10.0
    } else {
        0.0
    };
    (width, base_h + extra)
}

pub fn startup_banner_count(flags: PreviewFlags) -> usize {
    if flags.mock {
        let state = mock_state(flags.mock_windows, flags.mock_next, flags.mock_hijacked);
        return banner_count_for(flags, Some(&state), true, false, false);
    }
    match backend::read_state() {
        Ok(state) => banner_count_for(flags, Some(&state), backend::has_privilege(), false, false),
        Err(_) => banner_count_for(flags, None, backend::has_privilege(), false, true),
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct PreviewFlags {
    pub mock: bool,
    pub mock_windows: bool,
    pub mock_next: bool,
    pub mock_hijacked: bool,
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
                "--mock-next" => {
                    flags.mock = true;
                    flags.mock_next = true;
                }
                "--mock-hijacked" => {
                    flags.mock = true;
                    flags.mock_hijacked = true;
                }
                "--compact" => flags.compact = true,
                _ => {}
            }
        }
        flags
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Main,
    Settings,
    DryRun,
}

struct Countdown {
    target: CardTarget,
    started_at: f64,
    total: f32,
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
    view: View,
    settings: SettingsState,
    popover_open: bool,
    countdown: Option<Countdown>,
    error_banner: Option<String>,
    helper_dismissed: bool,
    last_size: Option<(f32, f32)>,
    resize_retries: u8,
}

impl BootSwitchApp {
    pub fn new(cc: &eframe::CreationContext<'_>, flags: PreviewFlags) -> Self {
        Theme::load_fonts(&cc.egui_ctx);
        Theme::apply(&cc.egui_ctx);

        let config = AppConfig::load();
        let compact = flags.compact || config.compact_mode;
        let settings = SettingsState::new(&config);
        let mut app = Self {
            config,
            compact,
            flags,
            state: None,
            selected: CardTarget::Windows,
            has_priv: false,
            toast: None,
            pending_error: None,
            view: View::Main,
            settings,
            popover_open: false,
            countdown: None,
            error_banner: None,
            helper_dismissed: false,
            last_size: None,
            resize_retries: 0,
        };
        app.reload();
        if let Some(err) = app.pending_error.take() {
            let now = cc.egui_ctx.input(|i| i.time);
            app.toast = Some(Toast {
                text: err.clone(),
                expires_at: now + TOAST_SECS,
            });
            app.error_banner = Some(err);
        }
        app.selected = app.initial_selection();
        app
    }

    fn initial_selection(&self) -> CardTarget {
        match self.running_target() {
            Some(CardTarget::CachyOs) => CardTarget::Windows,
            Some(CardTarget::Windows) => CardTarget::CachyOs,
            None if cfg!(target_os = "windows") => CardTarget::CachyOs,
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

    fn target_id(&self, target: CardTarget) -> Option<String> {
        let state = self.state.as_ref()?;
        match target {
            CardTarget::CachyOs => state.linux_id.clone(),
            CardTarget::Windows => state.windows_id.clone(),
        }
    }

    fn apply_overrides(&mut self) {
        if let Some(st) = self.state.as_mut() {
            if let Some(id) = &self.config.linux_boot_id_override {
                st.linux_id = Some(id.clone());
            }
            if let Some(id) = &self.config.windows_boot_id_override {
                st.windows_id = Some(id.clone());
            }
        }
    }

    fn reload(&mut self) {
        if self.flags.mock {
            if self.state.is_none() {
                self.state = Some(mock_state(
                    self.flags.mock_windows,
                    self.flags.mock_next,
                    self.flags.mock_hijacked,
                ));
            }
            self.apply_overrides();
            self.has_priv = true;
            return;
        }
        match backend::read_state() {
            Ok(state) => {
                self.state = Some(state);
                self.apply_overrides();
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

    fn block_unpriv(&mut self) {
        self.helper_dismissed = false;
        self.error_banner = None;
        self.countdown = None;
    }

    fn handle_primary(&mut self, ctx: &egui::Context) {
        if self.countdown.is_some() {
            self.countdown = None;
            return;
        }
        if !self.flags.mock && !self.has_priv {
            self.block_unpriv();
            return;
        }
        let running = self.running_target();
        let selected = self.selected;
        if running != Some(selected) && self.config.default_action == DefaultAction::Countdown {
            self.begin_countdown(ctx, selected);
            return;
        }
        self.execute_action(ctx, selected);
    }

    fn begin_countdown(&mut self, ctx: &egui::Context, target: CardTarget) {
        if !self.flags.mock && !self.has_priv {
            self.block_unpriv();
            return;
        }
        self.popover_open = false;
        self.error_banner = None;
        let total = self.config.countdown_secs.clamp(3, 15) as f32;
        let now = ctx.input(|i| i.time);
        self.countdown = Some(Countdown {
            target,
            started_at: now,
            total,
        });
        ctx.request_repaint();
    }

    fn execute_action(&mut self, ctx: &egui::Context, target: CardTarget) {
        self.countdown = None;
        let running = self.running_target();
        let lang = self.config.language;
        if self.flags.mock {
            if running == Some(target) {
                if let Some(st) = self.state.as_mut() {
                    st.next = None;
                }
            } else if let Some(id) = self.target_id(target)
                && let Some(st) = self.state.as_mut()
            {
                st.next = Some(id);
            }
            let label = action_bar::primary_label(lang, target, running);
            self.show_toast(ctx, format!("[Mock] {label}"));
            self.error_banner = None;
            return;
        }
        if !self.has_priv {
            self.block_unpriv();
            return;
        }
        if running == Some(target) {
            let has_next = self.state.as_ref().and_then(|s| s.next.as_ref()).is_some();
            if has_next && let Err(err) = backend::clear_boot_next() {
                self.error_banner = Some(err);
                return;
            }
            if let Err(err) = backend::reboot() {
                self.error_banner = Some(err);
            }
            return;
        }
        let Some(id) = self.target_id(target) else {
            self.error_banner = Some("Boot ID not found".to_string());
            return;
        };
        if let Err(err) = backend::set_boot_next(&id) {
            self.error_banner = Some(err);
            return;
        }
        if let Err(err) = backend::reboot() {
            self.error_banner = Some(err);
        }
    }

    fn set_next_only(&mut self, ctx: &egui::Context) {
        let target = self.selected;
        let lang = self.config.language;
        if self.flags.mock {
            if let Some(id) = self.target_id(target) {
                let label = self
                    .state
                    .as_ref()
                    .and_then(|s| s.entries.get(&id))
                    .map(|e| e.label.clone())
                    .unwrap_or_else(|| format!("Boot{id}"));
                if let Some(st) = self.state.as_mut() {
                    st.next = Some(id);
                }
                self.show_toast(
                    ctx,
                    format!(
                        "[Mock] {}: {label}",
                        I18n::get(lang, UiString::SetBootNextOnly)
                    ),
                );
            }
            self.error_banner = None;
            return;
        }
        if !self.has_priv {
            self.block_unpriv();
            return;
        }
        let Some(id) = self.target_id(target) else {
            self.error_banner = Some("Boot ID not found".to_string());
            return;
        };
        if let Err(err) = backend::set_boot_next(&id) {
            self.error_banner = Some(err);
            return;
        }
        self.reload();
        self.show_toast(ctx, I18n::get(lang, UiString::BootNextArmed));
    }

    fn clear_next(&mut self, ctx: &egui::Context) {
        let lang = self.config.language;
        if self.flags.mock {
            if let Some(st) = self.state.as_mut() {
                st.next = None;
            }
            self.show_toast(ctx, "[Mock] BootNext cleared");
            self.error_banner = None;
            return;
        }
        if !self.has_priv {
            self.block_unpriv();
            return;
        }
        match backend::clear_boot_next() {
            Ok(()) => {
                self.reload();
                self.show_toast(ctx, I18n::get(lang, UiString::BootNextCleared));
            }
            Err(err) => self.error_banner = Some(err),
        }
    }

    fn toggle_compact(&mut self, ctx: &egui::Context) {
        self.compact = !self.compact;
        self.config.compact_mode = self.compact;
        if let Err(err) = self.config.save() {
            self.show_toast(ctx, err);
        }
    }

    fn save_config(&mut self, ctx: &egui::Context, now: f64) {
        match self.config.save() {
            Ok(()) => {
                self.settings.saved_until = now + 1.5;
                self.compact = self.flags.compact || self.config.compact_mode;
                self.apply_overrides();
            }
            Err(err) => {
                self.error_banner = Some(err.clone());
                self.show_toast(ctx, err);
            }
        }
    }

    fn refresh(&mut self, ctx: &egui::Context) {
        self.pending_error = None;
        self.reload();
        if let Some(err) = self.pending_error.take() {
            self.show_toast(ctx, err.clone());
            self.error_banner = Some(err);
        }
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

        if self.view == View::Main {
            if left {
                self.selected = CardTarget::CachyOs;
            } else if right {
                self.selected = CardTarget::Windows;
            } else if tab {
                self.selected = self.selected.toggled();
            }
        }

        if f5 || ctrl_r {
            self.refresh(ctx);
        }
        if ctrl_m {
            self.toggle_compact(ctx);
        }
        if enter && self.view == View::Main && !self.popover_open && self.countdown.is_none() {
            self.handle_primary(ctx);
        }
        if esc {
            if self.countdown.is_some() {
                self.countdown = None;
            } else if self.popover_open {
                self.popover_open = false;
            } else if self.view != View::Main {
                self.view = View::Main;
            } else {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }
}

fn mock_state(windows_running: bool, mock_next: bool, mock_hijacked: bool) -> BootState {
    let mk = |id: &str, label: &str| BootEntry {
        id: id.to_string(),
        label: label.to_string(),
        description: String::new(),
        path: String::new(),
        is_active: true,
    };
    let mut entries = HashMap::new();
    entries.insert("0000".to_string(), mk("0000", "Windows Boot Manager"));
    entries.insert("0004".to_string(), mk("0004", "cachyos"));
    entries.insert("0005".to_string(), mk("0005", "UEFI OS"));
    let (current, order): (&str, Vec<&str>) = if mock_hijacked {
        (
            if windows_running { "0000" } else { "0004" },
            vec!["0000", "0004", "0005"],
        )
    } else if windows_running {
        ("0000", vec!["0000", "0004", "0005"])
    } else {
        ("0004", vec!["0004", "0000", "0005"])
    };
    BootState {
        current: Some(current.to_string()),
        next: if mock_next {
            Some("0000".to_string())
        } else {
            None
        },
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
        if let Some(cd) = self.countdown.as_ref() {
            let elapsed = (now - cd.started_at) as f32;
            if elapsed >= cd.total {
                let target = cd.target;
                self.countdown = None;
                self.execute_action(&ctx, target);
            } else {
                ctx.request_repaint_after(Duration::from_millis(33));
            }
        }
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
        let card_h: f32 = if compact { 132.0 } else { 168.0 };
        let action_h = if compact { 40.0 } else { 44.0 };
        let lang = self.config.language;

        let title_rect = Rect::from_min_size(full.min, egui::vec2(full.width(), titlebar::HEIGHT));
        let status_rect = Rect::from_min_size(
            egui::pos2(full.left(), full.bottom() - status_bar::HEIGHT),
            egui::vec2(full.width(), status_bar::HEIGHT),
        );

        let tb_action = titlebar::draw(ui, &painter, title_rect, lang, compact);
        match tb_action {
            TitlebarAction::None => {}
            TitlebarAction::SetLang(new_lang) => {
                self.config.language = new_lang;
                if let Err(err) = self.config.save() {
                    self.error_banner = Some(err.clone());
                    self.show_toast(&ctx, err);
                }
            }
            TitlebarAction::ToggleCompact => self.toggle_compact(&ctx),
            TitlebarAction::Refresh => self.refresh(&ctx),
            TitlebarAction::Settings => {
                self.view = View::Settings;
                self.popover_open = false;
                self.countdown = None;
            }
            TitlebarAction::Close => {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
        let lang = self.config.language;

        let hijack_fix = self
            .state
            .as_ref()
            .filter(|s| uefi::is_boot_order_hijacked(s))
            .map(uefi::build_restore_order_cmd);
        let next_locked: Option<(String, String)> = self.state.as_ref().and_then(|s| {
            s.next.as_ref().map(|id| {
                let label = s
                    .entries
                    .get(id)
                    .map(|e| e.label.clone())
                    .unwrap_or_default();
                (id.clone(), label)
            })
        });
        let helper_warning = !self.flags.mock && !self.has_priv && !self.helper_dismissed;
        let banner_count = banner_count_for(
            self.flags,
            self.state.as_ref(),
            self.has_priv,
            self.helper_dismissed,
            self.error_banner.is_some(),
        );
        let banner_h = banners::height_for(banner_count);

        let (desired_w, base_h) = match self.view {
            View::Main => compute_window_size(compact, banner_count),
            View::Settings => (
                if compact { COMPACT_WIDTH } else { FULL_WIDTH },
                titlebar::HEIGHT
                    + status_bar::HEIGHT
                    + 2.0 * pad
                    + settings::content_height(
                        self.settings.tab,
                        self.state.as_ref().map_or(0, |s| s.entries.len()),
                    ),
            ),
            View::DryRun => (
                if compact { COMPACT_WIDTH } else { FULL_WIDTH },
                if compact {
                    DRY_RUN_HEIGHT_COMPACT
                } else {
                    DRY_RUN_HEIGHT_FULL
                },
            ),
        };
        let desired = (desired_w, base_h);
        if self.last_size != Some(desired) {
            let size = egui::vec2(desired_w, base_h);
            ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(size));
            ctx.send_viewport_cmd(egui::ViewportCommand::MaxInnerSize(size));
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
            self.last_size = Some(desired);
            self.resize_retries = 0;
        } else if self.resize_retries < MAX_RESIZE_RETRIES {
            let actual = ctx.input(|i| i.viewport().inner_rect).map(|r| r.size());
            if actual.is_some_and(|s| {
                (s.x - desired_w).abs() > RESIZE_TOLERANCE
                    || (s.y - base_h).abs() > RESIZE_TOLERANCE
            }) {
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(
                    desired_w, base_h,
                )));
                self.resize_retries += 1;
            }
        }

        match self.view {
            View::Main => {
                let mut cursor = title_rect.bottom() + pad;
                if banner_count > 0 {
                    let brect = Rect::from_min_size(
                        egui::pos2(full.left() + pad, cursor),
                        egui::vec2(full.width() - 2.0 * pad, banner_h),
                    );
                    let b_action = {
                        let data = BannerData {
                            hijack_fix: hijack_fix.as_deref(),
                            next_locked: next_locked
                                .as_ref()
                                .map(|(id, label)| (id.as_str(), label.as_str())),
                            error: self.error_banner.as_deref(),
                            helper_warning,
                        };
                        banners::draw(ui, &painter, brect, lang, &data)
                    };
                    match b_action {
                        BannerAction::None => {}
                        BannerAction::CopyFix(fix) => {
                            ctx.copy_text(fix);
                            self.show_toast(&ctx, I18n::get(lang, UiString::CopiedLabel));
                        }
                        BannerAction::CopySetup => {
                            ctx.copy_text(HELPER_INSTALL_CMD.to_string());
                            self.show_toast(&ctx, I18n::get(lang, UiString::CopiedLabel));
                        }
                        BannerAction::ResetNext => self.clear_next(&ctx),
                        BannerAction::DismissError => {
                            self.error_banner = None;
                            self.helper_dismissed = true;
                        }
                    }
                    cursor += banner_h + 10.0;
                }

                let action_top = status_rect.top() - pad - action_h;
                let available_cards = (action_top - 8.0 - cursor).max(0.0);
                let cards_rect = Rect::from_min_size(
                    egui::pos2(full.left() + pad, cursor),
                    egui::vec2(full.width() - 2.0 * pad, card_h.min(available_cards)),
                );
                if cards_rect.height() > 1.0
                    && let Some(clicked) = cards::draw(
                        ui,
                        &painter,
                        cards_rect,
                        compact,
                        lang,
                        self.state.as_ref(),
                        self.selected,
                    )
                {
                    self.selected = clicked;
                }

                let action_rect = Rect::from_min_size(
                    egui::pos2(full.left() + pad, action_top),
                    egui::vec2(full.width() - 2.0 * pad, action_h),
                );
                let running = self.running_target();
                let ab_action = {
                    let cd_view = self.countdown.as_ref().map(|cd| {
                        let elapsed = ((now - cd.started_at) as f32).clamp(0.0, cd.total);
                        let remaining = (cd.total - elapsed).ceil().max(1.0) as u32;
                        let name = match cd.target {
                            CardTarget::CachyOs => "CachyOS",
                            CardTarget::Windows => "Windows 11",
                        };
                        let template = I18n::get(lang, UiString::RestartingToFmt);
                        let text = template.replacen("{}", name, 1).replacen(
                            "{}",
                            &remaining.to_string(),
                            1,
                        );
                        CountdownView {
                            text,
                            progress: if cd.total > 0.0 {
                                elapsed / cd.total
                            } else {
                                0.0
                            },
                        }
                    });
                    action_bar::draw(
                        ui,
                        &painter,
                        action_rect,
                        lang,
                        self.selected,
                        running,
                        cd_view.as_ref(),
                    )
                };
                let mut opened_now = false;
                match ab_action {
                    ActionBarAction::None => {}
                    ActionBarAction::Primary => self.handle_primary(&ctx),
                    ActionBarAction::Chevron => {
                        self.popover_open = !self.popover_open;
                        opened_now = self.popover_open;
                    }
                    ActionBarAction::CancelCountdown => {
                        self.countdown = None;
                    }
                }

                if self.popover_open {
                    let dx = full.right() - action_rect.right();
                    let dy = full.bottom() - action_rect.top() + 6.0;
                    let result = action_bar::draw_popover(
                        &ctx,
                        egui::vec2(-dx, -dy),
                        lang,
                        self.config.countdown_secs,
                    );
                    if !opened_now
                        && ctx.input(|i| i.pointer.any_click())
                        && ctx
                            .input(|i| i.pointer.latest_pos())
                            .is_some_and(|p| !result.rect.contains(p))
                    {
                        self.popover_open = false;
                    }
                    match result.action {
                        PopupAction::None => {}
                        PopupAction::Item(item) => {
                            self.popover_open = false;
                            match item {
                                PopupItem::SetNextOnly => self.set_next_only(&ctx),
                                PopupItem::Countdown => {
                                    let target = self.selected;
                                    self.begin_countdown(&ctx, target);
                                }
                                PopupItem::DryRun => {
                                    self.view = View::DryRun;
                                    self.countdown = None;
                                }
                            }
                        }
                    }
                }
            }
            View::Settings => {
                let content_rect = Rect::from_min_max(
                    egui::pos2(full.left() + pad, title_rect.bottom() + pad),
                    egui::pos2(full.right() - pad, status_rect.top() - pad),
                );
                let selected_id = self.target_id(self.selected);
                let action = settings::draw(
                    ui,
                    content_rect,
                    lang,
                    &mut self.config,
                    &mut self.settings,
                    self.state.as_ref(),
                    selected_id.as_deref(),
                    self.has_priv,
                    self.flags.mock,
                    now,
                );
                match action {
                    SettingsAction::None => {}
                    SettingsAction::Back => self.view = View::Main,
                    SettingsAction::ConfigChanged => self.save_config(&ctx, now),
                    SettingsAction::ClearOverrides => {
                        self.config.linux_boot_id_override = None;
                        self.config.windows_boot_id_override = None;
                        self.settings.sync_from(&self.config);
                        self.save_config(&ctx, now);
                        if self.flags.mock {
                            if let Some(st) = self.state.as_mut() {
                                if st.entries.contains_key("0004") {
                                    st.linux_id = Some("0004".to_string());
                                }
                                if st.entries.contains_key("0000") {
                                    st.windows_id = Some("0000".to_string());
                                }
                            }
                        } else {
                            self.refresh(&ctx);
                        }
                    }
                    SettingsAction::CopyText(text) => {
                        ctx.copy_text(text);
                        self.show_toast(&ctx, I18n::get(lang, UiString::CopiedLabel));
                    }
                }
            }
            View::DryRun => {
                let content_rect = Rect::from_min_max(
                    egui::pos2(full.left() + pad, title_rect.bottom() + pad),
                    egui::pos2(full.right() - pad, status_rect.top() - pad),
                );
                let target_name = match self.selected {
                    CardTarget::CachyOs => "CachyOS",
                    CardTarget::Windows => "Windows 11",
                };
                let target_id = self
                    .target_id(self.selected)
                    .unwrap_or_else(|| "XXXX".to_string());
                let order = self
                    .state
                    .as_ref()
                    .map(|s| s.order.join(","))
                    .unwrap_or_default();
                let action = dry_run::draw(ui, content_rect, lang, target_name, &target_id, &order);
                match action {
                    DryRunAction::None => {}
                    DryRunAction::Back | DryRunAction::Close => self.view = View::Main,
                    DryRunAction::Copy(text) => {
                        ctx.copy_text(text);
                        self.show_toast(&ctx, I18n::get(lang, UiString::CopiedLabel));
                    }
                }
            }
        }

        status_bar::draw(
            &painter,
            status_rect,
            compact,
            lang,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn banner_startup_size_is_taller_and_clean_sizes_exact() {
        for compact in [false, true] {
            let clean = compute_window_size(compact, 0);
            let expected = if compact {
                (COMPACT_WIDTH, COMPACT_HEIGHT)
            } else {
                (FULL_WIDTH, FULL_HEIGHT)
            };
            assert_eq!(clean, expected);
            for banners in 1..=3 {
                let with_banner = compute_window_size(compact, banners);
                assert!(with_banner.1 > clean.1);
                assert_eq!(with_banner.0, clean.0);
            }
        }
    }
}
