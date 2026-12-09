//! Thuộc: COMIC > Khám phá. Làm: cửa sổ truyện (bấm thẻ): bìa lớn, tên, trạng thái, chip thể loại, giới thiệu cuộn, lưới chương 3 cột (mới nhất trước), nút Theo dõi (lưu cục bộ) / Đọc từ đầu / Bình luận / Đóng (Esc). Hiện cache đĩa trước rồi làm mới ở nền (quá 10 phút). Không làm: mạng (comic/api.rs), bình luận (bước 3), trình đọc (bước 5), tìm kiếm.
//! Dựng lại từ web/js/comic/cm_app.js (detail) + web/css/comic/cm_app.css (.cma-pop, .cma-pop-l/-r, .cma-tags, .cma-dbox, .cma-act, .cma-chs, .cma-ch): cửa sổ rộng tối đa 900, đệm 14x16, bo 16, khe 12; cột trái 272 (bìa 170%), khe cột 18; chip 11,5 px; hộp giới thiệu tối đa 10,85 em + 22; chương: ô cao 34, khe 6, cột tối thiểu 170.
use super::comments::CmtPanel;
use crate::comic::{api::{self, Detail, Item}, cache, covers::Covers};
use crate::ui::common::{icon::{self, Icon}, text::ellipsize, theme::{bold, fz, plain, semi, Palette}, tooltip::tip};
use crossbeam_channel::{unbounded, Receiver, Sender};
use egui::{load::SizedTexture, pos2, vec2, Align2, Color32, Context, Image, Key, Modifiers, Rect, Response, RichText, ScrollArea, Sense, Stroke, StrokeKind, TextureHandle, Ui, UiBuilder};

const PAD_X: f32 = 16.0;
const PAD_Y: f32 = 14.0;
const GAP: f32 = 12.0;
const COL_GAP: f32 = 18.0;
const LEFT_W: f32 = 272.0;
const BTN_H: f32 = 30.0;
const VW_H: f32 = 26.0; // v0.8.38: khung lượt xem dưới bìa
const CH_W: f32 = 170.0;
const CH_H: f32 = 34.0;
const CH_GAP: f32 = 6.0;
const TAG_H: f32 = 22.0;
const FRESH_SECS: u64 = 600;

struct Res { slug: String, r: Result<Detail, String>, head: bool } // head = phần đầu (thông tin + thể loại + giới thiệu), chương chưa đủ

#[derive(Clone, Copy, PartialEq)]
enum Ic { None, Back, Heart(bool) }

enum Act { Close, Retry, Fav, Cmt, Read, Done }

pub struct DetailWin {
    item: Option<Item>,
    det: Option<Detail>,
    busy: bool,
    pf_at: Option<std::time::Instant>, pf_slug: String, // v0.8.5: lúc mở xong trang truyện -> sau 0,24 giây tải sẵn ảnh chương sắp đọc
    msg: String,
    follows: Vec<Item>,
    short: Vec<Option<String>>, short_w: i32, // tên chương đã cắt "…" (tính một lần mỗi cỡ cột)
    auto: bool, done_menu: bool, pick_done: bool, // v1.1.12: auto = mở là đọc tiếp ngay (Theo dõi trên điện thoại); nút "Đã đọc": bảng chọn / đang chờ chọn chương
    rd: Option<super::reader::ReadReq>, // v0.7.2: chương vừa bấm, app lấy để mở Trình đọc
    cmt: CmtPanel, // v0.6.3: khung bình luận bên phải (nút Bình luận)
    tx: Sender<Res>, rx: Receiver<Res>,
    ctx: Context,
}

impl DetailWin {
    pub fn new(ctx: &Context) -> Self {
        let (tx, rx) = unbounded();
        Self { item: None, det: None, busy: false, pf_at: None, pf_slug: String::new(), msg: String::new(), follows: vec![], short: vec![], short_w: 0, auto: false, done_menu: false, pick_done: false, rd: None, cmt: CmtPanel::new(ctx), tx, rx, ctx: ctx.clone() }
    }

    pub fn is_open(&self) -> bool { self.item.is_some() }
    pub fn close(&mut self) { self.item = None; self.pf_at = None; self.pf_slug.clear(); self.auto = false; self.done_menu = false; self.pick_done = false; }
    /// v1.1.12: mở truyện và đọc tiếp ngay từ chương đang đọc gần nhất (chưa đọc gì thì từ chương đầu).
    pub fn open_resume(&mut self, it: &Item) { self.open(it); self.auto = true; }
    /// Hẹn tải sẵn ảnh chương sắp đọc (mỗi lần mở một truyện chỉ hẹn một lần).
    fn pf_arm(&mut self) { if let Some(it) = &self.item { if self.pf_slug != it.id { self.pf_slug = it.id.clone(); self.pf_at = Some(std::time::Instant::now()); } } }
    pub fn take_read(&mut self) -> Option<super::reader::ReadReq> { self.rd.take() }

    /// Mở cửa sổ cho một truyện: có cache thì hiện ngay (quá 10 phút thì hỏi lại ở nền), chưa có thì tải.
    pub fn open(&mut self, it: &Item) {
        self.follows = cache::follows_load(); // luôn nạp lại: Khám phá và Theo dõi cùng ghi một file
        self.item = Some(it.clone());
        self.pf_slug.clear(); self.pf_at = None;
        self.cmt.open = false;
        self.auto = false; self.done_menu = false; self.pick_done = false;
        self.msg.clear();
        self.short.clear();
        self.short_w = 0;
        match cache::detail_load(&it.id) {
            Some((d, age)) => { self.det = Some(d); self.busy = false; self.pf_arm(); if age > FRESH_SECS { self.request(); } }
            None => { self.det = None; self.request(); }
        }
    }

    fn request(&mut self) {
        let Some(it) = &self.item else { return };
        self.busy = true;
        self.msg.clear();
        crate::comic::prog::DET.begin(2); // v0.8.5: số bước để hiện %
        let (slug, tx, ctx) = (it.id.clone(), self.tx.clone(), self.ctx.clone());
        std::thread::spawn(move || {
            // v0.8.5: tải CHUNG với lần tải sẵn khi rê chuột (không tải hai lần); phần đầu (giới thiệu + thể loại) hiện ngay, chương về sau
            let (t2, c2, s2) = (tx.clone(), ctx.clone(), slug.clone());
            let r = crate::comic::pf::detail_get(&slug, &move |d| { let _ = t2.send(Res { slug: s2.clone(), r: Ok(d), head: true }); c2.request_repaint(); });
            let _ = tx.send(Res { slug, r, head: false });
            ctx.request_repaint();
        });
    }

    fn poll(&mut self) {
        while let Ok(res) = self.rx.try_recv() {
            if self.item.as_ref().map_or(true, |i| i.id != res.slug) { continue; } // kết quả của truyện đã đóng
            if !res.head { self.busy = false; }
            match res.r {
                Ok(mut d) => {
                    if res.head { if let Some(old) = &self.det { if !old.chaps.is_empty() { d.chaps = old.chaps.clone(); } } } // phần đầu chưa có danh sách chương đủ: giữ danh sách đã nhớ
                    self.det = Some(d); // lưu đĩa + RAM đã làm trong pf::detail_get
                    self.msg.clear();
                    self.short.clear();
                    if !res.head { self.pf_arm(); }
                }
                Err(e) => { if self.det.is_none() { self.msg = e; } } // đã có bản nhớ thì giữ, không báo lỗi
            }
        }
    }

    fn is_fav(&self, id: &str) -> bool { self.follows.iter().any(|f| f.id == id) }

    fn toggle_fav(&mut self, it: &Item) {
        if let Some(p) = self.follows.iter().position(|f| f.id == it.id) { self.follows.remove(p); } else { self.follows.insert(0, it.clone()); }
        let v = self.follows.clone();
        let (id, on) = (it.id.clone(), self.is_fav(&it.id));
        std::thread::spawn(move || { cache::follows_save(&v); crate::platform::shell::below_normal(); crate::comic::sync::on_toggle(&id, on); }); // v0.6.18: đẩy lên website ở nền
    }

    /// Vẽ cửa sổ đè lên trang `page` (nền tối 50%, bấm nền không đóng). Gọi sau khi đã vẽ lưới.
    pub fn ui(&mut self, ui: &mut Ui, pal: &Palette, page: Rect, covers: &mut Covers, cu: &crate::core::config::ComicUi) {
        let Some(it) = self.item.clone() else { return };
        self.poll();
        if self.auto {
            if !self.msg.is_empty() { self.auto = false; }
            else if let Some(d) = self.det.as_ref().filter(|d| !d.chaps.is_empty()) {
                self.auto = false;
                let nums: Vec<String> = d.chaps.iter().map(|c| c.num.clone()).collect();
                let idx = crate::comic::cache::pos_load(&it.id).and_then(|(n, _, _)| nums.iter().position(|x| *x == n)).or_else(|| crate::comic::readstate::last_idx(&it.id, &nums)).unwrap_or(0);
                self.rd = Some(super::reader::ReadReq { slug: it.id.clone(), cid: d.id.clone(), title: if d.title.is_empty() { it.title.clone() } else { d.title.clone() }, nums, idx });
            }
        }
        if let Some(t) = self.pf_at { // v0.8.5: tải sẵn danh sách ảnh + 2 ảnh đầu của chương sắp đọc (Kotatsu: sau ~0,24 giây)
            if t.elapsed().as_millis() >= 240 { self.pf_at = None; if let Some(d) = &self.det { crate::comic::pf::chapter_prefetch(&it.id, d); } }
            else { ui.ctx().request_repaint_after(std::time::Duration::from_millis(250)); }
        }
        if crate::input::esc::hit(ui.ctx(), crate::input::esc::Ov::Detail) { ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)); if self.cmt.open { self.cmt.open = false; } else { self.item = None; return; } } // Esc đóng khung bình luận trước, rồi mới đóng cửa sổ truyện (như app cũ)
        let p = ui.painter().clone();
        p.rect_filled(page, 0.0, Color32::from_black_alpha(128));
        ui.interact(page, ui.id().with("cm_det_bg"), Sense::click_and_drag()); // chặn chuột xuống lưới phía dưới

        let f = cu.dfs.clamp(80, 150) as f32 / 100.0; // v0.7.11: cỡ chữ cửa sổ truyện
        let (ch_h, tag_h) = (CH_H * f.max(1.0), TAG_H * f.max(1.0));
        let fav = self.is_fav(&it.id);
        let det = self.det.as_ref();
        let dim = pal.dim;
        let tint = if pal.dark { Color32::from_white_alpha(14) } else { Color32::from_black_alpha(12) };

        // ---- đo cỡ
        let pw = (page.width() - 28.0).min(cu.dw).max(320.0);
        let max_h = (page.height() * cu.dh as f32 / 100.0 - 28.0).max(260.0);
        let narrow = pw < 560.0; // v1.1.5: màn hẹp (điện thoại): đầu = bìa + tên / chip, rồi giới thiệu ngang, rồi hàng nút, rồi chương 1 cột
        let iw = pw - 2.0 * PAD_X;
        let lw = if narrow { (iw * 0.36).min(150.0) } else { LEFT_W };
        let rw = (iw - lw - COL_GAP).max(100.0);
        let avail = max_h - 2.0 * PAD_Y - BTN_H - GAP;
        let url = if it.cover.is_empty() { det.map_or(String::new(), |d| d.cover.clone()) } else { it.cover.clone() };
        let tex = covers.get_big(&url).or_else(|| covers.get(&url)); // v0.7.11: bìa lớn nét; chưa xong thì tạm dùng bìa lưới
        let ar = tex.as_ref().map_or(1.5, |t| { let s = t.size_vec2(); (s.y / s.x.max(1.0)).clamp(1.0, 2.2) }); // v0.7.11: đúng tỉ lệ ảnh thật (trước: cố định 170% nên bị cắt / phóng to)
        let vwh = if it.vw.is_empty() || narrow { 0.0 } else { VW_H + 6.0 };
        let cover_h = (cu.dcv * ar).min(lw * ar).min(if narrow { avail * 0.4 } else { (avail - 8.0 - 2.0 * BTN_H - 6.0 - vwh).max(120.0) });
        let cover_w = cover_h / ar;
        let left_h = if narrow { cover_h } else { cover_h + 8.0 + 2.0 * BTN_H + 6.0 + vwh };

        let title = det.map_or(it.title.clone(), |d| if d.title.is_empty() { it.title.clone() } else { d.title.clone() });
        let tg = p.layout(title, bold(20.0 * f), pal.text, rw);
        let meta = det.map_or(String::new(), |d| cap_first(&[d.status.clone(), if d.author.is_empty() { String::new() } else { format!("Tác giả: {}", d.author) }].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ")));
        let mg = if meta.is_empty() { None } else { Some(p.layout_no_wrap(meta, plain(12.5 * f), dim)) };
        // chip thể loại: tự xuống dòng
        let mut chips: Vec<(Rect, std::sync::Arc<egui::Galley>)> = vec![];
        let (mut cx, mut cy) = (0.0f32, 0.0f32);
        for t in det.map(|d| d.tags.as_slice()).unwrap_or(&[]) {
            let g = p.layout_no_wrap(t.clone(), plain(11.5 * f), dim);
            let w = g.size().x + 22.0;
            if cx > 0.0 && cx + w > rw { cx = 0.0; cy += tag_h + 6.0; }
            chips.push((Rect::from_min_size(pos2(cx, cy), vec2(w, tag_h)), g));
            cx += w + 6.0;
        }
        let tags_h = if chips.is_empty() { 0.0 } else { cy + tag_h };
        // giới thiệu
        let desc = match det { Some(d) if !d.desc.is_empty() => d.desc.clone(), Some(_) => "Chưa có giới thiệu.".to_string(), None => if self.msg.is_empty() { ui.ctx().request_repaint_after(std::time::Duration::from_millis(150)); crate::comic::prog::DET.label() } else { String::new() } };
        let lh = fz(12.5 * f) * 1.55;
        let dw = if narrow { iw } else { rw };
        let dg = p.layout(desc.clone(), plain(12.5 * f), dim, dw - 24.0 - 10.0);
        let desc_h = if desc.is_empty() { 0.0 } else { (dg.rows.len() as f32 * lh + 22.0).min(fz(12.5 * f) * if narrow { 6.2 } else { 10.85 } + 22.0) };
        let msg_h = if self.msg.is_empty() { 0.0 } else { p.layout(self.msg.clone(), plain(12.5 * f), dim, rw).size().y + 8.0 + BTN_H };
        let n = det.map_or(0, |d| d.chaps.len());
        let cols = if narrow { 3 } else { (((dw + CH_GAP) / (CH_W + CH_GAP)).floor() as usize).max(1) }; // v1.1.7: điện thoại = 3 cột
        let rows = (n + cols - 1) / cols;
        let chs_h = if n > 0 { rows as f32 * (ch_h + CH_GAP) } else if det.is_some() { 24.0 } else { 0.0 };
        let top_h = tg.size().y + 8.0 + mg.as_ref().map_or(0.0, |g| g.size().y + 8.0) + if tags_h > 0.0 { tags_h + 8.0 } else { 0.0 } + if desc_h > 0.0 { desc_h + 8.0 } else { 0.0 } + if msg_h > 0.0 { msg_h + 8.0 } else { 0.0 };
        let body_h = if narrow { avail } else { left_h.max(top_h + chs_h).min(avail) };
        let pop = Rect::from_center_size(page.center(), vec2(pw, body_h + BTN_H + GAP + 2.0 * PAD_Y));
        let inner = pop.shrink2(vec2(PAD_X, PAD_Y));
        p.rect_filled(pop, 16.0, pal.bg);
        p.rect_stroke(pop, 16.0, Stroke::new(1.0, pal.line), StrokeKind::Inside);

        let mut act: Option<Act> = None;

        // ---- hàng đầu: nút Đóng bên phải
        let cw_btn = pill_w(&p, "Đóng", true);
        let r = Rect::from_min_size(pos2(inner.right() - cw_btn, inner.top()), vec2(cw_btn, BTN_H));
        if tip(pill(ui, &p, pal, "cm_det_x", r, "Đóng", Ic::Back, false, true), "Đóng cửa sổ (phím Esc)").clicked() { act = Some(Act::Close); }

        let top = inner.top() + BTN_H + GAP;

        // ---- cột trái: bìa + nút
        let cv = Rect::from_min_size(pos2(inner.left(), top), vec2(cover_w, cover_h));
        paint_cover(ui, cv, tex, 12.0, pal);
        if vwh > 0.0 { // khung lượt xem (icon mắt + số) ngay dưới bìa
            let vr = Rect::from_min_size(pos2(cv.left(), cv.bottom() + 6.0), vec2(cover_w, VW_H));
            p.rect_filled(vr, 8.0, tint);
            p.rect_stroke(vr, 8.0, Stroke::new(1.0, pal.line), egui::StrokeKind::Inside);
            super::explore::views_c(&p, vr.left() + 10.0, vr.center().y + 8.0, &it.vw, 1.2, pal.text);
            tip(ui.interact(vr, ui.id().with("cm_det_vw"), Sense::hover()), "Số lượt xem của truyện");
        }
        // ---- cột phải
        let rx = inner.left() + lw + COL_GAP;
        let mut y = top;
        p.galley(pos2(rx, y), tg.clone(), pal.text);
        y += tg.size().y + 8.0;
        if let Some(g) = &mg { p.galley(pos2(rx, y), g.clone(), dim); y += g.size().y + 8.0; }
        for (r, g) in &chips {
            let rr = r.translate(vec2(rx, y));
            p.rect_filled(rr, 11.0, tint);
            p.rect_stroke(rr, 11.0, Stroke::new(1.0, pal.line), StrokeKind::Inside);
            p.galley(pos2(rr.left() + 11.0, rr.center().y - g.size().y / 2.0), g.clone(), dim);
        }
        if tags_h > 0.0 { y += tags_h + 8.0; }
        let dx = if narrow { inner.left() } else { rx };
        if narrow { y = y.max(top + cover_h + 8.0); }
        if desc_h > 0.0 {
            let b = Rect::from_min_size(pos2(dx, y), vec2(dw, desc_h));
            p.rect_filled(b, 12.0, tint);
            p.rect_stroke(b, 12.0, Stroke::new(1.0, pal.line), StrokeKind::Inside);
            ui.scope_builder(UiBuilder::new().max_rect(b.shrink2(vec2(12.0, 10.0))), |ui| {
                ScrollArea::vertical().id_salt("cm_det_desc").auto_shrink([false, false]).show(ui, |ui| {
                    ui.add(egui::Label::new(RichText::new(desc.clone()).font(plain(12.5 * f)).color(dim).line_height(Some(lh))).selectable(false));
                });
            });
            y += desc_h + 8.0;
        }
        if msg_h > 0.0 {
            let g = p.layout(self.msg.clone(), plain(12.5 * f), dim, dw);
            let h = g.size().y;
            p.galley(pos2(dx, y), g, dim);
            let r = Rect::from_min_size(pos2(dx, y + h + 8.0), vec2(pill_w(&p, "Thử lại", false), BTN_H));
            if tip(pill(ui, &p, pal, "cm_det_retry", r, "Thử lại", Ic::None, false, true), "Tải lại thông tin truyện").clicked() { act = Some(Act::Retry); }
            y += msg_h + 8.0;
        }
        let bw_of = |b: &(&str, &str, Ic, bool, bool)| if b.0 == "vw" { p.layout_no_wrap(b.1.to_string(), plain(12.0), Color32::WHITE).size().x + 42.0 } else { pill_w(&p, b.1, b.2 != Ic::None) };
        let mut btns: Vec<(&str, &str, Ic, bool, bool)> = vec![("fav", if fav { "Đang theo dõi" } else { "Theo dõi" }, Ic::Heart(fav), fav, true)];
        if n > 0 { btns.push(("read", "Đọc từ đầu", Ic::None, false, true)); btns.push(("done", if self.pick_done { "Chọn chương…" } else { "Đã đọc" }, Ic::None, self.pick_done || self.done_menu, true)); }
        btns.push(("cmt", "Bình luận", Ic::None, self.cmt.open, true));
        let mut done_r: Option<Rect> = None;
        let (bx, mut by, bw) = if narrow { (inner.left(), y, iw) } else { (inner.left(), cv.bottom() + 8.0 + vwh, lw) };
        if narrow && !it.vw.is_empty() { btns.insert(0, ("vw", it.vw.as_str(), Ic::None, false, false)); }
        let mut i = 0;
        while i < btns.len() { // xếp hàng kiểu flex-wrap: các nút chia đều chỗ thừa
            let (mut j, mut used) = (i, 0.0f32);
            while j < btns.len() { let w = bw_of(&btns[j]); if j > i && used + CH_GAP + w > bw { break; } used += if j > i { CH_GAP } else { 0.0 } + w; j += 1; }
            let extra = (bw - used).max(0.0) / (j - i) as f32;
            let mut x = bx;
            for b in &btns[i..j] {
                let w = (bw_of(b) + extra).min(bw);
                let r = Rect::from_min_size(pos2(x, by), vec2(w, BTN_H));
                if b.0 == "done" { done_r = Some(r); }
                if b.0 == "vw" { p.rect_stroke(r, BTN_H / 2.0, Stroke::new(1.0, pal.line), StrokeKind::Inside); super::explore::views_c(&p, r.left() + 14.0, r.center().y + 6.0, &it.vw, 1.15, pal.text); tip(ui.interact(r, ui.id().with("cm_det_vw"), Sense::hover()), "Số lượt xem của truyện"); x += w + CH_GAP; continue; }
                let tipt = match b.0 {
                    "fav" => if fav { "Bỏ khỏi thư viện theo dõi" } else { "Thêm vào thư viện theo dõi (lưu trên máy này)" },
                    "read" => "Đọc từ chương đầu tiên (trong Trình đọc bấm F để toàn màn hình)",
                    "done" => if self.pick_done { "Bấm một chương trong danh sách: các chương từ đầu đến chương đó được đánh dấu đã đọc (bấm nút này để hủy)" } else { "Đánh dấu đã đọc: chọn đến chương mới nhất hoặc đến một chương tự chọn" },
                    _ => if self.cmt.open { "Đóng khung bình luận (phím Esc)" } else { "Mở khung bình luận của truyện ở bên phải" },
                };
                if tip(pill(ui, &p, pal, &format!("cm_det_{}", b.0), r, b.1, b.2, b.3, b.4), tipt).clicked() { if b.0 == "fav" { act = Some(Act::Fav); } else if b.0 == "cmt" { act = Some(Act::Cmt); } else if b.0 == "read" { act = Some(Act::Read); } else if b.0 == "done" { act = Some(Act::Done); } }
                x += w + CH_GAP;
            }
            by += BTN_H + CH_GAP;
            i = j;
        }
        if narrow { y = by + 2.0; }
        if self.done_menu { // v1.1.12: bảng chọn của nút "Đã đọc"
            if let (Some(r), Some(d)) = (done_r, det) {
                let mut pickc: u8 = 0;
                egui::Area::new(egui::Id::new("cm_done_menu")).order(egui::Order::Foreground).fixed_pos(pos2(r.left(), r.bottom() + 4.0)).show(ui.ctx(), |ui| {
                    egui::Frame::popup(ui.style()).show(ui, |ui| {
                        if tip(ui.button("Đã đọc đến chương mới nhất"), "Đánh dấu đã đọc mọi chương, từ chương đầu đến chương mới nhất hiện có").clicked() { pickc = 1; }
                        if tip(ui.button("Đã đọc đến chương chọn..."), "Rồi bấm một chương trong danh sách: các chương từ đầu đến chương đó được đánh dấu đã đọc").clicked() { pickc = 2; }
                    });
                });
                if pickc == 1 { self.done_menu = false; mark_done(&it.id, d.chaps.iter().map(|c| c.num.clone()).collect()); }
                if pickc == 2 { self.done_menu = false; self.pick_done = true; }
            }
        }

        // khung bình luận (mép phải cửa sổ, rộng tối đa 400): con trỏ ở trong đó thì lưới chương bên dưới không ăn lăn chuột
        let cmt_rect = Rect::from_min_max(pos2(pop.right() - 400.0_f32.min(pop.width() * 0.92), pop.top()), pop.max);
        let sd = if self.cmt.open && ui.input(|i| i.pointer.hover_pos()).map_or(false, |q| cmt_rect.contains(q)) { Some(ui.input_mut(|i| std::mem::take(&mut i.smooth_scroll_delta))) } else { None };
        // ---- lưới chương (mới nhất trước), ảo hóa theo hàng
        let area = Rect::from_min_max(pos2(dx, y), pos2(dx + dw, inner.bottom()));
        if let Some(d) = det {
            if n == 0 { p.text(pos2(dx, area.top() + 4.0), Align2::LEFT_TOP, "Chưa có chương nào.", plain(12.5 * f), dim); }
            else if area.height() > 20.0 {
                let cw = ((dw - CH_GAP * (cols - 1) as f32) / cols as f32).max(60.0);
                let wi = cw.round() as i32;
                if wi != self.short_w || self.short.len() != n { self.short = vec![None; n]; self.short_w = wi; }
                let short = &mut self.short;
                let chaps = &d.chaps;
                let mut pick: Option<usize> = None;
                let pickm = self.pick_done;
                ui.scope_builder(UiBuilder::new().max_rect(area), |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ScrollArea::vertical().id_salt("cm_det_chs").auto_shrink([false, false]).show_rows(ui, ch_h + CH_GAP, rows, |ui, range| {
                        for r in range {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = CH_GAP;
                                for c in 0..cols {
                                    let k = r * cols + c;
                                    if k >= n { break; }
                                    let ch = &chaps[n - 1 - k];
                                    let (cell, resp) = ui.allocate_exact_size(vec2(cw, ch_h + CH_GAP), Sense::click());
                                    if !ui.is_rect_visible(cell) { continue; }
                                    let rc = Rect::from_min_size(cell.min, vec2(cw, ch_h));
                                    let name = format!("Chương {}{}", if ch.num.is_empty() { "?" } else { &ch.num }, if ch.title.is_empty() || narrow { String::new() } else { format!(" — {}", ch.title) });
                                    let pp = ui.painter();
                                    let st = crate::comic::readstate::state(&it.id, &ch.num); // v0.7.12: 1 đã đọc (mờ, không viền), 2 chưa đọc (đậm, vạch màu nhấn)
                                    if st != 1 { pp.rect_filled(rc, 10.0, tint); }
                                    pp.rect_stroke(rc, 10.0, Stroke::new(1.0, if resp.hovered() || st == 2 { pal.accent } else if st == 1 { Color32::TRANSPARENT } else { pal.line }), StrokeKind::Inside);
                                    if st == 2 { pp.rect_filled(Rect::from_min_size(rc.min, vec2(3.0, rc.height())), egui::CornerRadius { nw: 10, sw: 10, ne: 0, se: 0 }, pal.accent); }
                                    let (tc, dc) = if st == 1 { (pal.text.gamma_multiply(0.4), dim.gamma_multiply(0.4)) } else { (pal.text, dim) };
                                    let dw = if ch.date.is_empty() || narrow { 0.0 } else { pp.layout_no_wrap(ch.date.clone(), plain(11.0 * f), dim).size().x + 10.0 };
                                    if short[k].is_none() { short[k] = Some(ellipsize(pp, &name, &plain(12.5 * f), cw - 24.0 - dw)); }
                                    pp.text(pos2(rc.left() + 12.0, rc.center().y), Align2::LEFT_CENTER, short[k].as_deref().unwrap_or(""), if st == 2 { bold(12.5 * f) } else { plain(12.5 * f) }, tc);
                                    if !ch.date.is_empty() && !narrow { pp.text(pos2(rc.right() - 12.0, rc.center().y), Align2::RIGHT_CENTER, &ch.date, plain(11.0 * f), dc); }
                                    if resp.clicked() { pick = Some(n - 1 - k); }
                                    if resp.hovered() { tip(resp, &if pickm { format!("Đánh dấu đã đọc đến {name}") } else { format!("Đọc {name}") }); }
                                }
                            });
                        }
                    });
                });
                if let Some(k) = pick { if let Some(d) = det {
                    if self.pick_done { // v1.1.12: nút "Đã đọc" > chọn chương: đánh dấu đã đọc từ đầu đến chương này
                        self.pick_done = false;
                        let nums: Vec<String> = d.chaps.iter().take(k + 1).map(|c| c.num.clone()).collect();
                        mark_done(&it.id, nums);
                    } else {
                        self.rd = Some(super::reader::ReadReq { slug: it.id.clone(), cid: d.id.clone(), title: if d.title.is_empty() { it.title.clone() } else { d.title.clone() }, nums: d.chaps.iter().map(|c| c.num.clone()).collect(), idx: k });
                    }
                } }
            }
        }

        if let Some(d) = sd { ui.input_mut(|i| i.smooth_scroll_delta = d); }
        self.cmt.ui(ui, pal, cmt_rect, det.map(|d| d.id.as_str()));
        match act {
            Some(Act::Cmt) => self.cmt.open = !self.cmt.open,
            Some(Act::Done) => { if self.pick_done { self.pick_done = false; } else { self.done_menu = !self.done_menu; } }
            Some(Act::Read) => { if let Some(d) = det { self.rd = Some(super::reader::ReadReq { slug: it.id.clone(), cid: d.id.clone(), title: if d.title.is_empty() { it.title.clone() } else { d.title.clone() }, nums: d.chaps.iter().map(|c| c.num.clone()).collect(), idx: 0 }); } }
            Some(Act::Close) => self.item = None,
            Some(Act::Retry) => self.request(),
            Some(Act::Fav) => self.toggle_fav(&it),
            None => {}
        }
    }
}

/// v1.1.12: đánh dấu đã đọc các chương `nums` (nhỏ -> lớn): nhớ ngay trong app (chấm đỏ -> xám, đồng bộ sang máy kia) và báo website chương cuối.
fn mark_done(slug: &str, nums: Vec<String>) {
    let Some(last) = nums.last().cloned() else { return };
    crate::comic::readstate::mark_many(slug, &nums);
    let slug = slug.to_string();
    std::thread::spawn(move || { crate::platform::shell::below_normal(); let _ = std::panic::catch_unwind(|| crate::comic::api::track(&slug, &last)); });
}

/// Viết hoa chữ cái đầu mỗi từ (css text-transform: capitalize của .cma-meta).
fn cap_first(s: &str) -> String {
    s.split(' ').map(|w| { let mut c = w.chars(); match c.next() { Some(f) => f.to_uppercase().collect::<String>() + c.as_str(), None => String::new() } }).collect::<Vec<_>>().join(" ")
}

fn pill_w(p: &egui::Painter, label: &str, icon: bool) -> f32 {
    p.layout_no_wrap(label.to_string(), semi(12.0), Color32::WHITE).size().x + if icon { 24.0 } else { 0.0 } + 24.0
}

/// Nút viên thuốc của app cũ (.pill): viền mảnh (ghost) hoặc đặc màu chữ (đang bật); `enabled` = false thì mờ, không bấm được.
fn pill(ui: &mut Ui, p: &egui::Painter, pal: &Palette, id: &str, r: Rect, label: &str, ic: Ic, filled: bool, enabled: bool) -> Response {
    let resp = ui.interact(r, ui.id().with(id), if enabled { Sense::click() } else { Sense::hover() });
    let hot = resp.hovered() && enabled;
    let rad = r.height() / 2.0;
    let (bg, mut fg) = if filled { (pal.text, pal.bg) } else { (if hot { if pal.dark { Color32::from_white_alpha(26) } else { Color32::from_black_alpha(20) } } else { Color32::TRANSPARENT }, pal.text) };
    if !enabled { fg = fg.gamma_multiply(0.5); }
    p.rect_filled(r, rad, bg);
    if !filled { p.rect_stroke(r, rad, Stroke::new(1.0, if enabled { pal.line } else { pal.line.gamma_multiply(0.6) }), StrokeKind::Inside); }
    let g = p.layout_no_wrap(label.to_string(), semi(12.0), fg);
    let iw = if ic == Ic::None { 0.0 } else { 24.0 };
    let x0 = r.center().x - (iw + g.size().x) / 2.0;
    let ir = Rect::from_center_size(pos2(x0 + 8.0, r.center().y), vec2(16.0, 16.0));
    match ic {
        Ic::Back => icon::paint(p, Icon::Back, ir, fg),
        Ic::Heart(on) => icon::draw_heart(p, ir.center(), 11.0, on, fg),
        Ic::None => {}
    }
    p.galley(pos2(x0 + iw, r.center().y - g.size().y / 2.0), g, fg);
    resp
}

/// Bìa phủ kín ô (object-fit: cover), bo góc; chưa có ảnh thì ô xám mờ.
fn paint_cover(ui: &Ui, rect: Rect, tex: Option<TextureHandle>, radius: f32, pal: &Palette) {
    let p = ui.painter();
    p.rect_filled(rect, radius, Color32::from_black_alpha(56));
    match &tex {
        Some(t) => {
            let ts = t.size_vec2();
            let (a, ra) = (ts.x / ts.y.max(1.0), rect.width() / rect.height().max(1.0));
            let uv = if a > ra { let m = (1.0 - ra / a) / 2.0; Rect::from_min_max(pos2(m, 0.0), pos2(1.0 - m, 1.0)) } else { let m = (1.0 - a / ra) / 2.0; Rect::from_min_max(pos2(0.0, m), pos2(1.0, 1.0 - m)) };
            Image::new(SizedTexture::new(t.id(), ts)).uv(uv).fit_to_exact_size(rect.size()).corner_radius(radius).paint_at(ui, rect);
        }
        None => { p.rect_filled(rect, radius, Color32::from_white_alpha(18)); }
    }
    p.rect_stroke(rect, radius, Stroke::new(1.0, pal.line.gamma_multiply(0.7)), StrokeKind::Inside);
}
