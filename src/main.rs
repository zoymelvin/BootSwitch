#![allow(dead_code)] // Phase 3 surface (write actions, settings, dry-run) kept ahead of UI wiring
#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

mod app;
mod config;
mod i18n;
mod platform;
mod uefi;
mod ui;

use app::{BootSwitchApp, PreviewFlags, compute_window_size, startup_banner_count};
use config::AppConfig;
use eframe::egui;

fn main() -> eframe::Result<()> {
    let flags = PreviewFlags::parse(std::env::args().skip(1));
    let config = AppConfig::load();
    let compact = flags.compact || config.compact_mode;
    let banner_count = startup_banner_count(flags);
    let (width, height) = compute_window_size(compact, banner_count);
    let size = egui::vec2(width, height);

    let icon_size = 64u32;
    let icon = egui::IconData {
        rgba: ui::icons::app_icon_rgba(icon_size),
        width: icon_size,
        height: icon_size,
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("BootSwitch")
            .with_app_id("bootswitch")
            .with_inner_size(size)
            .with_min_inner_size(size)
            .with_max_inner_size(size)
            .with_resizable(true)
            .with_icon(std::sync::Arc::new(icon))
            .with_decorations(config.use_native_decorations),
        ..Default::default()
    };

    eframe::run_native(
        "BootSwitch",
        options,
        Box::new(move |cc| Ok(Box::new(BootSwitchApp::new(cc, flags)))),
    )
}
