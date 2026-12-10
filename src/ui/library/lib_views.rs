//! Thuộc: Thư viện nhạc (tách từ lib_page.rs, là module con của nó). Làm: vẽ cột chữ cái A-Z, cây thư mục, lưới Album, danh sách bài (menu chuột phải gồm Thêm vào danh sách phát) và trang các danh sách phát. Không làm: trạng thái lọc / sắp xếp và nút phát (lib_page.rs), lưu danh sách phát (library/playlists.rs).
use super::*;
use crate::ui::common::{svg::{self, P}, theme::{bold, plain, semi}};

const USER: [P; 1] = [P::Path("M5 20c0-4 3-6 7-6s7 2 7 6")];

/// Màu chữ với độ mờ `a` (nền nhẹ trên cả chủ đề tối lẫn sáng).
fn g_text(pal: &Palette, a: f32) -> Color32 { pal.text.gamma_multiply(a) }

/// Vị trí các cột của bảng bài hát (x tính từ lề trái hàng, rộng); rộng 0 = cột bị ẩn.
struct SongCols { thumb_x: f32, title: (f32, f32), artist: (f32, f32), album: (f32, f32), stack: bool }
impl SongCols {
    fn new(total: f32) -> Self {
        if total < 520.0 { // v1.2.0: điện thoại: bìa sát lề trái, tên bài ở trên, ca sĩ ở dưới (hai dòng), không cột Album
            let (pad, tx) = (4.0, 4.0 + 48.0 + 10.0);
            let w = (total - tx - 6.0).max(80.0);
            return Self { thumb_x: pad, title: (tx, w), artist: (tx, w), album: (tx, 0.0), stack: true };
        }
        let (pad, gap) = (10.0 + 8.0, 12.0); // lề hàng 10 (+8 nền chọn) và khoảng cách cột 12
        let inner = (total - pad * 2.0).max(300.0);
        let hide_alb = total < 560.0;
        // chia phần mềm (fr): tên 2.2, ca sĩ 1.4, album 1.4 (ẩn Album thì tên 2 / ca sĩ 1.3); chỉ còn bìa 48 cố định
        let n_cols = 3 + usize::from(!hide_alb); // bìa, tên, ca sĩ, [album]
        let gaps = gap * (n_cols as f32 - 1.0);
        let fr_total = if hide_alb { 3.3 } else { 5.0 };
        let free = (inner - 48.0 - gaps).max(120.0);
        let (t, a, l) = if hide_alb { (2.0, 1.3, 0.0) } else { (2.2, 1.4, 1.4) };
        let u = free / fr_total;
        let mut x = pad;
        let thumb_x = x; x += 48.0 + gap;
        let title = (x, t * u); x += t * u + gap;
        let artist = (x, a * u); x += a * u + gap;
        let album = if hide_alb { (x, 0.0) } else { (x, l * u) };
        Self { thumb_x, title, artist, album, stack: false }
    }
}

impl LibPage {
    /// Cột chữ cái A-Z bên phải lưới Album: bấm để cuộn tới mục bắt đầu bằng chữ đó.
    pub(super) fn letter_bar(&mut self, ui: &mut Ui, pal: &Palette, h: f32) {
        let lh = (h / 27.0).clamp(10.0, 18.0);
        ui.add_space(((h - lh * 27.0) * 0.5).max(0.0)); // căn giữa theo chiều dọc (như .alb-az)
        for k in 0..27 {
            let (rect, resp) = ui.allocate_exact_size(vec2(22.0, lh), Sense::click());
            let has = self.letters[k] != usize::MAX;
            if has && resp.hovered() { ui.painter().rect_filled(rect, 4.0, pal.line); }
            let ch = if k == 0 { '#' } else { (b'A' + k as u8 - 1) as char };
            ui.painter().text(rect.center(), Align2::CENTER_CENTER, ch, semi(10.5), if has { pal.text.gamma_multiply(0.9) } else { pal.dim.gamma_multiply(0.35) });
            if has && tip(resp, &self.letter_tips[k]).clicked() { self.jump = Some(self.letters[k]); }
        }
    }

    /// Cây thư mục kiểu app cũ (lib_tree.css): tiêu đề "Thư mục" cao 34 bấm để thu gọn / mở; mục lùi 17, đường nối chữ L bo 7 nối các mục, mục chọn nền đậm + chữ đậm, số bài mờ bên phải.
    /// Tiêu đề nhánh cây (.lt-hd): cao 34, chữ đậm, mũi tên thu gọn bên phải; trả về true khi bấm.
    fn tree_head(ui: &mut Ui, pal: &Palette, label: &str, open: bool, tp: &str) -> bool {
        let (hr, hresp) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::click());
        if hresp.hovered() { ui.painter().rect_filled(hr, 10.0, pal.line.gamma_multiply(0.5)); ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        ui.painter().text(pos2(hr.left() + 10.0, hr.center().y), Align2::LEFT_CENTER, label, semi(14.0), pal.text);
        let c = pos2(hr.right() - 16.0, hr.center().y);
        let d = if open { 4.0 } else { -4.0 };
        let st = egui::Stroke::new(1.5_f32, pal.dim);
        ui.painter().line_segment([pos2(c.x - 4.0, c.y - d * 0.5), pos2(c.x, c.y + d * 0.5)], st);
        ui.painter().line_segment([pos2(c.x, c.y + d * 0.5), pos2(c.x + 4.0, c.y - d * 0.5)], st);
        tip(hresp, tp).clicked()
    }

    /// Cây bên trái kiểu app cũ (lib_tree.css): nhánh "Thư mục" (thư mục + thư mục con) và nhánh "Danh sách phát"; mục lùi 17, đường nối chữ L bo 7, mục chọn chữ đậm, số bài mờ bên phải.
    pub(super) fn tree(&mut self, ui: &mut Ui, pal: &Palette, p: &Player) {
        let rh = 30.0;
        let total = ui.available_height();
        let fh = if self.pl_open { (total * 0.6).max(120.0) } else { (total - 40.0).max(60.0) };
        if Self::tree_head(ui, pal, "Thư mục", self.tree_open, "Thu gọn / mở rộng sơ đồ thư mục") { self.tree_open = !self.tree_open; }
        let mut pick: Option<(Option<usize>, Option<usize>)> = None;
        if self.tree_open {
        // Hàng cây: (0 = Tất cả, 1 = thư mục k, 2 = thư mục con j của thư mục k đang chọn); thư mục con chỉ hiện dưới thư mục đang chọn (như app cũ).
        let mut rows: Vec<(u8, usize, usize)> = vec![(0, 0, 0)];
        for k in 0..self.folders.len() {
            rows.push((1, k, 0));
            if self.folder == Some(k) { for j in 0..self.folders[k].subs.len() { rows.push((2, k, j)); } }
        }
        let n = rows.len();
        ScrollArea::vertical().id_salt("tree").max_height(fh - 40.0).auto_shrink([false, true]).show_rows(ui, rh, n, |ui, range| {
            for r_i in range {
                let (kind, k, j) = rows[r_i];
                let ind = if kind == 2 { 34.0 } else { 17.0 };
                let (full, r) = ui.allocate_exact_size(vec2(ui.available_width(), rh), Sense::click());
                let rect = Rect::from_min_max(pos2(full.left() + ind, full.top()), full.max);
                let sel = match kind { 0 => self.folder.is_none(), 1 => self.folder == Some(k) && self.sub.is_none(), _ => self.sub == Some(j) };
                let ln = egui::Stroke::new(1.0_f32, pal.line);
                let lx = rect.left() + 1.0;
                let mid = rect.center().y;
                let last = r_i + 1 == n || (kind == 2 && rows[r_i + 1].0 != 2) || (kind == 0 && false);
                ui.painter().line_segment([pos2(lx, rect.top()), pos2(lx, if last { mid - 7.0 } else { rect.bottom() })], ln);
                ui.painter().line_segment([pos2(lx + 7.0, mid), pos2(lx + 13.0, mid)], ln);
                ui.painter().add(egui::epaint::QuadraticBezierShape::from_points_stroke([pos2(lx, mid - 7.0), pos2(lx, mid), pos2(lx + 7.0, mid)], false, Color32::TRANSPARENT, ln));
                let bg = Rect::from_min_max(pos2(rect.left() + 4.0, rect.top() + 1.0), pos2(rect.right() - 2.0, rect.bottom() - 1.0));
                if sel || r.hovered() { ui.painter().rect_filled(bg, 8.0, pal.line.gamma_multiply(if sel { 1.0 } else { 0.6 })); }
                let (name, cnt) = match kind {
                    0 => ("Tất cả thư mục", self.total_text.as_str()),
                    1 => { let f = &self.folders[k]; (if f.name.is_empty() { "(thư mục gốc)" } else { f.name.as_str() }, f.n_text.as_str()) }
                    _ => { let s = &self.folders[k].subs[j]; (s.0.as_str(), s.1.as_str()) }
                };
                let pt = ui.painter_at(Rect::from_min_max(rect.min, pos2(rect.right() - 36.0, rect.bottom())));
                pt.text(pos2(rect.left() + 20.0, mid), Align2::LEFT_CENTER, name, if sel { semi(13.0) } else { plain(13.0) }, if sel { pal.text } else { pal.text.gamma_multiply(0.8) });
                ui.painter().text(pos2(rect.right() - 8.0, mid), Align2::RIGHT_CENTER, cnt, plain(11.0), pal.dim);
                if tip(r, "Chỉ hiện các bài trong thư mục này").clicked() { pick = Some(match kind { 0 => (None, None), 1 => (Some(k), None), _ => (Some(k), Some(j)) }); }
            }
        });
        }
        if let Some((f, sb)) = pick {
            if self.mode == Mode::Lists || self.mode == Mode::Liked { self.set_mode(Mode::Song); }
            self.folder = f; self.sub = sb; self.sel_album = None; self.dirty = true;
        }
        // Nhánh Danh sách phát.
        ui.add_space(6.0);
        if Self::tree_head(ui, pal, "Danh sách phát", self.pl_open, "Thu gọn / mở rộng cây danh sách phát") { self.pl_open = !self.pl_open; }
        if self.pl_open {
            let n = p.lists.items.len();
            if n == 0 { ui.label(RichText::new("Chưa có danh sách phát").size(11.0).color(pal.dim)); }
            let mut open_list: Option<usize> = None;
            ScrollArea::vertical().id_salt("pltree").auto_shrink([false, false]).show_rows(ui, rh, n, |ui, range| {
                for k in range {
                    let (full, r) = ui.allocate_exact_size(vec2(ui.available_width(), rh), Sense::click());
                    let rect = Rect::from_min_max(pos2(full.left() + 17.0, full.top()), full.max);
                    let sel = self.mode == Mode::Lists && self.sel_list == Some(k);
                    let ln = egui::Stroke::new(1.0_f32, pal.line);
                    let (lx, mid) = (rect.left() + 1.0, rect.center().y);
                    ui.painter().line_segment([pos2(lx, rect.top()), pos2(lx, if k + 1 == n { mid - 7.0 } else { rect.bottom() })], ln);
                    ui.painter().line_segment([pos2(lx + 7.0, mid), pos2(lx + 13.0, mid)], ln);
                    ui.painter().add(egui::epaint::QuadraticBezierShape::from_points_stroke([pos2(lx, mid - 7.0), pos2(lx, mid), pos2(lx + 7.0, mid)], false, Color32::TRANSPARENT, ln));
                    let bg = Rect::from_min_max(pos2(rect.left() + 4.0, rect.top() + 1.0), pos2(rect.right() - 2.0, rect.bottom() - 1.0));
                    if sel || r.hovered() { ui.painter().rect_filled(bg, 8.0, pal.line.gamma_multiply(if sel { 1.0 } else { 0.6 })); }
                    let pt = ui.painter_at(Rect::from_min_max(rect.min, pos2(rect.right() - 36.0, rect.bottom())));
                    pt.text(pos2(rect.left() + 20.0, mid), Align2::LEFT_CENTER, &p.lists.items[k].name, if sel { semi(13.0) } else { plain(13.0) }, if sel { pal.text } else { pal.text.gamma_multiply(0.8) });
                    ui.painter().text(pos2(rect.right() - 8.0, mid), Align2::RIGHT_CENTER, p.lists.items[k].tracks.len().to_string(), plain(11.0), pal.dim);
                    if tip(r, "Mở danh sách phát này").clicked() { open_list = Some(k); }
                }
            });
            if let Some(k) = open_list { self.mode = Mode::Lists; self.sel_album = None; self.sel_list = Some(k); self.dirty = true; }
        }
    }

    /// Lưới Album (lib_albums.css): cột tự chia theo cỡ bìa (--alb-sz, khoảng cách 18 x 14), thẻ đệm 8, bìa vuông bo 12; chưa có bìa = ô mờ + chữ cái đầu (\"?\" nếu không có tên), nhãn năm góc trên trái, nút phát tròn góc dưới phải khi rê chuột, tên đậm + nghệ sĩ (\" · N bài\" khi > 1).
    pub(super) fn album_grid(&mut self, ui: &mut Ui, pal: &Palette, p: &Player, thumbs: &mut Thumbs) -> Option<(usize, bool)> {
        let (sz, gx, gy) = (self.cover_px as f32, 14.0_f32, 18.0_f32);
        let w = ui.available_width();
        let cols = (((w + gx) / (sz + gx)).floor() as usize).max(1);
        let colw = (w - gx * (cols as f32 - 1.0)) / cols as f32;
        let cover = (colw - 16.0).max(40.0);
        let card_h = 8.0 + cover + 9.0 + 20.0 + 2.0 + 17.0 + 8.0;
        let row_h = card_h + gy;
        let rows = (self.albums.len() + cols - 1) / cols;
        let mut open: Option<String> = None;
        let mut aact: Option<(usize, bool)> = None;
        let mut sa = ScrollArea::vertical().id_salt("albums").max_height(bot_cut(ui)).auto_shrink([false, false]);
        if let Some(k) = self.jump.take() { sa = sa.vertical_scroll_offset((k / cols) as f32 * (row_h + ui.spacing().item_spacing.y)); }
        let so = sa.show_rows(ui, row_h, rows, |ui, range| {
            for r in range {
                let (rect, _) = ui.allocate_exact_size(vec2(w, row_h), Sense::hover());
                for c in 0..cols {
                    let k = r * cols + c;
                    if k >= self.albums.len() { break; }
                    let a = &self.albums[k];
                    let cell = Rect::from_min_size(pos2(rect.left() + c as f32 * (colw + gx), rect.top()), vec2(colw, card_h));
                    let resp = ui.interact(cell, ui.id().with(("alb", k)), Sense::click());
                    let cr = Rect::from_min_size(pos2(cell.left() + 8.0, cell.top() + 8.0), vec2(cover, cover));
                    let pc = pos2(cr.right() - 8.0 - 17.0, cr.bottom() - 8.0 - 17.0);
                    let presp = ui.interact(Rect::from_center_size(pc, vec2(34.0, 34.0)), ui.id().with(("albpl", k)), Sense::click());
                    let hov = resp.hovered() || presp.hovered();
                    if hov { ui.painter().rect_filled(cell, 14.0, pal.line.gamma_multiply(0.5)); }
                    match thumbs.get(&p.tracks[a.tracks[0]].path) {
                        Some(tex) => { ui.painter().image(tex.id(), cr, lw::cover_uv(tex.size_vec2()), Color32::WHITE); }
                        None => {
                            ui.painter().rect_filled(cr, 12.0, pal.line);
                            let ch = a.title.chars().next().or_else(|| a.artist.chars().next()).map_or('?', |c| c.to_uppercase().next().unwrap_or(c));
                            ui.painter().text(cr.center(), Align2::CENTER_CENTER, ch, bold(36.0), pal.dim.gamma_multiply(0.7));
                        }
                    }
                    if self.show_year && a.year > 0 {
                        let g = ui.painter().layout_no_wrap(a.ytext.clone(), bold(12.0), pal.text);
                        let yr = Rect::from_min_size(pos2(cr.left() + 8.0, cr.top() + 8.0), vec2(g.size().x + 16.0, g.size().y + 4.0));
                        ui.painter().rect_filled(yr, 8.0, pal.line);
                        ui.painter().galley(pos2(yr.left() + 8.0, yr.top() + 2.0), g, pal.text);
                    }
                    if hov {
                        ui.painter().circle_filled(pc, 17.0, pal.text);
                        crate::ui::common::icon::paint(ui.painter(), Icon::Play, Rect::from_center_size(pc, vec2(16.0, 16.0)), lw::on_text(pal));
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    let pt = ui.painter_at(cell.shrink2(vec2(8.0, 0.0)));
                    pt.text(pos2(cr.left(), cr.bottom() + 9.0), Align2::LEFT_TOP, album_name(&a.title), semi(14.0), pal.text);
                    pt.text(pos2(cr.left(), cr.bottom() + 31.0), Align2::LEFT_TOP, &a.meta, plain(12.5), pal.dim);
                    if tip(presp.clone(), "Phát album này").clicked() { aact = Some((k, false)); }
                    else if tip(resp.clone(), "Mở album này để xem và phát các bài").clicked() { open = Some(a.title.clone()); }
                    resp.context_menu(|ui| {
                        if tip(ui.button("Phát album"), "Phát các bài của album này từ đầu").clicked() { aact = Some((k, false)); ui.close(); }
                        if tip(ui.button("Trộn album"), "Phát các bài của album này theo thứ tự ngẫu nhiên").clicked() { aact = Some((k, true)); ui.close(); }
                    });
                }
            }
        });
        if crate::input::hold::tick(ui.ctx(), so.state.offset.y <= 1.0, so.inner_rect) { self.hold_rescan = true; } // v1.1.12: Android: đè giữ 1,5 giây ở đầu danh sách = làm mới thư viện
        if let Some(s) = open { self.sel_album = Some(s); self.dirty = true; }
        aact
    }

    /// Đầu trang một album (lib_albhero.css / lib_albhero.js): nền bìa mờ dần xuống, nút "Album" quay lại, bìa lớn (16vw, 120-200), tên 22-34 đậm, nghệ sĩ (bấm mở trang nghệ sĩ), "N BÀI (thời lượng)", năm + LOSSLESS / LOSSY, nút Phát / Trộn cao 40. Trả về (bấm quay lại, nghệ sĩ cần mở, Some(trộn?) nếu bấm Phát / Trộn).
    pub(super) fn album_hero(&mut self, ui: &mut Ui, pal: &Palette, thumbs: &mut Thumbs, fr: &mut Free, nu: &NowUi) -> (bool, Option<String>, Option<bool>) {
        let Some(h) = self.hero.as_ref() else { return (false, None, None) };
        let (mut back, mut art, mut play) = (false, None, None);
        let w = ui.available_width();
        let vw = w + 230.0; // gần đúng bề ngang cửa sổ (đơn vị vw của app cũ)
        let cov = (vw * 0.16).clamp(120.0, 200.0);
        let ts = (vw * 0.03).clamp(22.0, 34.0);
        let col_h = ts * 1.2 + 22.0 + 14.0 + 20.0 + 40.0 + 9.0 * 4.0 + 8.0; // cột chữ: tên, nghệ sĩ, thống kê, năm, nút
        let rh = cov.max(col_h);
        let hh = 12.0 + 28.0 + 14.0 + rh + 16.0;
        let (rect, _) = ui.allocate_exact_size(vec2(w, hh), Sense::hover());
        let tex = h.cover.as_ref().and_then(|c| thumbs.get(c));
        // Nền bìa mờ như app cũ (thẻ bo góc, màu bìa mờ mịn): ảnh nền 24x24 do luồng nền tính sẵn (thumbs.blur), phóng to nội suy => mịn, không vỡ hạt; không blur thật (B3.5).
        let card = rect.shrink2(vec2(10.0, 4.0));
        if tex.is_some() {
            if let Some(bt) = h.cover.as_ref().and_then(|c| thumbs.blur(c)) {
                // Như .ah-bg của app cũ: ảnh bìa mờ phủ thẻ (nới 30 px mỗi cạnh, cắt giữa kiểu cover), tối 55% độ đục 90% (sáng: 110% / 45%), mờ dần xuống đáy (mask 45% -> trong suốt).
                let (op, br) = if pal.dark { (0.9_f32, 0.55_f32) } else { (0.45, 1.0) };
                let big = card.expand(30.0);
                let (fx, fy) = if big.width() >= big.height() { (1.0, big.height() / big.width()) } else { (big.width() / big.height(), 1.0) };
                let m1 = big.top() + 0.45 * big.height();
                let (r, n) = (22.0_f32, 8);
                let mut rows: Vec<(f32, f32)> = vec![]; // (y, thụt vào hai bên để bo góc)
                for i in 0..=n { let dy = r * i as f32 / n as f32; rows.push((card.top() + dy, r - (r * r - (r - dy) * (r - dy)).max(0.0).sqrt())); }
                if m1 > card.top() + r && m1 < card.bottom() - r { rows.push((m1, 0.0)); }
                for i in (0..=n).rev() { let dy = r * i as f32 / n as f32; rows.push((card.bottom() - dy, r - (r * r - (r - dy) * (r - dy)).max(0.0).sqrt())); }
                let mut mesh = egui::Mesh::with_texture(bt.id());
                for (y, inset) in rows {
                    let al = if y <= m1 { 1.0 } else { (1.0 - (y - m1) / (big.bottom() - m1)).clamp(0.0, 1.0) } * op;
                    let v = (255.0 * br).min(255.0) * al;
                    let col = Color32::from_rgba_premultiplied(v as u8, v as u8, v as u8, (255.0 * al) as u8);
                    for x in [card.left() + inset, card.right() - inset] {
                        let uv = pos2(0.5 + (x - big.center().x) / big.width() * fx, 0.5 + (y - big.center().y) / big.height() * fy);
                        mesh.vertices.push(egui::epaint::Vertex { pos: pos2(x, y), uv, color: col });
                    }
                }
                let nr = mesh.vertices.len() as u32 / 2;
                for i in 0..nr.saturating_sub(1) { let k = i * 2; mesh.indices.extend_from_slice(&[k, k + 1, k + 2, k + 1, k + 3, k + 2]); }
                ui.painter().add(egui::Shape::mesh(mesh));
            }
        }
        // Nút "Album" quay lại: cao 28, đệm 8 / 12, bo 14, nền 14%.
        let bg = g_text(pal, 0.14);
        let bt = ui.painter().layout_no_wrap("Album".into(), semi(12.0), pal.text);
        let br = Rect::from_min_size(pos2(rect.left() + 28.0, rect.top() + 12.0), vec2(8.0 + 14.0 + 6.0 + bt.size().x + 12.0, 28.0));
        let (br, bs) = fr.xf(nu, "l.back", "Album: Quay lại", br); // Tùy chỉnh giao diện: dời / đổi cỡ
        let bresp = ui.interact(br, ui.id().with("ah_back"), Sense::click());
        ui.painter().rect_filled(br, 14.0 * bs, if bresp.hovered() { g_text(pal, 0.24) } else { bg });
        crate::ui::common::icon::paint(ui.painter(), Icon::Back, Rect::from_center_size(pos2(br.left() + (8.0 + 7.0) * bs, br.center().y), vec2(14.0, 14.0) * bs), pal.text);
        let bt = ui.painter().layout_no_wrap("Album".into(), semi(12.0 * bs), pal.text);
        ui.painter().galley(pos2(br.left() + 28.0 * bs, br.center().y - bt.size().y * 0.5), bt, pal.text);
        if tip(bresp, "Bỏ lọc và quay lại trang Album").clicked() { back = true; }
        // Bìa lớn.
        let top = rect.top() + 12.0 + 28.0 + 14.0;
        let cr0 = Rect::from_min_size(pos2(rect.left() + 28.0, top + (rh - cov)), vec2(cov, cov)); // hàng canh đáy (align-items: flex-end)
        let (cr, _) = fr.xf(nu, "l.cov", "Album: Bìa", cr0);
        let cr0 = cr0; let x = cr0.right() + 22.0; // cột chữ giữ chỗ cũ khi bìa bị dời
        match &tex {
            Some(t) => { ui.painter().image(t.id(), cr, lw::cover_uv(t.size_vec2()), Color32::WHITE); }
            None => {
                ui.painter().rect_filled(cr, 8.0, g_text(pal, 0.08));
                let ch = h.title.chars().next().map_or('?', |c| c.to_uppercase().next().unwrap_or(c));
                ui.painter().text(cr.center(), Align2::CENTER_CENTER, ch, bold(48.0), pal.dim.gamma_multiply(0.7));
            }
        }
        // Cột chữ: canh đáy bằng đáy hàng.
        let tw = (rect.right() - 28.0 - x).max(60.0);
        let mut y = top + rh - col_h;
        let tg = ui.painter().layout_no_wrap(h.title.clone(), bold(ts), pal.text);
        ui.painter_at(Rect::from_min_size(pos2(x, y), vec2(tw, ts * 1.7))).galley(pos2(x, y), tg, pal.text); // cao 1.7 lần cỡ chữ: không cắt chân chữ (g, y, ạ)
        y += ts * 1.2 + 9.0;
        if !h.artist.is_empty() { // avatar tròn 22 + tên (semi 14); bấm mở trang nghệ sĩ
            let ng = ui.painter().layout_no_wrap(h.artist.clone(), semi(14.0), pal.text);
            let ar = Rect::from_min_size(pos2(x, y), vec2((22.0 + 8.0 + ng.size().x).min(tw), 22.0));
            let aresp = ui.interact(ar, ui.id().with("ah_artist"), Sense::click());
            let ac = pos2(x + 11.0, y + 11.0);
            ui.painter().circle_filled(ac, 11.0, g_text(pal, 0.16));
            ui.painter().circle_stroke(ac + vec2(0.0, -2.2), 2.4, egui::Stroke::new(1.2_f32, pal.text));
            svg::paint(ui.painter(), Rect::from_center_size(ac, vec2(12.0, 12.0)), &USER, pal.text, None);
            ui.painter_at(ar).galley(pos2(x + 30.0, y + 11.0 - ng.size().y * 0.5), ng.clone(), pal.text);
            if aresp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); ui.painter().line_segment([pos2(x + 30.0, y + 11.0 + ng.size().y * 0.5), pos2(x + 30.0 + ng.size().x, y + 11.0 + ng.size().y * 0.5)], egui::Stroke::new(1.0_f32, pal.text)); }
            if tip(aresp, &format!("Mở trang nghệ sĩ {}", h.artist)).clicked() { art = Some(h.artist.clone()); }
        }
        y += 22.0 + 9.0;
        ui.painter().text(pos2(x, y), Align2::LEFT_TOP, &h.stat, bold(11.0), pal.dim);
        y += 14.0 + 9.0;
        let mut yx = x;
        if !h.year.is_empty() { let g = ui.painter().layout_no_wrap(h.year.clone(), bold(11.0), pal.dim); let wv = g.size().x; ui.painter().galley(pos2(yx, y + 10.0 - g.size().y * 0.5), g, pal.dim); yx += wv + 8.0; }
        let ql = if h.lossless { "LOSSLESS" } else { "LOSSY" };
        let qg = ui.painter().layout_no_wrap(ql.into(), bold(11.0), pal.text);
        let qr = Rect::from_min_size(pos2(yx, y), vec2(qg.size().x + 14.0, 20.0));
        ui.painter().rect_filled(qr, 5.0, g_text(pal, 0.16));
        ui.painter().galley(pos2(qr.left() + 7.0, qr.center().y - qg.size().y * 0.5), qg, pal.text);
        y += 20.0 + 9.0 + 8.0;
        let pw = 22.0 * 2.0 + 23.0 + ui.painter().layout_no_wrap("Phát".into(), semi(14.0), pal.text).size().x;
        let sw = 22.0 * 2.0 + 23.0 + ui.painter().layout_no_wrap("Trộn".into(), semi(14.0), pal.text).size().x;
        if hpill(ui, pal, Icon::Play, "Phát", true, Rect::from_min_size(pos2(x, y), vec2(pw, 40.0)), fr, nu, "l.play", "Album: Phát", "Phát toàn bộ album, từ bài đầu tiên") { play = Some(false); }
        if hpill(ui, pal, Icon::Shuffle, "Trộn", false, Rect::from_min_size(pos2(x + pw + 10.0, y), vec2(sw, 40.0)), fr, nu, "l.shuf", "Album: Trộn", "Phát ngẫu nhiên toàn bộ album") { play = Some(true); }
        (back, art, play)
    }

    /// Tiêu đề cột (.vl-head): cao 34, chữ HOA 11.5 mờ, cột đang xếp màu nhấn + ▲/▼; bấm: tăng dần -> giảm dần -> về Mặc định (như app cũ).
    fn song_head(&mut self, ui: &mut Ui, pal: &Palette, cols: &SongCols) {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::hover());
        ui.painter().line_segment([pos2(rect.left(), rect.bottom()), pos2(rect.right(), rect.bottom())], egui::Stroke::new(1.0_f32, pal.line));
        let heads: [(u8, &str, f32, f32, &str); 3] = [
            (1, "TÊN BÀI", cols.title.0, cols.title.1, "Sắp xếp theo tên bài (bấm lần nữa: giảm dần, lần nữa: về mặc định ca sĩ → album → tên bài)"),
            (2, "CA SĨ", cols.artist.0, cols.artist.1, "Sắp xếp theo ca sĩ (bấm lần nữa: giảm dần, lần nữa: về mặc định ca sĩ → album → tên bài)"),
            (3, "ALBUM", cols.album.0, cols.album.1, "Sắp xếp theo album (bấm lần nữa: giảm dần, lần nữa: về mặc định ca sĩ → album → tên bài)"),
        ];
        for (k, name, mut x, mut w, tp) in heads {
            if cols.stack { // hai dòng: tiêu đề cột đặt cạnh nhau cho bấm xếp
                match k { 1 => { x = cols.title.0; w = 80.0; } 2 => { x = cols.title.0 + 90.0; w = 80.0; } _ => {} }
            }
            if w <= 0.0 { continue; }
            let cell = Rect::from_min_size(pos2(rect.left() + x, rect.top()), vec2(w, 34.0));
            let on = self.sort_song == k;
            let resp = ui.interact(cell, ui.id().with(("song_head", k)), Sense::click());
            if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
            let col = if on { pal.accent } else if resp.hovered() { pal.text } else { pal.dim };
            let mut txt = name.to_string();
            if on { txt.push_str(if self.sort_desc { " ▼" } else { " ▲" }); }
            let pt = ui.painter_at(cell);
            let g = pt.layout_no_wrap(txt, semi(11.5), col);
            pt.galley(pos2(cell.left(), cell.center().y - g.size().y * 0.5), g, col);
            if tip(resp, tp).clicked() {
                if self.sort_song != k { self.sort_song = k; self.sort_desc = false; }
                else if !self.sort_desc { self.sort_desc = true; }
                else { self.sort_song = 0; self.sort_desc = false; }
                self.dirty = true;
            }
        }
    }

    /// Bảng bài hát (v0.8.17): 48 bìa | 2.2fr tên | 1.4fr ca sĩ | 1.4fr album; khoảng cách 12, lề 10. Bỏ 3 cột Định dạng / Thời gian / Tim (thay bằng panel thông tin bên phải; Thích nằm ở menu chuột phải). Hẹp < 560: ẩn Album.
    pub(super) fn song_list(&mut self, ui: &mut Ui, pal: &Palette, p: &Player, thumbs: &mut Thumbs) -> RowActs {
        let rh = 56.0;
        let (mut play, mut qact, mut fav, mut pl): (Option<usize>, Option<(usize, bool)>, Option<usize>, Option<PlAct>) = (None, None, None, None);
        let (mut art, mut alb): (Option<String>, Option<String>) = (None, None);
        let mut pick: Option<PathBuf> = None;
        let in_list = self.sel_list.is_some();
        let cols = SongCols::new(ui.available_width());
        ui.add_space(4.0);
        if cfg!(target_os = "android") { // v1.2.0: số liệu tải Drive (điện thoại không có Cài đặt) để đo tốc độ mạng
            let g = crate::library::gdrive::stats();
            let o = crate::library::offline::status(); // v1.2.1: tiến độ lưu nhạc về máy
            if !o.is_empty() { ui.label(egui::RichText::new(o).size(10.0).color(pal.dim)); if crate::library::offline::active() { ui.ctx().request_repaint_after(std::time::Duration::from_secs(3)); } }
            if !g.is_empty() { ui.label(egui::RichText::new(g).size(10.0).color(pal.dim)); ui.ctx().request_repaint_after(std::time::Duration::from_secs(2)); }
        }
        self.song_head(ui, pal, &cols);
        let so = ScrollArea::vertical().id_salt("songs").max_height(bot_cut(ui)).auto_shrink([false, false]).show_rows(ui, rh, self.filtered.len(), |ui, range| {
            for k in range {
                let i = self.filtered[k];
                let t = &p.tracks[i];
                let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), rh), Sense::click());
                let cur = p.cur == Some(i);
                let chosen = if self.multi.is_empty() { self.info.sel.as_deref() == Some(t.path.as_path()) } else { self.multi.contains(&t.path) };
                if cur || chosen || resp.hovered() {
                    ui.painter().rect_filled(rect.shrink2(vec2(if cols.stack { 2.0 } else { 8.0 }, 1.0)), 8.0, pal.line.gamma_multiply(if cur || chosen { 1.0 } else { 0.6 }));
                }
                let tsz = if cols.stack { 46.0 } else { 42.0 };
                let tr = Rect::from_min_size(pos2(rect.left() + cols.thumb_x, rect.top() + (rh - tsz) / 2.0), vec2(tsz, tsz));
                match thumbs.get(&t.path) {
                    Some(tex) => { ui.painter().image(tex.id(), tr, lw::cover_uv(tex.size_vec2()), Color32::WHITE); }
                    None => { ui.painter().rect_filled(tr, 6.0, pal.line); }
                }
                let cell = |x: f32, w: f32| Rect::from_min_size(pos2(rect.left() + x, rect.top()), vec2(w, rh));
                let tc = if cols.stack { Rect::from_min_size(pos2(rect.left() + cols.title.0, rect.top() + 6.0), vec2(cols.title.1, 24.0)) } else { cell(cols.title.0, cols.title.1) };
                let mut link = |ui: &mut Ui, c: Rect, txt: &str, id: &str, tp: String| -> bool { // chữ bấm được: gạch chân khi rê chuột
                    let g = ui.painter().layout_no_wrap(txt.to_string(), plain(13.0), pal.dim);
                    let hr = Rect::from_min_size(c.min, vec2(g.size().x.min(c.width()), c.height()));
                    let rs = ui.interact(hr, ui.id().with((id, k)), Sense::click());
                    if rs.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); let y = c.center().y + g.size().y * 0.5; ui.painter_at(c).line_segment([pos2(c.left(), y), pos2(c.left() + g.size().x, y)], egui::Stroke::new(1.0_f32, pal.text)); }
                    tip(rs, &tp).clicked()
                };
                ui.painter_at(tc).text(pos2(tc.left(), tc.center().y), Align2::LEFT_CENTER, &t.title, semi(14.0), if cur { pal.accent } else { pal.text });
                let ac = if cols.stack { Rect::from_min_size(pos2(rect.left() + cols.artist.0, rect.top() + 30.0), vec2(cols.artist.1, 20.0)) } else { cell(cols.artist.0, cols.artist.1) };
                { // mỗi nghệ sĩ là một chữ bấm riêng: bấm ai mở trang người đó (dấu , & feat. x không bấm được)
                    let pa = ui.painter_at(ac);
                    let mut x = ac.left();
                    for (n, (seg, is_name)) in lw::artist_parts(&t.artist).into_iter().enumerate() {
                        if x >= ac.right() { break; }
                        let g = pa.layout_no_wrap(seg.to_string(), plain(13.0), pal.dim);
                        let wv = g.size().x;
                        if is_name {
                            let hr = Rect::from_min_size(pos2(x, ac.top()), vec2(wv.min(ac.right() - x), ac.height()));
                            let rs = ui.interact(hr, ui.id().with(("s_art", k, n)), Sense::click());
                            let hov = rs.hovered();
                            if hov { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); let y = ac.center().y + g.size().y * 0.5; pa.line_segment([pos2(x, y), pos2(x + wv, y)], egui::Stroke::new(1.0_f32, pal.text)); }
                            pa.galley(pos2(x, ac.center().y - g.size().y * 0.5), g, if hov { pal.text } else { pal.dim });
                            if tip(rs, &format!("Mở trang nghệ sĩ {}", seg)).clicked() { art = Some(seg.to_string()); }
                        } else {
                            pa.galley(pos2(x, ac.center().y - g.size().y * 0.5), g, pal.dim);
                        }
                        x += wv;
                    }
                }
                if cols.album.1 > 0.0 {
                    let lc = cell(cols.album.0, cols.album.1);
                    ui.painter_at(lc).text(pos2(lc.left(), lc.center().y), Align2::LEFT_CENTER, album_name(&t.album), plain(13.0), pal.dim);
                    if link(ui, lc, album_name(&t.album), "s_alb", format!("Mở {}", album_name(&t.album))) { alb = Some(t.album.clone()); }
                }
                if resp.clicked() { // bấm 1 lần: chọn, hiện thông tin; Ctrl: thêm / bớt; Shift: chọn cả dải
                    let m = ui.input(|i| i.modifiers);
                    if m.shift && self.anchor.is_some() {
                        let a = self.anchor.clone().and_then(|a| self.filtered.iter().position(|&j| p.tracks[j].path == a)).unwrap_or(k);
                        self.multi = self.filtered[a.min(k)..=a.max(k)].iter().map(|&j| p.tracks[j].path.clone()).collect();
                    } else if m.command {
                        if self.multi.is_empty() { if let Some(s) = self.info.sel.clone() { self.multi.insert(s); } }
                        if !self.multi.remove(&t.path) { self.multi.insert(t.path.clone()); }
                        self.anchor = Some(t.path.clone());
                    } else { self.multi.clear(); self.anchor = Some(t.path.clone()); pick = Some(t.path.clone()); }
                }
                if resp.double_clicked() { play = Some(i); pick = Some(t.path.clone()); self.multi.clear(); } // bấm 2 lần: phát
                let liked = p.favs.has(&t.path);
                resp.context_menu(|ui| {
                    if tip(ui.button(if liked { "Bỏ Thích" } else { "Thích" }), if liked { "Bỏ bài này khỏi Đã thích" } else { "Thích bài này (lưu vào Đã thích)" }).clicked() { fav = Some(i); ui.close(); }
                    if tip(ui.button("Phát tiếp theo"), "Phát bài này ngay sau bài đang phát").clicked() { qact = Some((i, true)); ui.close(); }
                    if tip(ui.button("Thêm vào hàng chờ"), "Thêm bài này vào cuối danh sách sắp phát").clicked() { qact = Some((i, false)); ui.close(); }
                    let mr = ui.menu_button("Thêm vào danh sách phát", |ui| {
                        for (k, l) in p.lists.items.iter().enumerate() {
                            if ui.button(l.name.as_str()).clicked() { pl = Some(PlAct::Add(i, k)); ui.close(); }
                        }
                        if ui.button("+ Danh sách mới").clicked() { pl = Some(PlAct::New(i)); ui.close(); }
                    });
                    tip(mr.response, "Thêm bài này vào một danh sách phát (hoặc tạo danh sách mới)");
                    if in_list && tip(ui.button("Chuyển lên trong danh sách"), "Dời bài này lên một vị trí trong danh sách phát (chỉ thấy đúng khi sắp xếp Mặc định)").clicked() { pl = Some(PlAct::Move(i, -1)); ui.close(); }
                    if in_list && tip(ui.button("Chuyển xuống trong danh sách"), "Dời bài này xuống một vị trí trong danh sách phát (chỉ thấy đúng khi sắp xếp Mặc định)").clicked() { pl = Some(PlAct::Move(i, 1)); ui.close(); }
                    if in_list && tip(ui.button("Bỏ khỏi danh sách phát"), "Bỏ bài này khỏi danh sách đang xem (không xóa file)").clicked() { pl = Some(PlAct::Remove(i)); ui.close(); }
                    if tip(ui.button("Hiện trong thư mục"), "Mở thư mục chứa tệp nhạc này trong File Explorer").clicked() { shell::reveal(&t.path); ui.close(); }
                });
            }
        });
        if crate::input::hold::tick(ui.ctx(), so.state.offset.y <= 1.0, so.inner_rect) { self.hold_rescan = true; } // v1.1.12: Android: đè giữ 1,5 giây ở đầu danh sách = làm mới thư viện
        RowActs { play, q: qact, fav, pl, art, alb, pick }
    }

    /// Trang các danh sách phát: mỗi hàng có Phát / Trộn / Đổi tên / Xóa (xóa hỏi lại bằng nút thứ hai; không xóa file nhạc).
    pub(super) fn lists_view(&mut self, ui: &mut Ui, pal: &Palette, p: &mut Player) {
        let (mut open, mut play, mut del, mut commit): (Option<usize>, Option<(usize, bool)>, Option<usize>, Option<(usize, String)>) = (None, None, None, None);
        let (mut ren, mut new_list, mut cancel) = (None::<usize>, false, false);
        if tip(ui.button("+ Danh sách mới"), "Tạo một danh sách phát trống (rồi đặt tên)").clicked() { new_list = true; }
        ui.add_space(6.0);
        let n = p.lists.items.len();
        if n == 0 {
            ui.label(RichText::new("Chưa có danh sách phát. Bấm chuột phải một bài > Thêm vào danh sách phát.").color(pal.dim));
        }
        let rh = 48.0;
        ScrollArea::vertical().id_salt("lists").max_height(bot_cut(ui)).auto_shrink([false, false]).show_rows(ui, rh, n, |ui, range| {
            for k in range {
                let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), rh), Sense::click());
                if resp.hovered() { ui.painter().rect_filled(rect.shrink2(vec2(4.0, 1.0)), 8.0, pal.line.gamma_multiply(0.6)); }
                let editing = self.renaming.as_ref().map_or(false, |r| r.0 == k);
                let mut x = rect.right() - 10.0;
                let mut btn = |ui: &mut Ui, label: &str, w: f32, tipt: &str| -> bool {
                    let r = Rect::from_min_size(pos2(x - w, rect.center().y - 13.0), vec2(w, 26.0));
                    x -= w + 6.0;
                    tip(ui.put(r, egui::Button::new(label)), tipt).clicked()
                };
                if editing {
                    if btn(ui, "Hủy", 44.0, "Bỏ đổi tên") { cancel = true; }
                    if btn(ui, "Lưu", 44.0, "Lưu tên mới (Enter)") { if let Some(r) = &self.renaming { commit = Some(r.clone()); } }
                    if let Some(r) = self.renaming.as_mut() {
                        let er = Rect::from_min_size(pos2(rect.left() + 16.0, rect.center().y - 13.0), vec2((x - rect.left() - 24.0).max(80.0), 26.0));
                        let te = ui.put(er, TextEdit::singleline(&mut r.1));
                        te.request_focus();
                        if te.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) { commit = Some(r.clone()); }
                        if ui.input(|i| i.key_pressed(egui::Key::Escape)) { cancel = true; }
                    }
                } else {
                    if self.confirm_del == Some(k) {
                        if btn(ui, "Hủy", 44.0, "Không xóa") { self.confirm_del = None; }
                        if btn(ui, "Xóa thật", 70.0, "Xóa danh sách này (các file nhạc vẫn còn nguyên)") { del = Some(k); }
                    } else {
                        if btn(ui, "Xóa", 44.0, "Xóa danh sách phát này (hỏi lại, không xóa file nhạc)") { self.confirm_del = Some(k); }
                        if btn(ui, "Đổi tên", 66.0, "Đổi tên danh sách phát này") { ren = Some(k); }
                    }
                    if btn(ui, "Trộn", 44.0, "Phát danh sách này theo thứ tự ngẫu nhiên") { play = Some((k, true)); }
                    if btn(ui, "Phát", 44.0, "Phát danh sách này từ đầu") { play = Some((k, false)); }
                    let pt = ui.painter_at(Rect::from_min_max(rect.min, pos2(x, rect.bottom())));
                    pt.text(pos2(rect.left() + 16.0, rect.top() + 8.0), Align2::LEFT_TOP, &p.lists.items[k].name, FontId::proportional(14.5), pal.text);
                    pt.text(pos2(rect.left() + 16.0, rect.top() + 28.0), Align2::LEFT_TOP, self.list_texts.get(k).map_or("", |s| s.as_str()), FontId::proportional(12.0), pal.dim);
                    if tip(resp, "Mở danh sách phát này").clicked() { open = Some(k); }
                }
            }
        });
        if new_list {
            let k = p.lists.new_list();
            self.renaming = Some((k, p.lists.items[k].name.clone()));
        }
        if let Some(k) = ren { self.renaming = Some((k, p.lists.items[k].name.clone())); self.confirm_del = None; }
        if cancel { self.renaming = None; }
        if let Some((k, name)) = commit { p.lists.rename(k, &name); self.renaming = None; }
        if let Some(k) = del { p.lists.delete(k); self.confirm_del = None; self.renaming = None; }
        if let Some((k, sh)) = play { let l = p.list_indices(k); p.play_list(l, sh); }
        if let Some(k) = open { self.sel_list = Some(k); self.dirty = true; }
    }
}

/// Nút viên thuốc cao 40 của đầu trang album, dời / đổi cỡ được trong Tùy chỉnh giao diện (nhãn `id`, `name`).
fn hpill(ui: &mut Ui, pal: &Palette, ic: Icon, label: &str, _first: bool, nat: Rect, fr: &mut Free, nu: &NowUi, id: &'static str, name: &'static str, tp: &str) -> bool {
    let (r, s) = fr.xf(nu, id, name, nat);
    let resp = ui.interact(r, ui.id().with(id), Sense::click());
    let hov = resp.hovered();
    if hov { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    let g = ui.painter().layout_no_wrap(label.to_string(), semi(14.0 * s), pal.text);
    let p = ui.painter();
    p.rect_filled(r, 20.0 * s, Color32::from_white_alpha(lw::soft_alpha(pal, false, hov))); // nền mềm cùng tông thư viện, không viền
    crate::ui::common::icon::paint(p, ic, Rect::from_center_size(pos2(r.left() + 30.0 * s, r.center().y), vec2(16.0, 16.0) * s), pal.text);
    p.galley(pos2(r.left() + 45.0 * s, r.center().y - g.size().y * 0.5), g, pal.text);
    tip(resp, tp).clicked()
}

/// v1.2.5: điện thoại: vùng cuộn thấp hơn khung 12 px để bìa hàng cuối không tràn ra khe giữa khung và Thanh phát. PC giữ nguyên.
fn bot_cut(ui: &egui::Ui) -> f32 { if cfg!(target_os = "android") { (ui.available_height() - 12.0).max(80.0) } else { f32::INFINITY } }
