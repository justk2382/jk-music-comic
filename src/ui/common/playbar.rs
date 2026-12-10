//! Thuộc: thanh phát (đáy, bố cục theo app cũ). Làm: khung bo góc bao quanh, bìa nhỏ + tên bài + ca sĩ / album / năm bấm được (trái); Trộn / Trước / Phát-Tạm dừng / Kế / Lặp và thanh tiến độ có thời gian hai đầu (giữa); Thích, Cài đặt âm thanh, âm lượng (phải); thanh tua / âm lượng kiểu app cũ (rãnh 4 → 6 px khi rê, núm trắng, bong bóng thời gian), thanh tua lấy màu bìa đổi màu mượt; mọi khối b.* dời / đổi cỡ được trong Tùy chỉnh giao diện. Không làm: Equalizer (Cài đặt), danh sách phát (trang Đang phát).
use super::{icon::{draw_heart, paint, Icon}, theme::{semi, Palette}, tooltip::tip};
use crate::core::config::NowUi;
use crate::ui::now::free_layout::Free;
use crate::library::{artists::split_artists, thumbs::Thumbs};
use crate::player::{Player, Repeat};
use crate::library::scan::fmt_time;
use egui::{self, pos2, vec2, Align2, Color32, FontId, Rect, Response, Sense, Ui};

/// Thanh trượt kiểu app cũ (.slider, app.css): ô bấm cao 18 px; rãnh 4 px (rê / kéo: 6 px) nền mờ; phần đã chạy tô `fill`; núm trắng 12 px hiện dần khi rê / kéo (0,15 giây), kèm vòng + quầng màu `fill` khi `glow`; `total` = có bong bóng thời gian khi rê (.tip: nền đen mờ, chữ trắng 11,5, bo 7). Trả về (phản hồi, giá trị 0..1).
fn slider(ui: &mut Ui, id: &str, r: Rect, frac: f32, pal: &Palette, fill: Color32, glow: bool, total: Option<f32>) -> (Response, f32) {
    let hit = Rect::from_center_size(r.center(), vec2(r.width(), 18.0));
    let resp = ui.interact(hit, ui.id().with(id), Sense::click_and_drag());
    let mut f = frac.clamp(0.0, 1.0);
    if resp.dragged() || resp.clicked() {
        if let Some(pt) = resp.interact_pointer_pos() { f = ((pt.x - r.left()) / r.width().max(1.0)).clamp(0.0, 1.0); }
    }
    let on = resp.hovered() || resp.dragged();
    let t = ui.ctx().animate_bool_with_time(ui.id().with((id, "hv")), on, 0.15);
    let h = 4.0 + 2.0 * t;
    let tr = Rect::from_center_size(r.center(), vec2(r.width(), h));
    let bg = if pal.dark { Color32::from_white_alpha(41) } else { Color32::from_black_alpha(46) };
    ui.painter().rect_filled(tr, 2.0, bg);
    let played = Rect::from_min_size(tr.min, vec2(tr.width() * f, h));
    if played.width() > 0.5 { ui.painter().rect_filled(played, 2.0, fill); }
    if t > 0.01 {
        let c = pos2(tr.left() + tr.width() * f, tr.center().y);
        let p = ui.painter();
        if glow {
            p.circle_filled(c, 15.0 * t, fill.gamma_multiply(0.14));
            p.circle_filled(c, 12.0 * t, fill.gamma_multiply(0.18));
            p.circle_filled(c, 9.0 * t, fill.gamma_multiply(0.55));
        }
        p.circle_filled(c + vec2(0.0, 1.0), 7.0 * t, Color32::from_black_alpha(70));
        p.circle_filled(c, 6.0 * t, Color32::WHITE);
    }
    if let (Some(total), true) = (total, on) {
        let hp = if resp.dragged() { f } else { ui.input(|i| i.pointer.hover_pos()).map_or(f, |q| ((q.x - r.left()) / r.width().max(1.0)).clamp(0.0, 1.0)) };
        let lp = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::new("sk_tip")));
        let g = lp.layout_no_wrap(fmt_time(hp * total), crate::ui::common::theme::plain(11.5), Color32::WHITE);
        let (w, hh) = (g.size().x + 16.0, g.size().y + 6.0);
        let bx = Rect::from_min_size(pos2(r.left() + r.width() * hp - w * 0.5, hit.top() - 2.0 - hh), vec2(w, hh));
        lp.rect_filled(bx, 7.0, Color32::from_black_alpha(222));
        lp.galley(pos2(bx.left() + 8.0, bx.top() + 3.0), g, Color32::WHITE);
    }
    (resp, f)
}

/// Một hàng chữ gồm nhiều đoạn; đoạn có `go` bấm được (rê chuột: sáng + gạch chân + trỏ tay). Cắt theo `clip`.
fn links(ui: &mut Ui, clip: Rect, y: f32, segs: &[(String, Option<(u8, String)>, String)], font: FontId, pal: &Palette, meta: &mut Option<(u8, String)>, id: &str) {
    let pt = ui.painter_at(clip);
    let mut x = clip.left();
    for (k, (txt, go, tp)) in segs.iter().enumerate() {
        if x >= clip.right() { break; }
        let g0 = pt.layout_no_wrap(txt.clone(), font.clone(), pal.dim);
        let r = Rect::from_min_size(pos2(x, y), g0.size());
        let mut col = pal.dim;
        if let Some(target) = go {
            let vis = r.intersect(clip);
            if vis.width() > 2.0 {
                let resp = ui.interact(vis, ui.id().with((id, k)), Sense::click());
                if resp.hovered() {
                    col = pal.text;
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    pt.line_segment([pos2(r.left(), r.bottom() - 1.0), pos2(r.right(), r.bottom() - 1.0)], egui::Stroke::new(1.0_f32, pal.text));
                }
                if tip(resp, tp).clicked() { *meta = Some(target.clone()); }
            }
        }
        let g = pt.layout_no_wrap(txt.clone(), font.clone(), col);
        pt.galley(pos2(x, y), g, col);
        x += r.width();
    }
}

/// Màu thanh tua đổi mượt (0,6 giây) về màu `target`.
fn smooth(ctx: &egui::Context, target: Color32) -> Color32 {
    let a = |k: &str, v: u8| ctx.animate_value_with_time(egui::Id::new(("sk_acc", k.to_string())), v as f32, 0.6).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgb(a("r", target.r()), a("g", target.g()), a("b", target.b()))
}

/// Nút icon trong ô `r` (đã qua Tùy chỉnh giao diện); trả về phản hồi.
fn btn_r(ui: &mut Ui, id: &str, r: Rect, ic: Icon, glyph: f32, col: Color32) -> Response {
    let resp = ui.interact(r, ui.id().with(id), Sense::click());
    if resp.hovered() { ui.painter().rect_filled(r, 8.0, col.gamma_multiply(0.12)); }
    paint(ui.painter(), ic, Rect::from_center_size(r.center(), vec2(glyph, glyph)), col);
    resp
}

/// Khối nút icon của Thanh phát: tâm tự nhiên `c`, dời / đổi cỡ theo `fr` (mã khối `id`).
fn blk_btn(ui: &mut Ui, fr: &mut Free, nu: &NowUi, id: &'static str, name: &'static str, c: egui::Pos2, ic: Icon, glyph: f32, col: Color32) -> Response {
    let (r, s) = fr.xf(nu, id, name, Rect::from_center_size(c, vec2(38.0, 34.0)));
    btn_r(ui, id, r, ic, glyph * s, col)
}

/// Trả về true nếu người dùng vừa đổi âm lượng (để lưu cấu hình). `center` = true khi bấm nút Trung tâm âm thanh; `mixer` = phản hồi của nút đó (app gắn menu chuột phải). Mỗi khối (b.*) dời / đổi cỡ được trong Tùy chỉnh giao diện (`fr`, `nu`).
/// Android (A2): thanh phát gọn cho màn hình dọc: hàng trên = bìa + tên bài + Trước / Phát / Kế; hàng dưới = thời gian + thanh tua. Không làm: Thích, Âm lượng, Trung tâm âm thanh (dùng nút âm lượng điện thoại).
#[allow(clippy::too_many_arguments)]
fn compact(ui: &mut Ui, pal: &Palette, p: &mut Player, thumbs: &mut Thumbs, meta: &mut Option<(u8, String)>, fr: &mut Free, nu: &NowUi, open_ok: bool, seek_color: bool) -> bool {
    use crate::ui::common::theme::plain;
    let rect = ui.max_rect();
    fr.bar = Some(rect);
    ui.painter().rect_filled(rect, 14.0, pal.panel);
    // v1.2.7: gọn 2 hàng: bìa vuông bên trái (bấm mở Đang phát); bên phải hàng nút (Ngẫu nhiên, Trước, Phát, Kế, Lặp, +, Danh sách) và hàng thanh tua. Không tên bài / nghệ sĩ.
    let cs = (rect.height() - 20.0).clamp(40.0, 64.0);
    let cover = Rect::from_min_size(pos2(rect.left() + 10.0, rect.center().y - cs * 0.5), vec2(cs, cs));
    match p.cur_track().and_then(|t| thumbs.get(&t.path)) {
        Some(tex) => { ui.put(cover, egui::Image::new(egui::load::SizedTexture::new(tex.id(), tex.size_vec2())).fit_to_exact_size(cover.size()).corner_radius(8.0)); }
        None => { ui.painter().rect_filled(cover, 8.0, pal.line); }
    }
    if open_ok && !fr.edit && p.cur_track().is_some() && tip(ui.interact(cover, egui::Id::new("bar_cover_open"), egui::Sense::click()), "Mở trang Đang phát").clicked() { *meta = Some((9, String::new())); }
    let x0 = cover.right() + 6.0;
    let x1 = rect.right() - 6.0;
    // v1.2.8: 3 nhóm cách nhau bằng gạch mỏng: [Ngẫu nhiên, Lặp] | [Trước, PHÁT (nền tròn), Kế] | [+, Danh sách]
    let g = 12.0;
    let step = (x1 - x0 - 2.0 * g) / 7.0;
    let cy = rect.top() + 24.0;
    let cx = |k: f32| x0 + step * (k + 0.5) + g * (if k < 2.0 { 0.0 } else if k < 5.0 { 1.0 } else { 2.0 });
    let sepc = pal.dim.gamma_multiply(0.35);
    for sx in [x0 + step * 2.0 + g * 0.5, x0 + step * 5.0 + g * 1.5] { ui.painter().line_segment([pos2(sx, cy - 10.0), pos2(sx, cy + 10.0)], egui::Stroke::new(1.0_f32, sepc)); }
    ui.painter().circle_filled(pos2(cx(3.0), cy), 17.0, pal.text.gamma_multiply(0.12));
    let sc = if p.shuffle { pal.text } else { pal.dim };
    let st = if p.shuffle { "Ngẫu nhiên: đang bật (bấm để tắt)" } else { "Ngẫu nhiên: đang tắt (bấm để bật phát ngẫu nhiên)" };
    if tip(blk_btn(ui, fr, nu, "b.shuf", "Thanh phát: Ngẫu nhiên", pos2(cx(0.0), cy), Icon::Shuffle, 18.0, sc), st).clicked() { p.shuffle = !p.shuffle; }
    if tip(blk_btn(ui, fr, nu, "b.prev", "Thanh phát: Bài trước", pos2(cx(2.0), cy), Icon::Prev, 18.0, pal.text), "Bài trước (về đầu bài nếu đã nghe quá 3 giây)").clicked() { p.prev(); }
    let (ic, t) = if p.playing { (Icon::Pause, "Tạm dừng") } else { (Icon::Play, "Phát") };
    if tip(blk_btn(ui, fr, nu, "b.play", "Thanh phát: Phát / Tạm dừng", pos2(cx(3.0), cy), ic, 22.0, pal.text), t).clicked() { p.toggle(); }
    if tip(blk_btn(ui, fr, nu, "b.next", "Thanh phát: Bài kế", pos2(cx(4.0), cy), Icon::Next, 18.0, pal.text), "Bài kế").clicked() { p.next(); }
    let (ri, rc, rt) = match p.repeat {
        Repeat::Off => (Icon::Repeat, pal.dim, "Lặp lại: đang tắt (bấm để lặp cả danh sách)"),
        Repeat::All => (Icon::Repeat, pal.text, "Lặp lại: cả danh sách (bấm để lặp một bài)"),
        Repeat::One => (Icon::Repeat1, pal.text, "Lặp lại: một bài (bấm để tắt lặp)"),
    };
    if tip(blk_btn(ui, fr, nu, "b.rep", "Thanh phát: Lặp lại", pos2(cx(1.0), cy), ri, 18.0, rc), rt).clicked() { p.repeat = p.repeat.cycle(); }
    let (padd_r, _) = fr.xf(nu, "b.padd", "Thanh phát: Thêm vào danh sách phát", Rect::from_center_size(pos2(cx(5.0), cy), vec2(38.0, 34.0)));
    let (plist_r, _) = fr.xf(nu, "b.plist", "Thanh phát: Chọn danh sách phát", Rect::from_center_size(pos2(cx(6.0), cy), vec2(38.0, 34.0)));
    let (pid_a, pid_l) = (egui::Id::new("pb_menu_add"), egui::Id::new("pb_menu_list"));
    let (mut open_a, mut open_l) = (ui.ctx().data(|d| d.get_temp::<bool>(pid_a)).unwrap_or(false), ui.ctx().data(|d| d.get_temp::<bool>(pid_l)).unwrap_or(false));
    if tip(btn_r(ui, "b.padd", padd_r, Icon::Plus, 18.0, pal.text), "Thêm bài đang phát vào một danh sách phát (hoặc tạo danh sách mới)").clicked() { open_a = !open_a; open_l = false; }
    if tip(btn_r(ui, "b.plist", plist_r, Icon::Folder, 18.0, if p.queue_is_list() { pal.accent } else { pal.text }), "Chọn danh sách phát: phát các bài trong danh sách đó (kể cả Ngẫu nhiên / Lặp lại)").clicked() { open_l = !open_l; open_a = false; }
    // Menu nổi (mở lên phía trên nút): thêm vào danh sách / chọn danh sách để phát
    let esc = ui.input(|i| i.key_pressed(egui::Key::Escape));
    let mut close = esc;
    if open_a || open_l {
        let anchor = if open_a { padd_r } else { plist_r };
        egui::Area::new(egui::Id::new("pb_menu")).order(egui::Order::Foreground).pivot(Align2::RIGHT_BOTTOM).fixed_pos(pos2(rect.right().min(anchor.right() + 6.0), anchor.top() - 6.0)).show(ui.ctx(), |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                ui.set_min_width(200.0);
                egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                    if open_a {
                        let path = p.cur_track().map(|t| t.path.clone());
                        if path.is_none() { ui.label("Chưa có bài đang phát."); }
                        if let Some(path) = path {
                            let names: Vec<String> = p.lists.items.iter().map(|l| l.name.clone()).collect();
                            for (k, n) in names.iter().enumerate() { if ui.button(n.as_str()).clicked() { p.lists.add(k, &path); close = true; } }
                            if ui.button("+ Danh sách mới").clicked() { let k = p.lists.new_list(); p.lists.add(k, &path); close = true; }
                        }
                    } else {
                        if ui.button("Tất cả bài hát").clicked() { let v: Vec<usize> = (0..p.tracks.len()).collect(); p.play_list(v, false); close = true; }
                        let lists: Vec<(String, Vec<std::path::PathBuf>)> = p.lists.items.iter().map(|l| (l.name.clone(), l.tracks.clone())).collect();
                        if lists.is_empty() { ui.label("Chưa có danh sách phát nào."); }
                        for (n, tr) in lists.iter() {
                            if ui.button(n.as_str()).clicked() {
                                let set: std::collections::HashSet<&std::path::PathBuf> = tr.iter().collect();
                                let v: Vec<usize> = p.tracks.iter().enumerate().filter(|(_, t)| set.contains(&t.path)).map(|(i, _)| i).collect();
                                p.play_list(v, false); close = true;
                            }
                        }
                    }
                });
            });
        });
        if close { open_a = false; open_l = false; }
    }
    ui.ctx().data_mut(|d| { d.insert_temp(pid_a, open_a); d.insert_temp(pid_l, open_l); });
    // Hàng thanh tua: thời gian + thanh
    let sy = rect.bottom() - 16.0;
    let sr = Rect::from_min_max(pos2(x0 + 40.0, sy - 4.0), pos2(x1 - 44.0, sy + 4.0));
    let dur = p.dur().max(1.0);
    let (resp, f) = slider(ui, "pb_seek", sr, p.frac(), pal, if seek_color { pal.accent } else { pal.text }, seek_color, Some(dur));
    if resp.drag_stopped() || resp.clicked() { p.seek(f * dur); }
    let shown = if resp.dragged() { fmt_time(f * dur) } else { p.pos_text.clone() };
    let dt = p.cur_track().map(|t| if t.dur > 1.0 { t.dur_text.clone() } else { "--:--".to_string() }).unwrap_or_else(|| fmt_time(0.0));
    ui.painter().text(pos2(x0 + 2.0, sy), Align2::LEFT_CENTER, shown, plain(12.0), pal.dim);
    ui.painter().text(pos2(x1 - 2.0, sy), Align2::RIGHT_CENTER, dt, plain(12.0), pal.dim);
    false
}

pub fn show(ui: &mut Ui, pal: &Palette, p: &mut Player, thumbs: &mut Thumbs, center: &mut bool, mixer: &mut Option<Response>, seek_color: bool, meta: &mut Option<(u8, String)>, fr: &mut Free, nu: &NowUi, open_ok: bool, mini: &mut bool) -> bool {
    if cfg!(target_os = "android") { return compact(ui, pal, p, thumbs, meta, fr, nu, open_ok, seek_color); }
    let fsb = crate::ui::common::theme::fs_get(); // cỡ gốc Thanh phát; khu tên bài f.fsbmeta, khu thời gian f.fsbtime nhân thêm
    let mut vol_changed = false;
    let rect = ui.max_rect();
    fr.bar = Some(rect);
    let path = p.cur_track().map(|t| t.path.clone());
    let target = if seek_color { path.as_ref().and_then(|x| thumbs.accent(x)) } else { None }.unwrap_or(pal.text);
    let ac = smooth(ui.ctx(), target);
    // Khung bo góc bao quanh thanh phát (app cũ có khung ngoài), pha nhẹ màu bìa vào nền.
    let tint = if seek_color && target != pal.text { Color32::from_rgb(((pal.panel.r() as u16 * 95 + ac.r() as u16 * 5) / 100) as u8, ((pal.panel.g() as u16 * 95 + ac.g() as u16 * 5) / 100) as u8, ((pal.panel.b() as u16 * 95 + ac.b() as u16 * 5) / 100) as u8) } else { pal.panel };
    let tint = if crate::ui::common::theme::glass() { tint.gamma_multiply((0.22 * crate::ui::common::theme::dens(2)).min(1.0)) } else { tint }; // Mica trong: khung thanh phát cũng trong suốt như app cũ
    ui.painter().rect_filled(rect, 14.0, tint);
    if crate::ui::common::theme::glass() && crate::ui::common::theme::veil_pct() > 0 { ui.painter().rect_filled(rect, 14.0, Color32::from_rgba_unmultiplied(8, 10, 16, (crate::ui::common::theme::veil_pct() as f32 * 2.55) as u8)); } // độ phủ tối của kính
    let cy = rect.center().y;
    let cx = rect.center().x;
    // v0.6.2: cửa sổ hẹp: thanh âm lượng co (144 -> 70 px) rồi cụm nút giữa khít lại (khe x f, tới 0,6) để KHÔNG đè lên nhóm Thích / Cài đặt / Âm lượng ở bên phải.
    let vw = (rect.width() / 2.0 - 352.0).clamp(70.0, 144.0);
    let f = ((rect.width() / 2.0 - 177.0 - vw - 8.0 - 19.0 - 52.0) / 148.0).clamp(0.6, 1.0);
    // --- Trái: bìa 52px + tên bài ---
    let nat_cover = Rect::from_center_size(pos2(rect.left() + 31.0 + 26.0, cy), vec2(52.0, 52.0));
    let (cover, _) = fr.xf(nu, "b.cover", "Thanh phát: ảnh bìa nhỏ", nat_cover);
    // Bìa nhỏ chỉ tương tác khi KHÔNG ở trang Đang phát (`open_ok`) và không đang chỉnh bố cục: rê vào = viền sáng + ảnh phóng nhẹ (hover.css app cũ), tooltip, bấm mở Đang phát.
    let can_open = open_ok && !fr.edit && p.cur_track().is_some();
    let hv = ui.ctx().animate_bool_with_time(egui::Id::new("bar_cover_hv"), can_open && ui.rect_contains_pointer(cover), 0.3);
    match p.cur_track().and_then(|t| thumbs.get(&t.path)) {
        Some(tex) => {
            let big = cover.expand(cover.width() * 0.03 * hv); // phóng 1,06 lần khi rê chuột
            ui.put(big, egui::Image::new(egui::load::SizedTexture::new(tex.id(), tex.size_vec2())).fit_to_exact_size(big.size()).corner_radius(8.0));
        }
        None => { ui.painter().rect_filled(cover, 8.0, pal.line); }
    }
    if hv > 0.01 { ui.painter().rect_stroke(cover, 8.0, egui::Stroke::new(2.0_f32, ac.gamma_multiply(0.55 * hv)), egui::StrokeKind::Outside); }
    if can_open {
        let r = ui.interact(cover, egui::Id::new("bar_cover_open"), egui::Sense::click());
        if r.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        if tip(r, "Mở trang Đang phát").clicked() { *meta = Some((9, String::new())); }
    }
    let tw = (cx - (148.0 * f + 82.0) - nat_cover.right() - 24.0).clamp(80.0, 380.0);
    let nat_meta = Rect::from_min_size(pos2(nat_cover.right() + 18.0, cy - 24.0), vec2(tw, 48.0));
    let (mr, ms) = fr.xf_wh(nu, "b.meta", "f.bmeta", "Thanh phát: cụm tên bài và nghệ sĩ (kéo chấm góc để đổi dài / ngắn)", nat_meta);
    crate::ui::common::theme::set_zone(fsb, nu.layout.get("f.fsbmeta"));
    let pt = ui.painter_at(mr);
    let title = p.cur_track().map(|t| t.title.clone()).unwrap_or_else(|| "Chưa phát bài nào".to_string());
    pt.text(pos2(mr.left(), mr.center().y - 2.0 * ms), Align2::LEFT_BOTTOM, title, semi(14.5 * ms), pal.text);
    let mut segs: Vec<(String, Option<(u8, String)>, String)> = vec![];
    if let Some(t) = p.cur_track() {
        for (k, a) in split_artists(&t.artist).iter().enumerate() {
            if k > 0 { segs.push((", ".into(), None, String::new())); }
            segs.push((a.clone(), Some((0, a.clone())), format!("Xem tất cả bài hát của {}", a)));
        }
        if segs.is_empty() { segs.push((t.artist.clone(), None, String::new())); }
        if !t.album.is_empty() {
            segs.push((" - ".into(), None, String::new()));
            segs.push((t.album.clone(), Some((1, t.album.clone())), format!("Xem tất cả bài hát trong album {}", t.album)));
        }
        if t.year > 0 {
            segs.push((" · ".into(), None, String::new()));
            segs.push((t.year.to_string(), Some((2, t.year.to_string())), format!("Xem tất cả bài hát phát hành năm {}", t.year)));
        }
    }
    let ly = mr.center().y - 1.0 * ms;
    links(ui, Rect::from_min_size(pos2(mr.left(), ly), vec2(mr.width(), 18.0 * ms)), ly, &segs, crate::ui::common::theme::plain(12.5 * ms), pal, meta, "pb_meta");
    crate::ui::common::theme::set_fs(fsb);
    // --- Giữa: nút điều khiển + thanh tiến độ ---
    let ty = cy - 10.0;
    let sc = if p.shuffle { pal.text } else { pal.dim };
    let st = if p.shuffle { "Ngẫu nhiên: đang bật (bấm để tắt)" } else { "Ngẫu nhiên: đang tắt (bấm để bật phát ngẫu nhiên)" };
    if tip(blk_btn(ui, fr, nu, "b.shuf", "Thanh phát: Ngẫu nhiên", pos2(cx - 148.0 * f, ty), Icon::Shuffle, 18.0, sc), st).clicked() { p.shuffle = !p.shuffle; }
    if tip(blk_btn(ui, fr, nu, "b.prev", "Thanh phát: Bài trước", pos2(cx - 74.0 * f, ty), Icon::Prev, 18.0, pal.text), "Bài trước (về đầu bài nếu đã nghe quá 3 giây)").clicked() { p.prev(); }
    let (ic, t) = if p.playing { (Icon::Pause, "Tạm dừng (Space)") } else { (Icon::Play, "Phát (Space)") };
    if tip(blk_btn(ui, fr, nu, "b.play", "Thanh phát: Phát / Tạm dừng", pos2(cx, ty), ic, 20.0, pal.text), t).clicked() { p.toggle(); }
    if tip(blk_btn(ui, fr, nu, "b.next", "Thanh phát: Bài kế", pos2(cx + 74.0 * f, ty), Icon::Next, 18.0, pal.text), "Bài kế").clicked() { p.next(); }
    let (ri, rc, rt) = match p.repeat {
        Repeat::Off => (Icon::Repeat, pal.dim, "Lặp lại: đang tắt (bấm để lặp cả danh sách)"),
        Repeat::All => (Icon::Repeat, pal.text, "Lặp lại: cả danh sách (bấm để lặp một bài)"),
        Repeat::One => (Icon::Repeat1, pal.text, "Lặp lại: một bài (bấm để tắt lặp)"),
    };
    if tip(blk_btn(ui, fr, nu, "b.rep", "Thanh phát: Lặp lại", pos2(cx + 148.0 * f, ty), ri, 18.0, rc), rt).clicked() { p.repeat = p.repeat.cycle(); }
    let sy = cy + 15.0;
    let sw = (rect.width() - (616.0 + vw)).clamp(100.0, 394.0);
    let nat_sr = Rect::from_center_size(pos2(cx, sy), vec2(sw, 8.0)); // vị trí tự nhiên của thanh tua: hai số thời gian bám vào đây, KHÔNG bám theo thanh tua đã dời / đổi dài
    let sr = fr.xf_w(nu, "b.seek", "f.seek", "Thanh phát: thanh tua (kéo chấm góc để đổi dài / ngắn)", nat_sr);
    let dur = p.dur().max(1.0);
    let (resp, f) = slider(ui, "pb_seek", sr, p.frac(), pal, if seek_color { pal.accent } else { pal.text }, seek_color, Some(dur));
    if resp.drag_stopped() || resp.clicked() { p.seek(f * dur); }
    let shown = if resp.dragged() { fmt_time(f * dur) } else { p.pos_text.clone() };
    let (tc, tcs) = fr.xf(nu, "b.tcur", "Thanh phát: số thời gian đầu", Rect::from_center_size(pos2(nat_sr.left() - 20.0 - 24.0, sy), vec2(48.0, 20.0)));
    crate::ui::common::theme::set_zone(fsb, nu.layout.get("f.fsbtime"));
    let tms = crate::ui::common::theme::show_times();
    if tms { ui.painter().text(pos2(tc.right(), tc.center().y), Align2::RIGHT_CENTER, shown, crate::ui::common::theme::plain(15.0 * tcs), pal.dim); }
    let dt = p.cur_track().map(|t| if t.dur > 1.0 { t.dur_text.clone() } else { "--:--".to_string() }).unwrap_or_else(|| fmt_time(0.0));
    let (td, tds) = fr.xf(nu, "b.tdur", "Thanh phát: số thời gian cuối", Rect::from_center_size(pos2(nat_sr.right() + 20.0 + 24.0, sy), vec2(48.0, 20.0)));
    if tms { ui.painter().text(pos2(td.left(), td.center().y), Align2::LEFT_CENTER, dt, crate::ui::common::theme::plain(15.0 * tds), pal.dim); }
    crate::ui::common::theme::set_fs(fsb);
    tip(resp, "Kéo hoặc bấm để tua tới vị trí khác trong bài");
    // --- Phải: Thích, Cài đặt âm thanh, âm lượng ---
    let nat_vr = Rect::from_center_size(pos2(rect.right() - 15.0 - vw / 2.0, cy), vec2(vw, 8.0));
    let vr = fr.xf_w(nu, "b.volbar", "f.vol", "Thanh phát: thanh âm lượng (kéo chấm góc để đổi dài / ngắn)", nat_vr);
    let (vresp, vf) = slider(ui, "pb_vol", vr, p.volume, pal, pal.text, false, None);
    if vresp.dragged() || vresp.clicked() { p.set_volume(vf); vol_changed = true; }
    tip(vresp, "Âm lượng");
    let (vi, vs) = fr.xf(nu, "b.vol", "Thanh phát: biểu tượng âm lượng", Rect::from_center_size(pos2(nat_vr.left() - 31.0, cy), vec2(24.0, 24.0)));
    let vir = ui.interact(vi.expand(4.0), ui.id().with("pb_mute"), Sense::click());
    if vir.hovered() { ui.painter().rect_filled(vi.expand(4.0), 8.0, pal.text.gamma_multiply(0.12)); }
    let muted = p.volume <= 0.001;
    let icol = if muted { pal.dim } else { pal.text };
    paint(ui.painter(), Icon::Vol, Rect::from_center_size(vi.center(), vec2(17.0 * vs, 17.0 * vs)), icol);
    if muted { let c = vi.center(); let d = 9.0 * vs; ui.painter().line_segment([pos2(c.x - d, c.y + d), pos2(c.x + d, c.y - d)], egui::Stroke::new(1.8_f32, pal.text)); }
    if tip(vir, if muted { "Bật tiếng (về lại mức âm lượng trước khi tắt)" } else { "Tắt tiếng (bấm lại để bật)" }).clicked() { p.toggle_mute(); vol_changed = true; }
    let mr2 = tip(blk_btn(ui, fr, nu, "b.audio", "Thanh phát: Trung tâm âm thanh", pos2(nat_vr.left() - 83.0, cy), Icon::Gear, 17.0, pal.text), "Trung tâm âm thanh: thiết bị, Equalizer, Crossfade, ReplayGain (chuột phải: lối tắt nhanh)");
    if mr2.clicked() { *center = true; }
    if tip(blk_btn(ui, fr, nu, "b.mini", "Thanh phát: Mini-Player", pos2(nat_vr.left() - 187.0, cy), Icon::Mini, 17.0, pal.text), "Mini-Player: thu cửa sổ thành thanh nhỏ luôn nằm trên cùng (M)").clicked() { *mini = true; } // v1.1.12: chuyển từ thanh tab xuống
    *mixer = Some(mr2);
    if let Some(i) = p.cur.filter(|&i| i < p.tracks.len()) {
        let liked = p.favs.has(&p.tracks[i].path);
        let (hr, hs) = fr.xf(nu, "b.fav", "Thanh phát: Đã thích", Rect::from_center_size(pos2(nat_vr.left() - 135.0, cy), vec2(38.0, 34.0)));
        let resp = ui.interact(hr, ui.id().with("pb_like"), Sense::click());
        if resp.hovered() { ui.painter().rect_filled(hr, 8.0, pal.dim.gamma_multiply(0.15)); }
        draw_heart(ui.painter(), hr.center(), 16.0 * hs, liked, pal.text);
        let t = if liked { "Bỏ Thích bài này" } else { "Thích bài này (lưu vào Đã thích)" };
        if tip(resp, t).clicked() { p.favs.toggle(&p.tracks[i].path); }
    }
    vol_changed
}
