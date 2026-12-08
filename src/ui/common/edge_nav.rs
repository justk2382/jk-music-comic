//! Thuộc: điều hướng trang. Làm: hai nút tròn mũi tên ở hai mép cửa sổ (giữa chiều cao) chuyển trang trước / kế tiếp theo thứ tự các chấm, xoay vòng trong 4 trang đã có (Đang phát ... Theo dõi; Trang chủ đã bỏ); số đo từ .tb-edge của app cũ (css/home/home_dots.css, js/home/home_dots.js): tròn 30, trái 6, phải 12, nền xám 24%, mờ 40% (rê vào: rõ 100%). Không làm: thanh 5 chấm (tabbar.rs), nội dung trang.
use super::{svg::{self, P}, tabbar::PAGE_NAMES, theme::Palette, tooltip::tip};
use egui::{self, pos2, vec2, Area, Color32, Context, Id, Order, Rect, Sense};

const CHEV_L: [P; 1] = [P::Path("M14.5 5.5L8 12l6.5 6.5")];
const CHEV_R: [P; 1] = [P::Path("M9.5 5.5L16 12l-6.5 6.5")];
const LAST: usize = 4; // xoay vòng giữa trang 1-4 (v0.7.8: đã bỏ trang 5 "Chương đang đọc")

fn nx(i: usize) -> usize { if i >= LAST { 1 } else { i + 1 } }
fn pv(i: usize) -> usize { if i <= 1 { LAST } else { i - 1 } }

/// Vẽ hai nút ở mép; bấm thì đổi `page`. Chỉ hiện khi đang ở trang 1-4.
pub fn show(ctx: &Context, pal: &Palette, page: &mut usize) {
    if *page < 1 || *page > LAST { return; }
    let sr = ctx.content_rect();
    let cy = sr.center().y;
    let mut go: Option<usize> = None;
    let ptr = ctx.pointer_hover_pos();
    for (id, left, x) in [("edge_l", true, sr.left() + 6.0), ("edge_r", false, sr.right() - 12.0 - 30.0)] {
        let r = Rect::from_min_size(pos2(x, cy - 15.0), vec2(30.0, 30.0));
        let near = ptr.map_or(false, |p| if left { p.x < sr.left() + 70.0 } else { p.x > sr.right() - 70.0 }); // chỉ hiện khi rê chuột vào sát mép bên đó
        if !near { continue; }
        Area::new(Id::new(id)).order(Order::Foreground).fixed_pos(r.min).show(ctx, |ui| {
            let resp = ui.allocate_rect(Rect::from_min_size(r.min, r.size()), Sense::click());
            let a: f32 = if resp.hovered() { 1.0 } else { 0.55 };
            if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
            ui.painter().circle_filled(r.center(), 15.0, Color32::from_rgba_unmultiplied(128, 128, 128, (61.0 * a) as u8));
            svg::paint(ui.painter(), Rect::from_center_size(r.center(), vec2(16.0, 16.0)), if left { &CHEV_L } else { &CHEV_R }, pal.text.gamma_multiply(a), None);
            let t = if left { format!("Trang trước: {}", PAGE_NAMES[pv(*page)]) } else { format!("Trang kế tiếp: {}", PAGE_NAMES[nx(*page)]) };
            if tip(resp, &t).clicked() { go = Some(if left { pv(*page) } else { nx(*page) }); }
        });
    }
    if let Some(p) = go { *page = p; }
}
