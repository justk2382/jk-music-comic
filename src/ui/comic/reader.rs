//! Thuộc: COMIC > Trình đọc. Làm: đọc chương cuộn dọc TRONG khung trang (thanh phát vẫn còn), ĐỌC LIÊN TỤC (kéo gần cuối thì tự tải chương sau nối tiếp), hai nút tròn mép trái / phải đổi chương, chấm tròn góc phải: rê vào hiện bảng chọn chương, ảnh tải nền + thu nhỏ + LRU có trần (B3), nền Mica / Sáng / Tối, báo website đã đọc khi chương thành chương đang đọc. PHÍM F = toàn màn hình cả app (QUY_TAC B14); Esc: thoát toàn màn hình trước rồi đóng.
//! Dựng lại từ web/js/comic/cm_app.js (rd, tuneApply, ngăn chương) + modules/comic/cm_gtt.py (pages, img, track). Không làm: bình luận theo chương (chưa làm), lưu ảnh trang ra đĩa, miniplayer trong trang đọc (người dùng bỏ).
use crate::comic::{api, cmt::{self, Cmt}};
use crate::core::{config::ComicUi, defaults};
use crate::ui::common::{theme::{plain, Palette}, tooltip::tip};
use crossbeam_channel::{unbounded, Receiver, Sender};
use egui::{pos2, vec2, Align2, Color32, ColorImage, Context, Key, Modifiers, Order, Rect, ScrollArea, Sense, Stroke, TextureHandle, TextureOptions, UiBuilder};
use lru::LruCache;
use std::{collections::HashSet, num::NonZeroUsize};

/// Yêu cầu đọc từ cửa sổ truyện: mã truyện, mã số truyện, tên, danh sách số chương (nhỏ -> lớn) và chương cần mở.
#[derive(Clone)]
pub struct ReadReq { pub slug: String, pub cid: String, pub title: String, pub nums: Vec<String>, pub idx: usize }

const HEAD: f32 = 38.0; // dòng "Chương N" đầu mỗi chương
const EST: f32 = 1.45; // tỉ lệ cao / rộng tạm của trang chưa tải
const KEY: usize = 10000;

enum Msg { Sent(u64, usize, Result<(bool, String), String>, String), Cmt(u64, usize, Result<cmt::CmtPage, String>), Pages(u64, usize, Result<Vec<String>, String>), Img(u64, usize, Option<ColorImage>) }

struct Seg { idx: usize, urls: Vec<String>, asp: Vec<f32>, err: String, cm: Vec<Cmt>, cm_more: bool, cm_page: u32, cm_busy: bool, cm_err: String, cm_h: f32, cm_req: bool, snd_busy: bool, snd_msg: String } // cm_*: bình luận riêng của chương (app cũ cm_cmt.js: khung dưới mỗi chương)

pub struct Reader {
    req: Option<ReadReq>,
    segs: Vec<Seg>,
    tex: LruCache<usize, TextureHandle>,
    inflight: HashSet<usize>,
    seq: u64,
    cur: usize, // chương đang đọc (chỉ số trong nums)
    list_open: bool,
    list_tog: bool, // v1.1.9: Android: chạm chấm tròn mở / đóng danh sách chương
    shown: std::collections::HashSet<String>, // bình luận spoil đã mở / cụm trả lời đã bung
    fs: bool, // F: toàn màn hình cả desktop
    pub fs_req: Option<bool>, // app lấy để đổi toàn màn hình cửa sổ
    goto_top: bool,
    drafts: std::collections::HashMap<usize, String>, // v0.7.9: chữ đang viết dở của từng chương
    pend: Option<(usize, f32)>, // v0.7.8: vị trí cũ cần cuộn về (trang, phần trang) khi ảnh các trang trên đã có kích thước
    top: Option<(usize, usize, f32)>, // vị trí đầu khung nhìn hiện tại (chương, trang, phần trang)
    saved: Option<(usize, usize, f32)>, last_save: std::time::Instant,
    tx: Sender<Msg>, rx: Receiver<Msg>,
    ctx: Context,
}

impl Reader {
    pub fn new(ctx: &Context) -> Self {
        let (tx, rx) = unbounded();
        let cap = NonZeroUsize::new(defaults::COMIC_PAGE_CAP).unwrap_or(NonZeroUsize::MIN);
        Self { req: None, segs: vec![], tex: LruCache::new(cap), inflight: HashSet::new(), seq: 0, cur: 0, list_open: false, list_tog: false, shown: Default::default(), fs: false, fs_req: None, goto_top: false, drafts: Default::default(), pend: None, top: None, saved: None, last_save: std::time::Instant::now(), tx, rx, ctx: ctx.clone() }
    }

    pub fn is_open(&self) -> bool { self.req.is_some() }

    pub fn open(&mut self, r: ReadReq) {
        let i = r.idx;
        let p = api_pos(&r, i);
        self.req = Some(r); self.start(i); self.pend = p; // mở lại đúng chương đọc dở thì cuộn về chỗ cũ
    }

    /// Ghi vị trí đọc hiện tại ra đĩa (luồng nền).
    fn save_pos(&self) {
        let (Some(r), Some((si, p, f))) = (&self.req, self.top) else { return };
        let Some(num) = r.nums.get(si).cloned() else { return };
        let slug = r.slug.clone();
        std::thread::spawn(move || crate::comic::cache::pos_save(&slug, &num, p, f));
    }

    pub fn close(&mut self) {
        self.save_pos();
        self.seq += 1; self.req = None; self.segs.clear(); self.tex.clear(); self.inflight.clear(); self.list_open = false; self.list_tog = false;
        if self.fs { self.fs = false; self.fs_req = Some(false); } // thoát Trình đọc thì cửa sổ về như cũ
    }

    /// Nhảy tới chương `idx`: bỏ các chương đã nối, nạp lại từ đầu chương đó.
    fn start(&mut self, idx: usize) {
        self.seq += 1;
        self.segs.clear(); self.tex.clear(); self.inflight.clear(); self.goto_top = true; self.pend = None; self.top = None; self.saved = None;
        self.cur = idx;
        self.push_seg(idx);
        self.track(idx);
    }

    fn push_seg(&mut self, idx: usize) {
        let Some(r) = &self.req else { return };
        let Some(num) = r.nums.get(idx).cloned() else { return };
        self.segs.push(Seg { idx, urls: vec![], asp: vec![], err: String::new(), cm: vec![], cm_more: true, cm_page: 0, cm_busy: false, cm_err: String::new(), cm_h: 90.0, cm_req: false, snd_busy: false, snd_msg: String::new() });
        let (slug, cid, seq, tx, ctx) = (r.slug.clone(), r.cid.clone(), self.seq, self.tx.clone(), self.ctx.clone());
        std::thread::spawn(move || {
            crate::platform::shell::below_normal();
            let res = std::panic::catch_unwind(|| api::pages(&slug, &cid, &num)).unwrap_or_else(|_| Err("Lỗi bất ngờ khi tải chương".to_string()));
            let _ = tx.send(Msg::Pages(seq, idx, res));
            ctx.request_repaint();
        });
    }

    /// Báo website đã đọc chương `idx` (nền, lỗi bỏ qua).
    fn track(&self, idx: usize) {
        let Some(r) = &self.req else { return };
        let Some(num) = r.nums.get(idx).cloned() else { return };
        let slug = r.slug.clone();
        crate::comic::readstate::mark(&slug, &num); // v0.7.12: đổi chấm đỏ -> xám / chương đã đọc NGAY, không chờ mạng
        std::thread::spawn(move || {
            crate::platform::shell::below_normal();
            let m = match std::panic::catch_unwind(|| api::track(&slug, &num)) { Ok(Ok(b)) => format!("{slug} {num}: {}", b.chars().take(160).collect::<String>()), Ok(Err(e)) => format!("{slug} {num}: LOI {e}"), Err(_) => format!("{slug} {num}: lỗi bất ngờ") };
            crate::comic::sync::log("track", &m); // v0.7.12: xem data/comic_cache/sync_debug.json để biết website có nhận báo đã đọc không
        });
    }

    /// v0.7.9: gửi bình luận đang viết của chương `idx` (nền).
    fn send_cmt(&mut self, idx: usize) {
        let Some(r) = &self.req else { return };
        let Some(num) = r.nums.get(idx).cloned() else { return };
        let text = self.drafts.get(&idx).cloned().unwrap_or_default();
        let Some(sg) = self.segs.iter_mut().find(|g| g.idx == idx) else { return };
        if sg.snd_busy { return; }
        sg.snd_busy = true; sg.snd_msg.clear();
        let (cid, seq, tx, ctx) = (r.cid.clone(), self.seq, self.tx.clone(), self.ctx.clone());
        std::thread::spawn(move || {
            crate::platform::shell::below_normal();
            let res = std::panic::catch_unwind(|| cmt::send(&cid, &num, &text)).unwrap_or_else(|_| Err("Lỗi bất ngờ khi gửi bình luận".to_string()));
            let _ = tx.send(Msg::Sent(seq, idx, res, text));
            ctx.request_repaint();
        });
    }

    /// Xin trang bình luận kế tiếp của chương `idx` (nền).
    fn cmt_req(&mut self, idx: usize) {
        let Some(r) = &self.req else { return };
        let Some(num) = r.nums.get(idx).cloned() else { return };
        let Some(sg) = self.segs.iter_mut().find(|g| g.idx == idx) else { return };
        if sg.cm_busy { return; }
        sg.cm_busy = true; sg.cm_err.clear();
        let (cid, page, seq, tx, ctx) = (r.cid.clone(), sg.cm_page, self.seq, self.tx.clone(), self.ctx.clone());
        std::thread::spawn(move || {
            crate::platform::shell::below_normal();
            let res = std::panic::catch_unwind(|| cmt::comments(&cid, &num, page)).unwrap_or_else(|_| Err("Lỗi bất ngờ khi tải bình luận".to_string()));
            let _ = tx.send(Msg::Cmt(seq, idx, res));
            ctx.request_repaint();
        });
    }

    fn want(&mut self, key: usize) {
        if self.tex.contains(&key) || self.inflight.contains(&key) || self.inflight.len() >= 4 { return; }
        let Some(u) = self.segs.iter().find(|s| s.idx == key / KEY).and_then(|s| s.urls.get(key % KEY)).cloned() else { return };
        self.inflight.insert(key);
        let (seq, tx, ctx) = (self.seq, self.tx.clone(), self.ctx.clone());
        std::thread::spawn(move || {
            crate::platform::shell::below_normal();
            let im = std::panic::catch_unwind(|| decode(&u)).ok().flatten();
            let _ = tx.send(Msg::Img(seq, key, im));
            ctx.request_repaint();
        });
    }

    fn poll(&mut self, ctx: &Context) {
        for _ in 0..3 {
            let Ok(m) = self.rx.try_recv() else { break };
            match m {
                Msg::Sent(s, idx, r, text) if s == self.seq => {
                    let mut ok = false;
                    if let Some(sg) = self.segs.iter_mut().find(|g| g.idx == idx) {
                        sg.snd_busy = false;
                        match r {
                            Ok((true, m)) => { ok = true; sg.snd_msg = if m.is_empty() { "Đã gửi bình luận.".into() } else { m }; sg.cm.insert(0, Cmt { id: format!("me{}", sg.cm.len()), name: "Bạn".into(), ch: self.req.as_ref().and_then(|q| q.nums.get(idx).cloned()).unwrap_or_default(), time: "Vừa xong".into(), text: crate::core::nfc::nfc_vi(text.trim()), own: true, ..Default::default() }); }
                            Ok((false, m)) => sg.snd_msg = m,
                            Err(e) => sg.snd_msg = e,
                        }
                    }
                    if ok { self.drafts.remove(&idx); }
                }
                Msg::Cmt(s, idx, r) if s == self.seq => { if let Some(sg) = self.segs.iter_mut().find(|g| g.idx == idx) { sg.cm_busy = false; match r {
                    Ok(p) => { let have: HashSet<String> = sg.cm.iter().map(|c| c.id.clone()).collect(); let add: Vec<Cmt> = p.items.into_iter().filter(|c| !have.contains(&c.id)).collect(); sg.cm_more = p.more && !add.is_empty(); sg.cm.extend(add); sg.cm_page += 1; }
                    Err(e) => sg.cm_err = e } } }
                Msg::Pages(s, idx, r) if s == self.seq => { if let Some(sg) = self.segs.iter_mut().find(|g| g.idx == idx) { match r { Ok(v) => { sg.asp = vec![0.0; v.len()]; sg.urls = v; } Err(e) => sg.err = e } } }
                Msg::Img(s, key, im) if s == self.seq => {
                    self.inflight.remove(&key);
                    let a = self.segs.iter_mut().find(|g| g.idx == key / KEY).and_then(|g| g.asp.get_mut(key % KEY));
                    match im {
                        Some(im) => { if let Some(a) = a { *a = im.size[1] as f32 / im.size[0].max(1) as f32; } self.tex.put(key, ctx.load_texture("comic_page", im, TextureOptions::LINEAR)); }
                        None => { if let Some(a) = a { if *a == 0.0 { *a = 0.5; } } } // ảnh lỗi: chừa chỗ nhỏ, không xin lại liên tục
                    }
                }
                _ => {}
            }
        }
        if !self.rx.is_empty() { ctx.request_repaint(); }
    }

    fn step(&mut self, d: i32) {
        let Some(r) = &self.req else { return };
        let n = self.cur as i32 + d;
        if n < 0 || n as usize >= r.nums.len() { return; }
        self.start(n as usize);
    }

    /// Vẽ Trình đọc trong khung trang `rect` (thanh tab và thanh phát vẫn còn).
    pub fn ui(&mut self, ctx: &Context, pal: &Palette, cu: &ComicUi, rect: Rect) {
        let Some(r) = self.req.clone() else { return };
        self.poll(ctx);
        if crate::input::esc::hit(ctx, crate::input::esc::Ov::Reader) {
            ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
            if self.fs { self.fs = false; self.fs_req = Some(false); } else { self.close(); return; }
        }
        let typing = ctx.wants_keyboard_input();
        if !typing && ctx.input(|i| i.key_pressed(crate::input::keymap::READER_FULL_KEY) && !i.modifiers.any()) { self.fs = !self.fs; self.fs_req = Some(self.fs); }
        if !typing && ctx.input(|i| i.key_pressed(Key::Backspace) && !i.modifiers.any()) { self.close(); return; }
        if !typing {
            if ctx.input(|i| i.key_pressed(Key::ArrowRight)) { self.step(1); }
            if ctx.input(|i| i.key_pressed(Key::ArrowLeft)) { self.step(-1); }
            let dy = ctx.input(|i| if i.key_pressed(Key::ArrowDown) { -90.0 } else if i.key_pressed(Key::ArrowUp) { 90.0 } else { 0.0 });
            if dy != 0.0 { ctx.input_mut(|i| i.smooth_scroll_delta.y += dy); }
        }
        let k = cu.rs.clamp(20, 400) as f32 / 100.0; // Cài đặt > COMIC > Trình đọc: tốc độ cuộn
        if (k - 1.0).abs() > 0.01 { ctx.input_mut(|i| i.smooth_scroll_delta.y *= k); }
        let full = self.fs; // F: toàn màn hình desktop, phủ kín cả cửa sổ
        let rect = if full || !rect.is_positive() { ctx.content_rect() } else { Rect::from_min_max(rect.min - vec2(7.0, 5.0), rect.max + vec2(7.0, 8.0)).intersect(ctx.content_rect()) }; // chế độ thường: phủ KÍN khung (lấp luôn khe viền quanh khung trang), vẫn chừa thanh tab + thanh phát
        let dark = match cu.rbg { 1 => false, 2 => true, _ => pal.dark };
        let bg = match cu.rbg { 1 => Color32::from_rgb(246, 246, 248), 2 => Color32::from_rgb(18, 18, 20), _ => if full { if pal.dark { Color32::from_rgb(30, 30, 34) } else { Color32::from_rgb(232, 234, 240) } } else { crate::ui::common::theme::frame_fill(pal) } }; // phủ kín thì nền đặc (không lộ thanh tab phía sau)
        let txt = if dark { Color32::from_gray(220) } else { Color32::from_gray(50) };
        let dim = if dark { Color32::from_gray(150) } else { Color32::from_gray(120) };
        let pw = (rect.width() * (if full { cu.rwf } else { cu.rw }).clamp(30, 100) as f32 / 100.0).max(200.0); // v0.7.10: toàn màn hình (F) và đọc thường mỗi kiểu một độ rộng
        let pw = if cfg!(target_os = "android") { rect.width() } else { pw }; // v1.1.9: điện thoại: trang truyện khít bề ngang màn hình như trên web
        let gap = cu.rg as f32;
        let tint = Color32::from_gray((cu.rb.clamp(30, 100) as f32 * 2.55) as u8);
        let x0 = rect.center().x - pw / 2.0;
        let n_ch = r.nums.len();
        let (mut leave, mut jump, mut open_out) = (false, None::<usize>, false);
        let (cur0, list_was) = (self.cur, self.list_open);
        let (tog0, mut tog_new) = (self.list_tog, self.list_tog);
        let (mut bottom, mut mid) = (0.0f32, self.cur);
        let mut at_top = false; // v1.1.12: đang ở đầu chương (để đè giữ 1,5 giây = tải lại hình)
        let mut want: Vec<usize> = vec![];
        let sh: Vec<f32> = self.segs.iter().map(|g| HEAD + if g.urls.is_empty() { 110.0 } else { g.asp.iter().map(|a| pw * if *a > 0.0 { *a } else { EST } + gap).sum::<f32>() + g.cm_h + 24.0 }).collect();
        let total: f32 = sh.iter().sum::<f32>() + 140.0;
        let goto = std::mem::take(&mut self.goto_top);
        let mut off_to: Option<f32> = if goto { Some(0.0) } else { None };
        let mut pend_done = false;
        if let Some((pi, fr)) = self.pend { // cuộn về vị trí cũ: chờ ảnh các trang phía trên có kích thước thật rồi mới cuộn (khỏi lệch)
            if let Some(s0) = self.segs.first() {
                if !s0.urls.is_empty() {
                    let pi = pi.min(s0.urls.len() - 1);
                    if s0.asp[..=pi].iter().all(|a| *a > 0.0) {
                        let up: f32 = s0.asp[..pi].iter().map(|a| pw * *a + gap).sum();
                        off_to = Some(HEAD + up + fr * pw * s0.asp[pi]); pend_done = true;
                    } else { for k in 0..=pi { if s0.asp[k] == 0.0 && want.len() < 4 { want.push(s0.idx * KEY + k); } } }
                } else if !s0.err.is_empty() { pend_done = true; }
            }
        }
        let mut new_top: Option<(usize, usize, f32)> = None;
        let (segs, tex, shown) = (&self.segs, &mut self.tex, &mut self.shown);
        let (mut new_h, mut need_cm, mut more_cm): (Vec<(usize, f32)>, Vec<usize>, Vec<usize>) = (vec![], vec![], vec![]);
        let (mut drafts, mut send_idx) = (std::mem::take(&mut self.drafts), None::<usize>);
        let mut p2 = *pal; p2.dark = dark; p2.text = txt; p2.dim = dim; p2.line = Color32::from_gray(if dark { 70 } else { 200 });
        let ctint = if dark { Color32::from_white_alpha(15) } else { Color32::from_black_alpha(12) };
        let (mut prev, mut next) = (false, false);
        egui::Area::new(egui::Id::new("cm_reader")).order(Order::Middle).fixed_pos(rect.min).show(ctx, |ui| {
            ui.set_clip_rect(rect);
            ui.painter().rect_filled(rect, 0.0, bg);
            ui.interact(rect, ui.id().with("cm_rd_bg"), Sense::click_and_drag()); // chặn chuột xuống cửa sổ truyện phía dưới
            ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
                let mut sa = ScrollArea::vertical().id_salt("cm_rd_scroll").auto_shrink([false, false]).enable_scrolling(!list_was);
                if let Some(o) = off_to { sa = sa.vertical_scroll_offset(o); }
                sa.show_viewport(ui, |ui, vp| {
                    let (area, _) = ui.allocate_exact_size(vec2(rect.width(), total), Sense::hover());
                    bottom = vp.max.y;
                    at_top = vp.min.y <= 1.0;
                    let (mut y, vm) = (0.0f32, (vp.min.y + vp.max.y) / 2.0);
                    for (si, sg) in segs.iter().enumerate() {
                        if vm >= y && vm < y + sh[si] { mid = sg.idx; }
                        if y + HEAD >= vp.min.y && y <= vp.max.y { ui.painter().text(pos2(rect.center().x, area.top() + y + HEAD / 2.0), Align2::CENTER_CENTER, format!("Chương {}", r.nums.get(sg.idx).map_or("", |s| s.as_str())), plain(13.0), dim); }
                        y += HEAD;
                        if sg.urls.is_empty() {
                            let m = if sg.err.is_empty() { "Đang tải chương…" } else { sg.err.as_str() };
                            ui.painter().text(pos2(rect.center().x, area.top() + y + 40.0), Align2::CENTER_CENTER, m, plain(13.0), dim);
                            y += 110.0; continue;
                        }
                        for (i, a) in sg.asp.iter().enumerate() {
                            let h = pw * if *a > 0.0 { *a } else { EST } + gap;
                            if y + h >= vp.min.y - 600.0 && (y <= vp.max.y + 900.0 || (i < 2 && y <= vp.max.y + 3500.0)) && want.len() < 6 { want.push(sg.idx * KEY + i); } // v0.7.8: 2 trang đầu của chương sau tải trước
                            if vp.min.y >= y && vp.min.y < y + h { new_top = Some((sg.idx, i, (((vp.min.y - y) / (h - gap).max(1.0)).clamp(0.0, 1.0) * 100.0).round() / 100.0)); }
                            if y + h >= vp.min.y && y <= vp.max.y {
                                if let Some(t) = tex.get(&(sg.idx * KEY + i)) {
                                    ui.painter().image(t.id(), Rect::from_min_size(pos2(x0, area.top() + y), vec2(pw, h - gap)), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), tint);
                                }
                            }
                            y += h;
                        }
                        // ---- bình luận riêng của chương (dưới các trang)
                        let (cy, ch) = (y + 12.0, sg.cm_h);
                        if cy <= vp.max.y + 1500.0 && !sg.cm_req && !sg.cm_busy { need_cm.push(sg.idx); }
                        if cy + ch >= vp.min.y && cy <= vp.max.y {
                            let br = Rect::from_min_size(pos2(x0, area.top() + cy), vec2(pw, 20000.0));
                            let used = ui.scope_builder(UiBuilder::new().max_rect(br), |ui| {
                                ui.spacing_mut().item_spacing.y = 8.0;
                                ui.label(egui::RichText::new("Bình luận").font(crate::ui::common::theme::bold(14.0)).color(txt));
                                if super::comments::compose(ui, &p2, drafts.entry(sg.idx).or_default(), sg.snd_busy, &sg.snd_msg) { send_idx = Some(sg.idx); }
                                for c in &sg.cm { super::comments::one_s(ui, &p2, c, ctint, shown, cu.rfs.clamp(70, 200) as f32 / 100.0); }
                                let dl = |t: &str| egui::RichText::new(t.to_string()).font(plain(12.5)).color(dim);
                                if sg.cm_busy { ui.label(dl("Đang tải bình luận…")); }
                                else if !sg.cm_err.is_empty() { ui.label(dl(&sg.cm_err)); if tip(ui.button("Thử lại"), "Tải lại bình luận của chương này").clicked() { more_cm.push(sg.idx); } }
                                else if sg.cm.is_empty() && sg.cm_req { ui.label(dl("Chương này chưa có bình luận.")); }
                                else if sg.cm_more && !sg.cm.is_empty() && tip(ui.button("Xem thêm bình luận"), "Tải trang bình luận kế tiếp của chương này").clicked() { more_cm.push(sg.idx); }
                            }).response.rect.height();
                            if (used - sg.cm_h).abs() > 1.0 { new_h.push((sg.idx, used.max(40.0))); }
                        }
                        y += ch + 24.0;
                    }
                });
            });
            // ---- hai nút tròn mép trong: chương trước / sau
            if cur0 > 0 { prev = circ(ui, pos2(rect.left() + 26.0, rect.center().y), true, "cm_rd_prev", "Chương trước (phím ←)"); }
            if cur0 + 1 < n_ch { next = circ(ui, pos2(rect.right() - 34.0, rect.center().y), false, "cm_rd_next", "Chương sau (phím →)"); }
            // ---- chấm tròn góc phải: rê vào hiện bảng chọn chương
            let touch = cfg!(target_os = "android"); // v1.1.9: điện thoại không có rê chuột: chạm chấm để mở, chạm lần nữa để tắt
            let dc = pos2(rect.right() - 34.0, rect.top() + 24.0);
            let dr = Rect::from_center_size(dc, vec2(30.0, 30.0));
            let dresp = ui.interact(dr, ui.id().with("cm_rd_dot"), if touch { Sense::click() } else { Sense::hover() });
            let mut tog = tog0; if touch && dresp.clicked() { tog = !tog; }
            ui.painter().circle_filled(dc, 15.0, Color32::from_black_alpha(if dresp.hovered() { 170 } else { 110 }));
            ui.painter().circle_filled(dc, 4.0, Color32::from_gray(235));
            let lw = cu.chw.clamp(140.0, 360.0);
            let panel = Rect::from_min_size(pos2(rect.right() - lw - 14.0, rect.top() + 46.0), vec2(lw, (rect.height() - 60.0).max(120.0)));
            let mp = ui.input(|i| i.pointer.hover_pos());
            open_out = if touch { tog } else { mp.map_or(false, |m| dr.contains(m) || (list_was && panel.contains(m))) };
            tog_new = tog;
            if open_out {
                let fill = if dark { Color32::from_rgb(40, 40, 46) } else { Color32::from_rgb(238, 238, 242) };
                ui.painter().rect_filled(panel, 12.0, fill);
                ui.painter().rect_stroke(panel, 12.0, Stroke::new(1.0, Color32::from_gray(if dark { 80 } else { 190 })), egui::StrokeKind::Inside);
                ui.interact(panel, ui.id().with("cm_rd_panel"), Sense::click_and_drag());
                let fs = cu.cfs.clamp(80, 150) as f32 / 100.0;
                ui.scope_builder(UiBuilder::new().max_rect(panel.shrink(8.0)), |ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    let (hr, hresp) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
                    ui.painter().rect_stroke(hr, 15.0, Stroke::new(1.0, Color32::from_gray(if dark { 90 } else { 170 })), egui::StrokeKind::Inside);
                    ui.painter().text(hr.center(), Align2::CENTER_CENTER, "Truyện", plain(13.0 * fs), txt);
                    if tip(hresp, "Thoát chương, về cửa sổ truyện (Esc)").clicked() { leave = true; }
                    ui.add_space(4.0);
                    ScrollArea::vertical().id_salt("cm_rd_chs").auto_shrink([false, false]).show_rows(ui, 28.0, n_ch, |ui, range| {
                        for rr in range {
                            let idx = n_ch - 1 - rr; // chương mới nhất ở trên cùng
                            let (cr, cresp) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::click());
                            let on = idx == cur0;
                            ui.painter().rect_filled(cr, 8.0, if on { Color32::from_rgb(70, 70, 76) } else if cresp.hovered() { Color32::from_gray(if dark { 70 } else { 214 }) } else { Color32::from_gray(if dark { 54 } else { 226 }) });
                            ui.painter().text(cr.center(), Align2::CENTER_CENTER, format!("Chương {}", r.nums[idx]), plain(12.5 * fs), if on { Color32::WHITE } else { txt });
                            if tip(cresp, "Đọc chương này").clicked() { jump = Some(idx); }
                        }
                    });
                });
            } else { tip(dresp, if touch { "Danh sách chương: chạm để mở, chạm lần nữa để tắt" } else { "Danh sách chương: rê chuột vào để chọn chương" }); }
        });
        self.list_open = open_out;
        self.list_tog = tog_new;
        self.drafts = drafts;
        if let Some(i) = send_idx { self.send_cmt(i); }
        if pend_done { self.pend = None; }
        if let Some(t) = new_top { self.top = Some(t); if self.pend.is_none() && self.saved != self.top && self.last_save.elapsed().as_secs() >= 3 { self.saved = self.top; self.last_save = std::time::Instant::now(); self.save_pos(); } }
        for (i, h) in new_h { if let Some(g) = self.segs.iter_mut().find(|g| g.idx == i) { g.cm_h = h; } }
        for i in need_cm { if let Some(g) = self.segs.iter_mut().find(|g| g.idx == i) { g.cm_req = true; } self.cmt_req(i); }
        for i in more_cm { self.cmt_req(i); }
        for k in want { self.want(k); }
        if leave { self.close(); return; }
        if crate::input::hold::tick(ctx, at_top && !list_was, rect) { let i = self.segs.first().map_or(self.cur, |g| g.idx); self.start(i); return; } // v1.1.12: Android: đè giữ 1,5 giây ở đầu chương = tải lại hình
        if let Some(i) = jump { self.list_tog = false; self.start(i); return; }
        if prev { self.step(-1); return; }
        if next { self.step(1); return; }
        if mid != self.cur { self.cur = mid; self.track(mid); }
        if cu.rc && bottom > total - 4000.0 { // đọc liên tục: gần cuối thì nối chương sau
            if let Some(g) = self.segs.last() { if !g.urls.is_empty() && g.idx + 1 < n_ch { let nx = g.idx + 1; self.push_seg(nx); } }
        }
    }
}

/// Nút tròn có mũi tên mép trong trang đọc (trái = chương trước, phải = chương sau).
fn circ(ui: &mut egui::Ui, c: egui::Pos2, left: bool, id: &str, tp: &str) -> bool {
    let resp = ui.interact(Rect::from_center_size(c, vec2(34.0, 34.0)), ui.id().with(id), Sense::click());
    ui.painter().circle_filled(c, 17.0, Color32::from_black_alpha(if resp.hovered() { 170 } else { 110 }));
    let s = if left { 1.0 } else { -1.0 };
    ui.painter().add(egui::Shape::line(vec![pos2(c.x + 3.0 * s, c.y - 7.0), pos2(c.x - 3.0 * s, c.y), pos2(c.x + 3.0 * s, c.y + 7.0)], Stroke::new(2.0, Color32::from_gray(235))));
    tip(resp, tp).clicked()
}

/// Tải + giải mã + thu nhỏ một ảnh trang (luồng nền). Rộng tối đa COMIC_PAGE_W.
fn decode(url: &str) -> Option<ColorImage> {
    let log = |e: String| crate::comic::sync::log("img", &format!("{e} | {}", url.chars().take(110).collect::<String>())); // v0.7.16: ghi lý do ảnh trang không hiện vào sync_debug.json
    let b = match api::page_bytes(url) { Ok(b) => b, Err(e) => { log(format!("tải lỗi: {e}")); return None; } };
    let mut im = match image::load_from_memory(&b) { Ok(i) => i, Err(e) => { log(format!("giải mã lỗi: {e} ({} byte)", b.len())); return None; } };
    drop(b);
    let w = defaults::COMIC_PAGE_W;
    if im.width() > w { let h = (im.height() as u64 * w as u64 / im.width().max(1) as u64).max(1) as u32; im = im.resize_exact(w, h, image::imageops::FilterType::Triangle); }
    let r = im.to_rgba8();
    Some(ColorImage::from_rgba_unmultiplied([r.width() as usize, r.height() as usize], r.as_raw()))
}

/// Vị trí đọc dở đã nhớ của truyện, chỉ khi đúng chương sắp mở (đọc một file nhỏ, một lần mỗi lần mở).
fn api_pos(r: &ReadReq, i: usize) -> Option<(usize, f32)> {
    let (n, p, f) = crate::comic::cache::pos_load(&r.slug)?;
    if r.nums.get(i) == Some(&n) { Some((p, f)) } else { None }
}
