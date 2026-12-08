//! Thuộc: trang Nghệ sĩ. Làm: hộp "Cắt ảnh" (kéo khung, 5 tỉ lệ: Tự do, 1:1, 4:3, 3:4, 16:9; Hủy / Áp dụng) và hộp "Xem cách hiển thị" (ảnh đầy đủ + 3 cỡ hiển thị). Không làm: cắt / lưu ảnh thật (library/artist_store.rs `crop_photo`), nạp ảnh (artist_photo.rs).
//! Dựng lại từ web/js/tag/tag_cover_crop.js (`cropBox`, `viewBox`, VIEW_ARTIST, MIN, RATIOS) và web/css/tag/tag_cover_crop.css của app cũ.
use crate::ui::common::{icon::{self, Icon}, theme::{bold, plain, semi, Palette as Pal}, tooltip::tip};
use egui::{pos2, vec2, Align2, Color32, Context, Image, Rect, Sense, Stroke, StrokeKind, TextureHandle, Ui};
use egui::load::SizedTexture;

const MIN: f32 = 0.05; // khung nhỏ nhất = 5% cạnh ảnh
const RATIOS: [(&str, f32, &str); 5] = [
    ("Tự do", 0.0, "Kéo khung theo ý muốn"),
    ("1:1", 1.0, "Khung vuông (khớp cách app hiển thị ảnh nghệ sĩ)"),
    ("4:3", 4.0 / 3.0, "Khung ngang 4:3"),
    ("3:4", 3.0 / 4.0, "Khung dọc 3:4"),
    ("16:9", 16.0 / 9.0, "Khung ngang 16:9"),
];

pub enum CropRes { None, Close, Apply([f32; 4]), Say(&'static str) }

pub struct Crop {
    tex: TextureHandle,
    dim: (u32, u32), // cỡ ảnh thật
    ratio: usize,
    r: [f32; 4], // x, y, w, h (tỉ lệ 0..1 so với ảnh)
    drag: Option<(u8, [f32; 4], egui::Pos2)>, // (tay nắm 0 = dời, 1 nw, 2 ne, 3 sw, 4 se), khung lúc bắt đầu kéo, điểm bấm
}

impl Crop {
    pub fn new(tex: TextureHandle, dim: (u32, u32)) -> Self { Self { tex, dim, ratio: 0, r: [0.0, 0.0, 1.0, 1.0], drag: None } }

    fn fit(&mut self) { // khung lớn nhất theo tỉ lệ, giữa ảnh
        let rr = RATIOS[self.ratio].1;
        if rr == 0.0 { self.r = [0.0, 0.0, 1.0, 1.0]; return; }
        let a = self.dim.0.max(1) as f32 / self.dim.1.max(1) as f32;
        let (mut w, mut h) = (1.0_f32, a / rr);
        if h > 1.0 { h = 1.0; w = a.recip() * rr; }
        self.r = [(1.0 - w) / 2.0, (1.0 - h) / 2.0, w, h];
    }

    pub fn ui(&mut self, ctx: &Context, pal: &Pal, title: &str) -> CropRes {
        let mut res = CropRes::None;
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) { return CropRes::Close; }
        egui::Window::new(title).id(egui::Id::new("artist_crop")).title_bar(false).collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
            if head(ui, pal, title) { res = CropRes::Close; }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                for (i, (t, _, tp)) in RATIOS.iter().enumerate() {
                    let on = self.ratio == i;
                    let b = egui::Button::new(egui::RichText::new(*t).font(semi(12.0)).color(if on { Color32::WHITE } else { pal.text })).fill(if on { pal.text } else { pal.line.gamma_multiply(0.5) }).corner_radius(8.0);
                    if tip(ui.add(b), tp).clicked() && !on { self.ratio = i; self.fit(); }
                }
            });
            ui.add_space(8.0);
            self.stage(ui, pal);
            ui.add_space(6.0);
            let (w, h) = (self.r[2] * self.dim.0 as f32, self.r[3] * self.dim.1 as f32);
            ui.label(egui::RichText::new(format!("Khung cắt: {}×{}", w.round(), h.round())).font(plain(12.0)).color(pal.dim));
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if tip(ui.button("Hủy"), "Đóng, không cắt").clicked() { res = CropRes::Close; }
                ui.add_space(6.0);
                if tip(ui.button("Áp dụng"), "Cắt ảnh theo khung đã chọn và lưu làm ảnh nghệ sĩ").clicked() {
                    res = if self.r[2] > 0.999 && self.r[3] > 0.999 { CropRes::Say("Khung đang là toàn bộ ảnh, chưa có gì để cắt") } else { CropRes::Apply(self.r) };
                }
            });
        });
        res
    }

    fn stage(&mut self, ui: &mut Ui, pal: &Pal) {
        let sz = self.tex.size_vec2();
        let k = (520.0 / sz.x.max(1.0)).min(380.0 / sz.y.max(1.0));
        let (ir, _) = ui.allocate_exact_size(vec2(sz.x * k, sz.y * k), Sense::hover());
        let p = ui.painter();
        Image::new(SizedTexture::new(self.tex.id(), sz)).fit_to_exact_size(ir.size()).corner_radius(6.0).paint_at(ui, ir);
        let b = Rect::from_min_size(pos2(ir.left() + self.r[0] * ir.width(), ir.top() + self.r[1] * ir.height()), vec2(self.r[2] * ir.width(), self.r[3] * ir.height()));
        let shade = Color32::from_black_alpha(140);
        for q in [Rect::from_min_max(ir.min, pos2(ir.right(), b.top())), Rect::from_min_max(pos2(ir.left(), b.bottom()), ir.max), Rect::from_min_max(pos2(ir.left(), b.top()), pos2(b.left(), b.bottom())), Rect::from_min_max(pos2(b.right(), b.top()), pos2(ir.right(), b.bottom()))] { p.rect_filled(q, 0.0, shade); }
        let acc = Color32::from_rgb(138, 180, 255);
        p.rect_stroke(b, 0.0, Stroke::new(2.0, acc), StrokeKind::Inside);
        let hs = [(1u8, b.left_top(), egui::CursorIcon::ResizeNwSe), (2, b.right_top(), egui::CursorIcon::ResizeNeSw), (3, b.left_bottom(), egui::CursorIcon::ResizeNeSw), (4, b.right_bottom(), egui::CursorIcon::ResizeNwSe)];
        let mv = ui.interact(b, egui::Id::new("crop_move"), Sense::drag());
        if mv.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::Move); }
        let mut act: Option<(u8, egui::Response)> = if mv.drag_started() || mv.dragged() { Some((0, mv)) } else { None };
        for (h, c, cur) in hs {
            let hr = Rect::from_center_size(c, vec2(14.0, 14.0));
            ui.painter().rect_filled(hr, 3.0, acc);
            let r = ui.interact(hr, egui::Id::new(("crop_h", h)), Sense::drag());
            if r.hovered() { ui.ctx().set_cursor_icon(cur); }
            if r.drag_started() || r.dragged() { act = Some((h, r)); }
        }
        let _ = pal;
        if let Some((h, r)) = act {
            if r.drag_started() { if let Some(o) = ui.input(|i| i.pointer.press_origin()) { self.drag = Some((h, self.r, o)); } }
            if let (Some((h0, s, o)), Some(cur)) = (self.drag, ui.input(|i| i.pointer.interact_pos())) {
                let (dx, dy) = ((cur.x - o.x) / ir.width(), (cur.y - o.y) / ir.height());
                self.r = drag(h0, s, dx, dy, RATIOS[self.ratio].1, self.dim.0.max(1) as f32 / self.dim.1.max(1) as f32);
            }
        } else if !ui.input(|i| i.pointer.any_down()) { self.drag = None; }
    }
}

/// Kéo khung (bản dịch từ pointerdown/mv trong tag_cover_crop.js). `a` = rộng / cao của ảnh.
fn drag(h: u8, s: [f32; 4], dx: f32, dy: f32, rr: f32, a: f32) -> [f32; 4] {
    if h == 0 { return [(s[0] + dx).clamp(0.0, 1.0 - s[2]), (s[1] + dy).clamp(0.0, 1.0 - s[3]), s[2], s[3]]; }
    let (west, north) = (h == 1 || h == 3, h == 1 || h == 2);
    let (mut x0, mut y0, mut x1, mut y1) = (s[0], s[1], s[0] + s[2], s[1] + s[3]);
    if west { x0 = (s[0] + dx).min(x1 - MIN).max(0.0); } else { x1 = (x1 + dx).max(x0 + MIN).min(1.0); }
    if north { y0 = (s[1] + dy).min(y1 - MIN).max(0.0); } else { y1 = (y1 + dy).max(y0 + MIN).min(1.0); }
    if rr > 0.0 { // giữ tỉ lệ: chiều rộng quyết định, chiều cao theo sau; neo ở góc đối diện
        let mut w = x1 - x0;
        let mut hh = w * a / rr;
        let max_h = if north { y1 } else { 1.0 - y0 };
        if hh > max_h { hh = max_h; w = hh * rr / a; }
        if west { x0 = x1 - w; } else { x1 = x0 + w; }
        if north { y0 = y1 - hh; } else { y1 = y0 + hh; }
    }
    [x0, y0, x1 - x0, y1 - y0]
}

fn head(ui: &mut Ui, pal: &Pal, title: &str) -> bool {
    let mut close = false;
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(title).font(bold(15.0)).color(pal.text));
        ui.add_space((ui.available_width() - 26.0).max(8.0));
        let (r, resp) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::click());
        if resp.hovered() { ui.painter().rect_filled(r, 6.0, pal.line.gamma_multiply(0.6)); }
        icon::paint(ui.painter(), Icon::Close, Rect::from_center_size(r.center(), vec2(12.0, 12.0)), pal.text);
        if tip(resp, "Đóng (Esc)").clicked() { close = true; }
    });
    close
}

// ---------- Xem cách hiển thị ----------
const VIEW: [(&str, f32, f32); 3] = [("Trang nghệ sĩ", 200.0, 18.0), ("Lưới nghệ sĩ (tròn)", 80.0, 40.0), ("Danh sách (tròn)", 38.0, 19.0)]; // VIEW_ARTIST của app cũ

pub struct View { tex: TextureHandle, dim: (u32, u32) }

impl View {
    pub fn new(tex: TextureHandle, dim: (u32, u32)) -> Self { Self { tex, dim } }

    /// true = đóng.
    pub fn ui(&mut self, ctx: &Context, pal: &Pal) -> bool {
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) { return true; }
        let mut close = false;
        egui::Window::new("Cách ảnh nghệ sĩ hiển thị").id(egui::Id::new("artist_view_win")).title_bar(false).collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
            if head(ui, pal, "Cách ảnh nghệ sĩ hiển thị") { close = true; }
            ui.add_space(10.0);
            let sz = self.tex.size_vec2();
            ui.horizontal_top(|ui| {
                let k = (200.0 / sz.x.max(1.0)).min(200.0 / sz.y.max(1.0));
                self.fig(ui, pal, "Ảnh đầy đủ", vec2(sz.x * k, sz.y * k), 6.0, false);
                for (t, s, r) in VIEW { ui.add_space(14.0); self.fig(ui, pal, t, vec2(s, s), r, true); }
            });
            ui.add_space(8.0);
            let (w, h) = self.dim;
            let msg = if (w as f32 / h.max(1) as f32 - 1.0).abs() < 0.02 { format!("Ảnh {}×{} (vuông): hiển thị đủ, không bị cắt.", w, h) }
                else { format!("Ảnh {}×{} (không vuông): app hiển thị khung vuông nên phần thừa {} bị che. Dùng “Cắt ảnh…” tỉ lệ 1:1 để chọn phần hiển thị.", w, h, if w > h { "hai bên" } else { "trên dưới" }) };
            ui.add(egui::Label::new(egui::RichText::new(msg).font(plain(12.0)).color(pal.dim)).wrap());
            ui.add_space(8.0);
            if tip(ui.button("Đóng"), "Đóng hộp này").clicked() { close = true; }
        });
        close
    }

    fn fig(&self, ui: &mut Ui, pal: &Pal, cap: &str, size: egui::Vec2, rad: f32, square: bool) {
        ui.vertical(|ui| {
            let (r, _) = ui.allocate_exact_size(size, Sense::hover());
            let sz = self.tex.size_vec2();
            let mut im = Image::new(SizedTexture::new(self.tex.id(), sz)).fit_to_exact_size(size).corner_radius(rad);
            if square { let a = sz.x / sz.y.max(1.0); im = im.uv(if a > 1.0 { let m = (1.0 - 1.0 / a) / 2.0; Rect::from_min_max(pos2(m, 0.0), pos2(1.0 - m, 1.0)) } else { let m = (1.0 - a) / 2.0; Rect::from_min_max(pos2(0.0, m), pos2(1.0, 1.0 - m)) }); }
            im.paint_at(ui, r);
            ui.label(egui::RichText::new(cap).font(plain(12.0)).color(pal.dim));
        });
    }
}
