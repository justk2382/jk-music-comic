//! Thuộc: trang Đang phát (bố cục theo app cũ 3.3.12: bìa + thông số bên trái; tên bài + 3 tab bên phải). Làm: bìa lớn (nạp nền, chỉ giữ khi đang ở trang), nhãn kỹ thuật (kèm Cutoff / DR / RG sau khi soi phổ), nút Thích / Thêm danh sách / Hiện trong thư mục, tab Lời bài hát (chỉnh độ trễ, Karaoke) / Tiếp theo / Xem phổ / Sửa lời; chạy soi phổ nền cho bài đang phát. Không làm: tính phổ (audio/analyze.rs), vẽ tab Xem phổ (spec_view.rs), phát nhạc (player.rs), đọc lời (library/lyrics.rs).
use super::{free_layout::Free, lyric_edit::{self, Act, LyEdit}, lyric_view::LyView, spec_view};
use crate::core::config::NowUi;
use crate::audio::analyze::{self, Report, Verdict};
use lru::LruCache;
use crate::library::{artists::split_artists, cover::{self, CoverMsg}, lyrics::{self, Lyrics}, techcache::{Tech, TechCache}, thumbs::Thumbs};
use crate::player::Player;
use crate::platform::shell;
use crate::ui::common::{icon::{draw_heart, paint, Icon}, text::ellipsize, theme::{bold, semi, Palette}, tooltip::tip};
use crossbeam_channel::{Receiver, Sender};
use egui::{self, pos2, vec2, Align2, Color32, FontId, Rect, Response, RichText, ScrollArea, Sense, Stroke, TextureHandle, TextureOptions, Ui, UiBuilder};
use std::{collections::HashMap, num::NonZeroUsize, path::PathBuf, sync::Arc};

pub struct NowPage {
    tx: Sender<PathBuf>,
    rx: Receiver<CoverMsg>,
    want: Option<PathBuf>,
    tex: Option<TextureHandle>,
    old: Option<TextureHandle>, // bìa bài trước, giữ để hòa dần sang bìa mới (app cũ: opacity .8s)
    fade_t0: f64,
    ph: bool,             // bìa đang hiện là bản nhỏ có sẵn trong bộ nhớ (hiện ngay), bản lớn đang nạp
    none_ok: bool,        // đã xác nhận bài này không có ảnh bìa (mới hiện chữ 'Không có ảnh bìa')
    ly_wait: bool,        // đang nạp lời bài mới: chưa hiện chữ 'chưa có lời'
    lyr: Option<Lyrics>, // lời của bài đang phát (nạp nền khi đổi bài)
    ltx: Sender<(PathBuf, Option<Lyrics>)>,
    lrx: Receiver<(PathBuf, Option<Lyrics>)>,
    tab: u8,             // 0 = Lời bài hát, 1 = Tiếp theo
    lv: LyView,          // khung vẽ lời có mốc thời gian (lyric_view.rs)
    edit: Option<LyEdit>, // cửa sổ Sửa lời đang mở (lyric_edit.rs)
    karaoke: bool,       // lời chữ lớn toàn trang
    offs: HashMap<PathBuf, f32>, // độ trễ lời (giây) riêng từng bài; chưa lưu giữa các lần mở
    pl_open: bool,       // bảng chọn danh sách phát đang mở
    ph_ly: bool,         // điện thoại (v1.2.12): đang xem lời thay chỗ ảnh bìa
    atx: Sender<(PathBuf, bool, bool)>, // gửi (bài, có vẽ phổ đồ?, soi nhẹ chạy chậm nền?) cho luồng soi phổ nền
    arx: Receiver<(PathBuf, Report)>,
    a_busy: Option<PathBuf>, // bài đang soi (mỗi lúc một bài)
    reports: LruCache<PathBuf, Arc<Report>>, // kết quả soi phổ gần đây (trần 6 bài; bài soi trước không giữ phổ đồ để nhẹ RAM)
    techs: TechCache,        // Cutoff / DR / RG đã nhớ trên đĩa (hiện ngay, không chờ)
    tech: Option<Tech>,      // thông số đã nhớ của bài đang phát
    spg_asked: Option<PathBuf>, // bài đã xin soi lại kèm phổ đồ (tránh xin lặp)
    spg_tex: Option<TextureHandle>, // phổ đồ của bài đang phát (chỉ giữ khi ở trang)
    chart: u8,           // biểu đồ Xem phổ: 0 Phổ đồ, 1 Đường cong, 2 Phân bổ bit, 3 = ẩn (mặc định)
    pub fr: Free,        // chế độ Tùy chỉnh giao diện (free_layout.rs)
}

const TAB_IDS: [(&str, &str); 4] = [("n.t.lyr", "Tab Lời bài hát"), ("n.t.up", "Tab Tiếp theo"), ("n.t.spec", "Tab Thông tin"), ("n.edit", "Nút Sửa lời")];

/// Dòng lời đang hát (đã cộng độ trễ `off`); usize::MAX nếu lời không có mốc thời gian.
/// -1 = chưa tới dòng đầu (như app cũ); lời không mốc thời gian thì i64::MIN.
fn cur_line(l: &Lyrics, pos: f32, off: f32) -> i64 {
    if l.synced { l.lines.partition_point(|x| x.0 + off <= pos) as i64 - 1 } else { i64::MIN }
}

/// Nút icon (SVG app cũ) trong ô `r`.
fn gbtn(ui: &mut Ui, r: Rect, ic: Icon, col: Color32, id: &str, isz: f32) -> Response {
    let resp = ui.interact(r, ui.id().with(id), Sense::click());
    if resp.hovered() { ui.painter().rect_filled(r, 8.0, col.gamma_multiply(0.12)); }
    paint(ui.painter(), ic, Rect::from_center_size(r.center(), vec2(isz, isz)), col);
    resp
}

/// Chữ bấm được (ca sĩ / album / năm): rê chuột gạch chân + trỏ tay; trả về true nếu bấm.
fn link(ui: &mut Ui, txt: &str, font: FontId, col: Color32, hover: Color32, tp: &str) -> bool {
    let r = ui.add(egui::Label::new(RichText::new(txt).font(font).color(col)).sense(Sense::click()));
    if r.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        ui.painter().line_segment([pos2(r.rect.left(), r.rect.bottom() - 1.0), pos2(r.rect.right(), r.rect.bottom() - 1.0)], Stroke::new(1.2_f32, hover));
    }
    tip(r, tp).clicked()
}

impl NowPage {
    pub fn new(ctx: &egui::Context) -> Self {
        let (tx, rx) = cover::spawn(ctx.clone());
        let (ltx, lrx) = crossbeam_channel::unbounded();
        let (atx, areq) = crossbeam_channel::unbounded::<(PathBuf, bool, bool)>();
        let (ares, arx) = crossbeam_channel::unbounded::<(PathBuf, Report)>();
        let c2 = ctx.clone();
        std::thread::spawn(move || {
            crate::platform::shell::low_priority(); // luồng soi phổ chạy mức nền: không giành CPU / ổ đĩa với phát nhạc và giao diện
            while let Ok((p, img, bg)) = areq.recv() {
                if bg { crate::platform::shell::low_priority(); } else { crate::platform::shell::normal_priority(); } // v0.4.20: người dùng đang chờ (bấm xem) thì chạy mức thường, soi nhẹ nền thì mức nền
                let gid = if crate::library::gdrive::is_gd(&p) { Some(p.to_str().and_then(|s| s.strip_prefix("gd://")).and_then(|s| s.split('/').next()).unwrap_or("").to_string()) } else { None }; // v1.2.5: bài Drive (gd://) không phải file thật: soi bản đã chép về máy
                let real = match &gid { Some(id) => crate::library::offline::local(id), None => Some(p.clone()) };
                let rep = match real {
                    Some(rp) => std::panic::catch_unwind(|| crate::library::speccache::analyze_cached(&rp, img, bg)).unwrap_or_else(|_| { let mut r = Report::empty(String::new(), 0); r.reason = "Lỗi khi phân tích file này.".into(); r }),
                    None => { let mut r = Report::empty(String::new(), 0); r.label = "Chưa lưu về máy".into(); r.reason = "Bài này chưa chép về điện thoại nên chưa có thông tin chi tiết. Lưu xong, bấm Phân tích lại.".into(); r }
                };
                let _ = ares.send((p, rep));
                c2.request_repaint();
            }
        });
        Self { tx, rx, want: None, tex: None, old: None, fade_t0: 0.0, ph: false, none_ok: false, ly_wait: false, ltx, lrx, lyr: None, tab: 1, lv: LyView::default(), edit: None, karaoke: false, offs: HashMap::new(), pl_open: false, ph_ly: false, atx, arx, a_busy: None, reports: LruCache::new(NonZeroUsize::new(6).unwrap()), techs: TechCache::load(), tech: None, spg_asked: None, spg_tex: None, chart: 3, fr: Free::default() }
    }

    /// Quét thư viện vừa ghi thêm thông số vào đĩa: nạp lại bộ nhớ và thông số bài đang phát.
    pub fn reload_techs(&mut self) { self.techs = TechCache::load(); self.tech = self.want.as_ref().and_then(|p| self.techs.get(p)); }

    /// Gọi khi rời trang: trả texture (B3.3).
    pub fn leave(&mut self) { self.tex = None; self.old = None; self.ph = false; self.none_ok = false; self.ly_wait = false; self.want = None; self.lyr = None; self.edit = None; self.karaoke = false; self.pl_open = false; self.spg_tex = None; self.fr.edit = false; }

    /// Trả về Some((loại, giá trị)) khi người dùng bấm ca sĩ (0) / album (1) / năm (2): app mở Thư viện đã lọc.
    pub fn ui(&mut self, ui: &mut Ui, pal: &Palette, p: &mut Player, thumbs: &mut Thumbs, nu: &mut NowUi) -> Option<(u8, String)> {
        let mut meta_go: Option<(u8, String)> = None;
        let fsb = crate::ui::common::theme::fs_get(); // cỡ gốc của trang; từng khu nhân thêm (f.fsnspec / f.fsntitle / f.fsntab)
        let cur_path: Option<PathBuf> = p.cur_track().map(|t| t.path.clone());
        if cur_path != self.want {
            self.want = cur_path.clone();
            self.tech = cur_path.as_ref().and_then(|p| self.techs.get(p));
            self.spg_asked = None;
            self.spg_tex = None; // bìa cũ giữ lại tới khi bìa mới nạp xong (không chớp ô trống)
            self.lyr = None;
            self.ly_wait = true;
            self.pl_open = false;
            self.lv.reset();
            self.none_ok = false; self.ph = false;
            if let Some(path) = &cur_path {
                // Hiện bìa ngay (không chờ giải mã bản lớn): lấy bản nhỏ đã có sẵn của bài; quay lại trang thì hiện liền, đổi bài thì hòa dần như cũ.
                if let Some(t) = thumbs.get(path) {
                    let had = self.tex.is_some();
                    self.old = if had { self.tex.take() } else { None };
                    self.tex = Some(t); self.ph = true;
                    self.fade_t0 = if had { ui.input(|i| i.time) } else { -10.0 };
                } else if thumbs.no_cover(path) { self.tex = None; self.old = None; self.none_ok = true; }
            }
            if let Some(path) = cur_path {
                let (ltx, c2, p2) = (self.ltx.clone(), ui.ctx().clone(), path.clone());
                std::thread::spawn(move || { let l = lyrics::load(&p2); let _ = ltx.send((p2, l)); c2.request_repaint(); });
                let _ = self.tx.send(path);
            }
        }
        while let Ok((path, img)) = self.rx.try_recv() {
            if Some(&path) == self.want.as_ref() {
                let nt = img.map(|im| ui.ctx().load_texture("cover", im, TextureOptions::LINEAR));
                if nt.is_none() { self.none_ok = true; }
                let instant = self.ph && nt.is_some(); // đang hiện bản nhỏ của đúng bài này: thay bản lớn, không hòa dần
                self.old = if nt.is_some() && !instant { self.tex.take() } else { None };
                self.tex = nt;
                self.fade_t0 = if instant { -10.0 } else { ui.input(|i| i.time) };
                self.ph = false;
            }
        }
        while let Ok((path, l)) = self.lrx.try_recv() {
            if Some(&path) == self.want.as_ref() {
                if l.is_some() && self.tab == 1 { self.tab = 0; } else if l.is_none() && self.tab == 0 { self.tab = 1; } // giữ nguyên tab Xem phổ
                self.lyr = l; self.ly_wait = false; self.lv.reset();
            }
        }
        while let Ok((path, rep)) = self.arx.try_recv() {
            if self.a_busy.as_ref() == Some(&path) { self.a_busy = None; }
            self.techs.put(&path, &rep); self.techs.save_if_dirty();
            if self.want.as_ref() == Some(&path) { self.tech = self.techs.get(&path); }
            self.reports.put(path, Arc::new(rep));
        }
        // Soi bài đang phát CHỈ khi người dùng mở tab Xem phổ (cần phổ đồ / đường cong). Thông số Cutoff / DR / RG do luồng quét thư viện (techscan.rs) soi MỘT lần rồi nhớ. Cũ: bài ĐÃ có thông số nhớ trên đĩa thì KHÔNG soi lại (trước đây vẫn soi lại cả bài + vẽ phổ đồ mỗi lần đổi bài = CPU vọt). Chưa có thì soi nền nhẹ sau khi nghe >= 3 giây (bấm chuyển bài liên tục không soi gì). Đang mở tab Xem phổ thì soi ngay; phổ đồ chỉ vẽ khi đang xem biểu đồ Phổ đồ.
        if self.a_busy.is_none() {
            if let Some(w) = self.want.clone() {
                let viewing = self.tab == 2;
                let cached = self.reports.contains(&w);
                let need_img = viewing && self.chart == 0 && self.spg_asked.as_ref() != Some(&w) && self.reports.peek(&w).map_or(false, |r| r.spg.is_none());
                if viewing && (!cached || need_img) { self.spg_asked = Some(w.clone()); self.a_busy = Some(w.clone()); let _ = self.atx.send((w, self.chart == 0, false)); }
            }
        }
        let rep: Option<Arc<Report>> = self.want.as_ref().and_then(|w| self.reports.get(w).cloned());
        if self.tab == 2 && self.chart == 0 && self.spg_tex.is_none() {
            if let Some((w, h, px)) = rep.as_ref().and_then(|r| r.spg.as_ref()) {
                let im = egui::ColorImage::from_rgba_unmultiplied([*w, *h], px);
                self.spg_tex = Some(ui.ctx().load_texture("spg", im, TextureOptions::LINEAR));
            }
        }
        let off = self.want.as_ref().and_then(|w| self.offs.get(w)).copied().unwrap_or(0.0);
        if self.karaoke {
            let mut exit = ui.input(|i| i.key_pressed(egui::Key::Escape));
            if let Some(l) = &self.lyr {
                let cur = cur_line(l, p.pos, off).clamp(0, l.lines.len().saturating_sub(1) as i64) as usize;
                ui.vertical_centered(|ui| {
                    ui.add_space(12.0);
                    if tip(ui.button("Thoát Karaoke"), "Quay lại trang Đang phát (Esc)").clicked() { exit = true; }
                    ui.add_space((ui.available_height() * 0.5 - 130.0).max(10.0));
                    for k in cur.saturating_sub(2)..(cur + 3).min(l.lines.len()) {
                        let txt = l.lines[k].1.as_str();
                        let rt = match k as i64 - cur as i64 { 0 => RichText::new(txt).size(44.0).strong().color(pal.accent), -1 | 1 => RichText::new(txt).size(26.0).color(pal.text), _ => RichText::new(txt).size(20.0).color(pal.dim) };
                        ui.add(egui::Label::new(rt).wrap());
                        ui.add_space(10.0);
                    }
                });
            } else { exit = true; }
            if exit { self.karaoke = false; }
            return None;
        }
        let up: Vec<usize> = p.upcoming(5);
        let (mut open_edit, mut kara) = (false, false);
        let mut go: Option<usize> = None;
        let mut like = false;
        let mut rerun = false;
        let mut seek_to: Option<f32> = None;
        let mut off_change: Option<f32> = None; // Some(giá trị mới)
        let mut pl_add: Option<Option<usize>> = None; // Some(Some(k)) thêm vào danh sách k; Some(None) tạo danh sách mới
        let Some(t) = p.cur_track() else {
            ui.centered_and_justified(|ui| ui.label(RichText::new(if cfg!(target_os = "android") { "Chưa phát bài nào. Vào Thư viện nhạc và chạm một bài." } else { "Chưa phát bài nào. Vào Thư viện nhạc (phím 3) và bấm một bài." }).color(pal.dim)));
            return None;
        };
        let full = ui.available_rect_before_wrap();
        ui.allocate_rect(full, Sense::hover());
        self.fr.page = Some(full);
        let sc = (full.height() / 850.0).clamp(0.6, 1.0);
        let phone = cfg!(target_os = "android"); // v1.2.4: điện thoại: bìa + tên bài trên cùng, thông số, 3 nút, rồi tab Lời bài hát / Tiếp theo / Thông tin (không Sửa lời)
        if phone { super::phone_now::show(ui, pal, p, thumbs, full, self.tex.as_ref(), self.lyr.as_ref(), self.ly_wait, &mut self.lv, off, &mut self.ph_ly); return meta_go; } // v1.2.12: điện thoại dùng bố cục riêng theo ảnh mẫu (phone_now.rs)
        let left_w = if phone { full.width() } else { (full.width() * 0.5 + nu.layout.get("f.col").map_or(0.0, |v| v[0])).clamp(240.0, (full.width() - 360.0).max(240.0)) }; // Chỉnh khung: độ rộng cột trái (f.col)
        self.fr.split_x = full.left() + left_w;

        // ---------- Cột trái: bìa, đường kẻ, nhãn kỹ thuật, 3 nút ----------
        let side = (left_w * 0.4295).min(full.height() * 0.468).clamp(180.0, 440.0);
        let side = (side + nu.layout.get("f.art").map_or(0.0, |v| v[0])).clamp(120.0, 700.0).min(left_w - 8.0); // Chỉnh khung: độ rộng ảnh bìa (f.art)
        let side = if phone { (full.width() * 0.34).clamp(96.0, 150.0) } else { side };
        let cover = if phone { Rect::from_min_size(pos2(full.left() + 16.0, full.top() + 10.0), vec2(side, side)) } else { Rect::from_min_size(pos2(full.left() + (left_w - side) * 0.5 - 22.0, full.top() + 66.0 * sc), vec2(side, side)) };
        let ccx = if phone { full.center().x } else { cover.center().x }; // tâm ngang của cụm thông số + 3 nút
        let (cv, _) = self.fr.xf(nu, "n.art", "Ảnh bìa lớn", cover);
        // Bóng đổ như app cũ (.np-art): 0 24px 60px -18px đen .65 và 0 2px 10px đen .35
        let shd = |r: Rect, off: f32, blur: u8, al: u8| egui::epaint::Shadow { offset: [0, 0], blur, spread: 0, color: Color32::from_black_alpha(al) }.as_shape(r.translate(vec2(0.0, off)), 16.0);
        ui.painter().add(shd(cv.shrink(12.0), 14.0, 30, 48));
        ui.painter().add(shd(cv, 2.0, 8, 34));
        // Đổi bìa: hiện dần 0,8 giây (smoothstep), bìa cũ nằm dưới tới khi xong
        let fa = ((ui.input(|i| i.time) - self.fade_t0) / 0.8).clamp(0.0, 1.0) as f32;
        let fa = fa * fa * (3.0 - 2.0 * fa);
        if fa >= 1.0 { self.old = None; } else { ui.ctx().request_repaint(); }
        if let Some(o) = &self.old { ui.put(cv, egui::Image::new(egui::load::SizedTexture::new(o.id(), o.size_vec2())).fit_to_exact_size(cv.size()).corner_radius(16.0)); }
        match &self.tex {
            Some(tex) => { ui.put(cv, egui::Image::new(egui::load::SizedTexture::new(tex.id(), tex.size_vec2())).fit_to_exact_size(cv.size()).corner_radius(16.0).tint(Color32::from_white_alpha((fa * 255.0) as u8))); }
            None => {
                ui.painter().rect_filled(cv, 16.0, pal.line);
                if self.none_ok || self.want.is_none() { ui.painter().text(cv.center(), Align2::CENTER_CENTER, "Không có ảnh bìa", crate::ui::common::theme::plain(13.0), pal.dim); } // đang nạp thì chỉ hiện ô trống, không chớp chữ
            }
        }
        let sep_y = cover.bottom() + if phone { 6.0 } else { 19.0 * sc };
        let (sr, _) = self.fr.xf(nu, "n.sep", "Vạch ngăn dưới ảnh bìa", Rect::from_min_max(pos2(cover.left() - 44.0, sep_y - 5.0), pos2(cover.right() + 44.0, sep_y + 5.0)));
        if !phone { ui.painter().line_segment([pos2(sr.left(), sr.center().y), pos2(sr.right(), sr.center().y)], Stroke::new(1.0_f32, pal.line)); }
        crate::ui::common::theme::set_zone(fsb, nu.layout.get("f.fsnspec"));
        // Nhãn kỹ thuật: định dạng, "16 bit · 44.1 kHz", từng thông số còn lại, năm.
        let mut chips: Vec<String> = vec![];
        if !t.fmt.is_empty() { chips.push(t.fmt.clone()); }
        let parts: Vec<&str> = t.info.split(" · ").filter(|x| !x.is_empty()).collect();
        if parts.len() >= 2 { chips.push(format!("{} · {}", parts[0], parts[1])); for x in &parts[2..] { chips.push((*x).to_string()); } } else { for x in &parts { chips.push((*x).to_string()); } }
        // Cutoff / DR: lấy từ kết quả soi vừa xong, hoặc từ thông số đã nhớ (hiện ngay); chưa có thì chưa hiện ô nào (không chữ giữ chỗ).
        let tinfo: Option<(String, Option<f32>)> = match rep.as_ref() { Some(r) if r.verdict != Verdict::Err => Some((r.cutoff_text(), r.dr)), Some(_) => None, None => self.tech.as_ref().map(|x| (x.cutoff_text(), x.dr)) };
        if let Some((c, d)) = tinfo {
            chips.push(format!("Cutoff {}", c));
            if let Some(d) = d { chips.push(format!("DR{}", d.round() as i32)); }
        }
        if t.year > 0 { chips.push(t.year.to_string()); }
        if !t.genre.is_empty() { chips.push(t.genre.clone()); }
        let row_w = if phone { (full.width() - 32.0).max(120.0) } else { (side + 130.0 + nu.layout.get("f.spec").map_or(0.0, |v| v[0])).max(120.0) }; // Chỉnh khung: độ rộng cụm thông số (f.spec)
        let fid = crate::ui::common::theme::plain(16.0);
        let mut rows: Vec<Vec<(String, f32)>> = vec![vec![]];
        let mut cur_w = 0.0_f32;
        for c in chips.iter() {
            let g = ui.painter().layout_no_wrap(c.clone(), fid.clone(), pal.text);
            let w = (g.size().x + 28.0).min(row_w);
            if cur_w + w > row_w && !rows.last().map_or(true, |r| r.is_empty()) { rows.push(vec![]); cur_w = 0.0; }
            cur_w += w + 8.0;
            rows.last_mut().unwrap().push((c.clone(), w));
        }
        let rg_txt: Option<String> = rep.as_ref().and_then(|r| r.rg_db.map(|g| (g, r.rg_peak))).or_else(|| self.tech.as_ref().and_then(|x| x.rg_db.map(|g| (g, x.rg_peak)))).map(|rg| match rg.1 { Some(pk) => format!("RG:  {:.2} dB | Peak: {:.6}", rg.0, pk), None => format!("RG:  {:.2} dB", rg.0) });
        let top0 = sep_y + if phone { 10.0 } else { 33.0 * sc };
        let gw = rows.iter().map(|r| r.iter().map(|x| x.1 + 8.0).sum::<f32>() - 8.0).fold(220.0_f32, f32::max);
        let mut y_end = top0 + rows.len() as f32 * 37.0;
        if rg_txt.is_some() { y_end += 28.0; }
        let nat = Rect::from_min_max(pos2(ccx - gw * 0.5, top0), pos2(ccx + gw * 0.5, y_end - 6.0));
        let (gr, gs) = self.fr.xf(nu, "n.spec", "Cụm thông số dưới ảnh bìa", nat);
        let mp = |q: egui::Pos2| gr.center() + (q - nat.center()) * gs;
        let lossless = matches!(t.fmt.to_uppercase().as_str(), "FLAC" | "ALAC" | "WAV" | "AIFF" | "APE" | "WV");
        let mut y = top0;
        for (ri, row) in rows.iter().enumerate() {
            let tw: f32 = row.iter().map(|x| x.1 + 8.0).sum::<f32>() - 8.0;
            let mut x = ccx - tw * 0.5;
            for (k, (txt, w)) in row.iter().enumerate() {
                let tcol = pal.text;
                let r = Rect::from_min_size(mp(pos2(x, y)), vec2(*w * gs, 30.0 * gs));
                let first = k == 0 && ri == 0;
                let (fa, fb) = if pal.dark { (Color32::from_rgba_unmultiplied(130, 110, 255, 70), Color32::from_white_alpha(30)) } else { (if lossless { Color32::from_rgb(167, 243, 208) } else { Color32::from_rgb(214, 208, 246) }, Color32::from_white_alpha(40)) };
                let fa = if pal.dark && lossless { Color32::from_rgba_unmultiplied(90, 220, 170, 70) } else { fa };
                ui.painter().rect_filled(r, 15.0 * gs, if first { fa } else { fb });
                let full_w = ui.painter().layout_no_wrap(txt.clone(), crate::ui::common::theme::plain(16.0 * gs), pal.text).size().x;
                let shown = if full_w <= (*w - 28.0) * gs + 4.0 { txt.clone() } else { ellipsize(ui.painter(), txt, &crate::ui::common::theme::plain(16.0 * gs), (*w - 28.0) * gs) }; // 0.0.37: chữ co theo gs không tuyến tính, không cắt oan thành "M..."
                let g = ui.painter().layout_no_wrap(shown.clone(), crate::ui::common::theme::plain(16.0 * gs), tcol);
                ui.painter().galley(pos2(r.left() + 14.0 * gs, r.center().y - g.size().y * 0.5), g, tcol);
                let is_year = t.year > 0 && *txt == t.year.to_string();
                let cr = ui.interact(r, ui.id().with(("np_chip", ri, k)), if is_year { Sense::click() } else { Sense::hover() });
                if is_year && cr.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
                if cr.hovered() { ui.painter().rect_filled(r, 15.0 * gs, pal.text.gamma_multiply(0.09)); } // hover như app cũ: chip sẫm nhẹ
                let base = if is_year { format!("Xem tất cả bài hát năm {}", t.year) } else if first { "Định dạng (codec) của tệp nhạc".to_string() } else if txt.contains(" · ") && txt.contains("kHz") { "Độ sâu bit · tần số lấy mẫu".to_string() } else if txt.ends_with("kbps") { "Bitrate trung bình của tệp".to_string() } else if txt.starts_with("Cutoff") { "Tần số cao nhất còn năng lượng; thấp hơn nhiều so với một nửa tần số lấy mẫu thường là nhạc đã bị nén MP3/AAC".to_string() } else if txt.starts_with("DR") && txt.len() <= 5 { "Dynamic Range: độ rộng động của bản thu, càng cao càng ít bị nén".to_string() } else if !t.genre.is_empty() && *txt == t.genre { "Thể loại nhạc (đọc từ tag của file)".to_string() } else { "Thông số của bài".to_string() };
                let cr = tip(cr, &if shown != *txt { format!("{}\n{}", txt, base) } else { base });
                if is_year && cr.clicked() { meta_go = Some((2, t.year.to_string())); }
                x += w + 8.0;
            }
            y += 37.0;
        }
        // Dòng ReplayGain (từ tag): "RG: -8.90 dB | Peak: 1.000000".
        if let Some(txt) = &rg_txt {
            let rf = crate::ui::common::theme::plain(15.5 * gs);
            let (lab_t, val_t) = match txt.split_once(' ') { Some((a, b)) => (format!("{} ", a), b.trim_start().to_string()), None => (String::new(), txt.clone()) };
            let gl = ui.painter().layout_no_wrap(lab_t, rf.clone(), pal.text);
            let gv = ui.painter().layout_no_wrap(val_t, rf, if pal.dark { pal.text.gamma_multiply(0.8) } else { Color32::from_rgb(92, 98, 110) }); // đậm hơn để dễ đọc trên nền màu bìa
            let p0 = mp(pos2(ccx, y + 16.0));
            let x0 = p0.x - (gl.size().x + gv.size().x) * 0.5;
            let rr = Rect::from_min_size(pos2(x0, p0.y), vec2(gl.size().x + gv.size().x, gl.size().y.max(gv.size().y)));
            let lw = gl.size().x;
            ui.painter().galley(pos2(x0, p0.y), gl, pal.text);
            ui.painter().galley(pos2(x0 + lw, p0.y), gv, pal.dim); // 0.0.38: nhãn "RG:" đậm, giá trị nhạt như app cũ
            let rh = ui.interact(rr, ui.id().with("np_rg_chip"), Sense::hover());
            tip(rh, "ReplayGain: mức tăng/giảm âm lượng ghi trong tag của bài này");
            y += 28.0;
        }
        crate::ui::common::theme::set_fs(fsb);
        // 3 nút: Thích, Thêm danh sách, Hiện trong thư mục.
        let by = if phone { y + 4.0 } else { y + 41.0 * sc };
        let (ar, as_) = self.fr.xf(nu, "n.act", "Khối 3 nút dưới ảnh bìa", Rect::from_center_size(pos2(ccx, by + 18.0), vec2(156.0, 36.0)));
        let bsz = vec2(40.0, 36.0) * as_;
        let liked = p.favs.has(&t.path);
        let r1 = Rect::from_center_size(pos2(ar.center().x - 58.0 * as_, ar.center().y), bsz);
        let r2 = Rect::from_center_size(ar.center(), bsz);
        let r3 = Rect::from_center_size(pos2(ar.center().x + 58.0 * as_, ar.center().y), bsz);
        if !phone { // v1.2.11: điện thoại bỏ 3 nút Thích / Thêm danh sách / Thư mục (nội dung xích lên)
        let hr = ui.interact(r1, ui.id().with("np_like"), Sense::click());
        if hr.hovered() { ui.painter().rect_filled(r1, 8.0, pal.dim.gamma_multiply(0.15)); }
        draw_heart(ui.painter(), r1.center(), 22.0 * as_, liked, pal.text);
        if tip(hr, if liked { "Bỏ Thích bài này" } else { "Thích bài này (lưu vào Đã thích)" }).clicked() { like = true; }
        if tip(gbtn(ui, r2, Icon::Plus, pal.text, "np_add", 18.0 * as_), "Thêm bài đang phát vào một danh sách phát (hoặc tạo danh sách mới)").clicked() { self.pl_open = !self.pl_open; }
        if tip(gbtn(ui, r3, Icon::Folder, pal.text, "np_dir", 18.0 * as_), "Mở thư mục chứa tệp nhạc này trong File Explorer").clicked() { shell::reveal(&t.path); }
        if self.pl_open {
            let mut close = ui.input(|i| i.key_pressed(egui::Key::Escape));
            egui::Area::new(egui::Id::new("np_pl_menu")).order(egui::Order::Foreground).fixed_pos(pos2(r2.left(), r2.bottom() + 6.0)).show(ui.ctx(), |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.set_min_width(180.0);
                    for (k, l) in p.lists.items.iter().enumerate() {
                        if ui.button(l.name.as_str()).clicked() { pl_add = Some(Some(k)); close = true; }
                    }
                    if ui.button("+ Danh sách mới").clicked() { pl_add = Some(None); close = true; }
                });
            });
            if close { self.pl_open = false; }
        }
        }

        // ---------- Cột phải: tên bài, tab, nội dung ----------
        let rx0n = full.left() + left_w + full.width() * 0.005;
        let (tx0, rx0, rx1, top) = if phone { (cover.right() + 14.0, full.left() + 12.0, full.right() - 12.0, cover.top() + (side - 84.0).max(0.0) * 0.5) } else { (rx0n, rx0n, full.right() - 52.0, full.top() + 42.0 * sc) };
        let (tfs, afs, bfs) = if phone { (24.0_f32, 17.0_f32, 14.0_f32) } else { (60.0 * sc.max(0.75), 26.0, 18.0) };
        // 3 dòng đầu cột phải (tên bài / nghệ sĩ / album · năm) là 3 khối riêng, dời và đổi cỡ được ở Tùy chỉnh giao diện.
        // v0.6.14: tên bài / nghệ sĩ / album · năm là 3 khu chữ RIÊNG (cỡ + độ đậm): f.fsntitle, f.fsnartist, f.fsnalbum
        let zt = |k: &str| crate::ui::common::theme::set_zone(fsb, nu.layout.get(k));
        let hw = (rx1 - tx0).max(60.0);
        zt("f.fsntitle");
        let th = ui.painter().layout_no_wrap("Ag".into(), bold(tfs), pal.text).size().y;
        zt("f.fsnartist");
        let ah = ui.painter().layout_no_wrap("Ag".into(), semi(afs), pal.text).size().y.max(afs - 2.0);
        zt("f.fsnalbum");
        let bh = ui.painter().layout_no_wrap("Ag".into(), crate::ui::common::theme::plain(bfs), pal.text).size().y.max(bfs + 2.0);
        let (tr, ts) = self.fr.xf_wh(nu, "n.title", "f.ntitle", "Tên bài hát", Rect::from_min_size(pos2(tx0, top), vec2(hw, th)));
        let (ar2, as2) = self.fr.xf_wh(nu, "n.artist", "f.nartist", "Tên nghệ sĩ", Rect::from_min_size(pos2(tx0, top + th + 8.0), vec2(hw, ah)));
        let (br2, bs2) = self.fr.xf_wh(nu, "n.album", "f.nalbum", "Album và năm", Rect::from_min_size(pos2(tx0, top + th + 8.0 + ah + 3.0), vec2(hw, bh)));
        ui.scope_builder(UiBuilder::new().max_rect(tr), |ui| {
            zt("f.fsntitle");
            ui.add(egui::Label::new(RichText::new(t.title.as_str()).font(bold(tfs * ts)).color(pal.text)).truncate()); // 0.0.37: tên bài đúng màu chữ chính
        });
        ui.scope_builder(UiBuilder::new().max_rect(ar2), |ui| {
            zt("f.fsnartist");
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                let parts = split_artists(&t.artist);
                let fa = semi(afs * as2);
                if parts.is_empty() { ui.label(RichText::new(t.artist.as_str()).font(fa.clone()).color(pal.text.gamma_multiply(0.86))); }
                for (k, a) in parts.iter().enumerate() {
                    if k > 0 { ui.label(RichText::new(", ").font(fa.clone()).color(pal.text.gamma_multiply(0.86))); }
                    if link(ui, a, fa.clone(), pal.text.gamma_multiply(0.86), pal.text, &format!("Xem tất cả bài hát của {}", a)) { meta_go = Some((0, a.clone())); }
                }
            });
        });
        ui.scope_builder(UiBuilder::new().max_rect(br2), |ui| {
            zt("f.fsnalbum");
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                let f = crate::ui::common::theme::plain(bfs * bs2);
                if !t.album.is_empty() && link(ui, &t.album, f.clone(), pal.dim, pal.text, &format!("Xem tất cả bài hát trong album {}", t.album)) { meta_go = Some((1, t.album.clone())); }
                if t.year > 0 {
                    if !t.album.is_empty() { ui.label(RichText::new(" · ").font(f.clone()).color(pal.dim)); }
                    let ys = t.year.to_string();
                    if link(ui, &ys, f, pal.dim, pal.text, &format!("Xem tất cả bài hát phát hành năm {}", ys)) { meta_go = Some((2, ys)); }
                }
            });
        });
        crate::ui::common::theme::set_zone(fsb, nu.layout.get("f.fsntab"));
        // Hàng tab (gạch chân tab đang chọn) + công cụ lời bên phải.
        if phone { ui.painter().line_segment([pos2(full.left() + 16.0, y + 7.0), pos2(full.right() - 16.0, y + 7.0)], egui::Stroke::new(1.0_f32, pal.dim.gamma_multiply(0.35))); } // v1.2.11: gạch mỏng ngăn khung thông số và hàng tab
        let ty = if phone { y + 12.0 } else { top + 150.0 * sc.max(0.8) + 18.0 };
        let trow = Rect::from_min_max(pos2(rx0, ty), pos2(rx1, ty + 40.0));
        let mut x = rx0 + 14.0;
        let labels: [(&str, &str); 4] = [("Lời bài hát", "Xem lời bài hát chạy theo nhạc"), ("Tiếp theo", "Xem các bài sắp phát"), ("Thông tin", "Thông tin chất lượng bài: Lossless thật hay giả, cutoff, dải động, phổ đồ, đường cong phổ, phân bổ bit"), ("Sửa lời", "Sửa hoặc thêm lời cho bài này (lưu thành file .lrc cùng tên cạnh file nhạc, không đụng file nhạc)")];
        let labels = &labels[..if phone { 3 } else { 4 }]; // điện thoại: bỏ tab Sửa lời
        // v0.6.2: cửa sổ hẹp thì 4 tab KHÔNG đè lên công cụ lời: thu khe giữa các tab (34 -> 12 px), còn chật thì bớt công cụ (mức 1: bỏ "− giây +"; mức 2: chỉ giữ Toàn màn hình).
        let sum_w: f32 = labels.iter().map(|(lb, _)| ui.painter().layout_no_wrap((*lb).to_string(), crate::ui::common::theme::plain(18.0), pal.dim).size().x).sum();
        let off_w = ui.painter().layout_no_wrap(format!("{:.1} giây", off), crate::ui::common::theme::plain(17.0), pal.dim).size().x;
        let tools_w = [34.0 + 34.0 + 38.0 + off_w + 11.0 + 28.0, 68.0, 34.0];
        let lv: usize = if self.tab != 0 { 0 } else { (0..3).find(|&l| trow.width() - tools_w[l] - 12.0 - 14.0 - sum_w - 3.0 * 12.0 >= 0.0).unwrap_or(2) };
        let tgap = if self.tab != 0 { 34.0 } else { ((trow.width() - tools_w[lv] - 12.0 - 14.0 - sum_w) / 3.0).clamp(12.0, 34.0) };
        for (k, (lb, tp)) in labels.iter().enumerate() {
            let sel = k as u8 == self.tab && k < 3;
            let g0 = ui.painter().layout_no_wrap((*lb).to_string(), crate::ui::common::theme::plain(18.0), pal.dim);
            let (r, ts) = self.fr.xf(nu, TAB_IDS[k].0, TAB_IDS[k].1, Rect::from_min_size(pos2(x - 6.0, ty), vec2(g0.size().x + 12.0, 36.0)));
            let resp = ui.interact(r, ui.id().with(("np_tab", k)), Sense::click());
            let col = if sel || resp.hovered() { pal.text } else { pal.dim };
            let sel_font = sel || resp.hovered();
            let g = ui.painter().layout_no_wrap((*lb).to_string(), if sel_font { semi(18.0 * ts) } else { crate::ui::common::theme::plain(18.0 * ts) }, col);
            ui.painter().galley(pos2(r.center().x - g.size().x * 0.5, r.center().y - g.size().y * 0.5), g, col);
            if resp.hovered() && !sel { ui.painter().rect_filled(Rect::from_min_max(r.min, pos2(r.right(), ty + 39.0)), 6.0, pal.accent.gamma_multiply(0.10)); }
            if sel { ui.painter().rect_filled(Rect::from_min_max(pos2(r.left() + 6.0, ty + 38.0), pos2(r.right() - 6.0, ty + 40.0)), 1.0, pal.accent); } // CSS .st::after: cách mép 12, cao 2, sát đường kẻ
            if tip(resp, tp).clicked() { if k < 3 { self.tab = k as u8; } else { open_edit = true; } }
            x += g0.size().x + tgap;
        }
        crate::ui::common::theme::set_fs(fsb);
        ui.painter().line_segment([pos2(rx0, ty + 39.0), pos2(rx1, ty + 39.0)], Stroke::new(1.0_f32, pal.line));
        if self.tab == 0 {
            // Công cụ lời: − độ trễ + | Reset | Toàn màn hình (Karaoke)
            let mut xr = trow.right();
            let cy = ty + 18.0;
            let sq = vec2(28.0, 28.0);
            let nat_full = Rect::from_center_size(pos2(xr - 14.0, cy), sq); xr -= 34.0;
            let nat_rst = Rect::from_center_size(pos2(xr - 14.0, cy), sq); if lv < 2 { xr -= 34.0; }
            let nat_plus = Rect::from_center_size(pos2(xr - 14.0, cy), sq); xr -= 38.0;
            let g = ui.painter().layout_no_wrap(format!("{:.1} giây", off), crate::ui::common::theme::plain(17.0), pal.dim);
            if lv == 0 { ui.painter().galley(pos2(xr - g.size().x, cy - g.size().y * 0.5), g.clone(), pal.dim); }
            xr -= g.size().x + 11.0;
            let nat_minus = Rect::from_center_size(pos2(xr - 14.0, cy), sq);
            let (r_full, s_full) = self.fr.xf(nu, "n.ly.full", "Nút Karaoke toàn màn hình", nat_full);
            let (r_rst, s_rst) = self.fr.xf(nu, "n.ly.reset", "Nút Reset lời", nat_rst);
            let (r_plus, s_plus) = self.fr.xf(nu, "n.ly.plus", "Nút Tăng độ trễ lời", nat_plus);
            let (r_minus, s_minus) = self.fr.xf(nu, "n.ly.minus", "Nút Giảm độ trễ lời", nat_minus);
            let step = if ui.input(|i| i.modifiers.shift) { 0.5 } else { 0.1 };
            let hit = |ui: &mut Ui, r: Rect, s: &str, id: &str, k: f32| -> Response {
                let resp = ui.interact(r, ui.id().with(id), Sense::click());
                if resp.hovered() { ui.painter().rect_filled(r, 8.0, pal.dim.gamma_multiply(0.15)); }
                ui.painter().text(r.center(), Align2::CENTER_CENTER, s, crate::ui::common::theme::plain(18.0 * k), pal.dim);
                resp
            };
            if lv == 0 && tip(hit(ui, r_minus, "−", "ly_m", s_minus), "Giảm độ trễ: lời hiện sớm hơn 0,1 giây (giữ Shift: 0,5 giây)").clicked() { off_change = Some(((off - step) * 10.0).round() / 10.0); }
            if lv == 0 && tip(hit(ui, r_plus, "+", "ly_p", s_plus), "Tăng độ trễ: lời hiện muộn hơn 0,1 giây (giữ Shift: 0,5 giây)").clicked() { off_change = Some(((off + step) * 10.0).round() / 10.0); }
            if lv < 2 && tip(gbtn(ui, r_rst, Icon::Reset, pal.text, "ly_r", 15.0 * s_rst), "Reset lời: đặt độ trễ về 0.0 giây").clicked() { off_change = Some(0.0); }
            if self.lyr.as_ref().map_or(false, |l| l.synced) && tip(gbtn(ui, r_full, Icon::Full, pal.text, "ly_f", 15.0 * s_full), "Chế độ Karaoke toàn màn hình (Esc để thoát)").clicked() { kara = true; }
        }
        let body_n = Rect::from_min_max(pos2(rx0, ty + 46.0), pos2(rx1, full.bottom() - 16.0));
        let body = if self.tab == 0 { self.fr.xf_frame(nu, "n.lyr", "Khung lời bài hát", body_n) } else { body_n };
        ui.scope_builder(UiBuilder::new().max_rect(body), |ui| {
            if self.tab == 0 {
                match &self.lyr {
                    None if self.ly_wait => {}
                    None => { ui.add_space(20.0); ui.label(RichText::new("Bài này chưa có lời (đọc từ tag của file nhạc, hoặc file .lrc cùng tên).").size(16.0).color(pal.dim)); }
                    Some(l) if l.synced => {
                        let area = ui.max_rect();
                        ui.allocate_rect(area, Sense::hover());
                        if let Some(k) = self.lv.show(ui, pal, l, p.pos, off, p.dur(), area) { seek_to = Some(l.lines[k].0 + off); }
                    }
                    Some(l) => {
                        ScrollArea::vertical().id_salt("lyrics").auto_shrink([false, false]).show(ui, |ui| {
                            ui.add_space(10.0);
                            for (_, txt) in l.lines.iter() { ui.label(RichText::new(txt.as_str()).size(17.0).color(pal.text.gamma_multiply(0.86))); ui.add_space(4.0); }
                        });
                    }
                }
            } else if self.tab == 2 {
                let fname = self.want.as_ref().and_then(|w| w.file_name()).map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
                super::hires_view::show(ui, pal, self.want.as_deref()); // v1.3.0: xác thực Hi-Res
                spec_view::show(ui, pal, rep.as_deref(), self.spg_tex.as_ref(), &mut self.chart, &fname, &mut rerun, self.a_busy.is_some());
            } else if !up.is_empty() {
              ScrollArea::vertical().id_salt("upnext").auto_shrink([false, false]).show(ui, |ui| { // v1.2.5: danh sách cuộn trong khung, không tràn xuống thanh phát
                ui.add_space(14.0);
                ui.label(RichText::new(if p.shuffle { "SẮP PHÁT · NGẪU NHIÊN" } else { "SẮP PHÁT" }).size(crate::ui::common::theme::fz(13.0)).strong().color(pal.dim));
                ui.add_space(8.0);
                for &i in &up {
                    let Some(u) = p.tracks.get(i) else { continue };
                    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), if phone { 56.0 } else { 80.0 * sc.max(0.8) }), Sense::click());
                    if resp.hovered() { ui.painter().rect_filled(rect, 10.0, pal.line.gamma_multiply(0.6)); }
                    let th = rect.height() - 12.0;
                    let tr = Rect::from_min_size(pos2(rect.left() + 6.0, rect.top() + 6.0), vec2(th, th));
                    match thumbs.get(&u.path) {
                        Some(tex) => { ui.painter().image(tex.id(), tr, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE); }
                        None => { ui.painter().rect_filled(tr, 8.0, pal.line); }
                    }
                    let pt = ui.painter_at(Rect::from_min_max(rect.min, pos2(rect.right() - 64.0, rect.bottom())));
                    let (f1, f2, d1, d2) = if phone { (15.0, 12.5, 17.0, 3.0) } else { (20.0, 15.0, 22.0, 6.0) }; // v1.2.8: điện thoại hàng gọn hơn
                    pt.text(pos2(tr.right() + 12.0, rect.center().y - d1), Align2::LEFT_TOP, &u.title, bold(f1), pal.text);
                    pt.text(pos2(tr.right() + 12.0, rect.center().y + d2), Align2::LEFT_TOP, &u.artist, crate::ui::common::theme::plain(f2), pal.dim);
                    ui.painter().text(pos2(rect.right() - 12.0, rect.center().y), Align2::RIGHT_CENTER, &u.dur_text, crate::ui::common::theme::plain(f2), pal.dim);
                    if tip(resp, "Phát ngay bài này").clicked() { go = Some(i); }
                }
              });
            }
        });
        if rerun { if let Some(w) = self.want.clone() { crate::library::speccache::forget(&w); self.reports.pop(&w); self.spg_tex = None; self.spg_asked = None; } }
        if kara { self.karaoke = true; }
        if let (Some(v), Some(w)) = (off_change, self.want.clone()) { if v == 0.0 { self.offs.remove(&w); } else { self.offs.insert(w, v.clamp(-30.0, 30.0)); } }
        if open_edit { if self.edit.is_some() { self.edit = None; } else { self.edit = Some(LyEdit::new(self.lyr.as_ref().map(|l| l.to_text()).unwrap_or_default(), t.path.clone(), &t.title, &t.artist, &t.album)); } } // bấm lại tab Sửa lời để tắt
        if let Some(ed) = self.edit.as_mut() {
            let title = t.title.clone();
            match lyric_edit::window(ui.ctx(), pal, ed, p, nu, &title, off) {
                Act::Close => self.edit = None,
                Act::Save => {
                    let text = ed.text.clone();
                    match self.want.clone().map(|w| lyrics::save(&w, &text)) {
                        Some(Ok(())) => { self.edit = None; self.lyr = lyrics::parse(&text); self.lv.reset(); if self.lyr.is_none() { self.tab = 1; } }
                        Some(Err(e)) => { ed.err = Some(e); }
                        None => {}
                    }
                }
                Act::None => {}
            }
        }
        if like { if let Some(i) = p.cur { if i < p.tracks.len() { p.favs.toggle(&p.tracks[i].path); } } }
        if let Some(a) = pl_add {
            if let Some(i) = p.cur {
                if i < p.tracks.len() { let k = match a { Some(k) => k, None => p.lists.new_list() }; p.lists.add(k, &p.tracks[i].path); }
            }
        }
        if let Some(t) = seek_to { p.seek(t); }
        if let Some(i) = go { p.play(i); }
        meta_go
    }
}
