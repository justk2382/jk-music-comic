//! Thuộc: trang Nghệ sĩ (module con của artist_page.rs). Làm: vẽ trang: nút Quay lại, ảnh, tên, thể loại, Phát / Trộn, bảng Album, Nghệ sĩ liên quan, Giới thiệu, Thông tin cơ bản, Hành trình sự nghiệp (mốc thời gian), Nổi bật, Danh sách bài hát (ảo hóa). Không làm: dữ liệu / dán / lưu (artist_page.rs).
//! Số đo lấy từ web/css/artist/artist.css của app cũ.
use super::*;
use crate::library::artist_store::career_line;
use crate::ui::common::{icon::{self, Icon}, theme::{bold, fz, plain, semi}, tooltip::tip};
use egui::load::SizedTexture;
use egui::{pos2, vec2, Align, Align2, Color32, FontId, Frame, Image, Layout, Margin, RichText, ScrollArea, Sense, Stroke, StrokeKind};
use crate::ui::common::theme::Palette as Pal;

fn card<R>(ui: &mut Ui, pal: &Pal, f: impl FnOnce(&mut Ui) -> R) -> egui::Response {
    let (fill, line) = if pal.dark { (Color32::from_white_alpha(13), Color32::from_white_alpha(18)) } else { (Color32::from_white_alpha(50), Color32::from_white_alpha(70)) };
    if cfg!(target_os = "android") { // v1.2.15: điện thoại không khung xám, nội dung hòa vào nền
        return Frame::new().inner_margin(Margin::symmetric(2, 6)).show(ui, |ui| { ui.set_width(ui.available_width()); f(ui) }).response;
    }
    Frame::new().fill(fill).stroke(Stroke::new(1.0_f32, line)).corner_radius(14.0).inner_margin(Margin::symmetric(20, 16))
        .show(ui, |ui| { ui.set_width(ui.available_width()); f(ui) }).response
}

/// Tiêu đề khung: thanh dọc + chữ đậm (như .art-h).
fn heading(ui: &mut Ui, pal: &Pal, t: &str) {
    let g = ui.painter().layout_no_wrap(t.to_string(), semi(15.0), pal.text);
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), g.size().y.max(20.0)), Sense::hover());
    ui.painter().rect_filled(Rect::from_min_size(pos2(r.left(), r.center().y - 9.0), vec2(3.0, 18.0)), 1.5, pal.text);
    ui.painter().galley(pos2(r.left() + 13.0, r.center().y - g.size().y * 0.5), g, pal.text);
    ui.add_space(10.0);
}

fn empty(ui: &mut Ui, pal: &Pal, t: &str) { ui.label(RichText::new(t).font(plain(13.0)).color(pal.dim)); }

fn gal(ui: &Ui, t: &str, font: FontId, col: Color32, wrap: f32, lh: Option<f32>) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple(t.to_string(), font, col, wrap);
    if let Some(h) = lh { for s in job.sections.iter_mut() { s.format.line_height = Some(h); } }
    ui.painter().layout_job(job)
}

fn cover_uv(sz: egui::Vec2) -> Rect {
    let a = sz.x / sz.y.max(1.0);
    if a > 1.0 { let m = (1.0 - 1.0 / a) / 2.0; Rect::from_min_max(pos2(m, 0.0), pos2(1.0 - m, 1.0)) }
    else { let m = (1.0 - a) / 2.0; Rect::from_min_max(pos2(0.0, m), pos2(1.0, 1.0 - m)) }
}

fn cover(ui: &mut Ui, pal: &Pal, thumbs: &mut Thumbs, p: &Player, i: usize, r: Rect, rad: f32) {
    match thumbs.get(&p.tracks[i].path) {
        Some(t) => { Image::new(SizedTexture::new(t.id(), t.size_vec2())).fit_to_exact_size(r.size()).corner_radius(rad).paint_at(ui, r); }
        None => { ui.painter().rect_filled(r, rad, pal.line); }
    }
}

/// Nút viên thuốc (Phát = đặc, Trộn = viền). Trả true khi bấm.
fn pill(ui: &mut Ui, pal: &Pal, ic: Icon, label: &str, filled: bool, enabled: bool, tp: &str, fr: &mut Free, nu: &NowUi, id: &'static str, name: &'static str) -> bool {
    let (bg, fg0) = if filled { (pal.text, if pal.dark { Color32::from_rgb(16, 17, 20) } else { Color32::from_rgb(246, 247, 250) }) } else { (Color32::TRANSPARENT, pal.text) };
    let fg = if enabled { fg0 } else { fg0.gamma_multiply(0.4) };
    let g0 = ui.painter().layout_no_wrap(label.to_string(), semi(14.0), fg);
    let (nat, _) = ui.allocate_exact_size(vec2(16.0 + 16.0 + 7.0 + g0.size().x + 16.0, 34.0), Sense::hover());
    let (r, s) = fr.xf(nu, id, name, nat); // Tùy chỉnh giao diện: dời / đổi cỡ được (a.play, a.shuf của app cũ)
    let resp = ui.interact(r, ui.id().with(id), if enabled { Sense::click() } else { Sense::hover() });
    let g = ui.painter().layout_no_wrap(label.to_string(), semi(14.0 * s), fg);
    let hov = enabled && resp.hovered();
    let p = ui.painter();
    if filled { p.rect_filled(r, 17.0 * s, if hov { bg.gamma_multiply(0.88) } else { bg }); }
    else { if hov { p.rect_filled(r, 17.0 * s, pal.line.gamma_multiply(0.5)); } p.rect_stroke(r, 17.0 * s, Stroke::new(1.0_f32, pal.dim.gamma_multiply(0.6)), StrokeKind::Inside); }
    icon::paint(p, ic, Rect::from_center_size(pos2(r.left() + 24.0 * s, r.center().y), vec2(16.0 * s, 16.0 * s)), fg);
    p.galley(pos2(r.left() + 39.0 * s, r.center().y - g.size().y * 0.5), g, fg);
    tip(resp, tp).clicked() && enabled
}

fn track_row(ui: &mut Ui, pal: &Pal, p: &Player, thumbs: &mut Thumbs, i: usize, num: Option<usize>) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 50.0), Sense::click());
    if ui.is_rect_visible(r) {
        let t = &p.tracks[i];
        let cur = p.cur == Some(i);
        let cy = r.center().y;
        if cur || resp.hovered() { ui.painter().rect_filled(r, 10.0, pal.line.gamma_multiply(if cur { 1.0 } else { 0.6 })); }
        let mut x = r.left() + 6.0;
        if let Some(n) = num { ui.painter().text(pos2(x + 20.0, cy), Align2::RIGHT_CENTER, n.to_string(), plain(12.0), pal.dim); x += 34.0; }
        cover(ui, pal, thumbs, p, i, Rect::from_min_size(pos2(x, cy - 20.0), vec2(40.0, 40.0)), 8.0);
        x += 50.0;
        ui.painter_at(Rect::from_min_max(pos2(x, r.top()), pos2(r.right() - 62.0, r.bottom()))).text(pos2(x, cy), Align2::LEFT_CENTER, &t.title, semi(14.0), if cur { pal.accent } else { pal.text });
        ui.painter().text(pos2(r.right() - 8.0, cy), Align2::RIGHT_CENTER, &t.dur_text, plain(12.5), pal.dim);
    }
    tip(resp, "Phát bài này, các bài còn lại của nghệ sĩ phát tiếp sau").clicked()
}

fn facts(ui: &mut Ui, pal: &Pal, f: &[(String, String)], w: f32) {
    for (k, (lab, val)) in f.iter().enumerate() {
        let gl = ui.painter().layout_no_wrap(lab.clone(), plain(12.5), pal.dim);
        let gv = gal(ui, val, semi(13.5), pal.text, (w - 146.0).max(60.0), Some(fz(13.5) * 1.55));
        let h = gv.size().y.max(gl.size().y) + if k == 0 { 12.0 } else { 20.0 };
        let (r, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
        let top = r.top() + if k == 0 { 2.0 } else { 10.0 };
        if k > 0 { ui.painter().hline(r.x_range(), r.top(), Stroke::new(1.0_f32, pal.line.gamma_multiply(0.7))); }
        ui.painter().galley(pos2(r.left(), top), gl, pal.dim);
        ui.painter().galley(pos2(r.left() + 146.0, top), gv, pal.text);
    }
}

/// Hành trình sự nghiệp: mỗi dòng "Năm: sự kiện" thành một mốc (chấm + viên thuốc năm + nội dung).
fn career(ui: &mut Ui, pal: &Pal, text: &str, w: f32) {
    let lines: Vec<(Option<String>, String)> = text.lines().map(str::trim).filter(|l| !l.is_empty()).map(career_line).collect();
    let n = lines.len();
    let (x0, tx) = (7.0_f32, 31.0_f32);
    for (k, (yr, t)) in lines.iter().enumerate() {
        let gt = gal(ui, t, plain(15.0), pal.text.gamma_multiply(0.92), (w - tx).max(80.0), Some(fz(15.0) * 1.7));
        let gy = yr.as_ref().map(|s| ui.painter().layout_no_wrap(s.clone(), bold(13.5), pal.text));
        let head = if gy.is_some() { 32.0 } else { 0.0 };
        let h = head + gt.size().y + if k + 1 < n { 22.0 } else { 0.0 };
        let (r, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
        let p = ui.painter();
        if k + 1 < n { p.line_segment([pos2(r.left() + x0, r.top()), pos2(r.left() + x0, r.bottom())], Stroke::new(2.0_f32, pal.dim.gamma_multiply(0.35))); }
        let c = pos2(r.left() + x0, r.top() + 10.0);
        p.circle_filled(c, 10.0, pal.text.gamma_multiply(0.10));
        p.circle_filled(c, 6.0, pal.text.gamma_multiply(0.85));
        let mut y0 = r.top();
        if let Some(g) = gy {
            let pr = Rect::from_min_size(pos2(r.left() + tx, y0), vec2(g.size().x + 24.0, 26.0));
            p.rect_filled(pr, 13.0, pal.text.gamma_multiply(0.10));
            p.rect_stroke(pr, 13.0, Stroke::new(1.0_f32, pal.text.gamma_multiply(0.16)), StrokeKind::Inside);
            p.galley(pos2(pr.left() + 12.0, pr.center().y - g.size().y * 0.5), g, pal.text);
            y0 += 32.0;
        }
        p.galley(pos2(r.left() + tx, y0), gt, pal.text);
    }
}

impl ArtistPage {
    fn back_btn(&self, ui: &mut Ui, pal: &Pal, fr: &mut Free, nu: &NowUi) -> bool {
        let g0 = ui.painter().layout_no_wrap("Quay lại".to_string(), plain(14.0), pal.text);
        let (nat, _) = ui.allocate_exact_size(vec2(14.0 + 16.0 + 7.0 + g0.size().x + 16.0, 32.0), Sense::hover());
        let (r, s) = fr.xf(nu, "a.back", "Nghệ sĩ: Quay lại", nat); // Tùy chỉnh giao diện: dời / đổi cỡ được (a.back của app cũ)
        let resp = ui.interact(r, ui.id().with("art_back"), Sense::click());
        let g = ui.painter().layout_no_wrap("Quay lại".to_string(), plain(14.0 * s), pal.text);
        let p = ui.painter();
        p.rect_filled(r, 10.0 * s, pal.line.gamma_multiply(if resp.hovered() { 0.9 } else { 0.5 }));
        icon::paint(p, Icon::Back, Rect::from_center_size(pos2(r.left() + 22.0 * s, r.center().y), vec2(16.0 * s, 16.0 * s)), pal.text);
        p.galley(pos2(r.left() + 37.0 * s, r.center().y - g.size().y * 0.5), g, pal.text);
        tip(resp, "Quay lại trang trước đó").clicked()
    }

    pub(super) fn draw(&mut self, ui: &mut Ui, pal: &Pal, p: &Player, thumbs: &mut Thumbs, out: &mut Out, pact: &mut Option<PhotoAct>, cp: &mut bool, fr: &mut Free, nu: &NowUi) {
        ui.add_space(14.0);
        let pad = if cfg!(target_os = "android") { 10.0 } else { 26.0 }; // v1.2.15: điện thoại lề hẹp
        ui.horizontal(|ui| {
            ui.add_space(pad);
            if self.back_btn(ui, pal, fr, nu) { *out = Out::Back; }
            if let Some((m, _)) = &self.toast { ui.add_space(12.0); ui.label(RichText::new(m.as_str()).font(plain(13.0)).color(pal.text)); }
        });
        ui.add_space(8.0);
        let (w, h) = (ui.available_width(), ui.available_height());
        ui.horizontal_top(|ui| {
            ui.add_space(pad);
            ui.allocate_ui_with_layout(vec2(if cfg!(target_os = "android") { w - pad * 2.0 } else { (w - 40.0).max(320.0) }, h), Layout::top_down(Align::Min), |ui| {
                ScrollArea::vertical().id_salt("artist_scroll").auto_shrink([false, false]).show(ui, |ui| self.body(ui, pal, p, thumbs, out, pact, cp, fr, nu));
            });
        });
    }

    fn body(&mut self, ui: &mut Ui, pal: &Pal, p: &Player, thumbs: &mut Thumbs, out: &mut Out, pact: &mut Option<PhotoAct>, cp: &mut bool, fr: &mut Free, nu: &NowUi) {
        let cw = ui.available_width();
        let fsb = crate::ui::common::theme::fs_get(); // cỡ gốc trang Nghệ sĩ; từng khu nhân thêm: f.fsahero, f.fsamain, f.fsaside
        crate::ui::common::theme::set_zone(fsb, nu.layout.get("f.fsahero"));
        self.hero(ui, pal, p, thumbs, cw, out, pact, fr, nu);
        crate::ui::common::theme::set_zone(fsb, nu.layout.get("f.fsamain"));
        ui.add_space(18.0);
        let gap = 18.0;
        if cw >= 900.0 {
            let side0 = ((cw - gap) / 2.6).max(250.0);
            let main = (cw - gap - side0 + nu.layout.get("f.acol").map_or(0.0, |v| v[0])).clamp(300.0, (cw - gap - 250.0).max(300.0)); // Chỉnh độ rộng cột (f.acol)
            let side = cw - gap - main;
            fr.split_x = ui.cursor().left() + main + gap * 0.5;
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.vertical(|ui| { ui.set_width(main); { crate::ui::common::theme::set_zone(fsb, nu.layout.get("f.fsamain")); self.main_card(ui, pal, cp); } });
                ui.add_space(gap);
                ui.vertical(|ui| { ui.set_width(side); { crate::ui::common::theme::set_zone(fsb, nu.layout.get("f.fsaside")); self.side(ui, pal, p, thumbs, out); } });
            });
        } else {
            fr.split_x = -10000.0;
            { crate::ui::common::theme::set_zone(fsb, nu.layout.get("f.fsamain")); self.main_card(ui, pal, cp); }
            ui.add_space(gap);
            { crate::ui::common::theme::set_zone(fsb, nu.layout.get("f.fsaside")); self.side(ui, pal, p, thumbs, out); }
        }
        crate::ui::common::theme::set_fs(fsb);
        ui.add_space(26.0);
    }

    fn hero(&mut self, ui: &mut Ui, pal: &Pal, p: &Player, thumbs: &mut Thumbs, cw: f32, out: &mut Out, pact: &mut Option<PhotoAct>, fr: &mut Free, nu: &NowUi) {
        let wide = cw >= 1100.0;
        let ph = if wide { (cw * 0.28).clamp(150.0, 230.0) } else { 200.0_f32.min(cw * 0.4) };
        let (rel_w, alb_w) = ((cw * 0.24).clamp(220.0, 320.0), (cw * 0.22).clamp(200.0, 300.0));
        let info_w = if wide { (cw - ph - rel_w - alb_w - 84.0).max(260.0) } else { (cw - ph - 28.0).max(200.0) };
        let mut r_info = Rect::NOTHING;
        if cfg!(target_os = "android") { // v1.2.15: điện thoại xếp dọc: ảnh lớn giữa, tên + nút bên dưới, Album rồi Nghệ sĩ liên quan (không chia đôi cột)
            ui.vertical_centered(|ui| self.photo(ui, pal, (cw * 0.62).min(320.0), pact));
            ui.add_space(16.0);
            r_info = ui.vertical(|ui| { ui.set_width(cw); self.info(ui, pal, cw, out, fr, nu); }).response.rect;
            ui.add_space(14.0);
            self.album_card(ui, pal, p, thumbs, out);
            ui.add_space(10.0);
            self.related_card(ui, pal, out);
            self.r_info = r_info;
            return;
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            self.photo(ui, pal, ph, pact);
            ui.add_space(28.0);
            r_info = ui.vertical(|ui| { ui.set_width(info_w); self.info(ui, pal, cw, out, fr, nu); }).response.rect;
            if wide {
                ui.add_space(28.0);
                ui.vertical(|ui| { ui.set_width(alb_w); self.album_card(ui, pal, p, thumbs, out); });
                ui.add_space(28.0);
                ui.vertical(|ui| { ui.set_width(rel_w); self.related_card(ui, pal, out); });
            }
        });
        if !wide {
            ui.add_space(18.0);
            let hw = (cw - 18.0) / 2.0;
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.vertical(|ui| { ui.set_width(hw); self.album_card(ui, pal, p, thumbs, out); });
                ui.add_space(18.0);
                ui.vertical(|ui| { ui.set_width(hw); self.related_card(ui, pal, out); });
            });
        }
        self.r_info = r_info;
    }

    fn photo(&mut self, ui: &mut Ui, pal: &Pal, sz: f32, pact: &mut Option<PhotoAct>) {
        let (rect, resp) = ui.allocate_exact_size(vec2(sz, sz), Sense::click());
        self.r_photo = rect;
        match self.photos.get(&self.name) {
            Some(t) => { Image::new(SizedTexture::new(t.id(), t.size_vec2())).uv(cover_uv(t.size_vec2())).fit_to_exact_size(rect.size()).corner_radius(18.0).paint_at(ui, rect); }
            None => {
                ui.painter().rect_filled(rect, 18.0, Color32::from_white_alpha(if pal.dark { 18 } else { 70 }));
                let ch = self.name.trim().chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_else(|| "?".to_string());
                ui.painter().text(rect.center(), Align2::CENTER_CENTER, ch, bold(72.0), pal.dim.gamma_multiply(0.8));
            }
        }
        let resp = tip(resp, "Ảnh nghệ sĩ: rê chuột vào đây rồi bấm Ctrl+V để dán ảnh; bấm chuột phải để chọn thao tác khác");
        resp.context_menu(|ui| {
            if tip(ui.button("Sao chép ảnh"), "Chép ảnh này vào clipboard để dán cho nghệ sĩ khác").clicked() { *pact = Some(PhotoAct::Copy); ui.close(); }
            if tip(ui.button("Dán ảnh"), "Dán ảnh đang có trong clipboard (ảnh, tệp ảnh hoặc link ảnh) làm ảnh nghệ sĩ").clicked() { *pact = Some(PhotoAct::Paste); ui.close(); }
            if tip(ui.button("Chọn ảnh từ máy…"), "Chọn một tệp ảnh (JPG, PNG, BMP) trong máy làm ảnh nghệ sĩ").clicked() { *pact = Some(PhotoAct::Pick); ui.close(); }
            if tip(ui.button("Xóa ảnh"), "Xóa ảnh nghệ sĩ này (không xóa tệp gốc của bạn)").clicked() { *pact = Some(PhotoAct::Clear); ui.close(); }
            ui.separator();
            if tip(ui.button("Cắt ảnh…"), "Mở hộp cắt: kéo khung, chọn tỉ lệ rồi Áp dụng").clicked() { *pact = Some(PhotoAct::Crop); ui.close(); }
            if tip(ui.button("Xem cách hiển thị…"), "Xem ảnh này hiển thị ra sao ở trang nghệ sĩ, lưới và danh sách").clicked() { *pact = Some(PhotoAct::View); ui.close(); }
        });
    }

    fn info(&mut self, ui: &mut Ui, pal: &Pal, cw: f32, out: &mut Out, fr: &mut Free, nu: &NowUi) {
        ui.label(RichText::new("NGHỆ SĨ").font(plain(12.0)).color(pal.dim));
        ui.add_space(4.0);
        ui.add(egui::Label::new(RichText::new(self.name.as_str()).font(bold((cw * 0.034).clamp(28.0, 52.0))).color(pal.text)).wrap());
        ui.add_space(6.0);
        ui.label(RichText::new(self.meta.as_str()).font(plain(13.0)).color(pal.dim));
        if !self.tags.is_empty() {
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                for t in &self.tags {
                    Frame::new().fill(Color32::from_white_alpha(if pal.dark { 20 } else { 60 })).stroke(Stroke::new(1.0_f32, Color32::from_white_alpha(if pal.dark { 26 } else { 80 }))).corner_radius(14.0).inner_margin(Margin::symmetric(11, 4))
                        .show(ui, |ui| { ui.label(RichText::new(t.as_str()).font(plain(12.0)).color(pal.text)); });
                }
            });
        }
        ui.add_space(14.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let can = !self.rows.is_empty();
            if pill(ui, pal, Icon::Play, "Phát", true, can, "Phát toàn bộ bài của nghệ sĩ này, từ bài đầu tiên", fr, nu, "a.play", "Nghệ sĩ: Phát tất cả") { *out = Out::Play(self.rows.clone(), false); }
            if pill(ui, pal, Icon::Shuffle, "Trộn", false, can, "Phát ngẫu nhiên toàn bộ bài của nghệ sĩ này", fr, nu, "a.shuf", "Nghệ sĩ: Phát ngẫu nhiên") { *out = Out::Play(self.rows.clone(), true); }
        });
    }

    fn album_card(&self, ui: &mut Ui, pal: &Pal, p: &Player, thumbs: &mut Thumbs, out: &mut Out) {
        card(ui, pal, |ui| {
            heading(ui, pal, "Album");
            if self.albums.is_empty() { empty(ui, pal, "Chưa có album trong thư viện."); return; }
            ScrollArea::vertical().id_salt("art_alb").max_height(176.0).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                for a in &self.albums {
                    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 44.0), Sense::click());
                    if resp.hovered() { ui.painter().rect_filled(r, 10.0, pal.line.gamma_multiply(0.5)); }
                    cover(ui, pal, thumbs, p, a.track, Rect::from_min_size(pos2(r.left() + 6.0, r.center().y - 18.0), vec2(36.0, 36.0)), 6.0);
                    ui.painter_at(Rect::from_min_max(pos2(r.left() + 50.0, r.top()), pos2(r.right() - 56.0, r.bottom()))).text(pos2(r.left() + 50.0, r.center().y), Align2::LEFT_CENTER, &a.name, semi(13.5), pal.text);
                    ui.painter().text(pos2(r.right() - 8.0, r.center().y), Align2::RIGHT_CENTER, format!("{} bài", a.n), plain(12.0), pal.dim);
                    if tip(resp, &format!("Mở trang album: {}", a.name)).clicked() { *out = Out::Album(a.name.clone()); }
                }
            });
        });
    }

    fn related_card(&mut self, ui: &mut Ui, pal: &Pal, out: &mut Out) {
        card(ui, pal, |ui| {
            heading(ui, pal, "Nghệ sĩ liên quan");
            if self.related.is_empty() { empty(ui, pal, "Chưa có nghệ sĩ hát chung trong thư viện."); return; }
            ui.spacing_mut().item_spacing.y = 4.0;
            for (n, c) in &self.related {
                let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 46.0), Sense::click());
                if resp.hovered() { ui.painter().rect_filled(r, 10.0, pal.line.gamma_multiply(0.5)); }
                let av = Rect::from_min_size(pos2(r.left() + 6.0, r.center().y - 19.0), vec2(38.0, 38.0));
                match self.photos.get(n) {
                    Some(t) => { Image::new(SizedTexture::new(t.id(), t.size_vec2())).uv(cover_uv(t.size_vec2())).fit_to_exact_size(av.size()).corner_radius(19.0).paint_at(ui, av); }
                    None => {
                        ui.painter().circle_filled(av.center(), 19.0, Color32::from_white_alpha(if pal.dark { 20 } else { 70 }));
                        let ch = n.trim().chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_else(|| "?".to_string());
                        ui.painter().text(av.center(), Align2::CENTER_CENTER, ch, bold(15.0), pal.dim);
                    }
                }
                ui.painter_at(Rect::from_min_max(pos2(r.left() + 54.0, r.top()), pos2(r.right() - 56.0, r.bottom()))).text(pos2(r.left() + 54.0, r.center().y), Align2::LEFT_CENTER, n, semi(14.0), pal.text);
                ui.painter().text(pos2(r.right() - 8.0, r.center().y), Align2::RIGHT_CENTER, format!("{} bài", c), plain(12.0), pal.dim);
                if tip(resp, &format!("Mở trang nghệ sĩ: {}", n)).clicked() { *out = Out::Open(n.clone()); }
            }
        });
    }

    fn main_card(&mut self, ui: &mut Ui, pal: &Pal, cp: &mut bool) {
        let area = ui.interact(self.r_main, ui.id().with("art_main"), Sense::click()); // đăng ký TRƯỚC khung: nút bên trong (Sao chép prompt) được ưu tiên bấm; trước đây đăng ký sau nên nuốt cú bấm
        let resp = card(ui, pal, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let w = ui.available_width();
            ui.horizontal(|ui| {
                let b = egui::Button::new(RichText::new("Sao chép prompt tìm Google").font(semi(12.0)).color(pal.text)).fill(pal.line.gamma_multiply(0.5)).corner_radius(10.0).min_size(vec2(0.0, 28.0));
                if tip(ui.add(b), "Chép câu lệnh mẫu để dán vào Google / AI tìm thông tin nghệ sĩ này, rồi rê chuột vào khung thông tin và bấm Ctrl+V để dán kết quả").clicked() { *cp = true; }
            });
            ui.add_space(10.0);
            if self.rec.is_empty() {
                ui.label(RichText::new("Chưa có thông tin. Bấm nút trên để chép câu lệnh, dán vào Google, rồi rê chuột vào khung này và bấm Ctrl+V để dán kết quả.").font(plain(12.0)).color(pal.dim));
            }
            if !self.rec.bio.is_empty() {
                heading(ui, pal, "Giới thiệu");
                let g = gal(ui, &self.rec.bio, plain(14.0), pal.text, w, Some(fz(14.0) * 1.65));
                let (r, _) = ui.allocate_exact_size(g.size(), Sense::hover());
                ui.painter().galley(r.min, g, pal.text);
                ui.add_space(10.0);
                ui.label(RichText::new(self.rec.note()).font(plain(11.5)).color(pal.dim));
            }
            if !self.rec.facts.is_empty() {
                ui.add_space(22.0);
                let r = ui.available_rect_before_wrap();
                ui.painter().hline(r.x_range(), r.top(), Stroke::new(1.0_f32, pal.line));
                ui.add_space(20.0);
                heading(ui, pal, "Thông tin cơ bản");
                facts(ui, pal, &self.rec.facts, w);
            }
            if !self.rec.career.is_empty() {
                ui.add_space(22.0);
                let r = ui.available_rect_before_wrap();
                ui.painter().hline(r.x_range(), r.top(), Stroke::new(1.0_f32, pal.line));
                ui.add_space(20.0);
                heading(ui, pal, "Hành trình sự nghiệp");
                career(ui, pal, &self.rec.career, w);
            }
        });
        self.r_info = self.r_info.union(resp.rect);
        self.r_main = resp.rect;
        area.context_menu(|ui| {
            if tip(ui.button("Sao chép prompt tìm Google"), "Chép câu lệnh mẫu để dán vào Google / AI tìm thông tin nghệ sĩ này, rồi dán kết quả lại vào khung này").clicked() { *cp = true; ui.close(); }
        });
    }

    fn side(&self, ui: &mut Ui, pal: &Pal, p: &Player, thumbs: &mut Thumbs, out: &mut Out) {
        card(ui, pal, |ui| {
            heading(ui, pal, "Nổi bật");
            ui.spacing_mut().item_spacing.y = 0.0;
            for (k, &i) in self.rows.iter().take(3).enumerate() {
                if track_row(ui, pal, p, thumbs, i, Some(k + 1)) { *out = Out::PlayFrom(self.rows.clone(), i); }
            }
        });
        if self.rows.len() <= 3 { return; }
        ui.add_space(14.0);
        card(ui, pal, |ui| {
            heading(ui, pal, "Danh sách bài hát");
            ui.spacing_mut().item_spacing.y = 0.0;
            let rest = &self.rows[3..];
            let rh = 50.0;
            let (clip, top) = (ui.clip_rect(), ui.cursor().top()); // chỉ dựng hàng đang nhìn thấy
            let first = (((clip.top() - top) / rh).floor().max(0.0) as usize).min(rest.len());
            let last = ((((clip.bottom() - top) / rh).ceil().max(0.0) as usize) + 1).min(rest.len());
            if first > 0 { ui.add_space(first as f32 * rh); }
            for k in first..last {
                let i = rest[k];
                if track_row(ui, pal, p, thumbs, i, None) { *out = Out::PlayFrom(self.rows.clone(), i); }
            }
            if last < rest.len() { ui.add_space((rest.len() - last) as f32 * rh); }
        });
    }
}
