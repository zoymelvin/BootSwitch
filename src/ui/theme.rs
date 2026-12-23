use eframe::egui;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Obsidian + Blue palette. True-neutral matte grayscale surfaces (R=G=B),
/// zero gradients, zero glow.
pub struct Theme;

impl Theme {
    // Surfaces
    pub const BG_BACKDROP: egui::Color32 = egui::Color32::from_rgb(0x09, 0x09, 0x09); // #090909
    pub const BG_FOOTER: egui::Color32 = egui::Color32::from_rgb(0x0C, 0x0C, 0x0C); // #0C0C0C
    pub const BG_WINDOW: egui::Color32 = egui::Color32::from_rgb(0x11, 0x11, 0x11); // #111111
    pub const BG_CARD: egui::Color32 = egui::Color32::from_rgb(0x16, 0x16, 0x16); // #161616
    pub const BG_CARD_HOVER: egui::Color32 = egui::Color32::from_rgb(0x1A, 0x1A, 0x1A); // #1A1A1A
    pub const BG_POPOVER: egui::Color32 = egui::Color32::from_rgb(0x18, 0x18, 0x18); // #181818

    // Borders
    pub const BORDER_SUBTLE: egui::Color32 = egui::Color32::from_rgb(0x22, 0x22, 0x22); // #222222
    pub const BORDER_CARD: egui::Color32 = egui::Color32::from_rgb(0x26, 0x26, 0x26); // #262626
    pub const BORDER_HOVER: egui::Color32 = egui::Color32::from_rgb(0x35, 0x35, 0x35); // #353535

    // Accent
    pub const ACCENT_PRIMARY: egui::Color32 = egui::Color32::from_rgb(0x2E, 0x5A, 0x88); // #2E5A88
    pub const ACCENT_HOVER: egui::Color32 = egui::Color32::from_rgb(0x38, 0x69, 0x9B); // #38699B
    pub const ACCENT_PRESSED: egui::Color32 = egui::Color32::from_rgb(0x25, 0x4A, 0x70); // #254A70
    pub const ACCENT_TEXT: egui::Color32 = egui::Color32::from_rgb(0x6F, 0xA0, 0xD0); // #6FA0D0

    // Text
    pub const TEXT_PRIMARY: egui::Color32 = egui::Color32::from_rgb(0xED, 0xED, 0xED); // #EDEDED
    pub const TEXT_BTN: egui::Color32 = egui::Color32::from_rgb(0xF4, 0xF4, 0xF4); // #F4F4F4
    pub const TEXT_SECONDARY: egui::Color32 = egui::Color32::from_rgb(0xA1, 0xA1, 0xA1); // #A1A1A1
    pub const TEXT_MUTED: egui::Color32 = egui::Color32::from_rgb(0x6B, 0x6B, 0x6B); // #6B6B6B

    // Status
    pub const STATUS_GREEN: egui::Color32 = egui::Color32::from_rgb(0x4E, 0xA8, 0x7E); // #4EA87E
    pub const STATUS_AMBER: egui::Color32 = egui::Color32::from_rgb(0xC4, 0x92, 0x3A); // #C4923A

    // Icons
    pub const ICON_IDLE: egui::Color32 = egui::Color32::from_rgb(0x8E, 0x8E, 0x8E); // #8E8E8E

    // Banners, popover, countdown
    pub const BANNER_WARN_BG: egui::Color32 = egui::Color32::from_rgb(0x1B, 0x16, 0x0F); // #1B160F
    pub const BANNER_INFO_BG: egui::Color32 = egui::Color32::from_rgb(0x15, 0x18, 0x1C); // #15181C
    pub const POPOVER_BORDER: egui::Color32 = egui::Color32::from_rgb(0x2E, 0x2E, 0x2E); // #2E2E2E
    pub const COUNTDOWN_TRACK: egui::Color32 = egui::Color32::from_rgb(0x22, 0x43, 0x64); // #224364
    pub const COUNTDOWN_FILL: egui::Color32 = egui::Color32::from_rgb(0x3F, 0x76, 0xAD); // #3F76AD

    pub fn font(size: f32) -> egui::FontId {
        egui::FontId::new(size, egui::FontFamily::Proportional)
    }

    pub fn mono(size: f32) -> egui::FontId {
        egui::FontId::new(size, egui::FontFamily::Monospace)
    }

    pub fn apply(ctx: &egui::Context) {
        ctx.all_styles_mut(|style| {
            style.visuals.dark_mode = true;
            style.visuals.window_fill = Self::BG_WINDOW;
            style.visuals.panel_fill = Self::BG_WINDOW;
            style.visuals.extreme_bg_color = Self::BG_BACKDROP;
            style.visuals.window_stroke = egui::Stroke::new(1.0, Self::BORDER_CARD);
            style.visuals.window_corner_radius = egui::CornerRadius::same(0);
            style.visuals.selection.bg_fill = Self::ACCENT_PRIMARY;
            style.visuals.selection.stroke = egui::Stroke::new(1.0, Self::ACCENT_TEXT);
            style.visuals.override_text_color = Some(Self::TEXT_PRIMARY);
            let w = &mut style.visuals.widgets;
            w.noninteractive.bg_fill = Self::BG_WINDOW;
            w.noninteractive.weak_bg_fill = Self::BG_WINDOW;
            w.noninteractive.bg_stroke = egui::Stroke::new(1.0, Self::BORDER_CARD);
            w.noninteractive.fg_stroke = egui::Stroke::new(1.0, Self::TEXT_SECONDARY);
            w.inactive.bg_fill = Self::BG_CARD;
            w.inactive.weak_bg_fill = Self::BG_CARD;
            w.inactive.bg_stroke = egui::Stroke::new(1.0, Self::BORDER_CARD);
            w.inactive.fg_stroke = egui::Stroke::new(1.0, Self::TEXT_PRIMARY);
            w.hovered.bg_fill = Self::BG_CARD_HOVER;
            w.hovered.weak_bg_fill = Self::BG_CARD_HOVER;
            w.hovered.bg_stroke = egui::Stroke::new(1.0, Self::BORDER_HOVER);
            w.hovered.fg_stroke = egui::Stroke::new(1.0, Self::TEXT_PRIMARY);
            w.active.bg_fill = Self::ACCENT_PRESSED;
            w.active.weak_bg_fill = Self::ACCENT_PRESSED;
            w.active.bg_stroke = egui::Stroke::new(1.0, Self::ACCENT_PRIMARY);
            w.active.fg_stroke = egui::Stroke::new(1.0, Self::TEXT_PRIMARY);
            w.open.bg_fill = Self::BG_POPOVER;
            w.open.weak_bg_fill = Self::BG_POPOVER;
            w.open.bg_stroke = egui::Stroke::new(1.0, Self::BORDER_HOVER);
            w.open.fg_stroke = egui::Stroke::new(1.0, Self::TEXT_PRIMARY);
        });
    }

    /// Loads system fonts with graceful fallback to egui defaults.
    /// Search order: assets/fonts/ first, then system font directories.
    pub fn load_fonts(ctx: &egui::Context) {
        let mut fonts = egui::FontDefinitions::default();
        let mut loaded = false;

        let ui_candidates = [
            "Inter",
            "Noto Sans",
            "Liberation Sans",
            "Cantarell",
            "DejaVu Sans",
        ];
        let mono_candidates = [
            "JetBrains Mono",
            "Geist Mono",
            "Hack",
            "Liberation Mono",
            "DejaVu Sans Mono",
        ];

        let mut search_paths = Vec::new();
        // assets/fonts relative to CWD and executable dir
        search_paths.push(PathBuf::from("assets/fonts"));
        if let Ok(exe) = std::env::current_exe()
            && let Some(dir) = exe.parent()
        {
            search_paths.push(dir.join("assets/fonts"));
        }
        // system font dirs
        search_paths.push(PathBuf::from("/usr/share/fonts"));
        search_paths.push(PathBuf::from("/usr/local/share/fonts"));
        if let Some(home) = std::env::var_os("HOME") {
            search_paths.push(PathBuf::from(&home).join(".local/share/fonts"));
            search_paths.push(PathBuf::from(&home).join(".fonts"));
        }

        let mut files = Vec::new();
        for dir in &search_paths {
            collect_font_files(dir, 0, &mut files);
        }

        let ui_font = find_font(&files, &ui_candidates);
        let mono_font = find_font(&files, &mono_candidates);

        if let Some(path) = ui_font
            && let Ok(bytes) = std::fs::read(&path)
        {
            fonts.font_data.insert(
                "bootswitch-ui".to_owned(),
                Arc::new(egui::FontData::from_owned(bytes)),
            );
            fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .insert(0, "bootswitch-ui".to_owned());
            loaded = true;
        }
        if let Some(path) = mono_font
            && let Ok(bytes) = std::fs::read(&path)
        {
            fonts.font_data.insert(
                "bootswitch-mono".to_owned(),
                Arc::new(egui::FontData::from_owned(bytes)),
            );
            fonts
                .families
                .entry(egui::FontFamily::Monospace)
                .or_default()
                .insert(0, "bootswitch-mono".to_owned());
            loaded = true;
        }

        if loaded {
            ctx.set_fonts(fonts);
        }
    }
}

fn collect_font_files(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    if depth > 6 || !dir.is_dir() {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_font_files(&path, depth + 1, out);
        } else if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            let ext = ext.to_ascii_lowercase();
            if ext == "ttf" || ext == "otf" {
                out.push(path);
            }
        }
    }
}

fn find_font(files: &[PathBuf], candidates: &[&str]) -> Option<PathBuf> {
    for candidate in candidates {
        let needle = normalize(candidate);
        for path in files {
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            let lower = name.to_ascii_lowercase();
            let norm = normalize(&lower);
            let matches = norm.starts_with(&needle);
            let avoid = lower.contains("bold")
                || lower.contains("italic")
                || lower.contains("oblique")
                || lower.contains("light")
                || lower.contains("thin")
                || lower.contains("black")
                || lower.contains("extrabold");
            if matches && !avoid {
                return Some(path.clone());
            }
        }
        // second pass: allow non-regular variants if no regular found
        for path in files {
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            let lower = name.to_ascii_lowercase();
            if normalize(&lower).starts_with(&needle) {
                return Some(path.clone());
            }
        }
    }
    None
}

fn normalize(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_neutral(c: egui::Color32) {
        let [r, g, b, _] = c.to_array();
        assert_eq!(r, g);
        assert_eq!(g, b);
    }

    #[test]
    fn grayscale_surfaces_are_neutral() {
        assert_neutral(Theme::BG_BACKDROP);
        assert_neutral(Theme::BG_FOOTER);
        assert_neutral(Theme::BG_WINDOW);
        assert_neutral(Theme::BG_CARD);
        assert_neutral(Theme::BG_CARD_HOVER);
        assert_neutral(Theme::BG_POPOVER);
        assert_neutral(Theme::BORDER_SUBTLE);
        assert_neutral(Theme::BORDER_CARD);
        assert_neutral(Theme::BORDER_HOVER);
        assert_neutral(Theme::TEXT_PRIMARY);
        assert_neutral(Theme::TEXT_BTN);
        assert_neutral(Theme::TEXT_SECONDARY);
        assert_neutral(Theme::TEXT_MUTED);
    }
}
