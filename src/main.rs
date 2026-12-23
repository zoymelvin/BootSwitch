#![allow(dead_code)] // Phase 1: modules are wired into the UI in Phase 2.

use eframe::egui;

mod config;
mod i18n;
mod platform;
mod uefi;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("BootSwitch")
            .with_inner_size(egui::vec2(620.0, 480.0)),
        ..Default::default()
    };

    eframe::run_native(
        "BootSwitch",
        options,
        Box::new(|cc| Ok(Box::new(BootSwitchApp::new(cc)))),
    )
}

struct BootSwitchApp;

impl BootSwitchApp {
    fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self
    }
}

impl eframe::App for BootSwitchApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("BootSwitch - UEFI Boot Manager");
            ui.label("Placeholder UI for Phase 1");
            ui.separator();
            ui.label("Core backend modules scaffolded");
            ui.label("Config, i18n, uefi parsing, platform stubs ready");
        });
    }
}
