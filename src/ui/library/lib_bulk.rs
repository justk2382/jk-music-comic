//! Thuộc: Thư viện nhạc > Công cụ hàng loạt. Làm: cửa sổ 3 việc (Tải bìa, Điền thể loại, Xóa cụm chữ) cho các bài đang xem: Bước 1 tìm / xem trước (chưa ghi), Bước 2 hỏi xác nhận rồi ghi vào file; danh sách kết quả ảo hóa. Không làm: tìm mạng và ghi tag (library/bulk.rs, tagwrite.rs).
use crate::{input::esc::{self, Ov}, library::{bulk::{self, BTrack, Job, Kind, Msg, Row, St}, covsearch::{self, Thumb}, thumbs::Thumbs}, ui::{common::{theme::Palette, tooltip::tip}, library::lib_cover::CoverSearch}};
use crossbeam_channel::{unbounded, Receiver};
use egui::{pos2, vec2, Align2, Color32, Rect, RichText, ScrollArea, Sense, TextEdit};
use std::collections::HashMap;
use std::sync::atomic::Ordering;

/// Nhóm bài "không tìm thấy thể loại" theo nghệ sĩ chính: gán tay một lần cho cả nhóm.
struct Grp { name: String, idx: Vec<usize>, on: bool, val: String }

#[derive(Clone, Copy, PartialEq)]
enum Ph { Idle, Scanning, Review, Applying }

pub struct Bulk {
    pub open: bool, kind: Kind, tracks: Vec<BTrack>, genres: Vec<String>, input: String, overwrite: bool,
    rows: Vec<Row>, job: Option<Job>, ph: Ph, prog: (usize, usize), msg: String, ask: bool, changed: bool, stale: bool,
    cov: CoverSearch, prop: HashMap<usize, egui::TextureHandle>, ths: Vec<(Receiver<(usize, Option<Thumb>)>, Vec<usize>)>, edit_row: Option<usize>, groups: Vec<Grp>, // v0.8.22: nhóm gán tay thể loại; v0.8.21: cột Đề xuất (ảnh nhỏ) + chọn ảnh khác cho một dòng
}

impl Bulk {
    pub fn new() -> Self { Self { open: false, kind: Kind::Cover, tracks: vec![], genres: vec![], input: String::new(), overwrite: false, rows: vec![], job: None, ph: Ph::Idle, prog: (0, 0), msg: String::new(), ask: false, changed: false, stale: false, cov: CoverSearch::default(), prop: HashMap::new(), ths: vec![], edit_row: None, groups: vec![] } }

    /// Mở cửa sổ cho danh sách bài đang xem (chụp một lần lúc mở, không tính trong vòng vẽ).
    pub fn open_with(&mut self, tracks: Vec<BTrack>, genres: Vec<String>, kind: Kind) {
        if self.open { return self.close(); }
        *self = Self { open: true, tracks, genres, kind, ..Self::new() };
    }
    pub fn cov_open(&self) -> bool { self.cov.open }
    pub fn close(&mut self) {
        if let Some((_, st)) = &self.job { st.store(true, Ordering::Relaxed); }
        self.open = false; self.job = None; self.rows.clear(); self.tracks.clear(); self.prop.clear(); self.ths.clear(); self.groups.clear(); self.cov.close();
    }
    fn busy(&self) -> bool { matches!(self.ph, Ph::Scanning | Ph::Applying) }

    fn reset_view(&mut self) { self.rows.clear(); self.prop.clear(); self.ths.clear(); self.groups.clear(); self.ph = Ph::Idle; self.msg.clear(); self.ask = false; }

    /// Tải ảnh nhỏ cột Đề xuất cho các dòng `idx` (nền, 6 luồng).
    fn load_prop(&mut self, idx: Vec<usize>, ctx: &egui::Context) {
        if idx.is_empty() { return; }
        let urls: Vec<String> = idx.iter().map(|&i| covsearch::thumb_of(&self.rows[i].val)).collect();
        let (tx, rx) = unbounded();
        covsearch::load_thumbs(urls, tx, ctx.clone());
        self.ths.push((rx, idx));
    }

    fn poll_th(&mut self, ctx: &egui::Context) {
        let mut got = Vec::new();
        for (rx, map) in &self.ths { while let Ok((k, th)) = rx.try_recv() { if let Some(&i) = map.get(k) { got.push((i, th)); } } }
        for (i, th) in got {
            if let Some((w, h, rgba)) = th { self.prop.insert(i, ctx.load_texture(format!("bk{i}"), egui::ColorImage::from_rgba_unmultiplied([w, h], &rgba), egui::TextureOptions::LINEAR)); }
        }
    }

    fn poll(&mut self, ctx: &egui::Context) {
        let Some((rx, _)) = &self.job else { return };
        let mut fin: Option<Msg> = None;
        while let Ok(m) = rx.try_recv() {
            match m { Msg::Prog(i, n) | Msg::AProg(i, n) => self.prog = (i, n), Msg::Row(r) => self.rows.push(r), m => fin = Some(m) }
        }
        match fin {
            Some(Msg::Scanned) => {
                self.job = None;
                let ready = self.rows.iter().filter(|r| r.st == St::Ready).count();
                self.rows.sort_by_key(|r| match r.st { St::Ready => 0, St::Miss => 1, St::Err => 2, St::Skip => 3 });
                self.msg = if self.rows.is_empty() { "Không có bài nào cần xử lý.".into() } else { format!("Xong bước tìm: {} bài có kết quả, {} bài còn lại bỏ qua / không thấy. Chưa ghi gì vào file.", ready, self.rows.len() - ready) };
                self.ph = Ph::Review;
                if self.kind == Kind::Genre { self.build_groups(); }
                if self.kind == Kind::Cover { let idx: Vec<usize> = self.rows.iter().enumerate().filter(|(_, r)| r.st == St::Ready && !r.val.is_empty()).map(|(i, _)| i).collect(); self.load_prop(idx, ctx); }
            }
            Some(Msg::Applied(ok, errs)) => {
                self.job = None; self.ph = Ph::Idle; self.rows.clear(); self.prop.clear(); self.ths.clear(); self.groups.clear(); self.ask = false;
                if ok > 0 { self.changed = true; self.stale = true; }
                self.msg = if errs.is_empty() { format!("Đã ghi {} file.", ok) } else { format!("Đã ghi {} file, lỗi {}: {}{}", ok, errs.len(), errs.iter().take(3).cloned().collect::<Vec<_>>().join(" | "), if errs.iter().any(|e| e.contains("denied") || e.contains("being used") || e.contains("Access")) { "  (bài đang phát bị khóa: dừng phát rồi thử lại)" } else { "" }) };
            }
            _ => {}
        }
    }

    fn start_scan(&mut self, ctx: &egui::Context) {
        self.reset_view();
        if self.kind == Kind::Cut {
            if self.input.trim().is_empty() { self.msg = "Hãy nhập cụm chữ cần xóa.".into(); return; }
            self.rows = bulk::cut_rows(&self.tracks, &self.input);
            self.msg = if self.rows.is_empty() { "Không bài nào có cụm này trong tên.".into() } else { format!("{} bài sẽ đổi tên. Chưa ghi gì vào file.", self.rows.len()) };
            self.ph = Ph::Review; return;
        }
        self.prog = (0, self.tracks.len());
        self.job = Some(bulk::scan(self.kind, self.tracks.clone(), self.overwrite, self.genres.clone(), ctx.clone()));
        self.ph = Ph::Scanning;
    }
    /// Gom bài không tìm thấy thể loại theo nghệ sĩ chính (nhiều bài nhất lên đầu).
    fn build_groups(&mut self) {
        let mut m: Vec<(String, String, Vec<usize>)> = Vec::new(); // (khóa, tên hiện, dòng)
        for (i, r) in self.rows.iter().enumerate().filter(|(_, r)| r.st == St::Miss) {
            let a = self.tracks.iter().find(|t| t.path == r.path).map(|t| bulk::main_artist(&t.artist)).unwrap_or_default();
            let a = if a.trim().is_empty() { "(Không rõ nghệ sĩ)".to_string() } else { a.trim().to_string() };
            let k = a.to_lowercase();
            match m.iter_mut().find(|x| x.0 == k) { Some(x) => x.2.push(i), None => m.push((k, a, vec![i])) }
        }
        m.sort_by(|a, b| b.2.len().cmp(&a.2.len()));
        self.groups = m.into_iter().map(|(_, name, idx)| Grp { name, idx, on: false, val: String::new() }).collect();
    }
    fn group_count(&self) -> usize { self.groups.iter().filter(|g| g.on && !g.val.trim().is_empty()).map(|g| g.idx.len()).sum() }

    /// Bảng duyệt Điền thể loại: (1) tìm thấy, tick từng bài; (2) không tìm thấy, gán tay theo nghệ sĩ.
    fn genre_rows(&mut self, ui: &mut egui::Ui, pal: &Palette, busy: bool) {
        let n_ready = self.rows.iter().filter(|r| r.st == St::Ready).count();
        ui.label(RichText::new(format!("Tìm thấy ({n_ready} bài)")).strong());
        if n_ready == 0 { ui.label(RichText::new("Không bài nào tra được thể loại.").color(pal.dim)); }
        ScrollArea::vertical().id_salt("bulk_genre_found").max_height(170.0).auto_shrink([false, true]).show_rows(ui, 26.0, n_ready, |ui, range| { // ảo hóa (B3.2)
            for i in range {
                let r = &mut self.rows[i];
                ui.horizontal(|ui| {
                    tip(ui.add_enabled(!busy, egui::Checkbox::without_text(&mut r.on)), "Chọn / bỏ chọn bài này để ghi thể loại");
                    let w = (ui.available_width() - 200.0).max(80.0);
                    ui.add_sized([w, 22.0], egui::Label::new(RichText::new(&r.name).color(pal.text)).truncate());
                    ui.add_sized([190.0, 22.0], egui::Label::new(RichText::new(&r.found).color(pal.dim)).truncate());
                });
            }
        });
        if self.groups.is_empty() { return; }
        ui.add_space(8.0);
        let nm: usize = self.groups.iter().map(|g| g.idx.len()).sum();
        ui.label(RichText::new(format!("Không tìm thấy ({nm} bài, gom theo nghệ sĩ)")).strong());
        ui.label(RichText::new("Tick nghệ sĩ rồi bấm một thể loại để gán cho cả nhóm, hoặc gõ riêng từng dòng.").color(pal.dim));
        let mut assign: Option<String> = None;
        ui.horizontal_wrapped(|ui| {
            for g in self.genres.iter().take(18) {
                if tip(ui.add_enabled(!busy, egui::Button::new(g.as_str()).small()), "Gán thể loại này cho các nghệ sĩ đã tick").clicked() { assign = Some(g.clone()); }
            }
        });
        if let Some(a) = assign { for g in self.groups.iter_mut().filter(|g| g.on) { g.val = a.clone(); } }
        ScrollArea::vertical().id_salt("bulk_genre_groups").max_height(160.0).auto_shrink([false, true]).show_rows(ui, 28.0, self.groups.len(), |ui, range| {
            for i in range {
                let g = &mut self.groups[i];
                ui.horizontal(|ui| {
                    tip(ui.add_enabled(!busy, egui::Checkbox::without_text(&mut g.on)), "Tick để gán thể loại cho nghệ sĩ này (và để Áp dụng ghi nhóm này)");
                    ui.add_sized([260.0, 22.0], egui::Label::new(RichText::new(format!("{} ({} bài)", g.name, g.idx.len())).color(pal.text)).truncate());
                    tip(ui.add_enabled(!busy, TextEdit::singleline(&mut g.val).hint_text("Thể loại").desired_width(180.0)), "Gõ thể loại cho cả nhóm nghệ sĩ này");
                });
            }
        });
    }

    fn start_apply(&mut self, ctx: &egui::Context) {
        let mut todo: Vec<Row> = self.rows.iter().filter(|r| r.st == St::Ready && r.on).cloned().collect();
        if self.kind == Kind::Genre { for g in self.groups.iter().filter(|g| g.on && !g.val.trim().is_empty()) { for &i in &g.idx { let mut r = self.rows[i].clone(); r.st = St::Ready; r.val = g.val.trim().to_string(); r.on = true; todo.push(r); } } }
        self.prog = (0, todo.len());
        self.job = Some(bulk::apply(self.kind, todo, ctx.clone()));
        self.ph = Ph::Applying; self.ask = false;
    }

    /// Vẽ cửa sổ. Trả true khi vừa ghi xong (app quét lại thư viện để cập nhật tag mới).
    pub fn ui(&mut self, ctx: &egui::Context, pal: &Palette, thumbs: &mut Thumbs) -> bool {
        if !self.open { return false; }
        self.poll(ctx); self.poll_th(ctx);
        if esc::hit(ctx, Ov::Bulk) { self.close(); return std::mem::take(&mut self.changed); }
        let mut open = true;
        egui::Window::new("Công cụ hàng loạt").id(egui::Id::new("lib_bulk_win")).open(&mut open).collapsible(false).resizable(true).default_width(720.0).anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0)).show(ctx, |ui| {
            let busy = self.busy();
            ui.horizontal(|ui| {
                for (k, name, t) in [(Kind::Cover, "Tải bìa hàng loạt", "Tìm ảnh bìa từ 1200 px trở lên cho các bài đang xem (bỏ qua bài đã đủ cỡ), rồi mới ghi vào file khi bạn bấm Áp dụng"),
                    (Kind::Genre, "Điền thể loại", "Tra thể loại trên iTunes / Deezer cho các bài đang xem rồi ghi vào tag khi bạn bấm Áp dụng"),
                    (Kind::Cut, "Xóa cụm chữ", "Xóa một cụm chữ khỏi tên các bài đang xem và ghi đè lên file nhạc")] {
                    if tip(ui.add_enabled(!busy, egui::Button::new(name).selected(self.kind == k)), t).clicked() && self.kind != k { self.kind = k; self.reset_view(); }
                }
            });
            ui.add_space(4.0);
            ui.label(RichText::new(if self.stale { "Đã ghi xong: đóng cửa sổ rồi mở lại để làm tiếp với danh sách mới.".to_string() } else { format!("Áp dụng cho {} bài đang xem trong Thư viện.", self.tracks.len()) }).color(pal.dim));
            ui.add_space(6.0);
            let mut cut_changed = false;
            ui.horizontal(|ui| {
                match self.kind {
                    Kind::Genre => { tip(ui.add_enabled(!busy, egui::Checkbox::new(&mut self.overwrite, "Tra lại cả bài đã có thể loại")), "Bỏ chọn: chỉ điền cho bài chưa có thể loại"); }
                    Kind::Cut => { let r = tip(ui.add_enabled(!busy, TextEdit::singleline(&mut self.input).hint_text("Cụm chữ cần xóa khỏi tên bài").desired_width(300.0)), "Gõ cụm chữ cần xóa (không phân biệt hoa thường), ví dụ: (Official MV). Danh sách bên dưới đổi theo khi bạn gõ"); if r.changed() { cut_changed = true; } }
                    Kind::Cover => { ui.label(RichText::new("Nguồn: Apple Music, Deezer. Bấm tên bài để chọn ảnh khác.").color(pal.dim)); }
                }
                let lab = "Bắt đầu tìm";
                if self.kind != Kind::Cut && tip(ui.add_enabled(!busy && !self.stale && !self.tracks.is_empty(), egui::Button::new(lab)), "Chưa ghi gì vào file: chỉ tìm và hiện danh sách để bạn kiểm tra").clicked() { self.start_scan(ctx); }
                if busy && tip(ui.button("Dừng"), "Dừng việc đang chạy (kết quả đã có vẫn giữ)").clicked() { if let Some((_, st)) = &self.job { st.store(true, Ordering::Relaxed); } }
            });
            if cut_changed { // xem trước TỨC THÌ khi gõ (không mạng, chưa ghi gì)
                self.reset_view();
                if !self.input.trim().is_empty() {
                    self.rows = bulk::cut_rows(&self.tracks, &self.input);
                    self.msg = if self.rows.is_empty() { "Không bài nào có cụm này trong tên.".into() } else { format!("{} bài sẽ đổi tên. Chưa ghi gì vào file.", self.rows.len()) };
                    self.ph = Ph::Review;
                }
            }
            if busy { ui.add_space(4.0); ui.add(egui::ProgressBar::new(if self.prog.1 == 0 { 0.0 } else { self.prog.0 as f32 / self.prog.1 as f32 }).text(format!("{} / {}", self.prog.0, self.prog.1)).desired_width(ui.available_width())); }
            if !self.msg.is_empty() { ui.add_space(4.0); ui.label(RichText::new(&self.msg).color(pal.dim)); }
            if !self.rows.is_empty() {
                ui.separator();
                let n_on = self.rows.iter().filter(|r| r.st == St::Ready && r.on).count() + self.group_count();
                ui.horizontal(|ui| {
                    if tip(ui.add_enabled(!busy, egui::Button::new("Chọn hết")), "Chọn tất cả bài có kết quả").clicked() { for r in self.rows.iter_mut().filter(|r| r.st == St::Ready) { r.on = true; } }
                    if tip(ui.add_enabled(!busy, egui::Button::new("Bỏ chọn hết")), "Bỏ chọn tất cả").clicked() { for r in self.rows.iter_mut() { r.on = false; } }
                    ui.label(RichText::new(format!("Đã chọn {} bài", n_on)).color(pal.dim));
                });
                let rh = ui.spacing().interact_size.y + 4.0;
                if self.kind == Kind::Cover {
                    let mut open_row: Option<usize> = None;
                    ScrollArea::vertical().id_salt("bulk_cover_rows").max_height(300.0).auto_shrink([false, true]).show_rows(ui, 44.0, self.rows.len(), |ui, range| { // ảo hóa (B3.2)
                        for i in range {
                            let cur = thumbs.get(&self.rows[i].path);
                            let r = &mut self.rows[i];
                            ui.horizontal(|ui| {
                                if r.st == St::Ready { tip(ui.add_enabled(!busy, egui::Checkbox::without_text(&mut r.on)), "Chọn / bỏ chọn bài này để ghi bìa"); } else { ui.add_space(22.0); }
                                for tex in [cur.as_ref(), self.prop.get(&i)] {
                                    let (rc, _) = ui.allocate_exact_size(vec2(36.0, 36.0), Sense::hover());
                                    match tex { Some(t) => { ui.painter().image(t.id(), rc, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE); } None => { ui.painter().rect_filled(rc, 4.0, pal.line); } }
                                }
                                let nw = (ui.available_width() - 70.0 - 190.0 - 24.0).max(80.0);
                                let col = match r.st { St::Ready if r.weak => Color32::from_rgb(230, 170, 60), St::Ready => pal.text, _ => pal.dim };
                                let nm = ui.add_sized([nw, 36.0], egui::Label::new(RichText::new(&r.name).color(col)).truncate().sense(Sense::click()));
                                if tip(nm, "Bấm để chọn ảnh bìa khác cho bài này").clicked() && !busy && matches!(r.st, St::Ready | St::Miss) { open_row = Some(i); }
                                ui.add_sized([70.0, 36.0], egui::Label::new(RichText::new(&r.before).color(pal.dim)).truncate());
                                let st = match r.st { St::Ready => if r.note.is_empty() { "≥1200 · Sẵn sàng".to_string() } else { format!("≥1200 · {}", r.note) }, _ => r.note.clone() };
                                ui.add_sized([190.0, 36.0], egui::Label::new(RichText::new(st).color(pal.dim)).truncate());
                            });
                        }
                    });
                    if let Some(i) = open_row {
                        let path = self.rows[i].path.clone();
                        let q = match self.tracks.iter().find(|t| t.path == path) { Some(t) => covsearch::default_query(&t.artist, &t.album, &t.title), None => path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default() };
                        self.edit_row = Some(i); self.cov.open_pick(path, q, ctx);
                    }
                } else if self.kind == Kind::Cut {
                    ScrollArea::vertical().id_salt("bulk_cut_rows").max_height(300.0).auto_shrink([false, true]).show_rows(ui, 28.0, self.rows.len(), |ui, range| { // ảo hóa (B3.2)
                        for i in range {
                            let r = &mut self.rows[i];
                            let (old, new) = r.found.split_once("  →  ").map(|(a, b)| (a.to_string(), b.to_string())).unwrap_or_default();
                            ui.horizontal(|ui| {
                                tip(ui.add_enabled(!busy, egui::Checkbox::without_text(&mut r.on)), "Chọn / bỏ chọn bài này để đổi tên");
                                let w = ((ui.available_width() - 30.0) / 2.0).max(80.0);
                                ui.add_sized([w, 24.0], egui::Label::new(RichText::new(old).color(pal.dim)).truncate());
                                ui.label(RichText::new("→").color(pal.dim));
                                ui.add_sized([w, 24.0], egui::Label::new(RichText::new(new).color(pal.text)).truncate());
                            });
                        }
                    });
                } else if self.kind == Kind::Genre {
                    self.genre_rows(ui, pal, busy);
                } else {
                ScrollArea::vertical().max_height(280.0).auto_shrink([false, true]).show_rows(ui, rh, self.rows.len(), |ui, range| { // ảo hóa (B3.2)
                    for i in range {
                        let r = &mut self.rows[i];
                        ui.horizontal(|ui| {
                            if r.st == St::Ready { tip(ui.add_enabled(!busy, egui::Checkbox::without_text(&mut r.on)), "Chọn / bỏ chọn bài này để ghi"); } else { ui.add_space(22.0); }
                            let col = match r.st { St::Ready if r.weak => Color32::from_rgb(230, 170, 60), St::Ready => pal.text, _ => pal.dim };
                            let t = if r.st == St::Ready && !r.found.is_empty() { format!("{}   —   {}{}", r.name, r.found, if r.note.is_empty() { String::new() } else { format!("  ({})", r.note) }) } else { format!("{}   —   {}", r.name, r.note) };
                            ui.add(egui::Label::new(RichText::new(t).color(col)).truncate());
                        });
                    }
                });
                }
                ui.add_space(6.0);
                if self.ask {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("Ghi vào {} file nhạc? (không hoàn tác được)", n_on)).strong());
                        if tip(ui.button("Ghi"), "Xác nhận: bắt đầu ghi vào file nhạc").clicked() { self.start_apply(ctx); }
                        if tip(ui.button("Hủy"), "Không ghi gì cả").clicked() { self.ask = false; }
                    });
                } else if tip(ui.add_enabled(!busy && n_on > 0, egui::Button::new(format!("Áp dụng ({} bài)", n_on))), "Ghi kết quả đã chọn vào file nhạc (sẽ hỏi xác nhận)").clicked() { self.ask = true; }
            }
        });
        self.cov.ui(ctx, pal); // bảng chọn ảnh khác cho một dòng (chế độ chọn, không ghi file)
        if let Some(c) = self.cov.take_picked() {
            if let Some(i) = self.edit_row.take() {
                if let Some(r) = self.rows.get_mut(i) { r.val = c.full.clone(); r.found = format!("{} · {}", c.artist, c.name); r.st = St::Ready; r.note = "Bạn chọn tay".into(); r.on = true; r.weak = false; }
                self.load_prop(vec![i], ctx);
            }
        }
        if !open { self.close(); }
        std::mem::take(&mut self.changed)
    }
}
