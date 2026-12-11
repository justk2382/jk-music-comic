//! Thuộc: trang Đang phát - bản ĐIỆN THOẠI (Android, v1.2.12 theo ảnh mẫu người dùng). Làm: tiêu đề "Đang phát", bìa lớn giữa (hé bìa bài trước / kế hai bên), tên bài + nghệ sĩ, thanh tua, 5 nút điều khiển, vòng xoay bìa: kéo cả dải bìa, bìa kế trượt vào (v1.2.15), nút Lời bài hát (bấm thì lời thay chỗ ảnh bìa). Không làm: bố cục PC (now_page.rs), vẽ lời có mốc (lyric_view.rs), phát nhạc (player.rs).
use super::lyric_view::LyView;
use crate::library::{lyrics::Lyrics, thumbs::Thumbs};
use crate::player::{Player, Repeat};
use crate::ui::common::{icon::{paint, Icon}, text::ellipsize, theme::{bold, plain, semi, Palette}, tooltip::tip};
use egui::{pos2, vec2, Align2, Color32, Rect, Response, RichText, ScrollArea, Sense, Stroke, TextureHandle, Ui, UiBuilder};

static AUDIO_REQ: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// v1.2.20: nút Trung tâm âm thanh của trang Đang phát điện thoại vừa được chạm (app.rs mở bảng).
pub fn take_audio_req() -> bool { AUDIO_REQ.swap(false, std::sync::atomic::Ordering::Relaxed) }
static COVER: std::sync::Mutex<[f32; 4]> = std::sync::Mutex::new([0.0; 4]);
/// v1.2.14: điểm chạm nằm trên ảnh bìa trang Đang phát (app.rs bỏ qua vuốt đổi trang để vuốt bìa = đổi bài).
pub fn in_cover(p: egui::Pos2) -> bool { COVER.lock().map_or(false, |r| r[2] > r[0] && p.x >= r[0] && p.x <= r[2] && p.y >= r[1] && p.y <= r[3]) }
fn set_cover(r: Option<Rect>) { if let Ok(mut g) = COVER.lock() { *g = r.map_or([0.0; 4], |r| [r.left(), r.top(), r.right(), r.bottom()]); } }

fn ibtn(ui: &mut Ui, c: egui::Pos2, ic: Icon, col: Color32, id: &str, isz: f32) -> Response {
    let r = Rect::from_center_size(c, vec2(48.0, 48.0));
    let resp = ui.interact(r, ui.id().with(id), Sense::click());
    paint(ui.painter(), ic, Rect::from_center_size(c, vec2(isz, isz)), col);
    resp
}

#[allow(clippy::too_many_arguments)]
static INFO: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn show(ui: &mut Ui, pal: &Palette, p: &mut Player, thumbs: &mut Thumbs, full: Rect, tex: Option<&TextureHandle>, lyr: Option<&Lyrics>, ly_wait: bool, lv: &mut LyView, off: f32, show_ly: &mut bool) {
    let Some(t) = p.cur_track() else { return };
    let (title, artist, dur_text, dur) = (t.title.clone(), t.artist.clone(), t.dur_text.clone(), t.dur);
    let pt = ui.painter().clone();
    // Tiêu đề trên cùng
    pt.text(pos2(full.center().x, full.top() + 8.0), Align2::CENTER_TOP, "Đang phát", semi(15.0), pal.text);
    pt.text(pos2(full.center().x, full.top() + 28.0), Align2::CENTER_TOP, if p.queue_is_list() { "Danh sách phát" } else { "Tất cả bài hát" }, plain(12.5), pal.dim);
    // Dải dưới (tính từ đáy lên): nút Lời, hàng nút, thời gian, thanh tua, tên bài
    let ly_y = full.bottom() - 22.0;
    let ctl_y = ly_y - 56.0;
    let time_y = ctl_y - 44.0;
    let bar_y = time_y - 14.0;
    let name_y = bar_y - 70.0;
    let mid = Rect::from_min_max(pos2(full.left() + 12.0, full.top() + 54.0), pos2(full.right() - 12.0, name_y - 12.0));
    set_cover(None);
    let info = INFO.load(std::sync::atomic::Ordering::Relaxed) && !*show_ly;
    if info {
        let path = p.cur_track().map(|t| t.path.clone());
        ui.scope_builder(UiBuilder::new().max_rect(mid), |ui| { ScrollArea::vertical().id_salt("ph_info").auto_shrink([false, false]).show(ui, |ui| super::hires_view::show(ui, pal, path.as_deref())); });
    } else if *show_ly {
        // Lời bài hát thay chỗ ảnh bìa
        ui.scope_builder(UiBuilder::new().max_rect(mid), |ui| match lyr {
            None if ly_wait => {}
            None => { ui.centered_and_justified(|ui| ui.label(RichText::new("Bài này chưa có lời.").size(16.0).color(pal.dim))); }
            Some(l) if l.synced => {
                let area = ui.max_rect();
                ui.allocate_rect(area, Sense::hover());
                if let Some(k) = lv.show(ui, pal, l, p.pos, off, p.dur(), area) { p.seek(l.lines[k].0 + off); }
            }
            Some(l) => {
                ScrollArea::vertical().id_salt("ph_lyrics").auto_shrink([false, false]).show(ui, |ui| {
                    for (_, txt) in l.lines.iter() { ui.label(RichText::new(txt.as_str()).size(18.0).color(pal.text)); ui.add_space(6.0); }
                });
            }
        });
    } else {
        // v1.2.15: vòng xoay bìa: kéo là CẢ dải bìa chạy theo ngón tay, bìa kế trượt vào giữa; thả tay thì trôi êm về chỗ
        let side = mid.width().min(mid.height()).min(full.width() * 0.66).max(80.0);
        let step = side + 22.0;
        let c0 = mid.center();
        let prev = if !p.shuffle { p.cur.and_then(|c| c.checked_sub(1)) } else { None };
        let next = p.upcoming(1).first().copied();
        let dresp = ui.interact(mid, ui.id().with("ph_swipe"), Sense::click_and_drag());
        set_cover(Some(mid));
        let did = ui.id().with("ph_swipe_dx");
        let mut dx: f32 = ui.data(|d| d.get_temp(did)).unwrap_or(0.0);
        if dresp.dragged() {
            let d = dresp.drag_delta().x;
            let edge = (dx > 0.0 && prev.is_none()) || (dx < 0.0 && next.is_none());
            dx += if edge { d * 0.35 } else { d }; // hết bài hai đầu: kéo nặng tay
        } else if dresp.drag_stopped() {
            let v = ui.input(|i| i.pointer.velocity().x);
            if (dx < -step * 0.25 || v < -500.0) && next.is_some() { p.next(); dx += step; }
            else if (dx > step * 0.25 || v > 500.0) && prev.is_some() { p.prev(); dx -= step; }
        } else if dresp.clicked() {
            if let Some(q) = dresp.interact_pointer_pos() {
                if q.x < c0.x - side * 0.5 && prev.is_some() { p.prev(); dx -= step; }
                else if q.x > c0.x + side * 0.5 && next.is_some() { p.next(); dx += step; }
            }
        } else if dx != 0.0 {
            let dt = ui.input(|i| i.stable_dt).min(0.05);
            dx -= dx * (dt * 11.0).min(1.0);
            if dx.abs() < 0.5 { dx = 0.0; }
        }
        if dx != 0.0 { ui.ctx().request_repaint(); }
        ui.data_mut(|d| d.insert_temp(did, dx));
        // bài trước / bài kế lấy bìa nhỏ; bài giữa dùng bìa nét (tex). Đổi bài xong thì danh sách đã tính theo bài MỚI, nên lấy lại.
        let prev = if !p.shuffle { p.cur.and_then(|c| c.checked_sub(1)) } else { None };
        let next = p.upcoming(1).first().copied();
        for (k, idx) in [(-1.0f32, prev), (1.0, next), (0.0, p.cur)] {
            let Some(i) = idx else { continue };
            let x = c0.x + k * step + dx;
            let far = ((x - c0.x).abs() / step).min(1.0);
            let sz = side * (1.0 - 0.14 * far);
            let r = Rect::from_center_size(pos2(x, c0.y), vec2(sz, sz));
            if !r.intersects(full) { continue; }
            let a = (255.0 * (1.0 - 0.35 * far)) as u8;
            let near = (x - c0.x).abs() < step * 0.5;
            if near { pt.add(egui::epaint::Shadow { offset: [0, 10], blur: 28, spread: 0, color: Color32::from_black_alpha(60) }.as_shape(r, 14.0)); }
            let th = if k == 0.0 { tex.cloned() } else { p.tracks.get(i).map(|x| x.path.clone()).and_then(|q| thumbs.get(&q)) };
            match th {
                Some(tx) => { egui::Image::new(egui::load::SizedTexture::new(tx.id(), tx.size_vec2())).corner_radius(14.0).tint(Color32::from_white_alpha(a)).paint_at(ui, r); }
                None => { pt.rect_filled(r, 14.0, pal.line); }
            }
        }
    }
    // Tên bài + nghệ sĩ (giữa)
    let tw = full.width() - 40.0;
    let tt = ellipsize(&pt, &title, &bold(21.0), tw);
    pt.text(pos2(full.center().x, name_y), Align2::CENTER_TOP, tt, bold(21.0), pal.text);
    let at = ellipsize(&pt, &artist, &plain(15.0), tw);
    pt.text(pos2(full.center().x, name_y + 32.0), Align2::CENTER_TOP, at, plain(15.0), pal.dim);
    // Thanh tua
    let (x0, x1) = (full.left() + 26.0, full.right() - 26.0);
    let br = Rect::from_min_max(pos2(x0 - 14.0, bar_y - 22.0), pos2(x1 + 14.0, bar_y + 22.0)); // v1.2.20: vùng chạm cao hơn để dễ nắm núm
    let bresp = ui.interact(br, ui.id().with("ph_seek"), Sense::click_and_drag());
    // v1.2.20: nhớ vị trí ngón tay khi kéo; lúc nhấc tay điện thoại không còn tọa độ nên tua theo vị trí đã nhớ (trước đây tua về chỗ cũ = như không kéo)
    let sk = ui.id().with("ph_seek_f");
    let held: Option<f32> = ui.data(|d| d.get_temp(sk));
    let at = bresp.interact_pointer_pos().filter(|_| dur > 0.0 && (bresp.dragged() || bresp.clicked() || bresp.drag_stopped())).map(|q| ((q.x - x0) / (x1 - x0)).clamp(0.0, 1.0));
    if bresp.dragged() { if let Some(f) = at { ui.data_mut(|d| d.insert_temp(sk, f)); } }
    let frac = at.or(held).unwrap_or(if dur > 0.0 { (p.pos / dur).clamp(0.0, 1.0) } else { 0.0 });
    if dur > 0.0 && (bresp.drag_stopped() || bresp.clicked()) { p.seek(frac * dur); ui.data_mut(|d| d.remove::<f32>(sk)); }
    let kx = x0 + (x1 - x0) * frac;
    pt.line_segment([pos2(x0, bar_y), pos2(x1, bar_y)], Stroke::new(3.0, pal.dim.gamma_multiply(0.4)));
    pt.line_segment([pos2(x0, bar_y), pos2(kx, bar_y)], Stroke::new(3.0, pal.text));
    pt.circle_filled(pos2(kx, bar_y), 6.5, pal.text);
    tip(bresp, "Kéo hoặc chạm để tua");
    pt.text(pos2(x0, time_y), Align2::LEFT_TOP, p.pos_text.as_str(), plain(12.0), pal.dim);
    pt.text(pos2(x1, time_y), Align2::RIGHT_TOP, if dur > 0.0 { dur_text.as_str() } else { "--:--" }, plain(12.0), pal.dim);
    // 5 nút: Lặp lại, Trước, Phát / Dừng, Kế, Ngẫu nhiên
    let cx = |k: f32| full.left() + full.width() * (0.14 + k * 0.18);
    let (ri, rc, rt) = match p.repeat { Repeat::Off => (Icon::Repeat, pal.dim, "Lặp lại: đang tắt (chạm để lặp cả danh sách)"), Repeat::All => (Icon::Repeat, pal.text, "Lặp lại: cả danh sách (chạm để lặp một bài)"), Repeat::One => (Icon::Repeat1, pal.text, "Lặp lại: một bài (chạm để tắt lặp)") };
    if tip(ibtn(ui, pos2(cx(0.0), ctl_y), ri, rc, "ph_rep", 24.0), rt).clicked() { p.repeat = p.repeat.cycle(); }
    if tip(ibtn(ui, pos2(cx(1.0), ctl_y), Icon::Prev, pal.text, "ph_prev", 26.0), "Bài trước").clicked() { p.prev(); }
    pt.circle_filled(pos2(cx(2.0), ctl_y), 26.0, pal.text);
    let (pi, ptp) = if p.playing { (Icon::Pause, "Tạm dừng") } else { (Icon::Play, "Phát") };
    if tip(ibtn(ui, pos2(cx(2.0), ctl_y), pi, pal.bg, "ph_play", 24.0), ptp).clicked() { p.toggle(); }
    if tip(ibtn(ui, pos2(cx(3.0), ctl_y), Icon::Next, pal.text, "ph_next", 26.0), "Bài kế").clicked() { p.next(); }
    let sc = if p.shuffle { pal.text } else { pal.dim };
    if tip(ibtn(ui, pos2(cx(4.0), ctl_y), Icon::Shuffle, sc, "ph_shuf", 24.0), if p.shuffle { "Ngẫu nhiên: đang bật (chạm để tắt)" } else { "Ngẫu nhiên: đang tắt (chạm để bật)" }).clicked() { p.shuffle = !p.shuffle; }
    // Nút Lời bài hát (góc trái dưới)
    let lg = pt.layout_no_wrap("Lời bài hát".into(), semi(14.0), pal.text);
    let lr = Rect::from_min_size(pos2(full.left() + 16.0, ly_y - 14.0), vec2(lg.size().x + 20.0, 28.0));
    if *show_ly { pt.rect_filled(lr, 14.0, pal.text.gamma_multiply(0.12)); }
    pt.galley(pos2(lr.left() + 10.0, lr.center().y - lg.size().y * 0.5), lg, pal.text);
    let lresp = ui.interact(lr, ui.id().with("ph_ly"), Sense::click());
    if tip(lresp, if *show_ly { "Ẩn lời, hiện lại ảnh bìa" } else { "Hiện lời bài hát thay cho ảnh bìa" }).clicked() { *show_ly = !*show_ly; INFO.store(false, std::sync::atomic::Ordering::Relaxed); }
    // Nút Thông tin (kế Lời bài hát)
    let ig = pt.layout_no_wrap("Thông tin".into(), semi(14.0), pal.text);
    let ir = Rect::from_min_size(pos2(lr.right() + 8.0, ly_y - 14.0), vec2(ig.size().x + 20.0, 28.0));
    if info { pt.rect_filled(ir, 14.0, pal.text.gamma_multiply(0.12)); }
    pt.galley(pos2(ir.left() + 10.0, ir.center().y - ig.size().y * 0.5), ig, pal.text);
    if tip(ui.interact(ir, ui.id().with("ph_info_btn"), Sense::click()), "Thông tin bài và xác thực Hi-Res").clicked() { INFO.store(!info, std::sync::atomic::Ordering::Relaxed); *show_ly = false; }
    // v1.2.20: nút Trung tâm âm thanh (góc phải dưới): ReplayGain, Crossfade, Crossfeed, Gapless
    if tip(ibtn(ui, pos2(full.right() - 32.0, ly_y), Icon::Gear, pal.text, "ph_audio", 22.0), "Trung tâm âm thanh: ReplayGain, Crossfade, Crossfeed, Gapless").clicked() { AUDIO_REQ.store(true, std::sync::atomic::Ordering::Relaxed); ui.ctx().request_repaint(); }
}
