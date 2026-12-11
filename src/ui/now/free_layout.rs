//! Thuộc: trang Đang phát. Làm: chế độ Tùy chỉnh giao diện như app cũ (ui_free.js): kéo thả tự do các khối, đổi cỡ (kéo chấm góc / lăn chuột / phím + -), chọn nhiều (Ctrl + bấm), vạch căn chỉnh, lưới 8 / 16 px, hoàn tác / làm lại, đặt lại, kéo đổi rộng-cao khung lời. Không làm: vẽ nội dung trang (now_page.rs), lưu file (core/config.rs).
use crate::core::config::NowUi;
use crate::ui::common::{theme::Palette, tooltip::tip};
use egui::{self, pos2, vec2, Color32, Key, Pos2, Rect, Sense, Stroke, StrokeKind, Ui};
use std::collections::BTreeMap;

const SNAP: f32 = 6.0; // hút vào vạch trong 6 px (như app cũ)
const PINK: Color32 = Color32::from_rgb(255, 90, 150);
const FRAME_ID: &str = "n.lyr"; // khối có thêm khung đổi rộng-cao (lưu ở mã "f.lyr")

/// Thiết lập giao diện chung / theo trang đưa vào bảng Tùy chỉnh (bản sao; app.rs ghi ngược về cấu hình) - QUY_TAC B10.
#[derive(Clone, PartialEq)]
pub struct Misc { pub cover_tint: bool, pub seek_color: bool, pub show_times: bool, pub mica: bool, pub glass_veil: u8, pub ui_scale: f32, pub theme: String }

struct Blk { id: &'static str, name: &'static str, r: Rect }
struct Drag { start: Pos2, offs: Vec<(String, [f32; 3])>, primary: usize, rect0: Rect }
struct Size { id: &'static str, v0: [f32; 3], f0: [f32; 3], c: Pos2, start: Pos2 }

#[derive(Default)]
pub struct Free {
    pub edit: bool,
    sel: Vec<&'static str>,
    blks: Vec<Blk>,
    undo: Vec<NowLayout>,
    redo: Vec<NowLayout>,
    drag: Option<Drag>,
    size: Option<Size>,
    pub art_pg: bool, // đang ở trang Nghệ sĩ: bảng chỉ hiện mục của trang này (cỡ chữ Nghệ sĩ, độ rộng 2 cột Nghệ sĩ)
    pub lib_pg: bool, // đang ở trang Thư viện nhạc (app.rs đặt mỗi khung): bảng hiện ô cỡ chữ Thư viện
    pub now_pg: bool, // đang ở trang Đang phát (app.rs đặt mỗi khung): ẩn mục chỉ dành cho trang này khi ở trang khác
    pub split_x: f32, // x ranh giới hai cột (now_page.rs đặt mỗi khung)
    cols: bool, // Chỉnh độ rộng cột: chỉ còn thanh sáng ở ranh giới hai cột (như app cũ)
    frames: bool, // Chỉnh khung: hiện tay kéo độ rộng ở mép phải ảnh bìa và cụm thông số
    lines: Vec<(bool, f32, f32, f32)>, // vạch hồng: (dọc?, vị trí, từ, đến)
    pub bar: Option<Rect>,  // khung Thanh phát (playbar.rs đặt mỗi khung)
    pub search: Option<Rect>, // ô Tìm nhanh trên thanh tab (tabbar.rs đặt mỗi khung; hộp Ctrl + K gõ đè đúng chỗ này)
    pub top: Option<Rect>,  // khung thanh tab trên cùng (tabbar.rs đặt mỗi khung)
    pub page: Option<Rect>, // khung trang Đang phát (now_page.rs đặt mỗi khung)
}
type NowLayout = BTreeMap<String, [f32; 3]>;

fn get(l: &NowLayout, id: &str) -> [f32; 3] { l.get(id).copied().unwrap_or([0.0, 0.0, 100.0]) }
fn put(l: &mut NowLayout, id: &str, v: [f32; 3]) {
    let v = [v[0].clamp(-3000.0, 3000.0), v[1].clamp(-3000.0, 3000.0), v[2].clamp(40.0, 300.0)];
    if v[0].abs() < 0.5 && v[1].abs() < 0.5 && (v[2] - 100.0).abs() < 0.5 { l.remove(id); } else { l.insert(id.to_string(), v); }
}
/// Mã khung đi kèm khối (đổi rộng ở Chỉnh khung).
fn frame_of(id: &str) -> Option<&'static str> { match id { "n.art" => Some("f.art"), "n.spec" => Some("f.spec"), "b.seek" => Some("f.seek"), "b.volbar" => Some("f.vol"), "n.title" => Some("f.ntitle"), "n.artist" => Some("f.nartist"), "n.album" => Some("f.nalbum"), "b.meta" => Some("f.bmeta"), "t.search" => Some("f.srch"), "l.q" => Some("f.lq"), "l.asort" => Some("f.lasort"), "l.dec" => Some("f.ldec"), "l.qual" => Some("f.lqual"), "l.csz" => Some("f.lcsz"), _ => None } }
/// Nhóm khối: 1 = Thanh phát (b.*), 2 = thanh tab trên cùng (t.*), 0 = trang Đang phát. Mỗi nhóm bị kẹp / hút vạch theo khung của nhóm mình.
fn grp(id: &str) -> u8 { if id.starts_with("b.") { 1 } else if id.starts_with("t.") { 2 } else { 0 } }
/// Khối đổi được cả rộng lẫn cao bằng chấm góc (khung lời, gạch dọc, thanh tìm kiếm).
fn two_d(id: &str) -> bool { matches!(id, "n.lyr" | "t.search" | "n.libtree" | "n.libdiv" | "n.libdiv2" | "n.libinfo") }
/// Khối không lăn chuột đổi cỡ (chỉ đổi dài / rộng bằng chấm góc).
fn no_wheel(id: &str) -> bool { matches!(id, "n.lyr" | "b.seek" | "b.volbar" | "n.libtree" | "n.libdiv" | "n.libdiv2" | "n.libinfo" | "l.asort" | "l.dec" | "l.qual" | "l.csz") }
/// Mã lưu độ rộng thêm của khối có khung đổi rộng (lời: rộng + cao; thanh tua / âm lượng: chỉ rộng).
fn wh_key(id: &str) -> Option<&'static str> { match id { "n.lyr" => Some("f.lyr"), "b.seek" => Some("f.seek"), "b.volbar" => Some("f.vol"), "n.title" => Some("f.ntitle"), "n.artist" => Some("f.nartist"), "n.album" => Some("f.nalbum"), "b.meta" => Some("f.bmeta"), "t.search" => Some("f.srch"), "n.libtree" => Some("f.libtree"), "n.libdiv" => Some("f.libdiv"), "n.libdiv2" => Some("f.libdiv2"), "n.libinfo" => Some("f.libinfo"), "l.q" => Some("f.lq"), "l.asort" => Some("f.lasort"), "l.dec" => Some("f.ldec"), "l.qual" => Some("f.lqual"), "l.csz" => Some("f.lcsz"), _ => None } }
fn near(a: [f32; 3], t: &[(f32, Option<Rect>)]) -> Option<f32> {
    let mut best: Option<f32> = None;
    for v in a { for x in t { let d = x.0 - v; if d.abs() <= SNAP && best.map_or(true, |b| d.abs() < b.abs()) { best = Some(d); } } }
    best
}

impl Free {
    pub fn toggle(&mut self) { self.edit = !self.edit; self.reset_state(); }
    fn reset_state(&mut self) { self.cols = false; self.frames = false; self.sel.clear(); self.drag = None; self.size = None; self.lines.clear(); self.undo.clear(); self.redo.clear(); }
    pub fn begin(&mut self) { self.blks.clear(); }

    /// Vị trí / cỡ thật của khối `id` (tự nhiên `nat`): dời + đổi cỡ quanh tâm. Trả về (ô mới, hệ số cỡ).
    pub fn xf(&mut self, c: &NowUi, id: &'static str, name: &'static str, nat: Rect) -> (Rect, f32) {
        let v = get(&c.layout, id);
        let s = (v[2] / 100.0).clamp(0.4, 3.0);
        let r = Rect::from_center_size(nat.center() + vec2(v[0], v[1]), nat.size() * s);
        if self.edit { self.blks.push(Blk { id, name, r }); }
        (r, s)
    }

    /// Như `xf` nhưng không đổi cỡ chữ: dời và đổi rộng-cao (mã "f.lyr" giữ chênh lệch rộng / cao).
    pub fn xf_frame(&mut self, c: &NowUi, id: &'static str, name: &'static str, nat: Rect) -> Rect {
        let (v, f) = (get(&c.layout, id), get(&c.layout, "f.lyr"));
        let min = nat.min + vec2(v[0], v[1]);
        let r = Rect::from_min_size(min, vec2((nat.width() + f[0]).max(120.0), (nat.height() + f[1]).max(80.0)));
        if self.edit { self.blks.push(Blk { id, name, r }); }
        r
    }

    /// Dời + phóng to / thu nhỏ quanh tâm tự nhiên (như `xf`) rồi cộng thêm rộng / cao riêng (mã `fid`: [thêm rộng, thêm cao]); cạnh phải-dưới đi theo chấm góc. Dùng cho gạch dọc và thanh tìm kiếm. Trả về (ô, hệ số cỡ).
    pub fn xf_wh(&mut self, c: &NowUi, id: &'static str, fid: &'static str, name: &'static str, nat: Rect) -> (Rect, f32) {
        let (v, f) = (get(&c.layout, id), get(&c.layout, fid));
        let s = (v[2] / 100.0).clamp(0.4, 3.0);
        let sz = vec2((nat.width() * s + f[0]).max(6.0), (nat.height() * s + f[1]).max(6.0));
        let r = Rect::from_min_size(nat.center() + vec2(v[0], v[1]) - nat.size() * s * 0.5, sz);
        if self.edit { self.blks.push(Blk { id, name, r }); }
        (r, s)
    }

    /// Như `xf_frame` nhưng chỉ đổi độ dài (rộng), giữ nguyên bề dày: thanh tua / thanh âm lượng của Thanh phát. Ô kéo thả được nới cao để dễ chọn.
    pub fn xf_w(&mut self, c: &NowUi, id: &'static str, fid: &'static str, name: &'static str, nat: Rect) -> Rect {
        let (v, f) = (get(&c.layout, id), get(&c.layout, fid));
        let r = Rect::from_min_size(nat.min + vec2(v[0], v[1]), vec2((nat.width() + f[0]).max(40.0), nat.height()));
        if self.edit { self.blks.push(Blk { id, name, r: r.expand2(vec2(0.0, 9.0)) }); }
        r
    }

    /// Chạy lớp chỉnh trên toàn cửa sổ (kể cả Thanh phát nằm ngoài khung trang): gọi MỘT lần mỗi khung, sau khi vẽ trang và Thanh phát.
    pub fn run(&mut self, ctx: &egui::Context, pal: &Palette, c: &mut NowUi, zn: &mut [i32; 5], m: &mut Misc) {
        let Some(page) = self.page else { return };
        egui::Area::new(egui::Id::new("np_free_layer")).order(egui::Order::Foreground).fixed_pos(pos2(0.0, 0.0)).show(ctx, |ui| {
            if self.overlay(ui, pal, c, page, zn, m) { self.edit = false; }
        });
    }

    /// Ô cỡ chữ (%) của một khu (70-150), lưu ở phần tử [0] của mã khu; giữ nguyên độ đậm [1].
    fn fsel(&mut self, ui: &mut Ui, c: &mut NowUi, label: &str, key: &str) {
        let cur = get(&c.layout, key);
        let mut v = 100 + cur[0].round() as i32;
        ui.label(egui::RichText::new(label).size(11.5));
        if tip(ui.add(egui::Slider::new(&mut v, 70..=150).step_by(5.0)), "Cỡ chữ của khu này (100 = mặc định), nhân thêm lên cỡ cả trang").changed() { self.snap(&c.layout); put(&mut c.layout, key, [(v - 100) as f32, cur[1], 100.0]); }
    }

    /// Ô chọn độ đậm chữ (Mặc định / Thường / Đậm / Mỏng) của một khu; lưu ở phần tử [1] của mã khu (theme::weight_of).
    fn wsel(&mut self, ui: &mut Ui, c: &mut NowUi, label: &str, key: &str) {
        let cur = get(&c.layout, key);
        let mut w = cur[1].round().clamp(0.0, 3.0) as u8;
        let w0 = w;
        ui.label(egui::RichText::new(label).size(11.5));
        let nm = |v: u8| match v { 1 => "Thường", 2 => "Đậm", 3 => "Mỏng", _ => "Mặc định" };
        let r = egui::ComboBox::from_id_salt(("wsel", key)).width(78.0).selected_text(nm(w)).show_ui(ui, |ui| { for v in [0u8, 1, 2, 3] { ui.selectable_value(&mut w, v, nm(v)); } });
        tip(r.response, "Độ đậm chữ của khu này: Mặc định (theo thiết kế), Thường, Đậm hoặc Mỏng. Khu không chọn riêng thì theo cả trang");
        if w != w0 { self.snap(&c.layout); put(&mut c.layout, key, [cur[0], w as f32, 100.0]); }
    }

    fn snap(&mut self, l: &NowLayout) {
        self.undo.push(l.clone());
        if self.undo.len() > 50 { self.undo.remove(0); }
        self.redo.clear();
    }

    /// Vẽ lớp chỉnh (khung từng khối, chấm đổi cỡ, vạch căn chỉnh) + thanh công cụ. Trả về true khi người dùng thoát chế độ chỉnh.
    pub fn overlay(&mut self, ui: &mut Ui, pal: &Palette, c: &mut NowUi, page: Rect, zn: &mut [i32; 5], m: &mut Misc) -> bool {
        let blks = std::mem::take(&mut self.blks);
        let ctx = ui.ctx().clone();
        let typing = ctx.wants_keyboard_input();
        let (ctrl, alt, shift) = ui.input(|i| (i.modifiers.command, i.modifiers.alt, i.modifiers.shift));
        let mut exit = !typing && crate::input::esc::hit(ui.ctx(), crate::input::esc::Ov::Edit);
        let (mut started, mut moving, mut stopped): (Option<(usize, Pos2)>, Option<Pos2>, bool) = (None, None, false);
        let mut wheel: Option<(&'static str, f32)> = None;
        if self.cols { return self.cols_mode(ui, pal, c, page); }
        // 1) Khung + tương tác từng khối (đăng ký sau cùng nên nằm trên nút thật, chặn bấm nhầm).
        for (k, b) in blks.iter().enumerate() {
            let resp = ui.interact(b.r, egui::Id::new(("np_free", b.id)), Sense::click_and_drag());
            if resp.hovered() || resp.dragged() { ctx.set_cursor_icon(egui::CursorIcon::Move); }
            if resp.clicked() || resp.drag_started() {
                if ctrl { if let Some(p) = self.sel.iter().position(|x| *x == b.id) { self.sel.remove(p); } else { self.sel.push(b.id); } }
                else if !self.sel.contains(&b.id) { self.sel = vec![b.id]; }
            }
            if resp.drag_started() { if let Some(p) = resp.interact_pointer_pos() { started = Some((k, p)); } }
            if resp.dragged() { moving = resp.interact_pointer_pos(); }
            if resp.drag_stopped() { stopped = true; }
            if resp.hovered() && !no_wheel(b.id) {
                let sy = ui.input(|i| i.smooth_scroll_delta.y);
                if sy != 0.0 { wheel = Some((b.id, sy.signum() * 5.0)); }
            }
            let on = self.sel.contains(&b.id);
            ui.painter().rect_stroke(b.r.expand(2.0), 4.0, Stroke::new(if on { 2.0_f32 } else { 1.0_f32 }, if on { PINK } else { pal.dim.gamma_multiply(0.6) }), StrokeKind::Outside);
            tip(resp, &format!("{} - kéo để dời; kéo chấm góc hoặc lăn chuột để đổi cỡ; Ctrl + bấm để chọn nhiều", b.name));
        }
        if self.frames {
            let brown = pal.accent;
            for (id, nm) in [("n.art", "Khung ảnh bìa lớn"), ("n.spec", "Khung cụm thông số"), ("n.lyr", "Khung lời bài hát")] {
                let Some(b) = blks.iter().find(|b| b.id == id) else { continue };
                let r = b.r.expand(4.0);
                let pts = [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()];
                ui.painter().extend(egui::Shape::dashed_line(&pts, Stroke::new(1.0_f32, brown), 4.0, 3.0));
                let g = ui.painter().layout_no_wrap(nm.to_string(), egui::FontId::proportional(10.0), Color32::WHITE);
                let lr = Rect::from_min_size(r.left_top() + vec2(4.0, 4.0), g.size() + vec2(12.0, 4.0));
                ui.painter().rect_filled(lr, 8.0, brown);
                ui.painter().galley(lr.min + vec2(6.0, 2.0), g, Color32::WHITE);
            }
        }
        // 1b) Chỉnh khung: tay kéo ngang ở mép phải ảnh bìa lớn và cụm thông số (đổi độ rộng, bấm đúp để về mặc định).
        if self.frames {
            for (id, fid, nm) in [("n.art", "f.art", "Khung ảnh bìa lớn"), ("n.spec", "f.spec", "Khung cụm thông số dưới ảnh bìa")] {
                let Some(b) = blks.iter().find(|b| b.id == id) else { continue };
                let hr = Rect::from_center_size(pos2(b.r.right(), b.r.center().y), vec2(14.0, 44.0));
                let resp = ui.interact(hr, egui::Id::new(("np_free_fr", id)), Sense::click_and_drag());
                ui.painter().rect_filled(hr.shrink2(vec2(4.0, 0.0)), 3.0, PINK);
                if resp.hovered() || resp.dragged() { ctx.set_cursor_icon(egui::CursorIcon::ResizeHorizontal); }
                tip(resp.clone(), &format!("{} - kéo ngang để đổi độ rộng; bấm đúp để về mặc định", nm));
                if resp.drag_started() { self.snap(&c.layout); }
                if resp.dragged() { let v = get(&c.layout, fid); put(&mut c.layout, fid, [v[0] + resp.drag_delta().x * 2.0, 0.0, 100.0]); }
                if resp.double_clicked() { self.snap(&c.layout); c.layout.remove(fid); }
            }
        }
        // 1c) Chỉnh khung: tay kéo ranh giới hai cột (f.col) và mép trên Thanh phát (f.bar, cao thêm / bớt).
        if self.frames {
            let hc = Rect::from_center_size(pos2(self.split_x, page.center().y), vec2(14.0, 60.0));
            let rc = ui.interact(hc, egui::Id::new("np_free_col"), Sense::click_and_drag());
            ui.painter().rect_filled(hc.shrink2(vec2(4.0, 0.0)), 3.0, PINK);
            if rc.hovered() || rc.dragged() { ctx.set_cursor_icon(egui::CursorIcon::ResizeHorizontal); }
            tip(rc.clone(), "Độ rộng cột trái / phải - kéo ngang để đổi; bấm đúp để về mặc định");
            if rc.drag_started() { self.snap(&c.layout); }
            if rc.dragged() { let v = get(&c.layout, "f.col"); put(&mut c.layout, "f.col", [v[0] + rc.drag_delta().x, 0.0, 100.0]); }
            if rc.double_clicked() { self.snap(&c.layout); c.layout.remove("f.col"); }
            let hb = Rect::from_center_size(pos2(page.center().x, page.bottom() - 7.0), vec2(90.0, 14.0));
            let rb = ui.interact(hb, egui::Id::new("np_free_bar_h"), Sense::click_and_drag());
            ui.painter().rect_filled(hb.shrink2(vec2(0.0, 4.0)), 3.0, PINK);
            if rb.hovered() || rb.dragged() { ctx.set_cursor_icon(egui::CursorIcon::ResizeVertical); }
            tip(rb.clone(), "Khung Thanh phát - kéo lên / xuống để đổi độ cao; bấm đúp để về mặc định");
            if rb.drag_started() { self.snap(&c.layout); }
            if rb.dragged() { let v = get(&c.layout, "f.bar"); put(&mut c.layout, "f.bar", [0.0, (v[1] - rb.drag_delta().y).clamp(-21.0, 89.0), 100.0]); }
            if rb.double_clicked() { self.snap(&c.layout); c.layout.remove("f.bar"); }
            // Khung Thanh phát: nét đứt + nhãn, tay kéo ở mép phải để thu hẹp bề ngang (kéo vào trong = hẹp, bấm đúp = mặc định).
            if let Some(br) = self.bar {
                let r = br.expand(2.0);
                let pts = [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()];
                ui.painter().extend(egui::Shape::dashed_line(&pts, Stroke::new(1.0_f32, pal.accent), 4.0, 3.0));
                let g = ui.painter().layout_no_wrap("Khung Thanh phát".to_string(), egui::FontId::proportional(10.0), Color32::WHITE);
                let lr = Rect::from_min_size(r.left_top() + vec2(4.0, -6.0), g.size() + vec2(12.0, 4.0));
                ui.painter().rect_filled(lr, 8.0, pal.accent);
                ui.painter().galley(lr.min + vec2(6.0, 2.0), g, Color32::WHITE);
                let hw = Rect::from_center_size(pos2(br.right(), br.center().y), vec2(14.0, 44.0));
                let rw = ui.interact(hw, egui::Id::new("np_free_bar_w"), Sense::click_and_drag());
                ui.painter().rect_filled(hw.shrink2(vec2(4.0, 0.0)), 3.0, PINK);
                if rw.hovered() || rw.dragged() { ctx.set_cursor_icon(egui::CursorIcon::ResizeHorizontal); }
                tip(rw.clone(), "Khung Thanh phát - kéo ngang vào trong để thu hẹp bề ngang; bấm đúp để về mặc định");
                if rw.drag_started() { self.snap(&c.layout); }
                if rw.dragged() { let v = get(&c.layout, "f.barw"); put(&mut c.layout, "f.barw", [(v[0] - rw.drag_delta().x * 2.0).clamp(0.0, 240.0), 0.0, 100.0]); }
                if rw.double_clicked() { self.snap(&c.layout); c.layout.remove("f.barw"); }
            }
        }
        // 2) Bắt đầu kéo dời.
        if let Some((k, p)) = started {
            self.snap(&c.layout);
            let offs = self.sel.iter().map(|id| (id.to_string(), get(&c.layout, id))).collect();
            let primary = self.sel.iter().position(|x| *x == blks[k].id).unwrap_or(0);
            self.drag = Some(Drag { start: p, offs, primary, rect0: blks[k].r });
        }
        // 3) Đang kéo dời: lưới hoặc hút vạch, kẹp trong trang.
        self.lines.clear();
        if let (Some(d), Some(p)) = (&self.drag, moving) {
            let mut tot = p - d.start;
            let p0 = d.offs.get(d.primary).map(|x| x.1).unwrap_or([0.0, 0.0, 100.0]);
            if c.grid > 0 {
                let g = c.grid as f32;
                tot = vec2(((p0[0] + tot.x) / g).round() * g - p0[0], ((p0[1] + tot.y) / g).round() * g - p0[1]);
            }
            let gp = d.offs.get(d.primary).map_or(0, |x| grp(&x.0));
            let lim = match gp { 1 => self.bar.unwrap_or(page), 2 => self.top.unwrap_or(page), _ => page };
            let mut pr = d.rect0.translate(tot);
            let (mut fx, mut fy) = (0.0_f32, 0.0_f32);
            if pr.left() < lim.left() { fx = lim.left() - pr.left(); } else if pr.right() > lim.right() { fx = lim.right() - pr.right(); }
            if pr.top() < lim.top() { fy = lim.top() - pr.top(); } else if pr.bottom() > lim.bottom() { fy = lim.bottom() - pr.bottom(); }
            tot += vec2(fx, fy); pr = pr.translate(vec2(fx, fy));
            let (mut xs, mut ys): (Vec<(f32, Option<Rect>)>, Vec<(f32, Option<Rect>)>) = (vec![(lim.left(), None), (lim.center().x, None), (lim.right(), None)], vec![(lim.top(), None), (lim.center().y, None), (lim.bottom(), None)]);
            for b in blks.iter().filter(|b| !self.sel.contains(&b.id) && grp(b.id) == gp) {
                for v in [b.r.left(), b.r.center().x, b.r.right()] { xs.push((v, Some(b.r))); }
                for v in [b.r.top(), b.r.center().y, b.r.bottom()] { ys.push((v, Some(b.r))); }
            }
            if c.guides && c.grid == 0 && !alt {
                let dx = near([pr.left(), pr.center().x, pr.right()], &xs).unwrap_or(0.0);
                let dy = near([pr.top(), pr.center().y, pr.bottom()], &ys).unwrap_or(0.0);
                tot += vec2(dx, dy); pr = pr.translate(vec2(dx, dy));
                for v in [pr.left(), pr.center().x, pr.right()] { for t in xs.iter().filter(|t| (t.0 - v).abs() <= 1.5) {
                    let (a, b2) = t.1.map_or((lim.top(), lim.bottom()), |r| (r.top().min(pr.top()), r.bottom().max(pr.bottom())));
                    self.lines.push((true, v, a, b2));
                } }
                for v in [pr.top(), pr.center().y, pr.bottom()] { for t in ys.iter().filter(|t| (t.0 - v).abs() <= 1.5) {
                    let (a, b2) = t.1.map_or((lim.left(), lim.right()), |r| (r.left().min(pr.left()), r.right().max(pr.right())));
                    self.lines.push((false, v, a, b2));
                } }
            }
            let offs: Vec<(String, [f32; 3])> = d.offs.clone();
            for (id, o) in offs { put(&mut c.layout, &id, [o[0] + tot.x, o[1] + tot.y, o[2]]); }
        }
        if stopped { self.drag = None; self.lines.clear(); }
        // 4) Chấm đổi cỡ (khi chọn đúng một khối).
        if self.sel.len() == 1 {
            if let Some(b) = blks.iter().find(|b| b.id == self.sel[0]) {
                let hr = Rect::from_center_size(b.r.right_bottom(), vec2(16.0, 16.0));
                let hresp = ui.interact(hr, egui::Id::new(("np_free_h", b.id)), Sense::drag());
                ui.painter().circle_filled(b.r.right_bottom(), 6.0, PINK);
                if hresp.hovered() || hresp.dragged() { ctx.set_cursor_icon(egui::CursorIcon::ResizeNwSe); }
                tip(hresp.clone(), if b.id == FRAME_ID { "Kéo để đổi độ rộng và độ cao khung lời" } else if two_d(b.id) { "Kéo ngang để đổi rộng / dài, kéo dọc để đổi cao / ngắn; lăn chuột để to / nhỏ" } else if wh_key(b.id).is_some() { "Kéo ngang để đổi độ dài (dài / ngắn)" } else { "Kéo để đổi to / nhỏ" });
                if hresp.drag_started() {
                    self.snap(&c.layout);
                    if let Some(p) = hresp.interact_pointer_pos() { self.size = Some(Size { id: b.id, v0: get(&c.layout, b.id), f0: wh_key(b.id).map_or([0.0, 0.0, 100.0], |k| get(&c.layout, k)), c: b.r.center(), start: p }); }
                }
                if let (Some(z), true) = (&self.size, hresp.dragged()) {
                    if let Some(p) = hresp.interact_pointer_pos() {
                        if let Some(k) = wh_key(z.id) { let dy = if two_d(z.id) { p.y - z.start.y } else { 0.0 }; put(&mut c.layout, k, [z.f0[0] + (p.x - z.start.x), z.f0[1] + dy, 100.0]); }
                        else {
                            let k = (p - z.c).length() / (z.start - z.c).length().max(8.0);
                            put(&mut c.layout, z.id, [z.v0[0], z.v0[1], z.v0[2] * k]);
                        }
                    }
                }
                if hresp.drag_stopped() { self.size = None; }
            }
        }
        // 5) Lăn chuột đổi cỡ; phím mũi tên / + - / Delete.
        if let Some((id, d)) = wheel { self.snap(&c.layout); self.sel = vec![id]; let v = get(&c.layout, id); put(&mut c.layout, id, [v[0], v[1], v[2] + d]); }
        if !typing && !self.sel.is_empty() {
            let step = if shift { 10.0 } else { 1.0 };
            let (mut dx, mut dy, mut ds, mut rst) = (0.0_f32, 0.0_f32, 0.0_f32, false);
            ui.input(|i| {
                if i.key_pressed(Key::ArrowLeft) { dx = -step; } if i.key_pressed(Key::ArrowRight) { dx = step; }
                if i.key_pressed(Key::ArrowUp) { dy = -step; } if i.key_pressed(Key::ArrowDown) { dy = step; }
                if i.key_pressed(Key::Plus) || i.key_pressed(Key::Equals) { ds = 5.0; } if i.key_pressed(Key::Minus) { ds = -5.0; }
                if i.key_pressed(Key::Delete) || i.key_pressed(Key::Backspace) || i.key_pressed(Key::Num0) { rst = true; }
            });
            if dx != 0.0 || dy != 0.0 || ds != 0.0 || rst {
                self.snap(&c.layout);
                for id in self.sel.clone() {
                    let v = get(&c.layout, id);
                    if rst { put(&mut c.layout, id, [0.0, 0.0, 100.0]); if id == FRAME_ID { put(&mut c.layout, "f.lyr", [0.0, 0.0, 100.0]); } if let Some(f) = frame_of(id) { c.layout.remove(f); } }
                    else { put(&mut c.layout, id, [v[0] + dx, v[1] + dy, v[2] + ds]); }
                }
            }
        }
        let (z, y) = ui.input(|i| (i.modifiers.command && !i.modifiers.shift && i.key_pressed(Key::Z), i.modifiers.command && (i.key_pressed(Key::Y) || (i.modifiers.shift && i.key_pressed(Key::Z)))));
        if z && !typing { self.do_undo(c); }
        if y && !typing { self.do_redo(c); }
        // 6) Vạch căn chỉnh.
        for (vert, pos, a, b) in &self.lines {
            let (p1, p2) = if *vert { (pos2(*pos, *a), pos2(*pos, *b)) } else { (pos2(*a, *pos), pos2(*b, *pos)) };
            ui.painter().line_segment([p1, p2], Stroke::new(1.0_f32, PINK));
        }
        // 7) Thanh công cụ.
        let name = match self.sel.len() { 0 => "chưa chọn khối nào".to_string(), 1 => { let id = self.sel[0]; format!("{} ({}%)", blks.iter().find(|b| b.id == id).map_or(id, |b| b.name), get(&c.layout, id)[2].round() as i32) } n => format!("{} khối (kéo để dời cùng lúc)", n) };
        let (mut undo, mut redo, mut grid, mut guides, mut one, mut all, mut frm, mut cl) = (false, false, false, false, false, false, false, false);
        let hint = format!("Kéo thả tự do (bộ Phóng to): kéo nút để dời (giữ Ctrl + bấm để chọn nhiều nút rồi kéo cùng lúc); kéo chấm ở góc hoặc lăn chuột để đổi to/nhỏ; bật Chỉnh khung để kéo cạnh/góc đổi rộng-cao khung; vạch hồng giúp căn thẳng hàng (giữ Alt để tắt hút); phím ~ (Shift + `) để thoát. Đang chọn: {}", name);
        let pill = |t: String, on: bool| egui::Button::new(egui::RichText::new(t).size(12.0)).corner_radius(egui::CornerRadius::same(14)).stroke(Stroke::new(if on { 1.6_f32 } else { 1.0_f32 }, if on { pal.accent } else { pal.line }));
        egui::Area::new(egui::Id::new("np_free_bar")).order(egui::Order::Foreground).default_pos(pos2((page.center().x - 380.0).max(page.left()), (page.bottom() - 330.0).max(page.top()))).movable(true).show(&ctx, |ui| { // kéo bảng đi chỗ khác được (như app cũ)
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                ui.set_width((page.width() + 4.0).min(760.0));
                ui.label(egui::RichText::new("Kéo bảng này (chỗ trống) để dời sang nơi khác").size(10.5).strong().color(pal.dim));
                ui.label(egui::RichText::new(hint).size(10.5).color(pal.text));
                ui.horizontal_wrapped(|ui| {
                    if tip(ui.add(pill(format!("Vạch căn chỉnh: {}", if c.guides { "Bật" } else { "Tắt" }), c.guides)), "Bật / tắt vạch hồng giúp căn thẳng hàng khi kéo (giữ Alt để tạm tắt hút)").clicked() { guides = true; }
                    if !self.art_pg && tip(ui.add(pill(format!("Chỉnh khung: {}", if self.frames { "Bật" } else { "Tắt" }), self.frames)), "Bật / tắt tay kéo đổi khung: ảnh bìa lớn, cụm thông số, Thanh phát (khung lời đã có chấm góc riêng)").clicked() { frm = true; }
                    if (self.now_pg || self.art_pg) && tip(ui.add(pill("Chỉnh độ rộng cột".into(), false)), if self.art_pg { "Kéo thanh sáng để đổi độ rộng cột thông tin (trái) và cột Album / Nghệ sĩ liên quan (phải) của trang Nghệ sĩ" } else { "Chuyển sang chế độ kéo thanh sáng để đổi độ rộng hai cột" }).clicked() { cl = true; }
                    if tip(ui.add_enabled(!self.undo.is_empty(), pill("Hoàn tác".into(), false)), "Quay lại thao tác chỉnh trước (Ctrl + Z)").clicked() { undo = true; }
                    if tip(ui.add_enabled(!self.redo.is_empty(), pill("Làm lại".into(), false)), "Làm lại thao tác vừa hoàn tác (Ctrl + Y)").clicked() { redo = true; }
                    if tip(ui.add(pill(format!("Lưới: {}", if c.grid == 0 { "Tắt".to_string() } else { format!("{} px", c.grid) }), c.grid > 0)), "Bắt dính lưới: khi kéo dời, khối nhảy theo bước 8 hoặc 16 px (khi bật lưới thì vạch căn chỉnh tạm tắt)").clicked() { grid = true; }
                    if tip(ui.add_enabled(!self.sel.is_empty(), pill("Đặt lại nút này".into(), false)), "Đưa khối đang chọn về vị trí và cỡ mặc định (phím Delete)").clicked() { one = true; }
                    if tip(ui.add(pill("Đặt lại bộ này".into(), false)), "Đưa mọi khối đã chỉnh (thanh tab, Thanh phát, trang Đang phát, trang Nghệ sĩ) về bố cục mặc định").clicked() { all = true; }
                    if tip(ui.add(pill("Xong".into(), false)), "Thoát chế độ tùy chỉnh (Esc hoặc Shift + `)").clicked() { exit = true; }
                });
                // Độ đậm nhạt và cỡ chữ từng khung (zn = [đậm tab, đậm trang, đậm thanh phát, chữ trang, chữ thanh phát])
                let glass = crate::ui::common::theme::glass();
                if !self.art_pg { ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new("Độ đậm khung (%):").size(11.5).color(pal.text));
                    for (i, nm) in ["Thanh tab", "Trang", "Thanh phát"].into_iter().enumerate() {
                        ui.label(egui::RichText::new(nm).size(11.5).color(pal.text));
                        tip(ui.add_enabled(glass, egui::Slider::new(&mut zn[i], 0..=200).step_by(5.0)), "Độ đậm nền của khung: kéo xuống để nhạt / trong hơn, kéo lên để đậm hơn (100 = mặc định). Chỉ có tác dụng khi bật nền kính trong suốt");
                    }
                }); }
                if self.art_pg { ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new("Cỡ chữ trang Nghệ sĩ (%):").size(11.5).color(pal.text));
                    let mut fa = 100 + get(&c.layout, "f.fsart")[0].round() as i32;
                    if tip(ui.add(egui::Slider::new(&mut fa, 70..=150).step_by(5.0)), "Cỡ chữ cả trang Nghệ sĩ (tên, thông tin, danh sách bài); 100 = mặc định").changed() { self.snap(&c.layout); put(&mut c.layout, "f.fsart", [(fa - 100) as f32, 0.0, 100.0]); }
                    if tip(ui.add(pill("Mặc định".into(), false)), "Đưa cỡ chữ trang Nghệ sĩ về 100%").clicked() { self.snap(&c.layout); c.layout.remove("f.fsart"); }
                }); } else { ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new("Cỡ chữ khung (%):").size(11.5).color(pal.text));
                    if self.now_pg {
                        ui.label(egui::RichText::new("Trang").size(11.5).color(pal.text));
                        tip(ui.add(egui::Slider::new(&mut zn[3], 70..=150).step_by(5.0)), "Cỡ chữ của trang Đang phát (tên bài, tab, thông số; lời bài hát giữ cỡ riêng)");
                    }
                    if self.lib_pg {
                        ui.label(egui::RichText::new("Thư viện").size(11.5).color(pal.text));
                        let mut fl = 100 + get(&c.layout, "f.fslib")[0].round() as i32;
                        if tip(ui.add(egui::Slider::new(&mut fl, 70..=150).step_by(5.0)), "Cỡ chữ cả trang Thư viện nhạc (danh sách, lưới Album, trang album); 100 = mặc định").changed() { self.snap(&c.layout); put(&mut c.layout, "f.fslib", [(fl - 100) as f32, 0.0, 100.0]); }
                    }
                    ui.label(egui::RichText::new("Thanh phát").size(11.5).color(pal.text));
                    tip(ui.add(egui::Slider::new(&mut zn[4], 70..=150).step_by(5.0)), "Cỡ chữ ở Thanh phát (tên bài, ca sĩ, thời gian)");
                    if tip(ui.add(pill("Mặc định khung".into(), false)), "Đưa độ đậm ba khung về 100% và cỡ chữ về 100%").clicked() { *zn = [100; 5]; c.layout.remove("f.fslib"); }
                }); }
                // Chữ + thiết lập giao diện của TRANG ĐANG MỞ và phần CHUNG (QUY_TAC B10): cỡ chữ + độ đậm từng khu, cả trang.
                egui::ScrollArea::vertical().max_height(210.0).auto_shrink([true, true]).show(ui, |ui| {
                    let (pk, zs): (&str, &[(&str, &str)]) = if self.art_pg { ("f.fsart", &[("Đầu trang (tên, nút)", "f.fsahero"), ("Cột thông tin", "f.fsamain"), ("Cột Album / bài", "f.fsaside")]) }
                        else if self.lib_pg { ("f.fslib", &[("Hàng nút", "f.fslrow"), ("Cây thư mục", "f.fsltree"), ("Danh sách / lưới", "f.fslist")]) }
                        else if self.now_pg { ("f.fsnow", &[("Cụm thông số", "f.fsnspec"), ("Tên bài", "f.fsntitle"), ("Tên nghệ sĩ", "f.fsnartist"), ("Album và năm", "f.fsnalbum"), ("Hàng tab", "f.fsntab"), ("Tab Thông tin", "f.fsninfo")]) }
                        else { ("", &[]) };
                    if !pk.is_empty() {
                        ui.label(egui::RichText::new("Chữ của trang này").size(11.5).strong().color(pal.text));
                        ui.horizontal(|ui| { self.wsel(ui, c, "Cả trang: độ đậm", pk); });
                        for (n, k) in zs { ui.horizontal(|ui| { self.fsel(ui, c, n, k); self.wsel(ui, c, "độ đậm", k); }); }
                        if self.now_pg { tip(ui.checkbox(&mut m.cover_tint, "Nền ngả theo màu bìa bài hát"), "Màu nền và khung trang pha nhẹ màu ảnh bìa bài đang phát, đổi màu mượt khi sang bài"); }
                    }
                    ui.label(egui::RichText::new("Chung (mọi trang)").size(11.5).strong().color(pal.text));
                    ui.horizontal(|ui| { self.fsel(ui, c, "Thanh tab", "f.fstab"); self.wsel(ui, c, "độ đậm", "f.fstab"); });
                    ui.horizontal(|ui| { self.wsel(ui, c, "Thanh phát: độ đậm cả thanh", "f.fsbar"); });
                    ui.horizontal(|ui| { self.fsel(ui, c, "Thanh phát: tên bài / nghệ sĩ", "f.fsbmeta"); self.wsel(ui, c, "độ đậm", "f.fsbmeta"); });
                    ui.horizontal(|ui| { self.fsel(ui, c, "Thanh phát: số thời gian", "f.fsbtime"); self.wsel(ui, c, "độ đậm", "f.fsbtime"); });
                    ui.horizontal_wrapped(|ui| {
                        tip(ui.checkbox(&mut m.seek_color, "Thanh tua theo màu bìa"), "Phần đã nghe của thanh tua ở Thanh phát lấy màu từ ảnh bìa và đổi màu mượt khi sang bài");
                        tip(ui.checkbox(&mut m.show_times, "Hiện số thời gian hai đầu thanh tua"), "Bật / tắt hai số thời gian (đã nghe và tổng thời lượng) ở hai đầu thanh tua");
                    });
                    ui.horizontal_wrapped(|ui| {
                        ui.label(egui::RichText::new("Kiểu giao diện").size(11.5).color(pal.text));
                        for (id, name) in crate::ui::common::theme::THEMES { if ui.selectable_label(m.theme == id, name).clicked() { m.theme = id.into(); } }
                        tip(ui.checkbox(&mut m.mica, "Nền kính trong suốt (Windows 11)"), "Nền cửa sổ, khung và thanh phát trong suốt, thấy mờ hình nền và cửa sổ phía sau. Áp dụng khi mở lại app");
                    });
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("Độ phủ tối của kính").size(11.5).color(pal.text));
                        let mut v = m.glass_veil as i32;
                        if tip(ui.add(egui::Slider::new(&mut v, 0..=60).suffix("%")), "Kéo lên để thanh phát và khung tối hơn, dễ đọc hơn trên hình nền sáng; kéo về 0 để trong nhất").changed() { m.glass_veil = v as u8; }
                        ui.label(egui::RichText::new("Cỡ giao diện").size(11.5).color(pal.text));
                        tip(ui.add(egui::Slider::new(&mut m.ui_scale, 0.8..=1.5).step_by(0.05)), "Phóng to / thu nhỏ toàn bộ chữ và nút (áp dụng khi thả chuột)");
                    });
                });
            });
        });
        if cl { self.cols = true; self.sel.clear(); self.drag = None; self.size = None; self.lines.clear(); }
        if undo { self.do_undo(c); }
        if redo { self.do_redo(c); }
        if grid { c.grid = match c.grid { 0 => 8, 8 => 16, _ => 0 }; }
        if guides { c.guides = !c.guides; }
        if frm { self.frames = !self.frames; }
        if one && !self.sel.is_empty() { self.snap(&c.layout); for id in self.sel.clone() { c.layout.remove(id); if id == FRAME_ID { c.layout.remove("f.lyr"); } if let Some(f) = frame_of(id) { c.layout.remove(f); } } }
        if all { self.snap(&c.layout); c.layout.clear(); self.sel.clear(); }
        exit
    }

    /// Chế độ Chỉnh độ rộng cột: một thanh sáng dọc ở ranh giới hai cột (kéo ngang, bấm đúp = mặc định) + bảng nhỏ "Đặt lại bộ này / Xong".
    fn cols_mode(&mut self, ui: &mut Ui, pal: &Palette, c: &mut NowUi, page: Rect) -> bool {
        let ctx = ui.ctx().clone();
        let exit = !ctx.wants_keyboard_input() && crate::input::esc::hit(&ctx, crate::input::esc::Ov::Edit);
        let hc = Rect::from_min_max(pos2(self.split_x - 5.0, page.top()), pos2(self.split_x + 5.0, page.bottom()));
        let rc = ui.interact(hc, egui::Id::new("np_cols_bar"), Sense::click_and_drag());
        ui.painter().rect_filled(Rect::from_min_max(pos2(self.split_x - 1.0, page.top()), pos2(self.split_x + 1.0, page.bottom())), 1.0, pal.accent);
        if rc.hovered() || rc.dragged() { ctx.set_cursor_icon(egui::CursorIcon::ResizeHorizontal); }
        tip(rc.clone(), "Độ rộng cột trái / phải - kéo ngang để đổi; bấm đúp để về mặc định");
        if rc.drag_started() { self.snap(&c.layout); }
        let key = if self.art_pg { "f.acol" } else { "f.col" }; // Nghệ sĩ có độ rộng cột riêng (ly_art của app cũ)
        if rc.dragged() { let v = get(&c.layout, key); put(&mut c.layout, key, [v[0] + rc.drag_delta().x, 0.0, 100.0]); }
        if rc.double_clicked() { self.snap(&c.layout); c.layout.remove(key); }
        let mut reset = false;
        egui::Area::new(egui::Id::new("np_cols_bar_tb")).order(egui::Order::Foreground).fixed_pos(pos2((page.center().x - 360.0).max(page.left() + 8.0), page.bottom() - 60.0)).show(&ctx, |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Chỉnh bố cục (bộ Phóng to): kéo thanh sáng để đổi độ rộng hai cột").size(11.0).color(pal.text));
                    if tip(ui.button("Đặt lại bộ này"), "Đưa độ rộng hai cột về mặc định").clicked() { reset = true; }
                    if tip(ui.button("Xong"), "Quay lại chế độ tùy chỉnh giao diện").clicked() { self.cols = false; }
                });
            });
        });
        if reset { self.snap(&c.layout); c.layout.remove(key); }
        exit
    }

    fn do_undo(&mut self, c: &mut NowUi) {
        if let Some(p) = self.undo.pop() { self.redo.push(std::mem::replace(&mut c.layout, p)); }
    }
    fn do_redo(&mut self, c: &mut NowUi) {
        if let Some(p) = self.redo.pop() { self.undo.push(std::mem::replace(&mut c.layout, p)); }
    }
}
