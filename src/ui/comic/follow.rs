//! Thuộc: COMIC > Theo dõi. Làm: lưới thẻ bìa các truyện đã theo dõi (follows.json trên máy), ảo hóa theo hàng, cùng kiểu thẻ với Khám phá (tên trên bìa, chương mới nhất dưới bìa); bấm thẻ mở cửa sổ truyện (có nút Theo dõi / Bỏ theo dõi).
//! Dựng lại từ web/js/comic/cm_app.js (favs, grid, card, ago; nhóm tùy chỉnh `lib`) + web/css/comic/cm_app.css (.cma-card, .cma-rows, .cma-cr, .cma-tag, .cma-ov). v0.7.0: thẻ GIỐNG app cũ: bìa + tên trên bìa + tim ở góc phải + 2 hàng chương mới nhất (chấm đỏ, số chương, giờ đăng) dưới bìa. v0.6.19: mỗi lần vào trang hoặc bấm F5 thì kéo Theo dõi từ website ngay (như tải lại trang web), có dòng trạng thái nhỏ, không có nút riêng. Không làm: tiến độ đọc từ website, chấm \"Mới\" (cần lịch sử đọc), Lịch sử, Trình đọc.
use super::{detail::DetailWin, explore};
use crate::comic::{api::{self, Item}, cache, covers::Covers, sync};
use crossbeam_channel::{unbounded, Receiver, Sender};
use crate::core::config::ComicUi;
use crate::ui::common::{text::ellipsize, theme::{bold, plain, semi, Palette}, tooltip::tip};
use egui::{epaint::CornerRadius, load::SizedTexture, pos2, vec2, Align2, Color32, Context, Image, Margin, Rect, RichText, ScrollArea, Sense, Stroke, StrokeKind, TextureHandle, Ui};
use std::collections::{HashMap, HashSet};

pub struct FollowPage {
    items: Vec<Item>, started: bool,
    det: DetailWin,
    short: HashMap<String, String>, short_w: i32,
    read: HashMap<String, HashSet<String>>, // chương đã đọc theo website (chấm xám)
    agos: HashMap<String, (u64, Vec<String>)>, // chữ "N ngày trước" đã tính lại, đổi mỗi phút (B3.4)
    ctx: Context, tx: Sender<(u32, Result<sync::Report, String>)>, rx: Receiver<(u32, Result<sync::Report, String>)>,
    epoch: u32, done_at: Option<std::time::Instant>, // v0.8.4: epoch đổi khi đổi nguồn (bỏ kết quả của nguồn cũ); done_at = lúc đồng bộ xong (hiện "Đã làm mới" 2 giây)
    busy: bool, msg: String,
    busy_at: Option<std::time::Instant>, // v0.8.0: lúc bắt đầu đồng bộ; treo > 15 giây thì F5 được chạy lại
}

impl FollowPage {
    pub fn new(ctx: &Context) -> Self {
        let (tx, rx) = unbounded();
        Self { items: vec![], started: false, det: DetailWin::new(ctx), short: HashMap::new(), short_w: 0, agos: HashMap::new(), read: sync::read_load(), ctx: ctx.clone(), tx, rx, busy: false, msg: String::new(), busy_at: None, epoch: 0, done_at: None }
    }

    /// Kéo Theo dõi từ website ở luồng nền (kết quả về qua kênh, không chờ I/O ở luồng giao diện).
    fn start_sync(&mut self) {
        if self.busy && self.busy_at.map_or(true, |t| t.elapsed().as_secs() < 15) { return; } // v0.8.0: đang chạy dưới 15 giây thì thôi; treo lâu hơn thì cho chạy lại
        self.busy = true; self.busy_at = Some(std::time::Instant::now()); self.msg.clear(); crate::comic::prog::FOL.begin(4); crate::comic::api::clear_down(); // như tải lại trang web: không báo gì khi chạy / thành công, chỉ báo lỗi
        let (tx, ctx, ep) = (self.tx.clone(), self.ctx.clone(), self.epoch);
        self.done_at = None;
        std::thread::spawn(move || {
            crate::platform::shell::below_normal();
            let t0 = std::time::Instant::now();
            sync::log("sync_bat_dau", &format!("luc {}", sync::now_s())); // v0.8.0: file sync_debug.json đổi ngay khi đồng bộ bắt đầu
            let r = std::panic::catch_unwind(sync::pull_all).unwrap_or_else(|_| Err("Lỗi bất ngờ khi đồng bộ".to_string()));
            sync::log("sync_xong", &format!("luc {} mat {}s: {}", sync::now_s(), t0.elapsed().as_secs(), match &r { Ok(_) => "thanh cong".to_string(), Err(e) => format!("loi {e}") }));
            let _ = tx.send((ep, r));
            ctx.request_repaint();
        });
    }

    fn poll_sync(&mut self, covers: &mut Covers) {
        while let Ok((ep, r)) = self.rx.try_recv() {
            if ep != self.epoch { continue; } // kết quả của nguồn truyện cũ: bỏ
            self.busy = false;
            match r {
                Ok(rp) => {
                    self.msg.clear(); self.done_at = Some(std::time::Instant::now());
                    if rp.changed { self.read = sync::read_load(); self.items = cache::follows_load(); for it in self.items.iter().take(60) { covers.warm(&it.cover); } }
                }
                Err(e) => self.msg = format!("Chưa đồng bộ được: {e}"),
            }
        }
    }

    /// Rời trang: lần vào sau nạp lại danh sách (đã đổi ở Khám phá thì thấy ngay).
    pub fn leave(&mut self) { self.started = false; self.det.close(); }
    /// Đổi nguồn truyện: bỏ danh sách cũ, lần vẽ sau nạp Theo dõi của nguồn mới.
    pub fn reset(&mut self) { self.epoch += 1; self.done_at = None; self.leave(); self.items.clear(); self.busy = false; self.msg.clear(); }
    pub fn detail_open(&self) -> bool { self.det.is_open() }
    pub fn close_detail(&mut self) { self.det.close(); }
    pub fn take_read(&mut self) -> Option<super::reader::ReadReq> { self.det.take_read() }

    pub fn ui(&mut self, ui: &mut Ui, pal: &Palette, covers: &mut Covers, cu: &ComicUi, dcu: &ComicUi) {
        covers.poll(ui.ctx());
        self.poll_sync(covers);
        { let g = crate::platform::webfetch::closed_gen(); let k = ui.id().with("fw_wvgen"); let old: u64 = ui.data(|d| d.get_temp(k)).unwrap_or(0); if g != old { ui.data_mut(|d| d.insert_temp(k, g)); if !self.msg.is_empty() && self.started { self.msg.clear(); self.start_sync(); } } } // v1.2.20: khung website vừa đóng => bỏ lỗi cũ, đồng bộ lại
        if !self.started { self.items = cache::follows_load(); self.started = true; for it in self.items.iter().take(60) { covers.warm(&it.cover); } self.start_sync(); } // vào trang là đồng bộ ngay
        if ui.input(|i| i.key_pressed(crate::input::keymap::REFRESH_KEY)) { // F5
            let b = self.busy;
            std::thread::spawn(move || sync::log("f5", &format!("nhan phim luc {} dang_chay={b}", sync::now_s()))); // v0.8.0: bằng chứng app nhận được F5
            self.start_sync();
        }
        let was_open = self.det.is_open();
        let area0 = ui.max_rect();
        egui::Frame::new().inner_margin(Margin { left: explore::LM, right: explore::RM, top: 4, bottom: 0 }).show(ui, |ui| self.body(ui, pal, covers, cu));
        let area = ui.max_rect();
        if self.det.is_open() { self.det.ui(ui, pal, Rect::from_min_max(area.min - vec2(explore::LM as f32, 4.0), area.max + vec2(explore::RM as f32, 0.0)), covers, dcu); }
        if crate::platform::webfetch::shown() { // khung website đang hiện (để đăng nhập): nút đóng + đồng bộ lại
            let cr = Rect::from_min_size(pos2(area0.right() - 290.0, area0.bottom() - 40.0), vec2(230.0, 28.0));
            let r = ui.interact(cr, ui.id().with("cm_fwvclose"), Sense::click());
            explore::pill(ui, pal, cr, "Xong, đóng khung website", r.hovered());
            if tip(r, "Đăng nhập xong thì bấm để đóng khung website và đồng bộ lại Theo dõi").clicked() { crate::platform::webfetch::hide(); self.start_sync(); }
        }
        // v0.8.4: báo F5 / đồng bộ giống Khám phá (viên thuốc dưới giữa): đang chạy -> "Đang tải…", xong -> "Đã làm mới" 2 giây; lỗi hiện ở dòng trên cùng
        if self.msg.is_empty() && !self.det.is_open() {
            let strip = Rect::from_center_size(pos2(area.center().x, area.bottom() - 26.0), vec2(300.0, 28.0));
            if self.busy && !super::phone_login::showing() { explore::pill(ui, pal, strip, &crate::comic::prog::FOL.label(), false); ui.ctx().request_repaint_after(std::time::Duration::from_millis(150)); }
            else if let Some(t) = self.done_at { if t.elapsed().as_millis() < 2000 { explore::pill(ui, pal, strip, "Đã làm mới", false); ui.ctx().request_repaint_after(std::time::Duration::from_millis(400)); } }
        }
        if was_open && !self.det.is_open() { self.items = cache::follows_load(); } // đóng cửa sổ truyện: có thể vừa bỏ theo dõi
    }

    fn body(&mut self, ui: &mut Ui, pal: &Palette, covers: &mut Covers, cu: &ComicUi) {
        if cfg!(target_os = "android") && crate::comic::src::cur() != crate::comic::src::Src::Hvn { // v1.1.7: điện thoại đăng nhập website bằng mã 8 số từ PC
            if super::phone_login::phone_box(ui, pal) { self.start_sync(); }
            ui.add_space(4.0);
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            if !self.msg.is_empty() { ui.label(RichText::new(self.msg.as_str()).font(plain(12.0)).color(pal.dim)); }
            if !self.msg.is_empty() && api::is_blocked(&self.msg) && !crate::platform::webfetch::shown() && !cfg!(target_os = "android") {
                if tip(ui.small_button("Đăng nhập website"), "Mở khung website để đăng nhập một lần, app tự nhớ").clicked() {
                    std::thread::spawn(|| { let _ = crate::platform::webfetch::login(&crate::comic::src::host()); });
                }
            }
        });
        ui.add_space(4.0);
        if self.items.is_empty() {
            ui.add_space(24.0);
            ui.label(RichText::new("Chưa theo dõi truyện nào. Mở một truyện ở Khám phá rồi bấm Theo dõi.").font(plain(13.0)).color(pal.dim));
            return;
        }
        let gap = if cfg!(target_os = "android") { explore::PHONE_GAP } else { cu.gap }; // v1.1.11: điện thoại: lề + khe hẹp để bìa to hơn
        let aw = ui.available_width() - if cfg!(target_os = "android") { 2.0 } else { 16.0 };
        let cols = if cfg!(target_os = "android") { 3 } else { (((aw + gap) / (cu.cw + gap)).floor() as usize).max(1) }; // v1.1.9: điện thoại luôn 3 bìa / hàng
        let cw = ((aw - gap * (cols - 1) as f32) / cols as f32).max(60.0);
        let ch = (cw * cu.ar / 100.0).round();
        let row_h = ch + ROWS_H + gap; // bìa + 2 hàng chương (app cũ: .cma-rows)
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |t| t.as_secs());
        let mouse = ui.input(|i| i.pointer.hover_pos());
        let n = self.items.len();
        let rows = (n + cols - 1) / cols;
        let wi = cw.round() as i32 + cu.fs as i32 * 10000;
        if wi != self.short_w { self.short.clear(); self.short_w = wi; }
        let (hvv, fsv) = (cu.hv as f32 / 100.0, cu.fs as f32 / 100.0);
        let mut opened: Option<Item> = None;
        let sd = if self.det.is_open() { Some(ui.input_mut(|i| std::mem::take(&mut i.smooth_scroll_delta))) } else { None };
        ui.spacing_mut().item_spacing.y = 0.0;
        let (items, short, agos, read) = (&self.items, &mut self.short, &mut self.agos, &self.read);
        let so = ScrollArea::vertical().id_salt("cm_follow").auto_shrink([false, false]).show_rows(ui, row_h, rows, |ui, range| {
            for r in range {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for c in 0..cols {
                        let i = r * cols + c;
                        if i >= n { break; }
                        let it = &items[i];
                        let (cell, resp) = ui.allocate_exact_size(vec2(cw, row_h), Sense::click());
                        if !ui.is_rect_visible(cell) { continue; }
                        let hover = resp.hovered();
                        card_fav(ui, pal, Rect::from_min_size(cell.min, vec2(cw, ch + ROWS_H)), ch, it, covers.get(&it.cover), hover, short, agos, read, now, mouse, hvv, fsv);
                        if resp.clicked() { opened = Some(it.clone()); }
                        if hover { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); tip(resp, &format!("Mở truyện: {}", it.title)); }
                    }
                });
            }
        });
        if crate::input::hold::tick(ui.ctx(), so.state.offset.y <= 1.0 && !self.det.is_open(), so.inner_rect) { self.start_sync(); } // v1.1.10: Android: đè giữ 3 giây ở đầu = F5
        if let Some(d) = sd { ui.input_mut(|i| i.smooth_scroll_delta = d); }
        if let Some(it) = opened { self.det.open(&it); }
    }
}

const ROWS_H: f32 = 68.0; // .cma-rows: đệm trên 4 + 2 hàng x 28 + khe 2 + đệm dưới 6 (cm_app.css)
const RADIUS: f32 = 14.0;
const RED: Color32 = Color32::from_rgb(221, 51, 51); // chấm chương chưa đọc (#d33)

/// cm_app.js `ago`: giờ đăng website trả "N giây/phút/giờ/ngày trước" tại lúc lấy (`ts`); tính lại theo thời gian đã trôi qua. Ngày cụ thể giữ nguyên.
fn ago(t: &str, ts: u64, now: u64) -> String {
    let w: Vec<&str> = t.split_whitespace().collect();
    if ts == 0 || w.len() != 3 || w[2] != "trước" { return t.to_string(); }
    let (Ok(n), Some(m)) = (w[0].parse::<u64>(), match w[1] { "giây" => Some(1u64), "phút" => Some(60), "giờ" => Some(3600), "ngày" => Some(86400), _ => None }) else { return t.to_string() };
    let s = n * m + now.saturating_sub(ts);
    if s < 3600 { format!("{} phút trước", s / 60) } else if s < 86400 { format!("{} giờ trước", s / 3600) } else if s < 2_592_000 { format!("{} ngày trước", s / 86400) } else { t.to_string() }
}

/// Thẻ Theo dõi như app cũ (cm_app.js card, không plain): khung bo 14, bìa (tên trên bìa, tim góc phải), dưới bìa 2 hàng "chấm đỏ + số chương + giờ đăng".
#[allow(clippy::too_many_arguments)]
fn card_fav(ui: &Ui, pal: &Palette, rect: Rect, ch: f32, it: &Item, tex: Option<TextureHandle>, hover: bool, short: &mut HashMap<String, String>, agos: &mut HashMap<String, (u64, Vec<String>)>, read: &HashMap<String, HashSet<String>>, now: u64, mouse: Option<egui::Pos2>, hv: f32, fs: f32) {
    let p = ui.painter();
    let cover = Rect::from_min_size(rect.min, vec2(rect.width(), ch));
    let top = CornerRadius { nw: RADIUS as u8, ne: RADIUS as u8, sw: 0, se: 0 };
    p.rect_filled(rect, RADIUS, if pal.dark { Color32::from_white_alpha(14) } else { Color32::from_white_alpha(52) }); // v0.7.10: nền thẻ là lớp trắng mờ cùng tông khung trang (trước: đen đậm, lạc tông)
    match &tex {
        Some(t) => {
            let ts = t.size_vec2();
            let (a, ra) = (ts.x / ts.y.max(1.0), cover.width() / cover.height().max(1.0)); // object-fit: cover
            let uv = if a > ra { let m = (1.0 - ra / a) / 2.0; Rect::from_min_max(pos2(m, 0.0), pos2(1.0 - m, 1.0)) } else { let m = (1.0 - a / ra) / 2.0; Rect::from_min_max(pos2(0.0, m), pos2(1.0, 1.0 - m)) };
            Image::new(SizedTexture::new(t.id(), ts)).uv(uv).fit_to_exact_size(cover.size()).corner_radius(top).tint(Color32::from_gray(if hover { 204 + (51.0 * hv.min(1.0)).round() as u8 } else { 204 })).paint_at(ui, cover);
        }
        None => { p.rect_filled(cover, top, Color32::from_white_alpha(18)); }
    }
    explore::fade(p, cover, 52.0, true, 199);
    if !it.vw.is_empty() { explore::fade(p, cover, 30.0, false, 158); explore::views(p, cover.left() + 10.0, cover.bottom() - 7.0, &it.vw, fs); }
    if !short.contains_key(&it.id) { let s = ellipsize(p, &it.title, &bold(12.5 * fs), cover.width() - 16.0 - 26.0); short.insert(it.id.clone(), s); } // chừa chỗ cho tim
    p.text(pos2(cover.left() + 8.0, cover.top() + 8.0), Align2::LEFT_TOP, &short[&it.id], bold(12.5 * fs), Color32::WHITE);
    let tc = pos2(cover.right() - 17.0, cover.top() + 17.0); // .cma-tag: tròn 22, cách mép 6, nền màu nhấn
    p.circle_filled(tc, 11.0, pal.accent);
    crate::ui::common::icon::draw_heart(p, tc, 8.0, false, Color32::WHITE);
    // 2 hàng chương mới nhất
    let min = now / 60;
    if agos.get(&it.id).map_or(true, |(m, _)| *m != min) { agos.insert(it.id.clone(), (min, it.lat.iter().map(|(_, d)| ago(d, it.latts, now)).collect())); }
    let strs = &agos[&it.id].1;
    if it.lat.is_empty() { p.text(pos2(rect.left() + 14.0, cover.bottom() + 8.0), Align2::LEFT_TOP, "Chưa có thông tin chương", plain(11.5 * fs), pal.dim); }
    for (k, (num, _)) in it.lat.iter().enumerate().take(2) {
        let row = Rect::from_min_size(pos2(rect.left() + 8.0, cover.bottom() + 4.0 + k as f32 * 30.0), vec2(rect.width() - 16.0, 28.0));
        p.rect_filled(row, 8.0, if pal.dark { Color32::from_white_alpha(if mouse.map_or(false, |m| row.contains(m)) { 30 } else { 10 }) } else { Color32::from_white_alpha(if mouse.map_or(false, |m| row.contains(m)) { 120 } else { 56 }) }); // v0.7.10: mỗi hàng chương là viên mờ nhạt, rê chuột sáng thêm
        let c = row.center();
        let rd = read.get(&it.id).map_or(false, |s| s.contains(num.as_str())) || crate::comic::readstate::state(&it.id, num) == 1; // app cũ `rdn`: đã đọc = chấm xám mờ, chưa đọc = chấm đỏ
        p.circle_filled(pos2(row.left() + 8.0, c.y), 3.5, if rd { pal.dim.gamma_multiply(0.55) } else { RED });
        let g = p.layout_no_wrap(num.clone(), semi(12.0 * fs), pal.text);
        let nw = g.size().x;
        p.galley(pos2(row.left() + 22.0, c.y - g.size().y / 2.0), g, pal.text);
        if let Some(s) = strs.get(k) {
            let room = row.width() - 22.0 - nw - 16.0;
            if room > 20.0 { let s = ellipsize(p, s, &plain(11.0 * fs), room); p.text(pos2(row.right() - 2.0, c.y), Align2::RIGHT_CENTER, &s, plain(11.0 * fs), pal.dim); }
        }
    }
    p.rect_stroke(rect, RADIUS, Stroke::new(1.0, pal.line.gamma_multiply(0.7)), StrokeKind::Inside); // v0.7.10: viền nhẹ hơn
}
