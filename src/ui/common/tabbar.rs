//! Thuộc: thanh tab trên cùng. Làm: logo+phiên bản, 6 chấm, Cài đặt, thu nhỏ/phóng to/đóng, kéo cửa sổ. Không làm: nội dung trang, ô Tìm nhanh (Đợt 2).
use super::{icon::{icon_button, Icon}, theme::Palette, tooltip::tip};
use eframe::egui::{self, vec2, Context, RichText, Sense, Ui, ViewportCommand};

pub const PAGE_NAMES: [&str; 6] = ["Trang chủ", "Đang phát", "Thư viện nhạc", "Khám phá", "Theo dõi", "Chương đang đọc"];
const PAGE_TIPS: [&str; 6] = [
    "Trang chủ (1)", "Đang phát: bài đang phát và lời bài hát (2)", "Thư viện nhạc: duyệt, tìm kiếm và phát toàn bộ bài hát (3)",
    "Khám phá: tìm truyện theo tên hoặc xem truyện nổi bật (4)", "Theo dõi: truyện đang theo dõi, chương mới và tiến độ đọc (5)", "Chương đang đọc (6)",
];

/// Trả về true nếu bấm nút Cài đặt.
pub fn show(ui: &mut Ui, ctx: &Context, pal: &Palette, page: &mut usize) -> bool {
    let mut settings = false;
    let drag = ui.interact(ui.max_rect(), ui.id().with("drag"), Sense::click_and_drag());
    if drag.drag_started() { ctx.send_viewport_cmd(ViewportCommand::StartDrag); }
    if drag.double_clicked() {
        let max = ctx.input(|i| i.viewport().maximized).unwrap_or(false);
        ctx.send_viewport_cmd(ViewportCommand::Maximized(!max));
    }
    ui.horizontal_centered(|ui| {
        ui.add_space(8.0);
        ui.label(RichText::new("just.k").strong().size(15.0));
        ui.label(RichText::new(env!("CARGO_PKG_VERSION")).size(11.0).color(pal.dim));
        ui.add_space(10.0);
        for i in 0..6 {
            let (rect, r) = ui.allocate_exact_size(vec2(16.0, 22.0), Sense::click());
            let on = *page == i;
            let col = if on { pal.accent } else { pal.dim.gamma_multiply(0.7) };
            ui.painter().circle_filled(rect.center(), if on { 5.0 } else { 3.5 }, col);
            if tip(r.clone(), PAGE_TIPS[i]).clicked() { *page = i; }
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if tip(icon_button(ui, Icon::Close, pal.text), "Đóng").clicked() { ctx.send_viewport_cmd(ViewportCommand::Close); }
            let max = ctx.input(|i| i.viewport().maximized).unwrap_or(false);
            let (ic, t) = if max { (Icon::Restore, "Thu nhỏ lại") } else { (Icon::Max, "Phóng to") };
            if tip(icon_button(ui, ic, pal.text), t).clicked() { ctx.send_viewport_cmd(ViewportCommand::Maximized(!max)); }
            if tip(icon_button(ui, Icon::Min, pal.text), "Thu nhỏ").clicked() { ctx.send_viewport_cmd(ViewportCommand::Minimized(true)); }
            ui.add_space(6.0);
            if tip(icon_button(ui, Icon::Gear, pal.text), "Cài đặt: giao diện và cỡ chữ (`)").clicked() { settings = true; }
        });
    });
    settings
}
