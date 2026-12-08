//! Thuộc: Thư viện nhạc > bảng "Tìm ảnh bìa Online" của MỘT bài (v0.8.20). Làm: ô từ khóa + nút Tìm kiếm, lưới ảnh bìa (ảo hóa theo hàng, ảnh nhỏ tải ở nền), bấm chọn rồi "Dùng ảnh này" để ghi vào file; Esc / X đóng và xả ảnh. Không làm: tìm mạng + ghi tag (library/covsearch.rs), panel thông tin bài (lib_info.rs).
use crate::{input::esc::{self, Ov}, library::covsearch::{self, Cand, Thumb}, ui::common::{theme::{plain, semi, Palette}, tooltip::tip}};
use crossbeam_channel::{unbounded, Receiver};
use egui::{text::{LayoutJob, TextFormat, TextWrapping}, pos2, vec2, Align2, Color32, CornerRadius, Rect, RichText, ScrollArea, Sense, Stroke, StrokeKind, TextEdit};
use std::path::PathBuf;

const CARD: f32 = 132.0; // cạnh ảnh bìa trong lưới
const GAP: f32 = 12.0;
const TEXT_H: f32 = 40.0; // hai dòng chữ dưới ảnh

#[derive(Default)]
pub struct CoverSearch {
    pub open: bool, path: PathBuf, query: String, res: Vec<Cand>, tex: Vec<Option<egui::TextureHandle>>, sel: Option<usize>,
    rx_res: Option<Receiver<Vec<Cand>>>, rx_th: Option<Receiver<(usize, Option<Thumb>)>>, rx_use: Option<Receiver<Result<(), String>>>,
    msg: String, searched: bool, pick_mode: bool, picked: Option<Cand>, // pick_mode: chỉ CHỌN ảnh cho bảng hàng loạt, không ghi file
}

fn one_line(ui: &egui::Ui, t: &str, size: f32, col: Color32, w: f32) -> std::sync::Arc<egui::Galley> {
    let mut job = LayoutJob::single_section(t.to_string(), TextFormat::simple(plain(size), col));
    job.wrap = TextWrapping::truncate_at_width(w);
    ui.painter().layout_job(job)
}

impl CoverSearch {
    /// Mở bảng cho một bài và tìm ngay theo từ khóa gợi ý.
    pub fn open_for(&mut self, path: PathBuf, query: String, ctx: &egui::Context) {
        self.close();
        self.open = true; self.path = path; self.query = query;
        self.search(ctx);
    }

    /// Mở để CHỌN ảnh khác cho một dòng của bảng hàng loạt: bấm Chọn ảnh này thì đóng và `take_picked` trả ảnh (không ghi file).
    pub fn open_pick(&mut self, path: PathBuf, query: String, ctx: &egui::Context) { self.open_for(path, query, ctx); self.pick_mode = true; }
    pub fn take_picked(&mut self) -> Option<Cand> { self.picked.take() }

    pub fn close(&mut self) {
        self.pick_mode = false; self.open = false; self.res.clear(); self.tex.clear(); self.sel = None; // thả ảnh khỏi bộ nhớ / GPU
        self.rx_res = None; self.rx_th = None; self.rx_use = None; self.msg.clear(); self.searched = false;
    }

    fn search(&mut self, ctx: &egui::Context) {
        self.res.clear(); self.tex.clear(); self.sel = None; self.rx_th = None; self.msg.clear(); self.searched = false;
        let q = self.query.clone();
        if q.trim().is_empty() { self.msg = "Hãy nhập từ khóa (nghệ sĩ + album).".into(); return; }
        let (tx, rx) = unbounded();
        let c = ctx.clone();
        std::thread::spawn(move || { let _ = tx.send(covsearch::search(&q)); c.request_repaint(); });
        self.rx_res = Some(rx);
    }

    fn poll(&mut self, ctx: &egui::Context) {
        let r = self.rx_res.as_ref().and_then(|rx| rx.try_recv().ok());
        if let Some(r) = r {
            self.rx_res = None; self.searched = true;
            self.tex = (0..r.len()).map(|_| None).collect();
            if r.is_empty() { self.msg = "Không tìm thấy ảnh khớp. Thử sửa từ khóa rồi bấm Tìm kiếm.".into(); }
            else {
                let (tx, rx) = unbounded();
                covsearch::load_thumbs(r.iter().map(|x| x.thumb.clone()).collect(), tx, ctx.clone());
                self.rx_th = Some(rx);
            }
            self.res = r;
        }
        let mut got = Vec::new();
        if let Some(rx) = &self.rx_th { while let Ok(m) = rx.try_recv() { got.push(m); } }
        for (i, th) in got {
            if let (Some((w, h, rgba)), true) = (th, i < self.tex.len()) {
                self.tex[i] = Some(ctx.load_texture(format!("cov{i}"), egui::ColorImage::from_rgba_unmultiplied([w, h], &rgba), egui::TextureOptions::LINEAR));
            }
        }
    }

    /// Vẽ bảng. Trả true khi đã ghi bìa mới vào file (nơi gọi quét lại / làm mới bìa).
    pub fn ui(&mut self, ctx: &egui::Context, pal: &Palette) -> bool {
        if !self.open { return false; }
        if esc::hit(ctx, Ov::Cover) { self.close(); return false; }
        self.poll(ctx);
        let mut done = false;
        let r = self.rx_use.as_ref().and_then(|rx| rx.try_recv().ok());
        if let Some(r) = r { self.rx_use = None; match r { Ok(()) => done = true, Err(e) => self.msg = format!("Không ghi được bìa (bài đang phát bị khóa?): {e}") } }
        if done { self.close(); return true; }
        let (mut go, mut use_it, mut open) = (false, false, true);
        let busy_use = self.rx_use.is_some();
        egui::Window::new("Tìm ảnh bìa Online").id(egui::Id::new("lib_cover_win")).open(&mut open).collapsible(false).resizable(false)
            .fixed_size(vec2(CARD * 4.0 + GAP * 5.0 + 24.0, 500.0)).anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0)).show(ctx, |ui| {
            ui.horizontal(|ui| {
                let w = (ui.available_width() - 110.0).max(120.0);
                let te = tip(ui.add(TextEdit::singleline(&mut self.query).hint_text("Nghệ sĩ + album").desired_width(w).font(plain(13.0))), "Sửa từ khóa rồi bấm Tìm kiếm hoặc Enter (ví dụ: Lăng LD 11)");
                let enter = te.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                let searching = self.rx_res.is_some();
                if tip(ui.add_enabled(!searching && !busy_use, egui::Button::new(RichText::new(if searching { "Đang tìm..." } else { "Tìm kiếm" }).font(semi(13.0))).min_size(vec2(100.0, 28.0))), "Tìm ảnh bìa trên Apple Music và Deezer, đã lọc bỏ kết quả không liên quan").clicked() || (enter && !searching) { go = true; }
            });
            ui.add_space(4.0);
            ui.label(RichText::new(if self.msg.is_empty() { if self.searched { format!("{} ảnh khớp. Bấm một ảnh để chọn.", self.res.len()) } else { "Nguồn: Apple Music, Deezer.".into() } } else { self.msg.clone() }).font(plain(12.0)).color(pal.dim));
            ui.add_space(6.0);
            let cols = (((ui.available_width() + GAP) / (CARD + GAP)).floor() as usize).max(1);
            let rh = CARD + TEXT_H + GAP;
            let rows = (self.res.len() + cols - 1) / cols;
            ScrollArea::vertical().id_salt("cov_grid").max_height(360.0).auto_shrink([false, false]).show_rows(ui, rh, rows, |ui, range| { // ảo hóa (B3.2)
                for row in range {
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = GAP;
                        for i in row * cols..((row + 1) * cols).min(self.res.len()) {
                            let (rect, resp) = ui.allocate_exact_size(vec2(CARD, rh - GAP), Sense::click());
                            let resp = tip(resp, &format!("{} · {} ({}). Bấm để chọn, bấm đúp để dùng ngay", self.res[i].name, self.res[i].artist, self.res[i].src));
                            let img = Rect::from_min_size(rect.min, vec2(CARD, CARD));
                            let p = ui.painter();
                            match &self.tex[i] {
                                Some(t) => { p.image(t.id(), img, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE); }
                                None => { p.rect_filled(img, CornerRadius::same(8), pal.line); p.text(img.center(), Align2::CENTER_CENTER, "...", plain(14.0), pal.dim); }
                            }
                            if self.sel == Some(i) { p.rect_stroke(img.expand(2.0), CornerRadius::same(8), Stroke::new(2.5, pal.accent), StrokeKind::Outside); }
                            else if resp.hovered() { p.rect_stroke(img, CornerRadius::same(8), Stroke::new(1.5, pal.dim), StrokeKind::Inside); }
                            let g1 = one_line(ui, &self.res[i].name, 12.5, pal.text, CARD);
                            let g2 = one_line(ui, &self.res[i].artist, 11.5, pal.dim, CARD);
                            ui.painter().galley(pos2(rect.min.x, img.max.y + 4.0), g1, pal.text);
                            ui.painter().galley(pos2(rect.min.x, img.max.y + 22.0), g2, pal.dim);
                            if resp.clicked() { self.sel = Some(i); }
                            if resp.double_clicked() { self.sel = Some(i); use_it = true; }
                        }
                    });
                }
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let sel = self.sel.and_then(|i| self.res.get(i));
                ui.label(RichText::new(match sel { Some(c) => format!("Đã chọn: {} · {}", c.name, c.artist), None => "Chưa chọn ảnh nào".into() }).font(plain(12.0)).color(pal.dim));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if tip(ui.add_enabled(sel.is_some() && !busy_use, egui::Button::new(RichText::new(if busy_use { "Đang ghi..." } else if self.pick_mode { "Chọn ảnh này" } else { "Dùng ảnh này" }).font(semi(13.0))).min_size(vec2(110.0, 30.0))), if self.pick_mode { "Dùng ảnh này cho bài đó trong bảng (chưa ghi vào file, bấm Áp dụng ở bảng sau)" } else { "Tải ảnh lớn và ghi làm bìa vào file nhạc" }).clicked() { use_it = true; }
                });
            });
        });
        if go { self.search(ctx); }
        if use_it && self.pick_mode { self.picked = self.sel.and_then(|i| self.res.get(i)).cloned(); self.close(); return false; }
        if use_it && !busy_use {
            if let Some(c) = self.sel.and_then(|i| self.res.get(i)).cloned() {
                let (tx, rx) = unbounded();
                let (p, cx) = (self.path.clone(), ctx.clone());
                std::thread::spawn(move || { let _ = tx.send(covsearch::use_cover(&p, &c.full)); cx.request_repaint(); });
                self.rx_use = Some(rx); self.msg = "Đang tải ảnh lớn và ghi vào file...".into();
            }
        }
        if !open { self.close(); }
        false
    }
}
