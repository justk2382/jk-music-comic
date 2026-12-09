//! Thuộc: thanh tab trên cùng (bố cục theo app cũ). Làm: 2 chấm Mini / Cấu hình, 4 chấm trong viên thuốc, ô Tìm nhanh giữa, chấm Mini / Cấu hình (trước chấm trang), nút thu nhỏ / phóng to / đóng, kéo cửa sổ. Không làm: nội dung trang, hộp Tìm nhanh (quick.rs).
use super::{icon::{paint, Icon}, theme::Palette, tooltip::tip};
use crate::core::config::NowUi;
use crate::ui::now::free_layout::Free;
use egui::{self, pos2, vec2, Align2, Color32, Context, FontId, Rect, Sense, Stroke, Ui, ViewportCommand};

pub const PAGE_NAMES: [&str; 5] = ["", "Đang phát", "Thư viện nhạc", "Khám phá", "Theo dõi"];
const PAGE_TIPS: [&str; 5] = [
    "", "Đang phát: bài đang phát và lời bài hát (1)", "Thư viện nhạc: duyệt, tìm kiếm và phát toàn bộ bài hát (2)",
    "Khám phá: tìm truyện theo tên hoặc xem truyện nổi bật (3)", "Theo dõi: truyện đang theo dõi, chương mới và tiến độ đọc (4)",
];

/// Việc người dùng vừa bấm trên thanh.
#[derive(Default)]
pub struct Acts { pub toggle_max: bool, pub quick: bool, pub slots: Option<Rect> } // slots = ô nút vừa được bấm (menu thả xuống hiện ngay dưới)

/// Nút icon tại (x, cy); trả về true nếu bấm.
fn ib(ui: &mut Ui, id: &str, x: f32, cy: f32, ic: Icon, glyph: f32, col: Color32, t: &str) -> bool {
    let r = Rect::from_center_size(pos2(x, cy), vec2(32.0, 28.0));
    let resp = ui.interact(r, ui.id().with(id), Sense::click());
    if resp.hovered() { ui.painter().rect_filled(r, 7.0, col.gamma_multiply(0.12)); }
    paint(ui.painter(), ic, Rect::from_center_size(r.center(), vec2(glyph, glyph)), col);
    tip(resp, t).clicked()
}

pub fn show(ui: &mut Ui, ctx: &Context, pal: &Palette, page: &mut usize, quit: &mut bool, mini: &mut bool, fr: &mut Free, nu: &NowUi, scan: Option<(usize, usize)>, lock: bool) -> Acts {
    if cfg!(target_os = "android") { return show_and(ui, ctx, pal, page, fr, nu); } // v0.8.48: điện thoại: chỉ ô tìm + logo nguồn truyện
    let mut a = Acts::default();
    let rect = ui.max_rect();
    let cy = rect.center().y;
    let drag = ui.interact(rect, ui.id().with("drag"), Sense::click_and_drag());
    if drag.drag_started() && !lock { ctx.send_viewport_cmd(ViewportCommand::StartDrag); }
    if drag.double_clicked() && !lock {
        a.toggle_max = true;
    }
    // v0.8.30: viên thuốc 2 chấm (vàng = Mini-Player, xanh dương = Cấu hình) nằm TRƯỚC viên thuốc chấm trắng; bỏ chấm Công cụ
    let x0 = rect.left() + 10.0;
    let pill2 = Rect::from_min_size(pos2(x0, cy - 13.0), vec2(52.0, 26.0));
    ui.painter().rect_filled(pill2, 13.0, pal.line.gamma_multiply(0.75));
    let dots: [(Color32, &str, &str); 2] = [
        (Color32::from_rgb(244, 190, 66), "w_mini", "Mini-Player: thu cửa sổ thành thanh nhỏ luôn nằm trên cùng (M)"),
        (Color32::from_rgb(76, 150, 240), "w_slots", "Cấu hình: lưu / đổi nhanh 3 bộ cài đặt và giao diện tùy chỉnh, mở Cài đặt (`)"),
    ];
    for (i, (col, id, tt)) in dots.iter().enumerate() {
        let c = pos2(pill2.left() + 16.0 + i as f32 * 19.0, cy);
        let r = Rect::from_center_size(c, vec2(19.0, 26.0));
        let resp = ui.interact(r, ui.id().with(*id), Sense::click());
        ui.painter().circle_filled(c, if resp.hovered() { 6.5 } else { 5.5 }, *col);
        let clicked = tip(resp, tt).clicked();
        if i == 0 { if clicked && !lock { *mini = true; } } else if clicked { a.slots = Some(Rect::from_center_size(c, vec2(32.0, 28.0))); }
    }
    // 4 chấm trang 1-4 trong viên thuốc: cao 26, chấm 7 px (đang chọn 11 px), khe 10, đệm 12,5 => rộng ~87 px
    let pill = Rect::from_min_size(pos2(pill2.right() + 8.0, cy - 13.0), vec2(87.0, 26.0));
    ui.painter().rect_filled(pill, 13.0, pal.line.gamma_multiply(0.75));
    let mut cx = pill.left() + 12.5;
    for i in 1..5 {
        let on = *page == i;
        let d = if on { 11.0 } else { 7.0 };
        let c = pos2(cx + d * 0.5, cy);
        cx += d + 10.0;
        let r = Rect::from_center_size(c, vec2(d + 10.0, 26.0));
        let resp = ui.interact(r, ui.id().with(("dot", i)), Sense::click());
        ui.painter().circle_filled(c, d * 0.5, if on { Color32::WHITE } else { Color32::from_white_alpha(150) });
        if tip(resp, PAGE_TIPS[i]).clicked() { *page = i; }
    }
    // Phiên bản: ngay sau viên thuốc chấm (bỏ chữ logo just.k)
    let vg = ui.painter().layout_no_wrap(if cfg!(target_os = "android") { String::new() } else { env!("CARGO_PKG_VERSION").into() }, crate::ui::common::theme::plain(11.5), pal.dim);
    ui.painter().galley(pos2(pill.right() + 10.0, cy - vg.size().y * 0.5 + 1.0), vg.clone(), pal.dim);
    let sx = pill.right() + 10.0 + vg.size().x + 12.0;
    // Tiến độ quét thông số thư viện (chỉ hiện khi đang quét), ngay sau viên thuốc
    if let Some((d, t)) = scan {
        let g = ui.painter().layout_no_wrap(format!("Quét thông số {}/{}", d.min(t), t), crate::ui::common::theme::plain(11.5), pal.dim);
        let r = Rect::from_min_size(pos2(sx.max(pill.right() + 10.0 + vg.size().x + 14.0), cy - g.size().y * 0.5), g.size());
        ui.painter().galley(r.min, g, pal.dim);
        tip(ui.interact(r, ui.id().with("tech_prog"), Sense::hover()), "Đang quét một lần Cutoff / DR / ReplayGain của các bài chưa có; xong sẽ tự ẩn, các lần sau không quét lại");
    }
    // Ô Tìm nhanh (giữa)
    let and = cfg!(target_os = "android"); // A2: màn hình dọc: ô tìm thu thành nút kính lúp bên phải, bỏ nút cửa sổ PC
    let sw = if and { 40.0 } else { 440.0_f32.min((rect.width() - 760.0).max(220.0)) };
    fr.top = Some(rect);
    let (sr, ss) = fr.xf_wh(nu, "t.search", "f.srch", "Thanh tìm kiếm", Rect::from_center_size(pos2(if and { rect.right() - 30.0 } else { rect.center().x }, cy), vec2(sw, 30.0))); // dời / to nhỏ / dài ngắn / rộng hẹp trong Tùy chỉnh giao diện
    let scy = sr.center().y;
    fr.search = Some(sr);
    let resp = ui.interact(sr, ui.id().with("search"), Sense::click());
    ui.painter().rect(sr, sr.height() * 0.5, if pal.dark { pal.panel } else { egui::Color32::from_rgb(242, 243, 246) }, Stroke::new(1.0_f32, if pal.dark { pal.line } else { egui::Color32::from_rgb(232, 234, 238) }), egui::StrokeKind::Inside); // 0.0.38: ô tìm trắng như app cũ
    paint(ui.painter(), Icon::Search, Rect::from_center_size(pos2(sr.left() + 19.0 * ss, scy), vec2(13.0 * ss, 13.0 * ss)), pal.text);
    if !and { ui.painter().text(pos2(sr.left() + 36.0 * ss, scy), Align2::LEFT_CENTER, "Tìm nhanh...", FontId::proportional(crate::ui::common::theme::fz(13.0 * ss)), pal.dim); }
    if !cfg!(target_os = "android") { ui.painter().text(pos2(sr.right() - 16.0 * ss, scy), Align2::RIGHT_CENTER, "ctrl K", FontId::monospace(crate::ui::common::theme::fz(10.0 * ss)), pal.dim); }
    if tip(resp, "Tìm nhanh bài hát, nghệ sĩ, album (Ctrl+K)").clicked() { a.quick = true; }
    // Nút bên phải (từ phải sang trái); khoảng cách đo từ ảnh app cũ: 33 / 35 / 33 / 37 / 30; icon xám
    let g = pal.dim;
    let mut x = if and { rect.right() - 76.0 } else { rect.right() - 20.0 };
    if !and && ib(ui, "w_close", x, cy, Icon::Close, 12.0, g, "Đóng") { *quit = true; }
    x -= 33.0;
    let max = ctx.input(|i| i.viewport().maximized).unwrap_or(false);
    let (ic, t) = if lock { (if max { Icon::Restore } else { Icon::Max }, "Cửa sổ đang khóa (tắt ở Cài đặt > Cửa sổ)") } else if max { (Icon::Restore, "Thu nhỏ lại") } else { (Icon::Max, "Phóng to") };
    if !and && ib(ui, "w_max", x, cy, ic, 12.0, g, t) && !lock { a.toggle_max = true; } // phóng to / khôi phục do runner làm trực tiếp qua Windows (lệnh của egui bị kẹt khi đang phóng to)
    x -= 35.0;
    if !and && ib(ui, "w_min", x, cy, Icon::Min, 12.0, g, "Thu nhỏ") { ctx.send_viewport_cmd(ViewportCommand::Minimized(true)); }
    // v0.8.33/0.8.35: nguồn truyện (chỉ ở COMIC, trang 3-4): MỘT logo của website đang dùng, kế nút thu nhỏ; bấm = đổi nguồn (Tab cũng được)
    if *page >= 3 {
        use crate::comic::src::{cur, set, Src};
        let goc = cur() == Src::Goc;
        // v0.8.35: dùng ẢNH logo thật người dùng gửi (src_logo.rs), cao 24 px, rộng theo tỉ lệ ảnh; nền sáng để logo rõ ở mọi chủ đề
        let tex = super::src_logo::get(ctx, goc);
        let w = tex.as_ref().map(|t| { let s = t.size_vec2(); 28.0 * s.x / s.y }).unwrap_or(40.0); // v0.8.38: logo PNG trong suốt có viền trắng mảnh, không còn ô nền trắng
        let r = Rect::from_center_size(pos2(x - 16.0 - (w + 8.0) * 0.5, cy), vec2(w + 8.0, 26.0));
        let resp = ui.interact(r, ui.id().with("src_btn"), Sense::click());
        let p = ui.painter();
        if let Some(t) = &tex {
            p.image(t.id(), Rect::from_center_size(r.center(), vec2(w, 28.0)), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        }
        if resp.hovered() { p.rect_stroke(r.expand(2.0), 8.0, Stroke::new(1.5, pal.text), egui::StrokeKind::Outside); }
        if tip(resp, if goc { "Nguồn truyện: Góc Truyện Tranh (bấm hoặc Tab: đổi sang HentaiVN)" } else { "Nguồn truyện: HentaiVN (bấm hoặc Tab: đổi sang Góc Truyện Tranh)" }).clicked() { set(if goc { Src::Hvn } else { Src::Goc }); }
    }
    a
}

/// Android (v0.8.48): thanh trên chỉ có ô Tìm nhanh (cả bề ngang) + logo nguồn truyện ở góc phải (chỉ trang 3-4, bấm = đổi nguồn). Không chấm, không nút cửa sổ. Chuyển trang: vuốt ngang (app.rs) hoặc bấm bìa thanh phát.
fn show_and(ui: &mut Ui, ctx: &Context, pal: &Palette, page: &mut usize, fr: &mut Free, nu: &NowUi) -> Acts {
    let mut a = Acts::default();
    let rect = ui.max_rect();
    let cy = rect.center().y;
    fr.top = Some(rect);
    let comic = *page >= 3;
    // v0.8.53: 4 chấm trang (viên thuốc như PC) bên trái ô tìm; chạm chấm = đổi trang
    let pill = Rect::from_min_size(pos2(rect.left() + 6.0, cy - 13.0), vec2(87.0, 26.0));
    ui.painter().rect_filled(pill, 13.0, pal.line.gamma_multiply(0.75));
    let mut cx = pill.left() + 12.5;
    for i in 1..5 {
        let on = *page == i;
        let d = if on { 11.0 } else { 7.0 };
        let c = pos2(cx + d * 0.5, cy);
        cx += d + 10.0;
        let r = Rect::from_center_size(c, vec2(d + 10.0, 34.0));
        let resp = ui.interact(r, ui.id().with(("dot", i)), Sense::click());
        ui.painter().circle_filled(c, d * 0.5, if on { Color32::WHITE } else { Color32::from_white_alpha(150) });
        if tip(resp, PAGE_TIPS[i]).clicked() { *page = i; }
    }
    let tex = if comic { super::src_logo::get(ctx, crate::comic::src::cur() == crate::comic::src::Src::Goc) } else { None };
    let lw = if comic { tex.as_ref().map(|t| { let s = t.size_vec2(); 28.0 * s.x / s.y }).unwrap_or(40.0) + 8.0 } else { 0.0 };
    let right = rect.right() - 6.0 - if comic { lw + 8.0 } else { 0.0 };
    let (sr, ss) = fr.xf_wh(nu, "t.search", "f.srch", "Thanh tìm kiếm", Rect::from_min_max(pos2(pill.right() + 8.0, cy - 17.0), pos2(right, cy + 17.0)));
    let scy = sr.center().y;
    fr.search = Some(sr);
    let resp = ui.interact(sr, ui.id().with("search"), Sense::click());
    ui.painter().rect(sr, sr.height() * 0.5, if pal.dark { pal.panel } else { Color32::from_rgb(242, 243, 246) }, Stroke::new(1.0_f32, if pal.dark { pal.line } else { Color32::from_rgb(232, 234, 238) }), egui::StrokeKind::Inside);
    paint(ui.painter(), Icon::Search, Rect::from_center_size(pos2(sr.left() + 20.0 * ss, scy), vec2(14.0 * ss, 14.0 * ss)), pal.text);
    ui.painter().text(pos2(sr.left() + 38.0 * ss, scy), Align2::LEFT_CENTER, "Tìm nhanh...", FontId::proportional(crate::ui::common::theme::fz(14.0 * ss)), pal.dim);
    if tip(resp, "Tìm nhanh bài hát, nghệ sĩ, album, truyện").clicked() { a.quick = true; }
    if comic {
        use crate::comic::src::{cur, set, Src};
        let goc = cur() == Src::Goc;
        let r = Rect::from_center_size(pos2(rect.right() - 6.0 - lw * 0.5, cy), vec2(lw, 34.0));
        let resp = ui.interact(r, ui.id().with("src_btn"), Sense::click());
        if let Some(t) = &tex { ui.painter().image(t.id(), Rect::from_center_size(r.center(), vec2(lw - 8.0, 28.0)), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE); }
        if tip(resp, if goc { "Nguồn truyện: Góc Truyện Tranh (chạm: đổi sang HentaiVN)" } else { "Nguồn truyện: HentaiVN (chạm: đổi sang Góc Truyện Tranh)" }).clicked() { set(if goc { Src::Hvn } else { Src::Goc }); }
    }
    a
}
