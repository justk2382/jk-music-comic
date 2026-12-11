//! Thuộc: Thư viện nhạc > panel thông tin bài hát bên phải danh sách bài (v0.8.17; v0.8.26: bìa bo góc, chip thông số, nút lưới 2x2, thanh Lưu tag cố định đáy, nút Tìm lyric). Làm: bìa + cỡ bìa + nút Đổi ảnh / Xuất file / Tìm Online, các ô tag sửa được (tên bài, nghệ sĩ, album, năm, thể loại, ghi chú, ReplayGain), nút Lưu tag và Xóa bài (vào Thùng rác, hỏi lại). Đọc / ghi tag chạy luồng nền. Không làm: ghi file (library/tagwrite.rs), danh sách bài (lib_views.rs).
use super::*;
use crate::library::{lyrics, tagwrite::{self, Fields, Info as TagInfo, Tech}};
use crate::{input::esc::{self, Ov}, ui::now::lyric_find::Find};
use crate::ui::common::theme::{plain, semi};
use crossbeam_channel::{unbounded, Receiver};

pub const PANEL_W: f32 = 300.0;

#[derive(Default)]
pub struct InfoPanel {
    pub sel: Option<PathBuf>,           // bài được bấm chọn (None = theo bài đang phát)
    shown: Option<PathBuf>,             // bài đang nạp / hiển thị
    f: Fields, orig: Fields, cover: Option<(u32, u32, usize)>, loaded: bool,
    rx_load: Option<Receiver<Result<TagInfo, String>>>, rx_save: Option<Receiver<Result<(), String>>>, rx_pick: Option<Receiver<Option<PathBuf>>>, cover_job: bool, ask: Option<PathBuf>, // ask = bài vừa bấm sang khi còn sửa dở (hỏi Lưu / Bỏ / Ở lại)
    msg: Option<(bool, String)>,        // (là lỗi?, chữ)
    confirm: bool, rescan: bool,
    cov: crate::ui::library::lib_cover::CoverSearch, // v0.8.20: bảng Tìm ảnh bìa Online
    tech: Tech,                          // v0.8.25: định dạng / dung lượng / bit / kHz / kbps (chỉ đọc)
    ly: Option<Find>,                    // v0.8.25: bảng Tìm lyric cho bài đang xem
}

fn kb(n: usize) -> String { if n >= 1_048_576 { format!("{:.1} MB", n as f64 / 1_048_576.0) } else { format!("{} KB", (n + 512) / 1024) } }

impl InfoPanel {
    /// Việc quét lại thư viện đang chờ (sau khi ghi tag / xóa bài); gọi một lần mỗi khung.
    pub fn take_rescan(&mut self) -> bool { std::mem::take(&mut self.rescan) }

    fn load(&mut self, path: PathBuf, ctx: &egui::Context) {
        self.shown = Some(path.clone()); self.loaded = false; self.msg = None; self.confirm = false;
        self.f = Fields::default(); self.orig = Fields::default(); self.cover = None; self.rx_save = None; self.tech = Tech::default(); self.ly = None;
        let (tx, rx) = unbounded();
        let c = ctx.clone();
        std::thread::spawn(move || { let _ = tx.send(tagwrite::read_info(&path)); c.request_repaint(); });
        self.rx_load = Some(rx);
    }

    fn poll(&mut self, ctx: &egui::Context, thumbs: &mut Thumbs) {
        let r = self.rx_load.as_ref().and_then(|rx| rx.try_recv().ok());
        if let Some(r) = r {
            self.rx_load = None;
            match r { Ok(i) => { self.f = i.f.clone(); self.orig = i.f; self.cover = i.cover; self.tech = i.tech; self.loaded = true; } Err(e) => self.msg = Some((true, format!("Không đọc được tag: {e}"))) }
        }
        let r = self.rx_pick.as_ref().and_then(|rx| rx.try_recv().ok());
        if let Some(r) = r {
            self.rx_pick = None;
            if let (Some(img), Some(path)) = (r, self.shown.clone()) {
                let (tx, rx2) = unbounded();
                let c = ctx.clone();
                std::thread::spawn(move || { let _ = tx.send(tagwrite::set_cover_from_file(&path, &img)); c.request_repaint(); });
                self.rx_save = Some(rx2); self.cover_job = true; self.msg = None;
            }
        }
        let r = self.rx_save.as_ref().and_then(|rx| rx.try_recv().ok());
        if let Some(r) = r {
            self.rx_save = None;
            let was_cover = std::mem::take(&mut self.cover_job);
            match r {
                Ok(()) => {
                    self.rescan = true;
                    if was_cover { thumbs.clear(); if let Some(pp) = self.shown.clone() { self.load(pp, ctx); } self.msg = Some((false, "Đã đổi bìa".into())); }
                    else { self.orig = self.f.clone(); self.msg = Some((false, "Đã lưu tag".into())); if let Some(w) = self.ask.take() { self.load(w, ctx); self.msg = Some((false, "Đã lưu tag bài trước".into())); } }
                }
                Err(e) => self.msg = Some((true, format!("Không lưu được (đang phát hoặc bị khóa?): {e}"))),
            }
        }
    }

    pub fn cover_open(&self) -> bool { self.cov.open }

    /// Vẽ bảng Tìm ảnh bìa Online (gọi mỗi khung từ lib_page). True = vừa ghi bìa mới: nơi gọi quét lại thư viện.
    pub fn cover_ui(&mut self, ctx: &egui::Context, pal: &Palette, thumbs: &mut Thumbs) -> bool {
        if !self.cov.ui(ctx, pal) { return false; }
        thumbs.clear();
        if self.f == self.orig { if let Some(pp) = self.shown.clone() { self.load(pp, ctx); } } // đang sửa dở tag thì giữ nguyên, không nạp lại
        self.msg = Some((false, "Đã đổi bìa".into()));
        true
    }

    /// Kiểu ô nhập / nút trong panel: bo góc 8, nền xám nhạt theo màu app, không viền.
    fn style(ui: &mut Ui, pal: &Palette) {
        let v = ui.visuals_mut();
        v.extreme_bg_color = pal.line.gamma_multiply(0.4);
        let r = egui::CornerRadius::same(8);
        for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.noninteractive, &mut v.widgets.open] { w.corner_radius = r; }
        v.widgets.inactive.weak_bg_fill = pal.line.gamma_multiply(0.55);
        v.widgets.inactive.bg_stroke = egui::Stroke::NONE;
        v.widgets.hovered.weak_bg_fill = pal.line;
        v.widgets.hovered.bg_stroke = egui::Stroke::NONE;
    }

    /// Vẽ `add` trong khối rộng `fw`, căn giữa panel (ô nhập / nút không dài hết khung).
    fn centered<R>(ui: &mut Ui, pad: f32, fw: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
        let x0 = ui.cursor().left() + pad;
        ui.scope_builder(egui::UiBuilder::new().max_rect(Rect::from_min_size(egui::pos2(x0, ui.cursor().top()), vec2(fw, 100000.0))).layout(egui::Layout::top_down(egui::Align::Min)), add).inner
    }

    /// Thông số kỹ thuật dạng "chip" bo tròn, căn giữa, tự xuống dòng; thiếu dữ liệu thì không hiện chip đó.
    fn chips(&self, ui: &mut Ui, pal: &Palette, w: f32, fw: f32) {
        let t = &self.tech;
        let mut items: Vec<(String, &'static str, bool)> = vec![];
        if !t.ext.is_empty() { items.push((t.ext.to_uppercase(), "Định dạng file nhạc", true)); }
        if let Some(b) = t.bits { items.push((format!("{b}-bit"), "Độ sâu bit của âm thanh", false)); }
        if let Some(h) = t.hz { items.push((if h % 1000 == 0 { format!("{} kHz", h / 1000) } else { format!("{:.1} kHz", h as f32 / 1000.0) }, "Tần số lấy mẫu", false)); }
        if let Some(k) = t.kbps { items.push((format!("{k} kbps"), "Tốc độ bit trung bình của bài", false)); }
        if t.size > 0 { items.push((kb(t.size as usize), "Dung lượng file nhạc", false)); }
        if items.is_empty() { return; }
        let (h, gap, px) = (22.0_f32, 6.0_f32, 9.0_f32);
        let font = semi(11.5);
        let ws: Vec<f32> = items.iter().map(|(s, _, _)| ui.painter().layout_no_wrap(s.clone(), font.clone(), pal.text).size().x + 2.0 * px).collect();
        let mut rows: Vec<Vec<usize>> = vec![vec![]];
        let mut cur = 0.0_f32;
        for (i, wd) in ws.iter().enumerate() {
            let first = rows.last().map_or(true, |r| r.is_empty());
            let add = if first { *wd } else { gap + *wd };
            if !first && cur + add > fw { rows.push(vec![]); cur = *wd; } else { cur += add; }
            rows.last_mut().unwrap().push(i);
        }
        let (rect, _) = ui.allocate_exact_size(vec2(w, rows.len() as f32 * (h + gap) - gap), Sense::hover());
        for (ri, row) in rows.iter().enumerate() {
            let total: f32 = row.iter().map(|&i| ws[i]).sum::<f32>() + gap * (row.len() as f32 - 1.0);
            let mut x = rect.center().x - total * 0.5;
            let y = rect.top() + ri as f32 * (h + gap);
            for &i in row {
                let r = Rect::from_min_size(egui::pos2(x, y), vec2(ws[i], h));
                ui.painter().rect_filled(r, 11.0, if items[i].2 { pal.accent.gamma_multiply(0.16) } else { pal.line.gamma_multiply(0.45) });
                ui.painter().text(r.center(), Align2::CENTER_CENTER, &items[i].0, font.clone(), pal.text);
                tip(ui.interact(r, ui.id().with(("info_chip", i)), Sense::hover()), items[i].1);
                x += ws[i] + gap;
            }
        }
    }

    pub fn lyric_open(&self) -> bool { self.ly.as_ref().map_or(false, |f| f.open) }

    /// Vẽ bảng Tìm lyric (gọi mỗi khung từ lib_page). Áp dụng lời = lưu `<tên bài>.lrc` cạnh file nhạc (không đụng file nhạc).
    pub fn lyric_ui(&mut self, ctx: &egui::Context, pal: &Palette) {
        let Some(f) = self.ly.as_mut() else { return };
        if !f.open { return; }
        if esc::hit(ctx, Ov::Lyric) { f.open = false; return; }
        let (mut applied, mut open) = (None, true);
        egui::Window::new("Tìm lyric").id(egui::Id::new("lib_lyric_win")).open(&mut open).collapsible(false).resizable(false)
            .fixed_size(vec2(680.0, 290.0)).anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0)).show(ctx, |ui| { applied = f.ui(ui, pal); });
        if !open { f.open = false; }
        if let (Some(t), Some(p)) = (applied, self.shown.clone()) {
            self.msg = Some(match lyrics::save(&p, &t) { Ok(()) => (false, "Đã lưu lời (file .lrc cạnh bài nhạc)".into()), Err(e) => (true, e) });
            if let Some(f) = self.ly.as_mut() { f.open = false; }
        }
    }

    fn field(ui: &mut Ui, pal: &Palette, label: &str, val: &mut String, tp: &str) {
        ui.label(RichText::new(label).font(plain(11.0)).color(pal.dim));
        tip(ui.add(TextEdit::singleline(val).desired_width(f32::INFINITY).font(plain(13.0)).margin(egui::Margin::symmetric(8, 5))), tp);
        ui.add_space(6.0);
    }

    pub fn ui(&mut self, ui: &mut Ui, pal: &Palette, p: &Player, thumbs: &mut Thumbs) {
        let want = self.sel.clone().or_else(|| p.cur_track().map(|t| t.path.clone()));
        if want != self.shown {
            let dirty = self.loaded && self.f != self.orig && self.shown.is_some();
            match want {
                Some(w) if dirty => self.ask = Some(w), // sửa dở: chưa chuyển, hỏi trước
                Some(w) => { self.ask = None; self.load(w, ui.ctx()); }
                None => { self.shown = None; self.loaded = false; }
            }
        } else { self.ask = None; }
        self.poll(ui.ctx(), thumbs);
        let Some(path) = self.shown.clone() else {
            ui.centered_and_justified(|ui| ui.label(RichText::new("Bấm một bài để xem và sửa thông tin").color(pal.dim)));
            return;
        };
        let is_cur = p.cur_track().map_or(false, |t| t.path == path);
        let busy = self.rx_save.is_some();
        let (mut save, mut keep, mut drop_ch, mut del, mut del_ok, mut clr, mut pick_img, mut export, mut online, mut lyric) = (false, false, false, false, false, false, false, false, false, false);
        let w = ui.available_width() - 4.0;
        let fw = (w - 8.0).clamp(120.0, 250.0); // ô nhập / nút không dài hết panel
        let pad = ((w - fw) * 0.5).max(0.0);
        let foot = if self.loaded { 46.0 + if self.ask.is_some() { 64.0 } else { 0.0 } + if self.msg.is_some() { 22.0 } else { 0.0 } } else { 0.0 }; // thanh Lưu tag cố định ở đáy
        ScrollArea::vertical().id_salt("info_panel").max_height((ui.available_height() - foot).max(120.0)).auto_shrink([false, false]).show(ui, |ui| {
            Self::style(ui, pal);
            // 1) Bìa vuông bo góc + kích thước bìa
            let side = fw.min(240.0);
            let (rect, _) = ui.allocate_exact_size(vec2(w, side), Sense::hover());
            let cr = Rect::from_center_size(rect.center(), vec2(side, side));
            match thumbs.get(&path) {
                Some(tex) => { egui::Image::new(egui::load::SizedTexture::new(tex.id(), tex.size_vec2())).uv(lw::cover_uv(tex.size_vec2())).fit_to_exact_size(cr.size()).corner_radius(14.0).paint_at(ui, cr); }
                None => { ui.painter().rect_filled(cr, 14.0, pal.line); ui.painter().text(cr.center(), Align2::CENTER_CENTER, "Chưa có bìa", plain(12.0), pal.dim); }
            }
            ui.add_space(6.0);
            let cover_txt = match self.cover { Some((cw, ch, n)) if cw > 0 => format!("{cw}×{ch} · {}", kb(n)), Some((_, _, n)) => kb(n), None if self.loaded => "Chưa có bìa nhúng".into(), None => String::new() };
            ui.vertical_centered(|ui| ui.label(RichText::new(cover_txt).font(plain(11.5)).color(pal.dim)));
            ui.add_space(6.0);
            // 2) Thông số kỹ thuật (chip)
            if self.loaded { self.chips(ui, pal, w, fw); ui.add_space(10.0); }
            // 3) Bốn nút hành động xếp lưới 2 x 2, đúng bằng bề rộng ô nhập
            Self::centered(ui, pad, fw, |ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                let bw = (fw - 6.0) / 2.0;
                let gb = |t: &str| egui::Button::new(RichText::new(t.to_string()).font(plain(12.5))).min_size(vec2(bw, 28.0));
                ui.horizontal(|ui| {
                    if tip(ui.add_enabled(!busy, gb("Đổi ảnh")), "Chọn ảnh từ máy làm bìa và ghi vào file nhạc").clicked() { pick_img = true; }
                    if tip(ui.add_enabled(self.cover.is_some(), gb("Xuất file")), "Lưu bìa này thành file ảnh cạnh bài nhạc rồi mở thư mục").clicked() { export = true; }
                });
                ui.horizontal(|ui| {
                    if tip(ui.add(gb("Tìm bìa Online")), "Tìm ảnh bìa trên Apple Music và Deezer rồi chọn ghi vào file").clicked() { online = true; }
                    if tip(ui.add(gb("Tìm lyric")), "Tìm lời bài này trên LRCLIB, NetEase, Lời Việt và trong tag; Áp dụng sẽ lưu file .lrc cạnh bài nhạc").clicked() { lyric = true; }
                });
            });
            if !self.loaded && self.rx_load.is_some() { ui.add_space(8.0); ui.label(RichText::new("Đang đọc tag...").font(plain(12.0)).color(pal.dim)); return; }
            if !self.loaded { if let Some((_, m)) = &self.msg { ui.label(RichText::new(m).font(plain(12.0)).color(Color32::from_rgb(214, 70, 70))); } return; }
            // 4) Vạch mảnh rồi các ô tag
            ui.add_space(10.0);
            let (lx, ly) = (ui.cursor().left() + pad, ui.cursor().top());
            ui.painter().hline(lx..=lx + fw, ly, egui::Stroke::new(1.0, pal.line));
            ui.add_space(12.0);
            Self::centered(ui, pad, fw, |ui| {
                Self::field(ui, pal, "Tên bài", &mut self.f.title, "Sửa tên bài (bấm Lưu tag để ghi vào file)");
                Self::field(ui, pal, "Nghệ sĩ", &mut self.f.artist, "Sửa nghệ sĩ; nhiều người cách nhau bằng dấu phẩy");
                Self::field(ui, pal, "Album", &mut self.f.album, "Sửa tên album");
                ui.columns(2, |c| {
                    Self::field(&mut c[0], pal, "Năm", &mut self.f.year, "Sửa năm phát hành (chỉ số)");
                    Self::field(&mut c[1], pal, "Thể loại", &mut self.f.genre, "Sửa thể loại");
                });
                Self::field(ui, pal, "Ghi chú", &mut self.f.comment, "Sửa ghi chú của bài");
                // ReplayGain ít dùng: thu gọn mặc định
                egui::CollapsingHeader::new(RichText::new("ReplayGain").font(plain(11.5)).color(pal.dim)).id_salt("rg_head").default_open(false).show(ui, |ui| {
                    ui.columns(2, |c| {
                        tip(c[0].add(TextEdit::singleline(&mut self.f.rg_gain).hint_text("Gain (dB)").desired_width(f32::INFINITY).font(plain(13.0)).margin(egui::Margin::symmetric(8, 5))), "Độ chỉnh âm lượng của bài, ví dụ -8.20 dB");
                        tip(c[1].add(TextEdit::singleline(&mut self.f.rg_peak).hint_text("Peak").desired_width(f32::INFINITY).font(plain(13.0)).margin(egui::Margin::symmetric(8, 5))), "Đỉnh tín hiệu của bài, ví dụ 1.000000");
                    });
                    ui.add_space(4.0);
                    let has_rg = !self.f.rg_gain.is_empty() || !self.f.rg_peak.is_empty();
                    if tip(ui.add_enabled(has_rg, egui::Button::new(RichText::new("Xóa thông số ReplayGain").font(plain(12.0))).small()), "Xóa trắng hai ô ReplayGain (bấm Lưu tag để ghi vào file)").clicked() { clr = true; }
                });
                ui.add_space(8.0);
            });
        });
        // 5) Thanh đáy cố định: nhắc sửa dở, thông báo, Lưu tag (nổi bật khi có thay đổi) + Xóa bài
        if self.loaded {
            ui.add_space(6.0);
            Self::centered(ui, pad, fw, |ui| {
                Self::style(ui, pal);
                ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                let red = Color32::from_rgb(214, 70, 70);
                if self.ask.is_some() {
                    ui.label(RichText::new("Bạn đang sửa dở bài này. Chuyển sang bài mới?").font(plain(12.0)).color(red));
                    ui.horizontal_wrapped(|ui| {
                        if tip(ui.add_enabled(!busy, egui::Button::new(RichText::new("Lưu rồi chuyển").font(plain(12.0))).small()), "Ghi tag đang sửa vào file rồi chuyển sang bài mới").clicked() { save = true; }
                        if tip(ui.add(egui::Button::new(RichText::new("Bỏ thay đổi").font(plain(12.0))).small()), "Bỏ phần đang sửa và chuyển sang bài mới").clicked() { drop_ch = true; }
                        if tip(ui.add(egui::Button::new(RichText::new("Ở lại").font(plain(12.0))).small()), "Quay lại bài đang sửa").clicked() { keep = true; }
                    });
                }
                if let Some((err, m)) = &self.msg { ui.label(RichText::new(m).font(plain(12.0)).color(if *err { red } else { pal.dim })); }
                let dirty = self.f != self.orig;
                if self.confirm {
                    let bw = (fw - 6.0) / 2.0;
                    ui.horizontal(|ui| {
                        if tip(ui.add(egui::Button::new(RichText::new("Hủy").font(plain(13.0))).min_size(vec2(bw, 32.0))), "Không xóa").clicked() { self.confirm = false; }
                        if tip(ui.add(egui::Button::new(RichText::new("Xóa thật").font(semi(13.0)).color(red)).min_size(vec2(bw, 32.0))), "Chuyển file này vào Thùng rác (khôi phục được)").clicked() { del_ok = true; }
                    });
                } else {
                    ui.horizontal(|ui| {
                        let on = dirty && !busy;
                        let mut b = egui::Button::new(RichText::new(if busy { "Đang lưu..." } else { "Lưu tag" }).font(semi(13.0)).color(if on { pal.bg } else { pal.dim })).min_size(vec2(fw - 82.0 - 6.0, 32.0));
                        if on { b = b.fill(pal.accent); }
                        if tip(ui.add_enabled(on, b), "Ghi các ô trên vào file nhạc").clicked() { save = true; }
                        if tip(ui.add_enabled(!is_cur && !busy, egui::Button::new(RichText::new("Xóa bài").font(plain(13.0)).color(red)).min_size(vec2(82.0, 32.0))), if is_cur { "Bài đang phát, hãy chuyển sang bài khác rồi xóa" } else { "Xóa file nhạc này (vào Thùng rác, hỏi lại trước)" }).clicked() { del = true; }
                    });
                }
            });
        }
        if pick_img { let (tx, rx) = unbounded(); crate::platform::filedlg::pick_image(tx, ui.ctx().clone()); self.rx_pick = Some(rx); }
        if export {
            match tagwrite::cover_bytes(&path) {
                Some((d, ext)) => {
                    let out = path.with_extension(ext);
                    let out = if out.exists() { path.with_file_name(format!("{}-bia.{}", path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default(), ext)) } else { out };
                    match std::fs::write(&out, d) { Ok(()) => { shell::reveal(&out); self.msg = Some((false, "Đã xuất bìa cạnh bài nhạc".into())); } Err(e) => self.msg = Some((true, e.to_string())) }
                }
                None => self.msg = Some((true, "Bài chưa có bìa nhúng".into())),
            }
        }
        if lyric { let mut f = Find::new(path.clone(), self.f.title.trim(), self.f.artist.trim(), self.f.album.trim()); f.toggle(ui.ctx()); self.ly = Some(f); }
        if online { self.cov.open_for(path.clone(), crate::library::covsearch::default_query(&self.f.artist, &self.f.album, &self.f.title), ui.ctx()); }
        if keep { self.sel = self.shown.clone(); self.ask = None; }
        if drop_ch { if let Some(w) = self.ask.take() { self.load(w, ui.ctx()); } }
        if clr { self.f.rg_gain.clear(); self.f.rg_peak.clear(); }
        if del { self.confirm = true; }
        if del_ok {
            self.confirm = false;
            match crate::platform::shell::recycle(&path) {
                Ok(()) => { self.sel = None; self.shown = None; self.msg = None; self.rescan = true; }
                Err(e) => self.msg = Some((true, e)),
            }
        }
        if save {
            let (tx, rx) = unbounded();
            let (f, pp, c) = (self.f.clone(), path, ui.ctx().clone());
            std::thread::spawn(move || { let _ = tx.send(tagwrite::write_fields(&pp, &f)); c.request_repaint(); });
            self.rx_save = Some(rx); self.msg = None;
        }
    }
}
