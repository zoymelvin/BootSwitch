use eframe::egui::{self, Color32, Painter, Pos2, Rect, Shape, Stroke};

use super::theme::Theme;

/// Split Power Ring: off-white left C-arc, steel-blue right arc,
/// narrow bottom gap, and light-blue rounded stem bridging the top gap.
pub fn draw_app_logo(
    painter: &Painter,
    center: Pos2,
    size: f32,
    left_color: Color32,
    right_color: Color32,
    stem_color: Color32,
) {
    let stroke = (size * 0.15).max(1.6);
    let radius = (size - stroke) * 0.5;
    let bottom_gap = 0.10;
    let top_gap = 0.26;
    let segments = 20;

    let arc = |painter: &Painter, start: f32, end: f32, color: Color32| {
        let mut pts = Vec::with_capacity(segments + 1);
        for i in 0..=segments {
            let t = i as f32 / segments as f32;
            let a = start + (end - start) * t;
            pts.push(center + egui::Vec2::angled(a) * radius);
        }
        painter.line(pts, Stroke::new(stroke, color));
    };

    let right_start = -std::f32::consts::FRAC_PI_2 + top_gap;
    let right_end = std::f32::consts::FRAC_PI_2 - bottom_gap;
    arc(painter, right_start, right_end, right_color);

    let left_start = std::f32::consts::FRAC_PI_2 + bottom_gap;
    let left_end = std::f32::consts::FRAC_PI_2 * 3.0 - top_gap;
    arc(painter, left_start, left_end, left_color);

    // Rounded vertical pill stem bridging the top gap.
    let stem_w = stroke * 1.05;
    let stem = Rect::from_min_max(
        egui::pos2(center.x - stem_w * 0.5, center.y - size * 0.52),
        egui::pos2(center.x + stem_w * 0.5, center.y - size * 0.10),
    );
    painter.rect_filled(stem, stem_w * 0.5, stem_color);
}

/// Crisp official CachyOS logo rendered from embedded SVG‑derived PNG.
pub fn draw_cachyos_icon(painter: &Painter, rect: Rect, color: Color32) {
    use egui::{ColorImage, TextureOptions};

    static ICON_BYTES: &[u8] = include_bytes!("../../assets/icons/os-cachyos.png");
    static DECODE_FAILED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

    let ctx = painter.ctx();
    let key = egui::Id::unique("cachyos_icon_texture");

    // 1. Try to read cached texture handle (read‑only lock).
    let cached_id = ctx.data(|d| d.get_temp::<egui::TextureHandle>(key).map(|h| h.id()));

    if let Some(id) = cached_id {
        painter.image(
            id,
            rect,
            egui::Rect::from_min_max(egui::Pos2::ZERO, egui::Pos2::new(1.0, 1.0)),
            color,
        );
        return;
    }

    // 2. If decode already failed earlier, skip PNG and fall back.
    if DECODE_FAILED.load(std::sync::atomic::Ordering::Relaxed) {
        draw_fallback_cachyos_icon(painter, rect, color);
        return;
    }

    // 3. Decode PNG outside any egui lock.
    let decoder = png::Decoder::new(std::io::Cursor::new(ICON_BYTES));
    let (width, height, rgba) = match decoder.read_info() {
        Ok(mut reader) => {
            let mut buf = vec![0; reader.output_buffer_size().unwrap()];
            match reader.next_frame(&mut buf) {
                Ok(info) => (info.width as usize, info.height as usize, buf),
                Err(_) => {
                    DECODE_FAILED.store(true, std::sync::atomic::Ordering::Relaxed);
                    draw_fallback_cachyos_icon(painter, rect, color);
                    return;
                }
            }
        }
        Err(_) => {
            DECODE_FAILED.store(true, std::sync::atomic::Ordering::Relaxed);
            draw_fallback_cachyos_icon(painter, rect, color);
            return;
        }
    };

    // 4. Load texture (outside any data/memory lock).
    let image = ColorImage::from_rgba_unmultiplied([width, height], &rgba);
    let handle = ctx.load_texture("cachyos_icon", image, TextureOptions::LINEAR);

    // 5. Store handle with a short write lock.
    ctx.data_mut(|d| d.insert_temp(key, handle.clone()));

    painter.image(
        handle.id(),
        rect,
        egui::Rect::from_min_max(egui::Pos2::ZERO, egui::Pos2::new(1.0, 1.0)),
        color,
    );
}

fn draw_fallback_cachyos_icon(painter: &Painter, rect: Rect, color: Color32) {
    let center = rect.center();
    let radius = rect.width().min(rect.height()) * 0.40;
    let thick = radius * 0.30;
    let r_mid = radius - thick * 0.5;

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

/// RGBA pixels for the window icon: Split Power Ring in an obsidian squircle.
pub fn app_icon_rgba(size: u32) -> Vec<u8> {
    const FILL: [u8; 3] = [0x14, 0x14, 0x14];
    const BORDER: [u8; 3] = [0x2A, 0x2A, 0x2A];
    const LEFT: [u8; 3] = [0xED, 0xED, 0xED];
    const RIGHT: [u8; 3] = [0x3A, 0x73, 0xAE];
    const STEM: [u8; 3] = [0x6F, 0xA0, 0xD0];

    let s = size as f32;
    let c = s * 0.5;
    let inset = s * 0.06;
    let half_extent = s * 0.5 - inset;
    let corner = s * 0.24;
    let border = 1.0;
    let ring_r = s * 0.27;
    let ring_half = s * 0.072;
    let bottom_gap = 0.10f32;
    let top_gap = 0.26f32;
    let stem_r = s * 0.052;
    let stem_a = (c, c - s * 0.46);
    let stem_b = (c, c - s * 0.10);

    let mut rgba = vec![0u8; (size * size * 4) as usize];
    let samples = 4;
    let total = (samples * samples) as f32;

    for y in 0..size {
        for x in 0..size {
            let mut acc = [0.0f32; 4];
            for sy in 0..samples {
                for sx in 0..samples {
                    let px = x as f32 + (sx as f32 + 0.5) / samples as f32;
                    let py = y as f32 + (sy as f32 + 0.5) / samples as f32;

                    let qx = (px - c).abs() - (half_extent - corner);
                    let qy = (py - c).abs() - (half_extent - corner);
                    let outside = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt()
                        + qx.max(qy).min(0.0)
                        - corner;
                    if outside > 0.0 {
                        continue;
                    }
                    let mut color = if outside > -border { BORDER } else { FILL };

                    let dx = px - c;
                    let dy = py - c;
                    let dist = (dx * dx + dy * dy).sqrt();
                    if (dist - ring_r).abs() <= ring_half {
                        let mut a = dy.atan2(dx);
                        if a < -std::f32::consts::FRAC_PI_2 {
                            a += std::f32::consts::TAU;
                        }
                        let right = (-std::f32::consts::FRAC_PI_2 + top_gap)
                            ..=(std::f32::consts::FRAC_PI_2 - bottom_gap);
                        let left = (std::f32::consts::FRAC_PI_2 + bottom_gap)
                            ..=(std::f32::consts::FRAC_PI_2 * 3.0 - top_gap);
                        if right.contains(&a) {
                            color = RIGHT;
                        } else if left.contains(&a) {
                            color = LEFT;
                        }
                    }
                    if dist_to_segment((px, py), stem_a, stem_b) <= stem_r {
                        color = STEM;
                    }
                    acc[0] += color[0] as f32;
                    acc[1] += color[1] as f32;
                    acc[2] += color[2] as f32;
                    acc[3] += 1.0;
                }
            }
            let alpha = acc[3] / total;
            let idx = ((y * size + x) * 4) as usize;
            if alpha > 0.0 {
                rgba[idx] = (acc[0] / acc[3]).round() as u8;
                rgba[idx + 1] = (acc[1] / acc[3]).round() as u8;
                rgba[idx + 2] = (acc[2] / acc[3]).round() as u8;
                rgba[idx + 3] = (alpha * 255.0).round() as u8;
            }
        }
    }
    rgba
}
