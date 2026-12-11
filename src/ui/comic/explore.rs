//! Thuộc: COMIC > Khám phá. Làm: lưới bìa truyện ảo hóa theo hàng (tên truyện trên bìa, "Chương N" dưới bìa), cuộn vô hạn (tải thêm khi còn ~8 hàng, hàng cuối luôn đủ cột), nút Về đầu trang, hiện cache trước rồi làm mới ở nền (quá 5 phút). v0.5.3: bấm thẻ mở cửa sổ truyện (detail.rs); khi website chặn (403) hiện hộp "Kết nối website" để dán thông tin từ trình duyệt. Không làm: mạng / cache đĩa (comic/), cửa sổ truyện (detail.rs), bình luận (bước 3), tìm kiếm.
//! Dựng lại từ web/js/comic/cm_app.js (card, explore, search, fitRows) + web/css/comic/cm_app.css (.cma-grid, .cma-card, .cma-pl, .cma-ov, .cma-st; rê chuột: bìa sáng lên từ 80% lên 100%).
use super::detail::DetailWin;
use crate::comic::{api::{self, Item}, cache, covers::Covers};
use crate::core::defaults;
use crate::platform::shell;
use crate::ui::common::{text::ellipsize, theme::{bold, plain, semi, Palette}, tooltip::tip};
use crossbeam_channel::{unbounded, Receiver, Sender};
use egui::{epaint::Mesh, load::SizedTexture, pos2, vec2, Align2, Color32, Context, Image, Margin, Rect, RichText, ScrollArea, Sense, Shape, Stroke, StrokeKind, TextureHandle, Ui};
use std::collections::{HashMap, HashSet};

const RADIUS: f32 = 14.0; // bo góc thẻ (css 2.8.16: .cma-pl border-radius 14)
const AHEAD_ROWS: usize = 8; // tải trước ~8 hàng phía dưới (cm_app.js 2.7.3)

struct Res { epoch: u32, page: u32, np: u32, refresh: bool, r: Result<api::Page, String> }

pub struct ExplorePage {
    items: Vec<Item>,
    next: u32, // trang kế tiếp cần tải để nối vào cuối
    more: bool, busy: bool, started: bool, to_top: bool,
    epoch: u32, // đổi mỗi lần đổi nguồn truyện: kết quả của nguồn cũ bị bỏ
    msg: String, // lỗi gần nhất (rỗng = không lỗi)
    wv_gen: u64, // v1.2.20: số lần khung website đã đóng (webfetch::closed_gen)
    empt: u8, // số trang liên tiếp không thêm được truyện mới
    saved_n: usize, warm_to: usize, prev_off: f32, delta: f32, hov: Option<(String, std::time::Instant)>, first_vis: usize, // v0.6.1: số truyện đã lưu đĩa; số truyện đã nạp sẵn bìa (chỉ tải về đĩa, không dựng ảnh)
    tx: Sender<Res>, rx: Receiver<Res>,
    covers: Covers,
    det: DetailWin, // cửa sổ truyện (bấm thẻ)
    pub cu: crate::core::config::ComicUi, // Tùy chỉnh giao diện COMIC (app.rs đặt mỗi khung)
    paste: String, // ô dán thông tin từ trình duyệt (hộp Kết nối website)
    paste_msg: String,
    clip_at: Option<std::time::Instant>, clip_key: u64, // tự đọc cURL trong bộ nhớ tạm khi đang lỗi (v0.5.14)
    lab: String, lab_at: Option<std::time::Instant>, // chữ trên nút Kết nối (làm mới mỗi 20 giây)
    box_open: bool, // cửa sổ Kết nối website (khi đã có truyện mà tải thêm bị chặn / hết phiên)
    short: HashMap<String, String>, short_w: i32, // tên truyện đã cắt "…" theo bề ngang thẻ (tính một lần mỗi cỡ)
    ctx: Context,
}

/// v1.1.11: lề trái / phải khung danh sách và khe giữa các bìa (điện thoại hẹp hơn PC để bìa to hơn).
pub const LM: i8 = if cfg!(target_os = "android") { 3 } else { 18 };
pub const RM: i8 = if cfg!(target_os = "android") { 0 } else { 4 };
pub const PHONE_GAP: f32 = 5.0;

impl ExplorePage {
    pub fn new(ctx: &Context) -> Self {
        let (tx, rx) = unbounded();
        Self { items: vec![], next: 0, more: false, busy: false, started: false, to_top: false, epoch: 0, msg: String::new(), wv_gen: 0, empt: 0, saved_n: 0, warm_to: 0, prev_off: 0.0, delta: 0.0, hov: None, first_vis: 0, tx, rx, covers: Covers::new(ctx, defaults::COMIC_COVER_CAP), det: DetailWin::new(ctx), cu: Default::default(), paste: String::new(), paste_msg: String::new(), box_open: false, clip_at: None, clip_key: 0, lab: String::new(), lab_at: None, short: HashMap::new(), short_w: 0, ctx: ctx.clone() }
    }

    /// Xả texture bìa khi cửa sổ ẩn / thu nhỏ (cache đĩa giữ nguyên).
    pub fn release(&mut self) { self.covers.clear(); }
    /// Rời trang: lần vào sau làm mới ngay (v0.6.19).
    pub fn leave(&mut self) { self.started = false; }
    /// Đổi nguồn truyện: bỏ danh sách cũ, lần vẽ sau nạp danh sách của nguồn mới.
    pub fn reset(&mut self) { self.epoch = self.epoch.wrapping_add(1); self.started = false; self.items.clear(); self.busy = false; self.msg.clear(); self.next = 0; self.more = false; self.empt = 0; self.warm_to = 0; self.saved_n = 0; self.det.close(); }
    /// Cho ô Tìm truyện dùng chung bộ bìa và mở cửa sổ truyện.
    pub fn covers_mut(&mut self) -> &mut Covers { &mut self.covers }
    pub fn open_item(&mut self, it: &Item) { self.det.open(it); }
    pub fn detail_open(&self) -> bool { self.det.is_open() }
    pub fn close_detail(&mut self) { self.det.close(); }
    pub fn take_read(&mut self) -> Option<super::reader::ReadReq> { self.det.take_read() }

    fn request(&mut self, page: u32, refresh: bool) {
        self.busy = true;
        self.msg.clear();
        if refresh { crate::comic::api::clear_down(); } // F5 / vào trang: thử lại ngay dù vừa bị chặn
        crate::comic::prog::LIST.begin(if refresh { 2 } else { 2 * defaults::COMIC_PAR }); // v0.8.5: số bước để hiện %
        let (tx, ctx, epoch) = (self.tx.clone(), self.ctx.clone(), self.epoch);
        std::thread::spawn(move || {
            // làm mới trang đầu: 1 trang; còn lại: COMIC_PAR trang cùng lúc (v0.6.1, như app cũ 2.7.7)
            let r = if refresh { api::recent(page).map(|p| (p, 1)) } else { api::recent_multi(page, defaults::COMIC_PAR) };
            let (r, np) = match r { Ok((p, n)) => (Ok(p), n), Err(e) => (Err(e), 0) };
            let _ = tx.send(Res { epoch, page, np, refresh, r });
            ctx.request_repaint();
        });
    }

    /// Mỗi lần vào trang (v0.6.19, như bấm vào trang chủ website): có cache thì hiện ngay rồi làm mới ở nền, chưa có thì tải trang đầu.
    fn start(&mut self) {
        self.started = true;
        match cache::load_list() {
            // v0.8.38: danh sách nhớ từ bản cũ (đầu có lượt xem, đuôi không) thì tải lại từ đầu một lần
            Some((v, _, _)) if v.len() > 40 && v.first().map_or(false, |i| !i.vw.is_empty()) && v.last().map_or(false, |i| i.vw.is_empty()) => self.request(0, false),
            Some((v, age, next)) => { self.saved_n = v.len(); self.items = v; self.next = next; self.more = true; let _ = age; self.request(0, true); }
            None => self.request(0, false),
        }
    }

    fn poll(&mut self) {
        while let Ok(res) = self.rx.try_recv() {
            if res.epoch != self.epoch { continue; }
            self.busy = false;
            let pg = match res.r { Ok(p) => p, Err(e) => { self.msg = e; continue; } };
            if res.refresh {
                // làm mới trang đầu: truyện mới lên đầu, truyện cũ không trùng giữ lại phía sau (cm_app.js refreshRecent)
                let ids: HashSet<String> = pg.items.iter().map(|i| i.id.clone()).collect();
                let old: Vec<Item> = self.items.drain(..).filter(|i| !ids.contains(&i.id)).collect();
                self.items = pg.items.clone();
                self.items.extend(old);
                self.more = self.more || pg.more;
                self.persist();
            } else if res.page == 0 {
                self.items = pg.items;
                self.next = res.np.max(1); self.more = pg.more; self.empt = 0; self.warm_to = 0;
                self.persist();
            } else {
                let mut have: HashSet<String> = self.items.iter().map(|i| i.id.clone()).collect();
                let mut add = 0;
                for it in pg.items {
                    if have.insert(it.id.clone()) { self.items.push(it); add += 1; }
                    else if !it.vw.is_empty() { if let Some(o) = self.items.iter_mut().find(|x| x.id == it.id && x.vw.is_empty()) { o.vw = it.vw.clone(); } } // v0.8.38: truyện đã nhớ từ bản cũ chưa có lượt xem thì bổ sung
                }
                self.next = res.page + res.np.max(1);
                self.more = pg.more;
                if add == 0 { self.empt += 1; if self.empt >= 3 { self.more = false; } } else { self.empt = 0; }
                if self.saved_n < defaults::COMIC_LIST_KEEP { self.persist(); } // chỉ ghi đĩa khi danh sách nhớ còn ngắn hơn trần (B3.10: không đổi thì không ghi)
            }
        }
    }

    /// v0.6.1: lưu danh sách (tối đa COMIC_LIST_KEEP truyện đầu) kèm số trang đã nạp ra đĩa, ở luồng nền.
    fn persist(&mut self) {
        let keep = defaults::COMIC_LIST_KEEP;
        let n = self.items.len().min(keep);
        let next = if self.items.len() > keep { ((self.next as usize * keep / self.items.len()) as u32).max(1) } else { self.next.max(1) };
        let v: Vec<Item> = self.items[..n].to_vec();
        self.saved_n = n;
        std::thread::spawn(move || cache::save_list(&v, next));
    }

    pub fn ui(&mut self, ui: &mut Ui, pal: &Palette) {
        let g = crate::platform::webfetch::closed_gen(); // v1.2.20: khung website vừa đóng (đã xác minh) => bỏ dòng lỗi cũ, tải lại
        if g != self.wv_gen { self.wv_gen = g; if !self.msg.is_empty() { self.msg.clear(); self.request(if self.items.is_empty() { 0 } else { self.next }, false); } }
        if !self.started { self.start(); }
        if !self.busy && ui.input(|i| i.key_pressed(crate::input::keymap::REFRESH_KEY)) { self.request(0, true); } // F5
        self.covers.poll(ui.ctx());
        self.poll();
        self.auto_clip(ui.ctx());
        egui::Frame::new().inner_margin(Margin { left: LM, right: RM, top: 4, bottom: 0 }).show(ui, |ui| self.body(ui, pal));
    }

    fn body(&mut self, ui: &mut Ui, pal: &Palette) {
        if cfg!(target_os = "android") && crate::comic::src::cur() != crate::comic::src::Src::Hvn { // v1.1.12: khung đăng nhập điện thoại cũng có ở Khám phá
            if super::phone_login::phone_box(ui, pal) && !self.busy { self.request(0, true); }
            ui.add_space(2.0);
        }
        if self.items.is_empty() {
            ui.add_space(10.0);
            let dim = |t: &str| RichText::new(t.to_string()).font(plain(13.0)).color(pal.dim);
            if self.busy { ui.label(dim(&crate::comic::prog::LIST.label())); ui.ctx().request_repaint_after(std::time::Duration::from_millis(150)); }
            else if !self.msg.is_empty() {
                ui.label(dim(&self.msg));
                ui.add_space(8.0);
                if tip(ui.button("Thử lại"), "Tải lại danh sách truyện").clicked() { self.request(0, false); }
                if api::is_blocked(&self.msg) { ui.add_space(16.0); self.connect_box(ui, pal); }
            } else { ui.label(dim("Chưa có truyện nào.")); }
            return;
        }
        let gap = if cfg!(target_os = "android") { PHONE_GAP } else { self.cu.gap }; // v1.1.11: điện thoại: lề + khe hẹp để bìa to hơn
        let aw = ui.available_width() - if cfg!(target_os = "android") { 2.0 } else { 16.0 };
        let cols = if cfg!(target_os = "android") { 3 } else { (((aw + gap) / (self.cu.cw + gap)).floor() as usize).max(1) }; // v1.1.9: điện thoại luôn 3 bìa / hàng
        let cw = ((aw - gap * (cols - 1) as f32) / cols as f32).max(60.0);
        let ch = (cw * self.cu.ar / 100.0).round();
        let row_h = ch + gap;
        let n = self.items.len();
        let shown = if self.more && n >= cols { n / cols * cols } else { n }; // còn trang kế: bỏ thẻ lẻ cuối để hàng cuối luôn đủ cột
        let rows = (shown + cols - 1) / cols;
        let wi = cw.round() as i32 + self.cu.fs as i32 * 10000; // đổi cỡ chữ cũng cắt lại tên
        let (hvv, fsv) = (self.cu.hv as f32 / 100.0, self.cu.fs as f32 / 100.0);
        if wi != self.short_w { self.short.clear(); self.short_w = wi; }

        let mut last = 0usize;
        let mut first = 0usize;
        let mut opened: Option<Item> = None;
        let mut hv: Option<String> = None;
        // đang mở cửa sổ truyện: lưới phía dưới không ăn lăn chuột (trả lại sau khi vẽ lưới cho cửa sổ truyện dùng)
        let sd = if self.det.is_open() { Some(ui.input_mut(|i| std::mem::take(&mut i.smooth_scroll_delta))) } else { None };
        let mut sa = ScrollArea::vertical().id_salt("cm_explore").auto_shrink([false, false]);
        if self.to_top { sa = sa.vertical_scroll_offset(0.0); self.to_top = false; }
        ui.spacing_mut().item_spacing.y = 0.0;
        // v0.6.4: kéo thanh cuộn / lăn rất nhanh (> 1,5 hàng mỗi khung): chưa tải bìa ô lướt qua; dừng ~0,15 giây thì tải (hết CPU nhảy vọt khi kéo liên tục)
        let fast = self.delta > 1.5 * row_h; // độ dời khung trước
        if fast && !self.covers.hold { self.covers.cancel(); self.warm_to = self.warm_to.min(self.first_vis); } // bỏ việc nền đang chờ của vùng đã lướt qua
        self.covers.hold = fast;
        if fast { ui.ctx().request_repaint_after(std::time::Duration::from_millis(150)); }
        let (items, covers, short) = (&self.items, &mut self.covers, &mut self.short);
        let out = sa.show_rows(ui, row_h, rows, |ui, range| {
            last = range.end; first = range.start;
            for r in range {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for c in 0..cols {
                        let i = r * cols + c;
                        if i >= shown { break; }
                        let it = &items[i];
                        let (cell, resp) = ui.allocate_exact_size(vec2(cw, row_h), Sense::click());
                        if !ui.is_rect_visible(cell) { continue; }
                        let hover = resp.hovered();
                        card(ui, pal, Rect::from_min_size(cell.min, vec2(cw, ch)), it, covers.get(&it.cover), hover, short, hvv, fsv);
                        if resp.clicked() { opened = Some(it.clone()); }
                        if hover { hv = Some(it.id.clone()); ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); tip(resp, &it.title); }
                    }
                });
            }
        });
        if let Some(d) = sd { ui.input_mut(|i| i.smooth_scroll_delta = d); }
        // v0.6.8 / v0.8.5: rê chuột ~0,15 giây trên một thẻ thì tải sẵn trang truyện ở nền (không làm khi đang kéo nhanh)
        if crate::input::hold::tick(ui.ctx(), out.state.offset.y <= 1.0 && !self.det.is_open(), out.inner_rect) && !self.busy { self.request(0, true); } // v1.1.10: Android: đè giữ 3 giây ở đầu = F5
        match hv {
            Some(id) if !fast && !self.det.is_open() => {
                if self.hov.as_ref().map_or(true, |(h, _)| *h != id) { self.hov = Some((id, std::time::Instant::now())); }
                if let Some((h, t)) = &self.hov { if t.elapsed().as_millis() >= 150 { cache::detail_prefetch(h); } else { ui.ctx().request_repaint_after(std::time::Duration::from_millis(170)); } }
            }
            _ => self.hov = None,
        }
        // v0.6.1: nạp sẵn bìa AHEAD_ROWS hàng phía dưới (chỉ tải + thu nhỏ + lưu đĩa ở nền, chưa dựng ảnh), cuộn tới là có ngay như app cũ (warm)
        let warm_end = ((last + AHEAD_ROWS) * cols).min(shown);
        self.first_vis = first * cols;
        if !fast && self.warm_to < first * cols { self.warm_to = first * cols; } // nhảy xa: không nạp sẵn cả đoạn đã lướt qua
        if !fast && self.warm_to < warm_end {
            for it in &self.items[self.warm_to..warm_end] { self.covers.warm(&it.cover); }
            self.warm_to = warm_end;
        }
        if let Some(it) = opened { self.det.open(&it); }
        let off = out.state.offset.y;
        self.covers.hold = false;
        self.delta = (off - self.prev_off).abs(); self.prev_off = off;
        if self.more && !self.busy && self.msg.is_empty() && last + AHEAD_ROWS >= rows { self.request(self.next, false); }

        // Nút nổi: báo lỗi / đang tải (dưới giữa) và Về đầu trang (góc phải dưới)
        let area = ui.max_rect();
        let strip = Rect::from_center_size(pos2(area.center().x, area.bottom() - 26.0), vec2(if self.msg.is_empty() { 300.0 } else { (area.width() - 40.0).min(760.0) }, 28.0));
        if !self.msg.is_empty() {
            let r = ui.interact(strip, ui.id().with("cm_retry"), Sense::click());
            let why = ellipsize(ui.painter(), &self.msg, &plain(12.5), strip.width() - 40.0); pill(ui, pal, strip, &why, r.hovered());
            if tip(r, &self.msg).clicked() { if api::is_blocked(&self.msg) { self.box_open = true; } self.request(self.next, false); }
        } else if self.busy && !super::phone_login::showing() { pill(ui, pal, strip, &crate::comic::prog::LIST.label(), false); ui.ctx().request_repaint_after(std::time::Duration::from_millis(150)); }
        if off > 400.0 {
            let b = Rect::from_center_size(pos2(area.right() - 40.0, area.bottom() - 40.0), vec2(40.0, 40.0));
            let r = ui.interact(b, ui.id().with("cm_top"), Sense::click());
            let p = ui.painter();
            p.circle_filled(b.center(), 20.0, if pal.dark { Color32::from_white_alpha(if r.hovered() { 40 } else { 24 }) } else { Color32::from_black_alpha(if r.hovered() { 46 } else { 26 }) });
            p.circle_stroke(b.center(), 20.0, Stroke::new(1.0, pal.line));
            let (c, s) = (b.center(), Stroke::new(1.7, pal.text));
            p.line_segment([pos2(c.x - 6.0, c.y + 3.0), pos2(c.x, c.y - 3.0)], s);
            p.line_segment([pos2(c.x, c.y - 3.0), pos2(c.x + 6.0, c.y + 3.0)], s);
            if tip(r, "Về đầu trang").clicked() { self.to_top = true; ui.ctx().request_repaint(); }
        }
        if crate::platform::webfetch::shown() { // khung website (trình duyệt nhúng) đang hiện: có nút đóng
            let cr = Rect::from_min_size(pos2(area.right() - 270.0, area.bottom() - 40.0), vec2(200.0, 28.0));
            let r = ui.interact(cr, ui.id().with("cm_wvclose"), Sense::click());
            pill(ui, pal, cr, "Đóng khung website", r.hovered());
            if tip(r, "Đóng khung website rồi thử tải lại truyện").clicked() { crate::platform::webfetch::hide(); self.request(if self.items.is_empty() { 0 } else { self.next }, false); }
        }
        if self.lab_at.map_or(true, |t| t.elapsed().as_secs() > 20) { self.lab = api::status_label(); self.lab_at = Some(std::time::Instant::now()); }
        // v0.8.58: bỏ nhãn "Tự động (trình duyệt nhúng)"; Android không có nút Kết nối (không dán Cookie trên điện thoại)
        if !cfg!(target_os = "android") && !self.lab.starts_with("Tự động") {
            let lr = Rect::from_min_size(pos2(area.left() + 14.0, area.bottom() - 40.0), vec2(230.0, 28.0));
            let lresp = ui.interact(lr, ui.id().with("cm_conn"), Sense::click());
            pill(ui, pal, lr, &self.lab, lresp.hovered());
            let lt = format!("Kết nối website: cho biết còn bao lâu hết hạn đăng nhập; bấm để dán lại thông tin từ trình duyệt. {}", crate::comic::covers::stat());
            if tip(lresp, &lt).clicked() { self.box_open = true; self.lab_at = None; }
        }
        if self.box_open {
            let mut open = true;
            let p = *pal;
            egui::Window::new("Kết nối website").open(&mut open).collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0)).show(ui.ctx(), |ui| self.connect_box(ui, &p));
            if !open || (self.msg.is_empty() && !self.busy && api::has_access() && !self.paste_msg.is_empty()) { self.box_open = false; }
        }
        if self.det.is_open() { self.det.ui(ui, pal, Rect::from_min_max(area.min - vec2(LM as f32, 4.0), area.max + vec2(RM as f32, 0.0)), &mut self.covers, &self.cu); }
    }

    /// Đang lỗi / đang mở hộp Kết nối: mỗi 2 giây xem bộ nhớ tạm có cURL MỚI thì tự lưu và tải lại (không cần bấm nút). Bình thường (không lỗi) không chạy gì.
    fn auto_clip(&mut self, ctx: &Context) {
        if self.msg.is_empty() && !self.box_open { return; }
        ctx.request_repaint_after(std::time::Duration::from_secs(2));
        if self.clip_at.map_or(false, |t| t.elapsed().as_millis() < 1900) { return; }
        self.clip_at = Some(std::time::Instant::now());
        let t = crate::platform::clip::read_text().unwrap_or_default();
        if !t.contains("curl ") { return; }
        let k = crate::comic::covers::key_of(&t);
        if k == self.clip_key { return; }
        self.clip_key = k;
        self.apply_paste(&t);
    }

    /// Lưu thông tin từ lệnh cURL (dán hoặc lấy từ bộ nhớ tạm) rồi tải lại.
    fn apply_paste(&mut self, txt: &str) {
        match api::parse_curl(txt) {
            Some(mut a) => {
                api::merge_auth(&mut a);
                self.paste_msg = format!("Đã lưu: {}.{}", api::describe(&a), if a.auth.is_empty() { " THIẾU mã đăng nhập: dòng này là trang web, hãy chọn dòng khác (xem bước 2)." } else { "" });
                api::set_access(a);
                self.paste.clear();
                self.request(if self.items.is_empty() { 0 } else { self.next }, false);
            }
            None => self.paste_msg = "Chưa thấy lệnh cURL. Hãy làm bước 2 (Sao chép như cURL) rồi thử lại.".to_string(),
        }
    }

    /// Hộp "Kết nối website" (gọn, một chạm): website chặn (403) hoặc phiên hết hạn thì người dùng sao chép cURL từ trình duyệt rồi bấm "Dán và lưu"; app lấy Cookie + User-Agent + mã đăng nhập từ đó (thay cho nút "Mở website để xác minh" của app cũ).
    fn connect_box(&mut self, ui: &mut Ui, pal: &Palette) {
        ui.set_width(430.0);
        let line = |t: &str| RichText::new(t.to_string()).font(plain(12.5)).color(pal.text);
        ui.label(RichText::new("Làm khi báo 403 hoặc hết hạn (khoảng 10 giây)").font(bold(13.0)).color(pal.text));
        ui.add_space(2.0);
        ui.label(line("1. Firefox: tải lại trang truyện (F5), mở F12 > Mạng."));
        ui.label(line("2. Bấm lọc XHR, chuột phải một dòng có /api/ (ví dụ getCountReminder) > Sao chép giá trị > Sao chép như cURL (POSIX). Không chọn dòng trang-chu / document."));
        ui.label(line("3. Quay lại app: tự lưu sau ~2 giây (hoặc bấm \"Dán và lưu\" bên dưới)."));
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if tip(ui.button("Dán và lưu"), "Lấy lệnh cURL vừa sao chép trong bộ nhớ tạm, lưu thông tin (chỉ nằm trên máy này) rồi tải lại").clicked() {
                let t = crate::platform::clip::read_text().unwrap_or_default();
                self.apply_paste(&t);
            }
            if tip(ui.button("Mở website"), "Mở website truyện bằng trình duyệt của máy").clicked() { shell::open_url(&api::host()); }
            if api::has_access() && tip(ui.button("Xóa thông tin đã lưu"), "Xóa Cookie đã lưu của website").clicked() { api::set_access(api::Access::default()); self.paste_msg = "Đã xóa.".to_string(); }
        });
        ui.add_space(4.0);
        if let Some(s) = api::current_summary() { ui.label(RichText::new(format!("Đang dùng: {s}")).font(plain(11.5)).color(pal.dim)); }
        if !self.paste_msg.is_empty() { ui.label(RichText::new(self.paste_msg.clone()).font(plain(11.5)).color(pal.dim)); }
        ui.collapsing("Dán tay (nếu nút trên không đọc được)", |ui| {
            let r = ui.add(egui::TextEdit::singleline(&mut self.paste).desired_width(f32::INFINITY).font(plain(12.0)).hint_text("Dán lệnh cURL vào đây, tự lưu"));
            if r.changed() && !self.paste.trim().is_empty() { let t = self.paste.clone(); self.apply_paste(&t); }
        });
        super::phone_login::pc_box(ui, pal); // v1.1.7: tạo mã 8 số đăng nhập điện thoại
    }
}

pub(super) fn pill(ui: &Ui, pal: &Palette, r: Rect, text: &str, hot: bool) {
    let p = ui.painter();
    p.rect_filled(r, 14.0, if pal.dark { Color32::from_black_alpha(if hot { 190 } else { 150 }) } else { Color32::from_white_alpha(if hot { 235 } else { 200 }) });
    p.rect_stroke(r, 14.0, Stroke::new(1.0, pal.line), StrokeKind::Inside);
    p.text(r.center(), Align2::CENTER_CENTER, text, plain(12.5), pal.text);
}

/// Dải đen mờ dần ở mép trên / dưới thẻ, đầu dải bo theo góc thẻ (một mesh, không chồng nhiều lớp).
/// v0.5.14: chỉ ~6 hàng đỉnh (4 hàng ở phần bo góc + 1 giữa + 1 cuối) thay vì h/4 hàng; màu nội suy tuyến tính nên nhìn y hệt, ít đỉnh hơn ~60% mỗi thẻ mỗi khung.
/// v0.8.34: icon mắt + số lượt xem, góc dưới trái (x = mép trái, y = đáy dòng chữ).
pub(super) fn views(p: &egui::Painter, x: f32, y: f32, t: &str, fs: f32) { views_c(p, x, y, t, fs, Color32::from_gray(215)); }
/// v1.1.5: như `views` nhưng chọn màu (cửa sổ truyện dùng màu chữ của giao diện cho dễ thấy).
pub(super) fn views_c(p: &egui::Painter, x: f32, y: f32, t: &str, fs: f32, col: Color32) {
    let (w, c) = (12.0 * fs, pos2(x + 6.0 * fs, y - 5.5 * fs));
    let h = w * 0.3;
    let mut pts = Vec::with_capacity(22);
    for i in 0..=10 { let u = i as f32 / 5.0 - 1.0; pts.push(pos2(c.x + u * w * 0.5, c.y - h * (1.0 - u * u))); }
    for i in (0..=10).rev() { let u = i as f32 / 5.0 - 1.0; pts.push(pos2(c.x + u * w * 0.5, c.y + h * (1.0 - u * u))); }
    p.add(Shape::closed_line(pts, Stroke::new(1.2, col)));
    p.circle_filled(c, w * 0.17, col);
    p.text(pos2(x + w + 4.0, y), Align2::LEFT_BOTTOM, t, plain(10.5 * fs), col);
}

pub(super) fn fade(p: &egui::Painter, rect: Rect, h: f32, top: bool, a0: u8) {
    let ds = [0.0, RADIUS * 0.25, RADIUS * 0.5, RADIUS * 0.75, RADIUS, h];
    let mut m = Mesh::default();
    for (i, d) in ds.iter().enumerate() {
        let t = d / h;
        let y = if top { rect.top() + d } else { rect.bottom() - d };
        let inset = if *d < RADIUS { RADIUS - (RADIUS * RADIUS - (RADIUS - d) * (RADIUS - d)).max(0.0).sqrt() } else { 0.0 };
        let c = Color32::from_black_alpha((a0 as f32 * (1.0 - t)) as u8);
        m.colored_vertex(pos2(rect.left() + inset, y), c);
        m.colored_vertex(pos2(rect.right() - inset, y), c);
        if i > 0 { let b = (i * 2) as u32; m.add_triangle(b - 2, b - 1, b); m.add_triangle(b - 1, b + 1, b); }
    }
    p.add(Shape::mesh(m));
}

/// Một thẻ truyện: bìa phủ kín, tên truyện trên bìa (chữ trắng đậm, dải tối ở trên), "Chương N" dưới bìa (dải tối ở dưới).
pub(super) fn card(ui: &Ui, pal: &Palette, rect: Rect, it: &Item, tex: Option<TextureHandle>, hover: bool, short: &mut HashMap<String, String>, hv: f32, fs: f32) {
    let p = ui.painter();
    match &tex {
        Some(t) => {
            let ts = t.size_vec2();
            let (a, ra) = (ts.x / ts.y.max(1.0), rect.width() / rect.height().max(1.0)); // object-fit: cover
            let uv = if a > ra { let m = (1.0 - ra / a) / 2.0; Rect::from_min_max(pos2(m, 0.0), pos2(1.0 - m, 1.0)) } else { let m = (1.0 - a / ra) / 2.0; Rect::from_min_max(pos2(0.0, m), pos2(1.0, 1.0 - m)) };
            Image::new(SizedTexture::new(t.id(), ts)).uv(uv).fit_to_exact_size(rect.size()).corner_radius(RADIUS).tint(Color32::from_gray(if hover { 204 + (51.0 * hv.min(1.0)).round() as u8 } else { 204 })).paint_at(ui, rect);
        }
        None => { p.rect_filled(rect, RADIUS, Color32::from_black_alpha(56)); p.rect_filled(rect, RADIUS, Color32::from_white_alpha(18)); }
    }
    fade(p, rect, 52.0, true, 199);
    let has_v = !it.vw.is_empty(); // v0.8.34: lượt xem (icon mắt) nằm dưới hàng "Chương N"
    if !it.chap.is_empty() || has_v { fade(p, rect, if has_v { 56.0 } else { 39.0 }, false, 158); }
    if !short.contains_key(&it.id) { let s = ellipsize(p, &it.title, &bold(12.5 * fs), rect.width() - 16.0); short.insert(it.id.clone(), s); }
    p.text(pos2(rect.left() + 8.0, rect.top() + 8.0), Align2::LEFT_TOP, &short[&it.id], bold(12.5 * fs), Color32::WHITE);
    if !it.chap.is_empty() { p.text(pos2(rect.left() + 10.0, rect.bottom() - 7.0 - if has_v { 15.0 * fs } else { 0.0 }), Align2::LEFT_BOTTOM, &it.chap, semi(11.0 * fs), Color32::WHITE); }
    if has_v { views(p, rect.left() + 10.0, rect.bottom() - 7.0, &it.vw, fs); }
    p.rect_stroke(rect, RADIUS, Stroke::new(1.0, pal.line.gamma_multiply(0.7)), StrokeKind::Inside);
}
