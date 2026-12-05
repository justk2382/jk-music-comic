//! Thuộc: icon. Làm: vẽ icon nét đơn bằng đường nét, cùng màu chữ. Không làm: tooltip (tooltip.rs).
//! Đợt 0 chỉ có icon thanh tab; các icon còn lại thêm theo từng đợt (DAC_TA_TOOLTIP_ICON mục 1).
use eframe::egui::{self, pos2, vec2, Color32, Rect, Response, Sense, Stroke, Ui};

#[derive(Clone, Copy, PartialEq)]
pub enum Icon { Gear, Min, Max, Restore, Close }

pub fn icon_button(ui: &mut Ui, ic: Icon, color: Color32) -> Response {
    let (rect, r) = ui.allocate_exact_size(vec2(30.0, 26.0), Sense::click());
    if r.hovered() { ui.painter().rect_filled(rect, 6.0, color.gamma_multiply(0.12)); }
    draw(ui, ic, Rect::from_center_size(rect.center(), vec2(14.0, 14.0)), color);
    r
}

fn draw(ui: &Ui, ic: Icon, r: Rect, c: Color32) {
    let p = ui.painter();
    let s = Stroke::new(1.4, c);
    let (l, t, rt, b, m) = (r.left(), r.top(), r.right(), r.bottom(), r.center());
    match ic {
        Icon::Min => p.line_segment([pos2(l, m.y), pos2(rt, m.y)], s),
        Icon::Max => { p.rect_stroke(r.shrink(1.0), 2.0, s, egui::StrokeKind::Inside); }
        Icon::Restore => {
            p.rect_stroke(Rect::from_min_max(pos2(l, t + 3.0), pos2(rt - 3.0, b)), 2.0, s, egui::StrokeKind::Inside);
            p.line_segment([pos2(l + 3.0, t), pos2(rt, t)], s);
            p.line_segment([pos2(rt, t), pos2(rt, b - 3.0)], s);
        }
        Icon::Close => { p.line_segment([pos2(l, t), pos2(rt, b)], s); p.line_segment([pos2(rt, t), pos2(l, b)], s); }
        Icon::Gear => { // tạm: 3 thanh trượt (ý "tinh chỉnh"); thay bằng icon SVG app cũ ở đợt sau
            for (i, k) in [0.25_f32, 0.55, 0.85].iter().enumerate() {
                let y = t + r.height() * 0.15 + i as f32 * r.height() * 0.35;
                p.line_segment([pos2(l, y), pos2(rt, y)], s);
                p.circle_filled(pos2(l + r.width() * k, y), 2.2, c);
            }
        }
    }
}
