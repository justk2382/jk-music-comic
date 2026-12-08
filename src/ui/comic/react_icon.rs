//! Thuộc: COMIC > bình luận. Làm: vẽ 5 icon cảm xúc (👍 Thích, 🥰 Thương, 😆 Haha, 😢 Buồn, 😡 Giận) bằng nét vẽ egui (không cần phông emoji, không ảnh); nút chọn cảm xúc và chip đếm. Không làm: gửi cảm xúc lên website (comic/cmt.rs `act`), bố cục bình luận (comments.rs).
//! v0.8.14: thay chữ "Thích / Thương..." bằng icon (QUY_TAC B4: 5 emoji bình luận được phép).
use egui::{epaint::PathStroke, Color32, Pos2, Response, Sense, Shape, Stroke, Ui, vec2};

use crate::ui::common::theme::{plain, Palette};

fn arc(c: Pos2, r: f32, a0: f32, a1: f32) -> Vec<Pos2> {
    (0..=10).map(|k| { let a = a0 + (a1 - a0) * k as f32 / 10.0; Pos2::new(c.x + r * a.cos(), c.y + r * a.sin()) }).collect()
}

/// Vẽ icon cảm xúc `i` (0 Thích, 1 Thương, 2 Haha, 3 Buồn, 4 Giận) tâm `c`, bán kính `r`.
pub fn paint(p: &egui::Painter, i: usize, c: Pos2, r: f32) {
    let pi = std::f32::consts::PI;
    let ink = Color32::from_rgb(92, 58, 18);
    let st = |w: f32| PathStroke::new(w, ink);
    let at = |x: f32, y: f32| Pos2::new(c.x + x * r, c.y + y * r);
    let w = (r * 0.14).max(1.0);
    match i {
        0 => {
            p.circle_filled(c, r, Color32::from_rgb(24, 119, 242));
            let wh = Color32::WHITE;
            p.rect_filled(egui::Rect::from_min_max(at(-0.62, -0.02), at(-0.34, 0.58)), 1.0, wh);
            p.rect_filled(egui::Rect::from_min_max(at(-0.2, -0.02), at(0.66, 0.58)), 2.0, wh);
            p.add(Shape::convex_polygon(vec![at(-0.2, -0.02), at(0.12, -0.62), at(0.34, -0.56), at(0.34, -0.02)], wh, Stroke::NONE));
        }
        _ => {
            let face = if i == 4 { Color32::from_rgb(238, 88, 56) } else { Color32::from_rgb(255, 204, 77) };
            p.circle_filled(c, r, face);
            match i {
                1 => {
                    p.circle_filled(at(-0.52, 0.2), r * 0.2, Color32::from_rgb(255, 120, 150));
                    p.circle_filled(at(0.52, 0.2), r * 0.2, Color32::from_rgb(255, 120, 150));
                    p.add(Shape::line(arc(at(-0.34, -0.1), r * 0.16, pi, 2.0 * pi), st(w)));
                    p.add(Shape::line(arc(at(0.34, -0.1), r * 0.16, pi, 2.0 * pi), st(w)));
                    p.add(Shape::line(arc(at(0.0, 0.1), r * 0.42, 0.15 * pi, 0.85 * pi), st(w)));
                }
                2 => {
                    p.add(Shape::line(vec![at(-0.5, -0.4), at(-0.2, -0.22), at(-0.5, -0.04)], st(w)));
                    p.add(Shape::line(vec![at(0.5, -0.4), at(0.2, -0.22), at(0.5, -0.04)], st(w)));
                    let mut m = arc(at(0.0, 0.12), r * 0.5, 0.0, pi);
                    m.push(at(0.5, 0.12));
                    p.add(Shape::convex_polygon(m, ink, Stroke::NONE));
                }
                3 => {
                    p.circle_filled(at(-0.32, -0.2), r * 0.1, ink);
                    p.circle_filled(at(0.32, -0.2), r * 0.1, ink);
                    p.add(Shape::line(arc(at(0.0, 0.62), r * 0.34, 1.2 * pi, 1.8 * pi), st(w)));
                    p.circle_filled(at(-0.42, 0.18), r * 0.13, Color32::from_rgb(70, 150, 255));
                }
                _ => {
                    p.circle_filled(at(-0.32, -0.12), r * 0.1, ink);
                    p.circle_filled(at(0.32, -0.12), r * 0.1, ink);
                    p.add(Shape::line(vec![at(-0.6, -0.5), at(-0.12, -0.32)], st(w)));
                    p.add(Shape::line(vec![at(0.6, -0.5), at(0.12, -0.32)], st(w)));
                    p.add(Shape::line(arc(at(0.0, 0.7), r * 0.34, 1.2 * pi, 1.8 * pi), st(w)));
                }
            }
        }
    }
}

/// Nút chọn cảm xúc `i` (hình tròn nhỏ có icon, rê chuột sáng nền). Gọi `tip(...)` ở nơi dùng.
pub fn button(ui: &mut Ui, pal: &Palette, i: usize) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(26.0, 24.0), Sense::click());
    if resp.hovered() { ui.painter().rect_filled(rect, 8.0, if pal.dark { Color32::from_white_alpha(26) } else { Color32::from_black_alpha(20) }); }
    paint(ui.painter(), i, rect.center(), 9.0);
    resp
}

/// Chip đếm: icon + số người chọn (thay chữ "Thích 3").
pub fn chip(ui: &mut Ui, pal: &Palette, i: usize, n: u32) -> Response {
    let t = n.to_string();
    let g = ui.painter().layout_no_wrap(t, plain(10.5), pal.dim);
    let (rect, resp) = ui.allocate_exact_size(vec2(8.0 + 14.0 + 4.0 + g.size().x + 8.0, 20.0), Sense::hover());
    ui.painter().rect_stroke(rect, 9.0, Stroke::new(1.0_f32, pal.line), egui::StrokeKind::Inside);
    paint(ui.painter(), i, egui::pos2(rect.left() + 8.0 + 7.0, rect.center().y), 7.0);
    ui.painter().galley(egui::pos2(rect.left() + 8.0 + 14.0 + 4.0, rect.center().y - g.size().y / 2.0), g, pal.dim);
    resp
}
