//! Thuộc: Sửa lời. Làm: bảng "Tìm lời LRCLIB" (3 ô Tên bài / Nghệ sĩ / Album, danh sách kết quả, xem trước, Áp dụng lời này) giống app cũ (lyric_editor.js). Không làm: gọi mạng (library/lrclib.rs), cửa sổ Sửa lời (lyric_edit.rs).
use crate::library::lrclib::{self, Res, Row};
use crate::ui::common::{theme::{bold, plain, Palette}, tooltip::tip};
use crossbeam_channel::{unbounded, Receiver, Sender};
use egui::{self, pos2, vec2, Align2, Rect, RichText, Sense};
use std::path::PathBuf;

pub struct Find {
    pub open: bool,
    t: String, ar: String, al: String,
    rows: Vec<Row>,
    sel: Option<usize>,
    status: String,
    tok: u32,
    tried: bool,
    path: PathBuf,
    tx: Sender<Res>,
    rx: Receiver<Res>,
}

impl Find {
    pub fn new(path: PathBuf, t: &str, ar: &str, al: &str) -> Self {
        let (tx, rx) = unbounded();
        Self { open: false, t: t.into(), ar: ar.into(), al: al.into(), rows: vec![], sel: None, status: String::new(), tok: 0, tried: false, path, tx, rx }
    }

    fn run(&mut self, ctx: &egui::Context) {
        self.tok += 1;
        self.rows.clear();
        self.sel = None;
        self.status = "Đang tìm…".into();
        lrclib::search(ctx.clone(), self.tx.clone(), self.tok, self.path.clone(), self.t.trim().into(), self.ar.trim().into(), self.al.trim().into());
    }

    /// Bấm nút "Tìm lời LRCLIB": mở / đóng bảng; lần mở đầu tự tìm (như app cũ).
    pub fn toggle(&mut self, ctx: &egui::Context) {
        self.open = !self.open;
        if self.open && !self.tried { self.tried = true; self.run(ctx); }
    }

    fn poll(&mut self) {
        while let Ok(r) = self.rx.try_recv() {
            if r.tok != self.tok { continue; }
            self.status = format!("{} kết quả{}{}", r.rows.len(), if r.hidden > 0 { format!(" · đã ẩn {} bài không khớp tên / nghệ sĩ", r.hidden) } else { String::new() }, if r.err.is_empty() { String::new() } else { format!(" ({})", r.err) });
            self.sel = if r.rows.is_empty() { None } else { Some(0) };
            self.rows = r.rows;
        }
    }

    /// Vẽ bảng; trả về lời khi người dùng bấm "Áp dụng lời này".
    pub fn ui(&mut self, ui: &mut egui::Ui, pal: &Palette) -> Option<String> {
        self.poll();
        let ctx = ui.ctx().clone();
        let (mut go, mut hide, mut apply, mut pick) = (false, false, None, None);
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.horizontal(|ui| {
                let w = ((ui.available_width() - 120.0) / 3.0).max(80.0);
                for (s, h) in [(&mut self.t, "Tên bài"), (&mut self.ar, "Nghệ sĩ"), (&mut self.al, "Album")] {
                    let r = ui.add(egui::TextEdit::singleline(s).hint_text(h).desired_width(w));
                    if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) { go = true; }
                }
                if tip(ui.button("Tìm"), "Tìm lời theo Tên bài / Nghệ sĩ / Album (trên LRCLIB, NetEase, Lời Việt và trong tag của file)").clicked() { go = true; }
                if tip(ui.button("Ẩn"), "Ẩn bảng tìm lời").clicked() { hide = true; }
            });
            ui.add_space(4.0);
            ui.columns(2, |cols| {
                egui::ScrollArea::vertical().id_salt("lq_list").max_height(190.0).auto_shrink([false, false]).show(&mut cols[0], |ui| {
                    if self.rows.is_empty() {
                        ui.label(RichText::new(if self.status.starts_with("Đang") { "Đang tìm…" } else { "Không có kết quả" }).size(13.0).color(pal.dim));
                    }
                    for (i, r) in self.rows.iter().enumerate() {
                        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::click());
                        let on = self.sel == Some(i);
                        if on {
                            ui.painter().rect_filled(rect, 6.0, pal.accent.gamma_multiply(0.14));
                            ui.painter().rect_filled(Rect::from_min_size(rect.min, vec2(2.0, rect.height())), 1.0, pal.accent);
                        } else if resp.hovered() { ui.painter().rect_filled(rect, 6.0, pal.line.gamma_multiply(0.6)); }
                        let pt = ui.painter_at(rect);
                        let right = format!("{} · {}", r.source, if r.synced { "Có mốc" } else { "Txt" });
                        let rg = pt.text(pos2(rect.right() - 8.0, rect.center().y), Align2::RIGHT_CENTER, right, plain(12.0), pal.dim);
                        let left = Rect::from_min_max(rect.min, pos2(rg.left() - 6.0, rect.bottom()));
                        ui.painter_at(left).text(pos2(rect.left() + 8.0, rect.center().y), Align2::LEFT_CENTER, format!("{} · {}", r.title, r.artist), if on { bold(13.0) } else { plain(13.0) }, pal.text);
                        if tip(resp, "Bấm để xem trước lời này").clicked() { pick = Some(i); }
                    }
                });
                egui::ScrollArea::vertical().id_salt("lq_prev").max_height(190.0).auto_shrink([false, false]).show(&mut cols[1], |ui| {
                    if let Some(r) = self.sel.and_then(|i| self.rows.get(i)) { ui.label(RichText::new(r.text.as_str()).size(13.0).color(pal.text)); }
                });
            });
            ui.horizontal(|ui| {
                ui.label(RichText::new(self.status.as_str()).size(12.0).color(pal.dim));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let b = ui.add_enabled(self.sel.is_some(), egui::Button::new("Áp dụng lời này"));
                    if tip(b, "Thay lời đang sửa bằng lời đang xem trước (chưa lưu cho tới khi bấm Lưu lời)").clicked() {
                        apply = self.sel.and_then(|i| self.rows.get(i)).map(|r| r.text.clone());
                    }
                });
            });
        });
        if let Some(i) = pick { self.sel = Some(i); }
        if go { self.run(&ctx); }
        if hide { self.open = false; }
        apply
    }
}
