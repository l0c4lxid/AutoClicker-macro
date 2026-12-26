use egui::{pos2, vec2, Color32, Painter, Pos2, Rect, Rounding, Sense, Stroke, Ui, Vec2};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Dashboard,
    Shield,
    Bolt,
    Gear,
    Play,
    Pause,
    StopOctagon,
    Warning,
    Reset,
    Clock,
    Mouse,
    Keyboard,
    Volume,
    Sun,
    Moon,
    Target,
    Check,
    Key,
    Cpu,
    Sliders,
}

/// Allocates a square slot and draws a crisp anti-aliased vector icon.
pub fn draw_icon(ui: &mut Ui, icon: Icon, size: f32, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    paint_icon(ui.painter(), rect, icon, color);
}

/// Paints an icon centered inside `rect` with stroke thickness scaled to `rect`.
pub fn paint_icon(painter: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let c = rect.center();
    let s = rect.width().min(rect.height());
    let sw = (s * 0.11).max(1.25);
    let stroke = Stroke::new(sw, color);
    let r = s * 0.38;

    match icon {
        Icon::Dashboard => {
            let g = s * 0.08;
            let cell = (s * 0.78 - g) * 0.5;
            let left = c.x - cell - g * 0.5;
            let right = c.x + g * 0.5;
            let top = c.y - cell - g * 0.5;
            let bottom = c.y + g * 0.5;
            let rnd = Rounding::same(s * 0.1);
            painter.rect_stroke(Rect::from_min_size(pos2(left, top), vec2(cell, cell)), rnd, stroke);
            painter.rect_filled(Rect::from_min_size(pos2(right, top), vec2(cell, cell)), rnd, color);
            painter.rect_stroke(Rect::from_min_size(pos2(left, bottom), vec2(cell, cell)), rnd, stroke);
            painter.rect_stroke(Rect::from_min_size(pos2(right, bottom), vec2(cell, cell)), rnd, stroke);
        }
        Icon::Shield => {
            let pts = vec![
                pos2(c.x, c.y - r * 1.1),
                pos2(c.x + r * 0.9, c.y - r * 0.7),
                pos2(c.x + r * 0.78, c.y + r * 0.15),
                pos2(c.x, c.y + r * 1.1),
                pos2(c.x - r * 0.78, c.y + r * 0.15),
                pos2(c.x - r * 0.9, c.y - r * 0.7),
            ];
            painter.add(egui::Shape::closed_line(pts, stroke));
            // Inner checkmark
            let check = vec![
                pos2(c.x - r * 0.36, c.y),
                pos2(c.x - r * 0.08, c.y + r * 0.30),
                pos2(c.x + r * 0.38, c.y - r * 0.25),
            ];
            painter.add(egui::Shape::line(check, stroke));
        }
        Icon::Bolt => {
            let pts = vec![
                pos2(c.x + r * 0.15, c.y - r * 1.1),
                pos2(c.x - r * 0.65, c.y + r * 0.08),
                pos2(c.x + r * 0.02, c.y + r * 0.08),
                pos2(c.x - r * 0.18, c.y + r * 1.1),
                pos2(c.x + r * 0.65, c.y - r * 0.12),
                pos2(c.x - r * 0.02, c.y - r * 0.12),
            ];
            painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        Icon::Gear => {
            painter.circle_stroke(c, r * 0.52, stroke);
            painter.circle_stroke(c, r * 0.18, stroke);
            for i in 0..8 {
                let a = (i as f32) * std::f32::consts::TAU / 8.0;
                let p0 = c + vec2(a.cos(), a.sin()) * (r * 0.62);
                let p1 = c + vec2(a.cos(), a.sin()) * (r * 1.02);
                painter.line_segment([p0, p1], Stroke::new(sw * 1.35, color));
            }
        }
        Icon::Play => {
            let pts = vec![
                pos2(c.x - r * 0.62, c.y - r * 0.85),
                pos2(c.x + r * 0.85, c.y),
                pos2(c.x - r * 0.62, c.y + r * 0.85),
            ];
            painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        Icon::Pause => {
            let bw = r * 0.42;
            let bh = r * 1.55;
            let gap = r * 0.28;
            let rnd = Rounding::same(bw * 0.35);
            painter.rect_filled(
                Rect::from_center_size(pos2(c.x - gap - bw * 0.5, c.y), vec2(bw, bh)),
                rnd,
                color,
            );
            painter.rect_filled(
                Rect::from_center_size(pos2(c.x + gap + bw * 0.5, c.y), vec2(bw, bh)),
                rnd,
                color,
            );
        }
        Icon::StopOctagon => {
            let mut pts = Vec::with_capacity(8);
            for i in 0..8 {
                let a = (i as f32) * std::f32::consts::TAU / 8.0 + std::f32::consts::FRAC_PI_8;
                pts.push(c + vec2(a.cos(), a.sin()) * (r * 1.08));
            }
            painter.add(egui::Shape::closed_line(pts, stroke));
            let sq = r * 0.68;
            painter.rect_filled(
                Rect::from_center_size(c, vec2(sq, sq)),
                Rounding::same(s * 0.06),
                color,
            );
        }
        Icon::Warning => {
            let pts = vec![
                pos2(c.x, c.y - r * 1.0),
                pos2(c.x + r * 1.05, c.y + r * 0.88),
                pos2(c.x - r * 1.05, c.y + r * 0.88),
            ];
            painter.add(egui::Shape::closed_line(pts, stroke));
            painter.line_segment(
                [pos2(c.x, c.y - r * 0.32), pos2(c.x, c.y + r * 0.28)],
                stroke,
            );
            painter.circle_filled(pos2(c.x, c.y + r * 0.58), sw * 0.62, color);
        }
        Icon::Reset => {
            let rad = r * 0.86;
            let mut arc = Vec::with_capacity(18);
            let start = -std::f32::consts::FRAC_PI_2 + 0.65;
            let end = start + std::f32::consts::TAU * 0.78;
            for i in 0..=16 {
                let t = i as f32 / 16.0;
                let a = start + (end - start) * t;
                arc.push(c + vec2(a.cos(), a.sin()) * rad);
            }
            painter.add(egui::Shape::line(arc, stroke));
            // Arrow head at start
            let tip = c + vec2(start.cos(), start.sin()) * rad;
            let head = vec![
                tip,
                tip + vec2(-r * 0.48, -r * 0.10),
                tip + vec2(-r * 0.10, r * 0.46),
            ];
            painter.add(egui::Shape::convex_polygon(head, color, Stroke::NONE));
        }
        Icon::Clock => {
            painter.circle_stroke(c, r * 0.96, stroke);
            painter.line_segment([c, pos2(c.x, c.y - r * 0.54)], stroke);
            painter.line_segment([c, pos2(c.x + r * 0.44, c.y + r * 0.2)], stroke);
        }
        Icon::Mouse => {
            let body = Rect::from_center_size(c, vec2(r * 1.28, r * 1.92));
            painter.rect_stroke(body, Rounding::same(r * 0.64), stroke);
            painter.line_segment(
                [pos2(c.x, body.top() + r * 0.30), pos2(c.x, body.top() + r * 0.72)],
                stroke,
            );
        }
        Icon::Keyboard => {
            let body = Rect::from_center_size(c, vec2(r * 2.05, r * 1.38));
            painter.rect_stroke(body, Rounding::same(s * 0.1), stroke);
            let dot_r = (s * 0.055).max(1.0);
            for row in [-0.24_f32, 0.04_f32] {
                for col in [-0.56_f32, -0.19, 0.19, 0.56] {
                    painter.circle_filled(c + vec2(col * r, row * r), dot_r, color);
                }
            }
            painter.line_segment(
                [pos2(c.x - r * 0.48, c.y + r * 0.34), pos2(c.x + r * 0.48, c.y + r * 0.34)],
                stroke,
            );
        }
        Icon::Volume => {
            let cone = vec![
                pos2(c.x - r * 0.85, c.y - r * 0.32),
                pos2(c.x - r * 0.42, c.y - r * 0.32),
                pos2(c.x - r * 0.02, c.y - r * 0.78),
                pos2(c.x - r * 0.02, c.y + r * 0.78),
                pos2(c.x - r * 0.42, c.y + r * 0.32),
                pos2(c.x - r * 0.85, c.y + r * 0.32),
            ];
            painter.add(egui::Shape::convex_polygon(cone, color, Stroke::NONE));
            for (rad, span) in [(r * 0.42, 0.75_f32), (r * 0.78, 0.88_f32)] {
                let mut arc = Vec::with_capacity(9);
                for i in 0..=8 {
                    let t = i as f32 / 8.0;
                    let a = -span + t * span * 2.0;
                    arc.push(pos2(c.x + r * 0.08, c.y) + vec2(a.cos(), a.sin()) * rad);
                }
                painter.add(egui::Shape::line(arc, stroke));
            }
        }
        Icon::Sun => {
            painter.circle_stroke(c, r * 0.48, stroke);
            for i in 0..8 {
                let a = (i as f32) * std::f32::consts::TAU / 8.0;
                let p0 = c + vec2(a.cos(), a.sin()) * (r * 0.72);
                let p1 = c + vec2(a.cos(), a.sin()) * (r * 1.05);
                painter.line_segment([p0, p1], stroke);
            }
        }
        Icon::Moon => {
            let mut pts = Vec::with_capacity(18);
            let outer = r * 0.92;
            let start = -0.35_f32;
            let end = std::f32::consts::PI * 1.48;
            for i in 0..=12 {
                let t = i as f32 / 12.0;
                let a = start + (end - start) * t;
                pts.push(c + vec2(a.cos(), a.sin()) * outer);
            }
            let inner_c = c + vec2(r * 0.36, -r * 0.24);
            let inner = r * 0.72;
            for i in (0..=8).rev() {
                let t = i as f32 / 8.0;
                let a = 0.25 + t * 2.8;
                pts.push(inner_c + vec2(a.cos(), a.sin()) * inner);
            }
            painter.add(egui::Shape::closed_line(pts, stroke));
        }
        Icon::Target => {
            painter.circle_stroke(c, r * 0.74, stroke);
            painter.circle_filled(c, sw * 0.75, color);
            for d in [
                vec2(0.0, -1.0),
                vec2(0.0, 1.0),
                vec2(-1.0, 0.0),
                vec2(1.0, 0.0),
            ] {
                painter.line_segment([c + d * (r * 0.56), c + d * (r * 1.06)], stroke);
            }
        }
        Icon::Check => {
            let pts = vec![
                pos2(c.x - r * 0.75, c.y + r * 0.05),
                pos2(c.x - r * 0.20, c.y + r * 0.62),
                pos2(c.x + r * 0.80, c.y - r * 0.52),
            ];
            painter.add(egui::Shape::line(pts, Stroke::new(sw * 1.25, color)));
        }
        Icon::Key => {
            let ring_c = pos2(c.x - r * 0.42, c.y);
            painter.circle_stroke(ring_c, r * 0.42, stroke);
            painter.line_segment(
                [pos2(ring_c.x + r * 0.42, c.y), pos2(c.x + r * 0.96, c.y)],
                stroke,
            );
            painter.line_segment(
                [pos2(c.x + r * 0.58, c.y), pos2(c.x + r * 0.58, c.y + r * 0.40)],
                stroke,
            );
            painter.line_segment(
                [pos2(c.x + r * 0.86, c.y), pos2(c.x + r * 0.86, c.y + r * 0.32)],
                stroke,
            );
        }
        Icon::Cpu => {
            let body = Rect::from_center_size(c, vec2(r * 1.24, r * 1.24));
            painter.rect_stroke(body, Rounding::same(s * 0.07), stroke);
            painter.rect_filled(
                Rect::from_center_size(c, vec2(r * 0.52, r * 0.52)),
                Rounding::same(s * 0.04),
                color,
            );
            for offset in [-0.32_f32, 0.32_f32] {
                let x = c.x + offset * r;
                let y = c.y + offset * r;
                painter.line_segment([pos2(x, body.top()), pos2(x, body.top() - r * 0.32)], stroke);
                painter.line_segment([pos2(x, body.bottom()), pos2(x, body.bottom() + r * 0.32)], stroke);
                painter.line_segment([pos2(body.left(), y), pos2(body.left() - r * 0.32, y)], stroke);
                painter.line_segment([pos2(body.right(), y), pos2(body.right() + r * 0.32, y)], stroke);
            }
        }
        Icon::Sliders => {
            for (y_off, knob_x) in [(-0.52_f32, -0.22_f32), (0.0, 0.35), (0.52, -0.4)] {
                let y = c.y + y_off * r;
                painter.line_segment([pos2(c.x - r * 0.9, y), pos2(c.x + r * 0.9, y)], stroke);
                let kx = c.x + knob_x * r;
                painter.circle_filled(pos2(kx, y), sw * 1.25, color);
            }
        }
    }
}

/// Clickable button with a crisp centered vector icon + label.
pub fn icon_button(
    ui: &mut Ui,
    icon: Icon,
    icon_size: f32,
    text: &str,
    font_size: f32,
    fill: Color32,
    stroke: Stroke,
    fg: Color32,
    rounding: Rounding,
    min_size: Vec2,
) -> egui::Response {
    let galley = ui.fonts(|f| {
        f.layout_no_wrap(
            text.to_string(),
            egui::FontId::proportional(font_size),
            fg,
        )
    });
    let gap = if text.is_empty() { 0.0 } else { 8.0 };
    let content_w = icon_size + gap + galley.size().x;
    let desired_w = min_size.x.max(content_w + 20.0);
    let desired_h = min_size.y.max(icon_size.max(galley.size().y) + 10.0);
    let (rect, response) = ui.allocate_exact_size(vec2(desired_w, desired_h), Sense::click());

    if ui.is_rect_visible(rect) {
        let hovered = response.hovered();
        let active = response.is_pointer_button_down_on();
        let bg = if active {
            adjust_brightness(fill, -14)
        } else if hovered {
            adjust_brightness(fill, 14)
        } else {
            fill
        };
        let border = if hovered && stroke == Stroke::NONE {
            Stroke::new(1.0_f32, adjust_brightness(fg, 0).gamma_multiply(0.35))
        } else if hovered {
            Stroke::new(stroke.width, adjust_brightness(stroke.color, 25))
        } else {
            stroke
        };

        let painter = ui.painter();
        painter.rect(rect, rounding, bg, border);

        let start_x = rect.center().x - content_w * 0.5;
        let icon_rect = Rect::from_center_size(
            pos2(start_x + icon_size * 0.5, rect.center().y),
            vec2(icon_size, icon_size),
        );
        paint_icon(painter, icon_rect, icon, fg);

        if !text.is_empty() {
            let text_pos: Pos2 = pos2(
                start_x + icon_size + gap,
                rect.center().y - galley.size().y * 0.5,
            );
            painter.galley(text_pos, galley, fg);
        }
    }

    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

fn adjust_brightness(color: Color32, delta: i16) -> Color32 {
    if color.a() == 0 {
        return color;
    }
    let shift = |v: u8| -> u8 { (v as i16 + delta).clamp(0, 255) as u8 };
    Color32::from_rgba_unmultiplied(shift(color.r()), shift(color.g()), shift(color.b()), color.a())
}
