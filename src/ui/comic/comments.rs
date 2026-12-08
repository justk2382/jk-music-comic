//! Thuộc: COMIC > cửa sổ truyện > Bình luận. Làm: khung bình luận bên phải cửa sổ truyện (nút Bình luận; rộng tối đa 400, phủ mép phải như .cma-cmp): mỗi bình luận gốc + trả lời là một khung (tên, Chương N, huy hiệu cấp, Ghim, giờ, nội dung, chip cảm xúc), bình luận tiết lộ nội dung bấm mới xem, hơn 3 trả lời thì ẩn bớt chỉ giữ 2 mới nhất, "Tải thêm", "Thử lại". Không làm: mạng (comic/cmt.rs), gửi / trả lời / cảm xúc / xóa / báo cáo (bước 3b), bình luận theo chương (trình đọc, bước 5).
//! Dựng lại từ web/js/comic/cm_cmt.js (one, item, foot, load) + web/css/comic/cm_cmt.css (.cmt-i, .cmt-k, .cmt-u, .cmt-sp, .cmt-o, .cmt-x). Cảm xúc hiện bằng icon vẽ (react_icon.rs, v0.8.14). v0.8.13: thêm Cảm xúc, Xóa (bình luận của mình), Báo cáo (xác nhận ngay tại chỗ, cm_cmt.js `act`).
use crate::comic::cmt::{self, Cmt};
use crate::ui::common::{theme::{bold, plain, semi, Palette}, tooltip::tip};
use crossbeam_channel::{unbounded, Receiver, Sender};
use egui::{Color32, Context, CornerRadius, Frame, Label, Margin, Rect, RichText, ScrollArea, Sense, Stroke, Ui, UiBuilder};
use std::{collections::{HashMap, HashSet}, sync::{Mutex, OnceLock}};

const RX_NAMES: [&str; 5] = ["Thích", "Thương", "Haha", "Buồn", "Giận"];
const MAX_KEEP: usize = 8; // số truyện nhớ bình luận trong bộ nhớ (như app cũ: C.size > 8)

#[derive(Default)]
struct St { items: Vec<Cmt>, more: bool, page: u32 }

/// v0.8.13: trạng thái hành động (xóa / báo cáo / cảm xúc) dùng chung khung bình luận và Trình đọc: dòng báo theo mã bình luận, bình luận đã xóa, cảm xúc của mình.
#[derive(Default)]
struct Acts { msg: HashMap<String, String>, gone: HashSet<String>, my: HashMap<String, usize> }
fn acts() -> &'static Mutex<Acts> { static A: OnceLock<Mutex<Acts>> = OnceLock::new(); A.get_or_init(|| Mutex::new(Acts::default())) }

/// Gửi hành động lên website ở luồng nền; kết quả ghi vào `acts()` rồi vẽ lại.
fn fire(ctx: &Context, kind: &'static str, key: String, root: String, index: usize, child: String, typ: usize) {
    if let Ok(mut a) = acts().lock() { a.msg.insert(key.clone(), "Đang gửi…".to_string()); }
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        let r = std::panic::catch_unwind(|| cmt::act(kind, &root, index, &child, typ)).unwrap_or_else(|_| Err("Lỗi bất ngờ".to_string()));
        if let Ok(mut a) = acts().lock() {
            match r {
                Ok(st) => match kind {
                    "delete" => { a.gone.insert(key.clone()); a.msg.remove(&key); }
                    "report" => { a.msg.insert(key.clone(), "Đã báo cáo bình luận.".to_string()); }
                    _ => { if st == "02" { a.my.remove(&key); a.msg.insert(key.clone(), "Đã gỡ cảm xúc.".to_string()); } else { a.my.insert(key.clone(), typ); a.msg.remove(&key); } }
                },
                Err(e) => { a.msg.insert(key.clone(), e); }
            }
        }
        ctx.request_repaint();
    });
}

struct Res { key: String, page: u32, r: Result<cmt::CmtPage, String> }

pub struct CmtPanel {
    pub open: bool,
    key: String, // mã số truyện đang xem
    st: St, busy: bool, err: String,
    keep: HashMap<String, St>,
    shown: HashSet<String>, // bình luận spoil đã bấm xem + cụm trả lời đã bấm "Hiển thị bình luận cũ"
    tx: Sender<Res>, rx: Receiver<Res>,
    draft: String, snd_busy: bool, snd_msg: String, // v0.7.9: khung viết bình luận của truyện
    stx: Sender<(String, Result<(bool, String), String>, String)>, srx: Receiver<(String, Result<(bool, String), String>, String)>,
    ctx: Context,
}

impl CmtPanel {
    pub fn new(ctx: &Context) -> Self {
        let (tx, rx) = unbounded();
        let (stx, srx) = unbounded();
        Self { draft: String::new(), snd_busy: false, snd_msg: String::new(), stx, srx, open: false, key: String::new(), st: St::default(), busy: false, err: String::new(), keep: HashMap::new(), shown: HashSet::new(), tx, rx, ctx: ctx.clone() }
    }

    /// Chuyển sang truyện `id` (mã số): cất bình luận truyện cũ, lấy lại bản nhớ nếu có.
    fn select(&mut self, id: &str) {
        if self.key == id { return; }
        if !self.key.is_empty() {
            if self.keep.len() >= MAX_KEEP { self.keep.clear(); }
            let old = std::mem::take(&mut self.st);
            self.keep.insert(std::mem::take(&mut self.key), old);
        }
        self.key = id.to_string();
        self.st = self.keep.remove(id).unwrap_or(St { items: vec![], more: true, page: 0 });
        self.busy = false; self.err.clear(); self.shown.clear();
    }

    fn request(&mut self) {
        if self.busy { return; }
        self.busy = true;
        self.err.clear();
        let (key, page, tx, ctx) = (self.key.clone(), self.st.page, self.tx.clone(), self.ctx.clone());
        std::thread::spawn(move || {
            let r = std::panic::catch_unwind(|| cmt::comments(&key, "", page)).unwrap_or_else(|_| Err("Lỗi bất ngờ khi tải bình luận".to_string()));
            let _ = tx.send(Res { key, page, r });
            ctx.request_repaint();
        });
    }

    fn send(&mut self) {
        if self.snd_busy || self.key.is_empty() { return; }
        self.snd_busy = true; self.snd_msg.clear();
        let (key, text, tx, ctx) = (self.key.clone(), self.draft.clone(), self.stx.clone(), self.ctx.clone());
        std::thread::spawn(move || {
            let r = std::panic::catch_unwind(|| cmt::send(&key, "", &text)).unwrap_or_else(|_| Err("Lỗi bất ngờ khi gửi bình luận".to_string()));
            let _ = tx.send((key, r, text));
            ctx.request_repaint();
        });
    }

    fn poll(&mut self) {
        while let Ok((key, r, text)) = self.srx.try_recv() {
            self.snd_busy = false;
            match r {
                Ok((true, m)) => { self.snd_msg = if m.is_empty() { "Đã gửi bình luận.".into() } else { m }; if key == self.key { self.draft.clear(); self.st.items.insert(0, Cmt { id: format!("me{}", self.st.items.len()), name: "Bạn".into(), time: "Vừa xong".into(), text: crate::core::nfc::nfc_vi(text.trim()), own: true, ..Default::default() }); } }
                Ok((false, m)) => self.snd_msg = m,
                Err(e) => self.snd_msg = e,
            }
        }
        while let Ok(res) = self.rx.try_recv() {
            if res.key != self.key || res.page != self.st.page { continue; } // kết quả của truyện khác / trang cũ
            self.busy = false;
            match res.r {
                Ok(p) => {
                    let have: HashSet<String> = self.st.items.iter().map(|c| c.id.clone()).collect();
                    let add: Vec<Cmt> = p.items.into_iter().filter(|c| !have.contains(&c.id)).collect();
                    self.st.more = p.more && !add.is_empty();
                    self.st.items.extend(add);
                    self.st.page += 1;
                }
                Err(e) => self.err = e,
            }
        }
    }

    /// Vẽ khung bình luận trong `rect` (mép phải cửa sổ truyện). `id` = mã số truyện (None: chưa tải xong thông tin truyện).
    pub fn ui(&mut self, ui: &mut Ui, pal: &Palette, rect: Rect, id: Option<&str>) {
        if !self.open { return; }
        self.poll();
        let p = ui.painter().clone();
        ui.interact(rect, ui.id().with("cm_cmt_bg"), Sense::click_and_drag()); // chặn chuột xuống cửa sổ truyện phía dưới
        p.rect_filled(rect, CornerRadius { nw: 0, sw: 0, ne: 16, se: 16 }, pal.bg);
        p.line_segment([rect.left_top(), rect.left_bottom()], Stroke::new(1.0_f32, pal.line));
        match id { Some(i) if !i.is_empty() => { self.select(i); if self.st.page == 0 && !self.busy && self.err.is_empty() { self.request(); } } _ => {} }
        let tint = if pal.dark { Color32::from_white_alpha(15) } else { Color32::from_black_alpha(12) };
        let mut more = false;
        let mut retry = false;
        let mut do_send = false;
        let mut close = false;
        let xr = Rect::from_center_size(egui::pos2(rect.right() - 26.0, rect.top() + 24.0), egui::vec2(28.0, 28.0)); // v0.7.11: nút X đóng khung bình luận
        let xresp = ui.interact(xr, ui.id().with("cm_cmt_x"), Sense::click());
        if xresp.hovered() { p.circle_filled(xr.center(), 14.0, if pal.dark { Color32::from_white_alpha(26) } else { Color32::from_black_alpha(20) }); }
        crate::ui::common::icon::paint(&p, crate::ui::common::icon::Icon::Close, Rect::from_center_size(xr.center(), egui::vec2(12.0, 12.0)), pal.text);
        if tip(xresp, "Đóng khung bình luận (phím Esc)").clicked() { close = true; }
        ui.scope_builder(UiBuilder::new().max_rect(rect.shrink(12.0)), |ui| {
            ui.label(RichText::new("Bình luận").font(bold(14.0)).color(pal.text));
            ui.add_space(6.0);
            if id.is_some() { let (b, m) = (self.snd_busy, self.snd_msg.clone()); if compose(ui, pal, &mut self.draft, b, &m) { do_send = true; } ui.add_space(6.0); }
            ScrollArea::vertical().id_salt("cm_cmt_list").auto_shrink([false, false]).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 8.0;
                for c in &self.st.items { one(ui, pal, c, tint, &mut self.shown); }
                let dim = |t: &str| RichText::new(t.to_string()).font(plain(12.5)).color(pal.dim);
                if id.is_none() { ui.label(dim("Đang tải thông tin truyện…")); }
                else if self.busy { ui.label(dim("Đang tải bình luận…")); }
                else if !self.err.is_empty() {
                    ui.label(dim(&self.err));
                    if tip(ui.button("Thử lại"), "Tải lại bình luận").clicked() { retry = true; }
                } else if self.st.items.is_empty() { ui.label(dim("Chưa có bình luận nào.")); }
                else if self.st.more && tip(ui.button("Tải thêm bình luận"), "Tải trang bình luận kế tiếp").clicked() { more = true; }
                ui.add_space(8.0);
            });
        });
        if more || retry { self.request(); }
        if do_send { self.send(); }
        if close { self.open = false; }
    }
}

/// Một bình luận gốc kèm các trả lời của nó (khung gốc, khung con thụt vào 14 px).
pub fn one(ui: &mut Ui, pal: &Palette, c: &Cmt, tint: Color32, shown: &mut HashSet<String>) { one_s(ui, pal, c, tint, shown, 1.0); }

/// v0.8.30: như `one` nhưng chữ nhân với `fs` (Tùy chỉnh: Trình đọc > Bình luận > Cỡ chữ).
pub fn one_s(ui: &mut Ui, pal: &Palette, c: &Cmt, tint: Color32, shown: &mut HashSet<String>, fs: f32) {
    if acts().lock().map_or(false, |a| a.gone.contains(&c.id)) { return; }
    Frame::new().fill(tint).stroke(Stroke::new(1.0_f32, pal.line)).corner_radius(12).inner_margin(Margin::symmetric(12, 10)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        if fs != 1.0 { for (_, f) in ui.style_mut().text_styles.iter_mut() { f.size *= fs; } } // nút / chữ mặc định (Báo cáo, Cảm xúc...) theo cỡ chữ
        body(ui, pal, c, shown, &c.id, 0, fs);
        let n = c.kids.len();
        let hid = if n > 3 { n - 2 } else { 0 }; // nhiều hơn 3 trả lời thì ẩn bớt, giữ 2 mới nhất (như website)
        let open = shown.contains(&format!("o{}", c.id));
        if hid > 0 && !open {
            ui.add_space(4.0);
            if tip(ui.small_button(format!("Hiển thị {hid} bình luận cũ")), "Hiện các trả lời cũ hơn").clicked() { shown.insert(format!("o{}", c.id)); }
        }
        for (i, k) in c.kids.iter().enumerate() {
            if i < hid && !open { continue; }
            if acts().lock().map_or(false, |a| a.gone.contains(&k.id)) { continue; }
            ui.add_space(8.0);
            let w = ui.available_width(); // v0.7.4: bề ngang chốt trước (trong ui.horizontal bề ngang còn lại bị co làm chữ rớt từng chữ)
            ui.horizontal_top(|ui| {
                ui.add_space(14.0);
                Frame::new().fill(tint).stroke(Stroke::new(1.0_f32, pal.line)).corner_radius(10).inner_margin(Margin::symmetric(10, 8)).show(ui, |ui| {
                    ui.set_width((w - 14.0 - 8.0 - 22.0).max(60.0));
                    ui.vertical(|ui| body(ui, pal, k, shown, &c.id, i + 1, fs)); // v0.7.9: khung nằm trong horizontal_top nên thừa hưởng bố cục NGANG (tên, chữ, chip nằm cùng hàng, chip bị bóp thành cột dọc); bọc vertical để xếp dọc: tên -> chữ -> chip cảm xúc ở dưới
                });
            });
        }
    });
}

/// Nội dung một bình luận: dòng tên + nhãn + giờ, chữ (spoil thì ẩn), chip cảm xúc.
fn body(ui: &mut Ui, pal: &Palette, c: &Cmt, shown: &mut HashSet<String>, root: &str, idx: usize, fs: f32) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        ui.add(Label::new(RichText::new(if c.name.is_empty() { "Ẩn danh" } else { c.name.as_str() }).font(bold(12.5 * fs)).color(pal.text)).selectable(false));
        if !c.ch.is_empty() { ui.add(Label::new(RichText::new(format!("Chương {}", c.ch)).font(plain(11.0 * fs)).color(pal.dim)).selectable(false)); }
        if !c.rk.is_empty() { badge(ui, pal, &c.rk, fs); }
        if c.pin { badge(ui, pal, "Ghim", fs); }
        ui.add(Label::new(RichText::new(&c.time).font(plain(11.0 * fs)).color(pal.dim)).selectable(false));
    });
    let key = format!("s{}", c.id);
    if c.spoil && !shown.contains(&key) {
        if tip(ui.small_button("Bình luận tiết lộ nội dung, bấm để xem"), "Bình luận tiết lộ nội dung truyện, bấm để xem").clicked() { shown.insert(key); }
    } else {
        ui.add(Label::new(text_job(&c.text, pal, fs)).wrap().selectable(false)); // v0.8.30: #tên được tag tô xanh như website
    }
    if c.rx.iter().any(|&n| n > 0) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            for (i, n) in c.rx.iter().enumerate() { if *n > 0 { let r = super::react_icon::chip(ui, pal, i, *n); tip(r, &format!("{} người: {}", n, RX_NAMES[i])); } }
        });
    }
    if c.id.is_empty() || c.id.starts_with("me") { return; } // bình luận vừa gửi chưa có mã thật
    let (ck, pk) = (format!("c{}", c.id), format!("p{}", c.id));
    let (msg, my) = acts().lock().map_or((String::new(), None), |a| (a.msg.get(&c.id).cloned().unwrap_or_default(), a.my.get(&c.id).copied()));
    let child = if idx == 0 { String::new() } else { c.id.clone() };
    let ctx = ui.ctx().clone();
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        if shown.contains(&ck) {
            let (q, ok, tp) = if c.own { ("Xóa bình luận này khỏi website?", "Xóa", "Xóa hẳn bình luận của bạn khỏi website") } else { ("Báo cáo bình luận này?", "Báo cáo", "Gửi báo cáo bình luận không lành mạnh cho website") };
            ui.add(Label::new(RichText::new(q).font(plain(11.5 * fs)).color(pal.text)).selectable(false));
            if tip(ui.small_button(ok), tp).clicked() { shown.remove(&ck); fire(&ctx, if c.own { "delete" } else { "report" }, c.id.clone(), root.to_string(), idx, child.clone(), 0); }
            if tip(ui.small_button("Hủy"), "Không làm gì").clicked() { shown.remove(&ck); }
        } else {
            let rb = match my { Some(i) => super::react_icon::button(ui, pal, i.min(4)), None => ui.small_button("Cảm xúc") }; // v0.8.30: đã chọn thì hiện icon cảm xúc, không hiện chữ
            let tp = match my { Some(i) => format!("Bạn đã chọn: {} (bấm để đổi hoặc gỡ)", RX_NAMES[i.min(4)]), None => "Chọn cảm xúc cho bình luận này (bấm lại cùng cảm xúc để gỡ)".to_string() };
            if tip(rb, &tp).clicked() { if shown.contains(&pk) { shown.remove(&pk); } else { shown.insert(pk.clone()); } }
            if c.own { if tip(ui.small_button("Xóa"), "Xóa bình luận của bạn khỏi website").clicked() { shown.insert(ck.clone()); } }
            else if tip(ui.small_button("Báo cáo"), "Báo cáo bình luận không lành mạnh cho website").clicked() { shown.insert(ck.clone()); }
        }
        if !msg.is_empty() { ui.add(Label::new(RichText::new(&msg).font(plain(11.0 * fs)).color(pal.dim)).selectable(false)); }
    });
    if shown.contains(&pk) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            for (i, n) in RX_NAMES.iter().enumerate() {
                if tip(super::react_icon::button(ui, pal, i), &format!("Chọn cảm xúc: {n}")).clicked() { shown.remove(&pk); fire(&ctx, "react", c.id.clone(), root.to_string(), idx, child.clone(), i); }
            }
        });
    }
}

/// v0.8.30: chữ bình luận; đoạn #tên (đánh dấu U+E000..U+E001 ở comic/cmt.rs) tô xanh để phân biệt với nội dung.
fn text_job(t: &str, pal: &Palette, fs: f32) -> egui::text::LayoutJob {
    let blue = if pal.dark { Color32::from_rgb(86, 156, 250) } else { Color32::from_rgb(22, 96, 214) };
    let mut j = egui::text::LayoutJob::default();
    let mut add = |s: &str, col: Color32| { if !s.is_empty() { j.append(s, 0.0, egui::text::TextFormat { font_id: plain(12.5 * fs), color: col, ..Default::default() }); } };
    let mut rest = t;
    while let Some(i) = rest.find('\u{E000}') {
        add(&rest[..i], pal.text);
        let r = &rest[i + '\u{E000}'.len_utf8()..];
        match r.find('\u{E001}') { Some(k) => { add(&r[..k], blue); rest = &r[k + '\u{E001}'.len_utf8()..]; } None => { rest = r; } }
    }
    add(rest, pal.text);
    j
}

fn badge(ui: &mut Ui, pal: &Palette, t: &str, fs: f32) { badge_tip(ui, pal, t, "", fs); }

fn badge_tip(ui: &mut Ui, pal: &Palette, t: &str, tp: &str, fs: f32) {
    let r = Frame::new().stroke(Stroke::new(1.0_f32, pal.line)).corner_radius(9).inner_margin(Margin::symmetric(8, 0)).show(ui, |ui| { ui.add(Label::new(RichText::new(t).font(semi(10.5 * fs)).color(pal.dim)).selectable(false)); });
    if !tp.is_empty() { tip(r.response, tp); }
}

/// v0.7.9: khung viết bình luận (ô nhập 5-500 ký tự + nút Gửi + dòng báo). Trả true khi bấm Gửi.
pub fn compose(ui: &mut Ui, pal: &Palette, text: &mut String, busy: bool, msg: &str) -> bool {
    let mut send = false;
    let r = ui.add(egui::TextEdit::multiline(text).desired_rows(2).desired_width(f32::INFINITY).char_limit(500).hint_text("Viết bình luận (5–500 ký tự)…"));
    if r.has_focus() { let id = r.id; ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("cm_compose_focus"), id)); } // v0.7.10: báo cho app.rs biết đây là ô gõ thật, đừng bỏ tiêu điểm của nó
    tip(r, "Nhập bình luận (5-500 ký tự); cần đăng nhập website, chưa đăng nhập thì app sẽ mở khung đăng nhập");
    ui.horizontal(|ui| {
        if tip(ui.add_enabled(!busy && !text.trim().is_empty(), egui::Button::new("Gửi")), "Gửi bình luận lên website").clicked() { send = true; }
        let t = if busy { "Đang gửi…" } else { msg };
        if !t.is_empty() { ui.add(Label::new(RichText::new(t).font(plain(11.5)).color(pal.dim)).wrap()); }
    });
    send
}
