use eframe::egui::{self, Color32, Painter, Pos2, Rect, Shape, Stroke};

use super::theme::Theme;

/// Two sleek opposing horizontal arrows:
/// top-right `#6FA0D0`, bottom-left `#EDEDED`.
pub fn draw_app_logo(painter: &Painter, center: Pos2, size: f32) {
    let s = size * 0.5;
    let stroke = (size * 0.09).max(1.2);

    // Top arrow pointing right
    let top_y = center.y - size * 0.18;
    let color_top = Theme::ACCENT_TEXT;
    painter.line_segment(
        [
            egui::pos2(center.x - s, top_y),
            egui::pos2(center.x + s, top_y),
        ],
        Stroke::new(stroke, color_top),
    );
    let head = size * 0.22;
    painter.line_segment(
        [
            egui::pos2(center.x + s - head, top_y - head),
            egui::pos2(center.x + s, top_y),
        ],
        Stroke::new(stroke, color_top),
    );
    painter.line_segment(
        [
            egui::pos2(center.x + s - head, top_y + head),
            egui::pos2(center.x + s, top_y),
        ],
        Stroke::new(stroke, color_top),
    );

    // Bottom arrow pointing left
    let bot_y = center.y + size * 0.18;
    let color_bot = Theme::TEXT_PRIMARY;
    painter.line_segment(
        [
            egui::pos2(center.x + s, bot_y),
            egui::pos2(center.x - s, bot_y),
        ],
        Stroke::new(stroke, color_bot),
    );
    painter.line_segment(
        [
            egui::pos2(center.x - s + head, bot_y - head),
            egui::pos2(center.x - s, bot_y),
        ],
        Stroke::new(stroke, color_bot),
    );
    painter.line_segment(
        [
            egui::pos2(center.x - s + head, bot_y + head),
            egui::pos2(center.x - s, bot_y),
        ],
        Stroke::new(stroke, color_bot),
    );
}

/// Stylized angular geometric C polygon opening right + 3 crisp diamond nodes.
pub fn draw_cachyos_icon(painter: &Painter, rect: Rect, color: Color32) {
    let center = rect.center();
    let radius = rect.width().min(rect.height()) * 0.40;
    let thick = radius * 0.30;
    let r_mid = radius - thick * 0.5;

    // Arc from 45° to 315° through top/left/bottom (opens right).
    let start = std::f32::consts::FRAC_PI_4;
    let end = start + std::f32::consts::PI * 1.5;
    let segments = 10;
    let mut pts = Vec::with_capacity(segments + 1);
    for i in 0..=segments {
        let t = i as f32 / segments as f32;
        let angle = start + (end - start) * t;
        pts.push(center + egui::Vec2::angled(angle) * r_mid);
    }
    painter.line(pts, Stroke::new(thick, color));

    // 3 crisp diamond accent nodes on the right opening.
    let node = radius * 0.16;
    let nx = center.x + radius * 0.78;
    for dy in [-radius * 0.42, 0.0, radius * 0.42] {
        draw_diamond(painter, egui::pos2(nx, center.y + dy), node, color);
    }
}

fn draw_diamond(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let points = vec![
        center + egui::vec2(0.0, -size),
        center + egui::vec2(size, 0.0),
        center + egui::vec2(0.0, size),
        center + egui::vec2(-size, 0.0),
    ];
    painter.add(Shape::convex_polygon(points, color, Stroke::NONE));
}

/// Windows 11 mark: 4 equal squares in a symmetric 2x2 grid, slight 1px radius.
pub fn draw_windows_icon(painter: &Painter, rect: Rect, color: Color32) {
    let side = rect.width().min(rect.height());
    let gap = side * 0.11;
    let cell = (side - gap) * 0.5;
    let origin = rect.center() - egui::vec2(side * 0.5, side * 0.5);
    for row in 0..2 {
        for col in 0..2 {
            let min = origin + egui::vec2(col as f32 * (cell + gap), row as f32 * (cell + gap));
            let square = Rect::from_min_size(min, egui::vec2(cell, cell));
            painter.rect_filled(square, 1.0, color);
        }
    }
}

/// Filled accent circle + crisp white 1.8px checkmark polyline.
pub fn draw_check_badge(painter: &Painter, center: Pos2, radius: f32) {
    painter.circle_filled(center, radius, Theme::ACCENT_PRIMARY);
    let stroke = Stroke::new(1.8, Color32::WHITE);
    let w = radius * 0.50;
    let h = radius * 0.45;
    painter.line(
        vec![
            center + egui::vec2(-w, 0.0),
            center + egui::vec2(-w * 0.15, h),
            center + egui::vec2(w, -h),
        ],
        stroke,
    );
}

pub fn draw_chevron_down(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let w = size * 0.5;
    let h = size * 0.28;
    painter.line(
        vec![
            center + egui::vec2(-w, -h * 0.5),
            center + egui::vec2(0.0, h),
            center + egui::vec2(w, -h * 0.5),
        ],
        Stroke::new(1.5, color),
    );
}

pub fn draw_power_restart(painter: &Painter, center: Pos2, radius: f32, color: Color32) {
    let stroke = Stroke::new(1.5, color);
    // Open circular arc with a generous top gap so the stem reads cleanly.
    let gap = 0.68;
    let start = -std::f32::consts::FRAC_PI_2 + gap;
    let end = -std::f32::consts::FRAC_PI_2 - gap + std::f32::consts::TAU;
    let segments = 16;
    let mut pts = Vec::with_capacity(segments + 1);
    for i in 0..=segments {
        let t = i as f32 / segments as f32;
        let a = start + (end - start) * t;
        pts.push(center + egui::Vec2::angled(a) * radius);
    }
    painter.line(pts, stroke);

    // Arrow head at the arc end.
    let tip = center + egui::Vec2::angled(start) * radius;
    let dir = egui::Vec2::angled(start + std::f32::consts::FRAC_PI_2);
    let head = radius * 0.52;
    let side = egui::vec2(-dir.y, dir.x) * head * 0.65;
    painter.line_segment([tip, tip - dir * head + side], stroke);
    painter.line_segment([tip, tip - dir * head - side], stroke);

    // Vertical power stem, clear of the arc gap.
    painter.line_segment(
        [
            center + egui::vec2(0.0, -radius * 1.02),
            center + egui::vec2(0.0, -radius * 0.12),
        ],
        stroke,
    );
}

pub fn draw_resize_toggle(painter: &Painter, rect: Rect, color: Color32) {
    let c = rect.center();
    let s = rect.width().min(rect.height()) * 0.28;
    let stroke = Stroke::new(1.4, color);
    // Opposing diagonal arrows
    painter.line_segment(
        [c + egui::vec2(-s, s), c + egui::vec2(-s * 0.15, s * 0.15)],
        stroke,
    );
    painter.line_segment([c + egui::vec2(-s, s * 0.2), c + egui::vec2(-s, s)], stroke);
    painter.line_segment([c + egui::vec2(-s * 0.2, s), c + egui::vec2(-s, s)], stroke);
    painter.line_segment(
        [c + egui::vec2(s, -s), c + egui::vec2(s * 0.15, -s * 0.15)],
        stroke,
    );
    painter.line_segment([c + egui::vec2(s, -s * 0.2), c + egui::vec2(s, -s)], stroke);
    painter.line_segment([c + egui::vec2(s * 0.2, -s), c + egui::vec2(s, -s)], stroke);
}

pub fn draw_refresh(painter: &Painter, center: Pos2, radius: f32, color: Color32) {
    let stroke = Stroke::new(1.4, color);
    let start = 0.4;
    let end = start + std::f32::consts::PI * 1.5;
    let segments = 14;
    let mut pts = Vec::with_capacity(segments + 1);
    for i in 0..=segments {
        let t = i as f32 / segments as f32;
        let a = start + (end - start) * t;
        pts.push(center + egui::Vec2::angled(a) * radius);
    }
    painter.line(pts, stroke);
    let tip = center + egui::Vec2::angled(end) * radius;
    let tangent = egui::Vec2::angled(end + std::f32::consts::FRAC_PI_2);
    let head = radius * 0.55;
    let side = egui::vec2(-tangent.y, tangent.x) * head * 0.65;
    painter.line_segment([tip, tip - tangent * head + side], stroke);
    painter.line_segment([tip, tip - tangent * head - side], stroke);
}

pub fn draw_gear(painter: &Painter, center: Pos2, radius: f32, color: Color32) {
    let stroke = Stroke::new(1.4, color);
    // 8 teeth + ring + center hole
    for i in 0..8 {
        let a = i as f32 * std::f32::consts::TAU / 8.0;
        let p1 = center + egui::Vec2::angled(a) * (radius * 0.78);
        let p2 = center + egui::Vec2::angled(a) * radius;
        painter.line_segment([p1, p2], Stroke::new(1.8, color));
    }
    painter.circle_stroke(center, radius * 0.62, stroke);
    painter.circle_stroke(center, radius * 0.22, stroke);
}

pub fn draw_close(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let s = size * 0.5;
    let stroke = Stroke::new(1.5, color);
    painter.line_segment(
        [center + egui::vec2(-s, -s), center + egui::vec2(s, s)],
        stroke,
    );
    painter.line_segment(
        [center + egui::vec2(s, -s), center + egui::vec2(-s, s)],
        stroke,
    );
}

pub fn draw_lock(painter: &Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(1.3, color);
    let w = rect.width();
    let body = Rect::from_center_size(
        egui::pos2(rect.center().x, rect.center().y + w * 0.12),
        egui::vec2(w * 0.62, w * 0.48),
    );
    painter.rect_stroke(body, 1.5, stroke, egui::StrokeKind::Middle);
    // Shackle
    let top_y = body.top();
    let sh_w = w * 0.36;
    let sh_h = w * 0.34;
    let cx = rect.center().x;
    painter.line(
        vec![
            egui::pos2(cx - sh_w * 0.5, top_y),
            egui::pos2(cx - sh_w * 0.5, top_y - sh_h * 0.55),
            egui::pos2(cx - sh_w * 0.25, top_y - sh_h),
            egui::pos2(cx + sh_w * 0.25, top_y - sh_h),
            egui::pos2(cx + sh_w * 0.5, top_y - sh_h * 0.55),
            egui::pos2(cx + sh_w * 0.5, top_y),
        ],
        stroke,
    );
}

pub fn draw_shield(painter: &Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(1.3, color);
    let w = rect.width();
    let h = rect.height();
    let cx = rect.center().x;
    let top = rect.top();
    let bottom = top + h;
    let pts = vec![
        egui::pos2(cx, top),
        egui::pos2(cx + w * 0.5, top + h * 0.14),
        egui::pos2(cx + w * 0.46, top + h * 0.62),
        egui::pos2(cx, bottom),
        egui::pos2(cx - w * 0.46, top + h * 0.62),
        egui::pos2(cx - w * 0.5, top + h * 0.14),
        egui::pos2(cx, top),
    ];
    painter.line(pts, stroke);
}

pub fn draw_warning_triangle(painter: &Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(1.3, color);
    let c = rect.center();
    let w = rect.width() * 0.5;
    let h = rect.height() * 0.5;
    painter.line(
        vec![
            egui::pos2(c.x, c.y - h),
            egui::pos2(c.x + w, c.y + h * 0.85),
            egui::pos2(c.x - w, c.y + h * 0.85),
            egui::pos2(c.x, c.y - h),
        ],
        stroke,
    );
    painter.line_segment(
        [
            egui::pos2(c.x, c.y - h * 0.35),
            egui::pos2(c.x, c.y + h * 0.35),
        ],
        stroke,
    );
    painter.circle_filled(egui::pos2(c.x, c.y + h * 0.62), 0.9, color);
}

pub fn draw_pin(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let stroke = Stroke::new(1.4, color);
    painter.circle_stroke(center + egui::vec2(0.0, -size * 0.22), size * 0.28, stroke);
    painter.line_segment(
        [
            center + egui::vec2(0.0, size * 0.05),
            center + egui::vec2(0.0, size * 0.65),
        ],
        stroke,
    );
    painter.line_segment(
        [
            center + egui::vec2(-size * 0.26, size * 0.14),
            center + egui::vec2(size * 0.26, size * 0.14),
        ],
        stroke,
    );
}

pub fn draw_clock(painter: &Painter, center: Pos2, radius: f32, color: Color32) {
    let stroke = Stroke::new(1.4, color);
    painter.circle_stroke(center, radius, stroke);
    painter.line_segment([center, center + egui::vec2(0.0, -radius * 0.58)], stroke);
    painter.line_segment(
        [center, center + egui::vec2(radius * 0.42, radius * 0.2)],
        stroke,
    );
}

pub fn draw_terminal(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let stroke = Stroke::new(1.3, color);
    let rect = Rect::from_center_size(center, egui::vec2(size * 1.35, size));
    painter.rect_stroke(rect, 2.5, stroke, egui::StrokeKind::Middle);
    painter.line(
        vec![
            center + egui::vec2(-size * 0.42, -size * 0.16),
            center + egui::vec2(-size * 0.12, size * 0.06),
            center + egui::vec2(-size * 0.42, size * 0.28),
        ],
        stroke,
    );
    painter.line_segment(
        [
            center + egui::vec2(size * 0.02, size * 0.28),
            center + egui::vec2(size * 0.36, size * 0.28),
        ],
        stroke,
    );
}

fn dist_to_segment(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (px, py) = p;
    let (ax, ay) = a;
    let (bx, by) = b;
    let dx = bx - ax;
    let dy = by - ay;
    let len2 = dx * dx + dy * dy;
    let t = if len2 == 0.0 {
        0.0
    } else {
        (((px - ax) * dx + (py - ay) * dy) / len2).clamp(0.0, 1.0)
    };
    let qx = ax + dx * t;
    let qy = ay + dy * t;
    ((px - qx).powi(2) + (py - qy).powi(2)).sqrt()
}

/// RGBA pixels for the window icon: BootSwitch opposing-arrow emblem.
pub fn app_icon_rgba(size: u32) -> Vec<u8> {
    let s = size as f32;
    let half = (s * 0.045).max(1.2);
    let top_y = s * 0.36;
    let bot_y = s * 0.64;
    let x0 = s * 0.18;
    let x1 = s * 0.82;
    let head = s * 0.15;
    let top_segs = [
        ((x0, top_y), (x1, top_y)),
        ((x1 - head, top_y - head), (x1, top_y)),
        ((x1 - head, top_y + head), (x1, top_y)),
    ];
    let bot_segs = [
        ((x0, bot_y), (x1, bot_y)),
        ((x0 + head, bot_y - head), (x0, bot_y)),
        ((x0 + head, bot_y + head), (x0, bot_y)),
    ];
    let mut rgba = vec![0u8; (size * size * 4) as usize];
    for y in 0..size {
        for x in 0..size {
            let p = (x as f32 + 0.5, y as f32 + 0.5);
            let on_top = top_segs
                .iter()
                .any(|(a, b)| dist_to_segment(p, *a, *b) <= half);
            let on_bot = bot_segs
                .iter()
                .any(|(a, b)| dist_to_segment(p, *a, *b) <= half);
            let (r, g, b, a) = if on_top {
                (0x6F, 0xA0, 0xD0, 255)
            } else if on_bot {
                (0xED, 0xED, 0xED, 255)
            } else {
                (0, 0, 0, 0)
            };
            let idx = ((y * size + x) * 4) as usize;
            rgba[idx] = r;
            rgba[idx + 1] = g;
            rgba[idx + 2] = b;
            rgba[idx + 3] = a;
        }
    }
    rgba
}
