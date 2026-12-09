//! Thuộc: Tìm nhanh (Ctrl+K). Làm: ô gõ đè đúng chỗ ô tìm trên thanh tab + khung kết quả bung ngay dưới (bìa 56, tên, nghệ sĩ · album, chip năm / định dạng / bit / kbps, nhãn LOSSLESS, thời lượng; mã app cũ web/js/music/p5.js + css/music/p5.css); bấm hoặc Enter để phát. Không làm: lọc Thư viện (ui/library), phát nhạc (player.rs).
use super::{theme::{bold, plain, semi, Palette}, tooltip::tip};
use crate::{library::{artists::split_artists, thumbs::Thumbs}, player::Player, ui::artist::artist_photo::Photos};
use egui::{pos2, vec2, Align2, Area, Color32, Context, Frame, Id, Key, Margin, Order, Rect, ScrollArea, Sense, Stroke, StrokeKind, TextEdit};

const ROW_H: f32 = 76.0;

pub struct Quick { pub open: bool, pub pick_artist: Option<String>, arts: Vec<(String, usize)>, photos: Option<Photos>, q: String, hits: Vec<usize>, shown_q: String, shown_ver: u32, res_rect: Rect, focus: bool }

impl Quick {
    pub fn new() -> Self { Self { open: false, pick_artist: None, arts: vec![], photos: None, q: String::new(), hits: vec![], shown_q: String::new(), shown_ver: u32::MAX, res_rect: Rect::NOTHING, focus: false } }
    pub fn toggle(&mut self) { self.open = !self.open; if self.open { self.q.clear(); self.shown_q = "\u{1}".into(); self.focus = true; } }

    /// Dựng lại danh sách khớp chỉ khi chữ gõ hoặc thư viện đổi (B3.4).
    fn refresh(&mut self, p: &Player) {
        let q = crate::core::fold::fold(self.q.trim());
        if q == self.shown_q && self.shown_ver == p.ver { return; }
        let all: Vec<usize> = if q.is_empty() { vec![] } else { (0..p.tracks.len()).filter(|&i| p.tracks[i].search.contains(&q)).collect() };
        let mut am: std::collections::HashMap<String, (String, usize)> = std::collections::HashMap::new(); // nghệ sĩ có tên khớp: (tên, số bài)
        for &i in &all { for a in split_artists(&p.tracks[i].artist) { let k = crate::core::fold::fold(&a); if k.contains(&q) { am.entry(k).or_insert((a, 0)).1 += 1; } } }
        let mut arts: Vec<(String, usize)> = am.into_values().collect();
        arts.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        arts.truncate(4);
        self.arts = arts;
        self.hits = all.into_iter().take(12).collect();
        self.shown_q = q; self.shown_ver = p.ver;
    }

    pub fn show(&mut self, ctx: &Context, pal: &Palette, p: &mut Player, thumbs: &mut Thumbs, bar: Option<Rect>) {
        if !self.open { return; }
        if crate::input::esc::hit(ctx, crate::input::esc::Ov::Quick) { self.open = false; return; }
        self.refresh(p);
        let scr = ctx.content_rect();
        // Ô gõ: cùng chỗ, cùng cỡ với ô Tìm nhanh trên thanh tab (xem tabbar.rs)
        let sw = 440.0_f32.min((scr.width() - 16.0 - 760.0).max(220.0));
        let sr = bar.unwrap_or_else(|| Rect::from_center_size(pos2(scr.center().x, 21.0), vec2(sw, 30.0))); // đúng ô trên thanh tab (kể cả khi đã dời / đổi cỡ)
        let ks = sr.height() / 30.0;
        let box_fill = if pal.dark { pal.panel } else { Color32::from_rgb(242, 243, 246) };
        let mut pick: Option<usize> = None;
        let mut artist: Option<String> = None;
        Area::new(Id::new("quick_bar")).order(Order::Foreground).fixed_pos(sr.min).show(ctx, |ui| {
            ui.set_min_size(sr.size());
            ui.painter().rect(sr, sr.height() * 0.5, box_fill, Stroke::new(1.0_f32, pal.text.gamma_multiply(0.55)), StrokeKind::Inside);
            super::icon::paint(ui.painter(), super::icon::Icon::Search, Rect::from_center_size(pos2(sr.left() + 19.0 * ks, sr.center().y), vec2(13.0 * ks, 13.0 * ks)), pal.text);
            if !cfg!(target_os = "android") { ui.painter().text(pos2(sr.right() - 16.0 * ks, sr.center().y), Align2::RIGHT_CENTER, "ctrl K", egui::FontId::monospace(10.0 * ks), pal.dim); }
            let er = Rect::from_min_max(pos2(sr.left() + 36.0 * ks, sr.top() + 3.0), pos2(sr.right() - 62.0 * ks, sr.bottom() - 3.0));
            let te = ui.put(er, TextEdit::singleline(&mut self.q).id(Id::new("quick_te")).frame(false).margin(Margin::ZERO).font(plain(12.5 * ks)).hint_text("Tìm nhanh...").desired_width(er.width()).vertical_align(egui::Align::Center));
            if self.focus || (!te.has_focus() && !ui.input(|i| i.pointer.any_down())) { te.request_focus(); self.focus = false; } // luôn có con trỏ nháy khi ô đang mở
            tip(te.clone(), "Gõ tên bài, nghệ sĩ hoặc album (Enter phát bài đầu, Esc đóng)");
            if te.has_focus() && ui.input(|i| i.key_pressed(Key::Enter)) { pick = self.hits.first().copied(); }
        });
        // Khung kết quả bung ngay dưới ô (rộng min(560, 80% cửa sổ), cao tối đa min(560, 76%))
        let has_q = !self.q.trim().is_empty();
        self.res_rect = Rect::NOTHING;
        if has_q {
            let w = 560.0_f32.min(scr.width() * 0.8);
            let maxh = 560.0_f32.min(scr.height() * 0.76);
            let fill = if pal.dark { pal.panel } else { Color32::from_rgb(240, 241, 245) };
            let r = Area::new(Id::new("quick_res")).order(Order::Foreground).fixed_pos(pos2((sr.center().x - w * 0.5).clamp(4.0, (scr.right() - w - 4.0).max(4.0)), sr.bottom() + 6.0)).show(ctx, |ui| {
                Frame::new().fill(fill).stroke(Stroke::new(1.0_f32, pal.line)).corner_radius(12.0).inner_margin(Margin::same(6))
                    .shadow(egui::epaint::Shadow { offset: [0, 10], blur: 28, spread: 0, color: Color32::from_black_alpha(60) })
                    .show(ui, |ui| {
                        ui.set_width(w - 12.0);
                        if !self.arts.is_empty() {
                            let ph = self.photos.get_or_insert_with(|| Photos::with_cap(ctx, 8, 128));
                            ph.poll(ctx);
                            for (n, c) in &self.arts { if let Some(a) = art_row(ui, pal, ph, n, *c, w - 12.0) { artist = Some(a); } }
                            if !self.hits.is_empty() { ui.add_space(4.0); }
                        }
                        if self.hits.is_empty() && self.arts.is_empty() {
                            ui.add_space(10.0);
                            ui.vertical_centered(|ui| ui.label(egui::RichText::new("Không tìm thấy bài hát nào").font(plain(12.5)).color(pal.dim)));
                            ui.add_space(10.0);
                        } else {
                            let h = (self.hits.len() as f32 * ROW_H).min(maxh - 12.0);
                            ScrollArea::vertical().max_height(h).min_scrolled_height(h).auto_shrink([false, false]).show(ui, |ui| {
                                for &i in &self.hits { if let Some(r) = row(ui, pal, p, thumbs, i, w - 12.0) { pick = Some(r); } }
                            });
                        }
                    });
            });
            self.res_rect = r.response.rect;
        }
        // Bấm ra ngoài thì đóng (như app cũ: pointerdown ngoài ô và khung kết quả)
        if ctx.input(|i| i.pointer.any_pressed()) {
            if let Some(pt) = ctx.input(|i| i.pointer.interact_pos()) { if !sr.contains(pt) && !self.res_rect.contains(pt) { self.open = false; } }
        }
        if let Some(a) = artist { self.pick_artist = Some(a); self.open = false; return; }
        if let Some(i) = pick { p.play_in(self.hits.clone(), i); self.open = false; }
    }
}

/// Một hàng kết quả. Trả về Some(i) khi bấm.
fn row(ui: &mut egui::Ui, pal: &Palette, p: &Player, thumbs: &mut Thumbs, i: usize, w: f32) -> Option<usize> {
    let t = &p.tracks[i];
    let (r, resp) = ui.allocate_exact_size(vec2(w, ROW_H), Sense::click());
    if resp.hovered() { ui.painter().rect_filled(r, 10.0, pal.line.gamma_multiply(0.55)); ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    let pt = ui.painter();
    let cov = Rect::from_min_size(pos2(r.left() + 12.0, r.center().y - 28.0), vec2(56.0, 56.0));
    match thumbs.get(&t.path) {
        Some(tex) => { egui::Image::new(egui::load::SizedTexture::new(tex.id(), tex.size_vec2())).fit_to_exact_size(cov.size()).corner_radius(8.0).paint_at(ui, cov); }
        None => { pt.rect_filled(cov, 8.0, pal.line); }
    }
    // Cuối hàng: thời lượng + nhãn LOSSLESS
    let mut rx = r.right() - 12.0;
    let dg = pt.layout_no_wrap(t.dur_text.clone(), plain(12.5), pal.dim);
    let dw = dg.size().x.max(38.0);
    pt.galley(pos2(rx - dg.size().x, r.center().y - dg.size().y * 0.5), dg, pal.dim);
    rx -= dw + 10.0;
    if t.lossless {
        let g = pt.layout_no_wrap("LOSSLESS".into(), bold(10.5), Color32::from_rgb(22, 140, 80));
        let b = Rect::from_center_size(pos2(rx - (g.size().x + 20.0) * 0.5, r.center().y), vec2(g.size().x + 20.0, 24.0));
        pt.rect(b, 6.0, Color32::from_rgb(214, 245, 228), Stroke::new(1.0_f32, Color32::from_rgb(120, 214, 160)), StrokeKind::Inside);
        pt.galley(pos2(b.left() + 10.0, b.center().y - g.size().y * 0.5), g, Color32::from_rgb(22, 140, 80));
        rx = b.left() - 10.0;
    }
    // Giữa: tên, nghệ sĩ · album, chip
    let mx = cov.right() + 14.0;
    let clip = Rect::from_min_max(pos2(mx, r.top()), pos2(rx.max(mx + 40.0), r.bottom()));
    let pc = ui.painter_at(clip);
    pc.text(pos2(mx, r.top() + 9.0), Align2::LEFT_TOP, &t.title, bold(14.5), pal.text);
    let art = if t.artist.is_empty() { "—".to_string() } else { t.artist.clone() };
    let sub = if t.album.is_empty() { art } else { format!("{} · {}", art, t.album) };
    pc.text(pos2(mx, r.top() + 29.0), Align2::LEFT_TOP, sub, plain(12.5), pal.dim);
    let mut chips: Vec<(String, bool)> = vec![];
    if t.year > 0 { chips.push((t.year.to_string(), false)); }
    if !t.fmt.is_empty() { chips.push((t.fmt.to_uppercase(), true)); }
    for part in t.info.split(" · ") {
        if part.ends_with(" bit") { chips.push((part.replace(" bit", "-bit"), false)); }
        else if part.ends_with("kbps") { chips.push((part.to_string(), false)); }
    }
    let mut cx = mx;
    for (s, strong) in chips {
        let col = if strong { pal.text } else { pal.dim };
        let g = pc.layout_no_wrap(s, semi(11.0), col);
        let b = Rect::from_min_size(pos2(cx, r.top() + 48.0), vec2(g.size().x + 14.0, 19.0));
        pc.rect(b, 5.0, pal.panel.gamma_multiply(0.6), Stroke::new(1.0_f32, pal.line), StrokeKind::Inside);
        pc.galley(pos2(b.left() + 7.0, b.center().y - g.size().y * 0.5), g, col);
        cx = b.right() + 5.0;
    }
    if tip(resp, "Phát bài này ngay").clicked() { Some(i) } else { None }
}

/// Hàng nghệ sĩ trong kết quả Tìm nhanh: ảnh tròn 36, tên, số bài. Trả Some(tên) khi bấm.
fn art_row(ui: &mut egui::Ui, pal: &Palette, ph: &mut Photos, name: &str, n: usize, w: f32) -> Option<String> {
    let (r, resp) = ui.allocate_exact_size(vec2(w, ROW_H), Sense::click());
    if resp.hovered() { ui.painter().rect_filled(r, 10.0, pal.line.gamma_multiply(0.55)); ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    let av = Rect::from_min_size(pos2(r.left() + 12.0, r.center().y - 28.0), vec2(56.0, 56.0)); // cùng cỡ bìa bài hát (56)
    match ph.get(name) {
        Some(t) => { let a = t.size_vec2().x / t.size_vec2().y.max(1.0); let uv = if a > 1.0 { let m = (1.0 - 1.0 / a) / 2.0; Rect::from_min_max(pos2(m, 0.0), pos2(1.0 - m, 1.0)) } else { let m = (1.0 - a) / 2.0; Rect::from_min_max(pos2(0.0, m), pos2(1.0, 1.0 - m)) };
            egui::Image::new(egui::load::SizedTexture::new(t.id(), t.size_vec2())).uv(uv).fit_to_exact_size(av.size()).corner_radius(28.0).paint_at(ui, av); }
        None => {
            ui.painter().circle_filled(av.center(), 28.0, Color32::from_white_alpha(if pal.dark { 20 } else { 70 }));
            let ch = name.trim().chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_else(|| "?".to_string());
            ui.painter().text(av.center(), Align2::CENTER_CENTER, ch, bold(22.0), pal.dim);
        }
    }
    let mx = av.right() + 14.0;
    ui.painter_at(Rect::from_min_max(pos2(mx, r.top()), pos2(r.right() - 130.0, r.bottom()))).text(pos2(mx, r.top() + 16.0), Align2::LEFT_TOP, name, bold(14.5), pal.text);
    ui.painter().text(pos2(mx, r.top() + 38.0), Align2::LEFT_TOP, "Nghệ sĩ", plain(12.0), pal.dim);
    ui.painter().text(pos2(r.right() - 12.0, r.center().y), Align2::RIGHT_CENTER, format!("{} bài", n), plain(12.5), pal.dim);
    if tip(resp, &format!("Mở trang nghệ sĩ {}", name)).clicked() { Some(name.to_string()) } else { None }
}
