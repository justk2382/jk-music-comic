//! Thuộc: trang Đang phát > tab Thông tin. Làm: ba tab con Phổ đồ / Đường cong phổ / Phân bổ bit (bấm mới hiện, bấm lại để ẩn), nút Phóng to và Phân tích lại. Không làm: đo (audio/specx.rs, audio/loud.rs).
use crate::audio::specx::{self, Specx};
use crate::library::hirescache::Sum;
use crate::ui::common::{theme::{fz, Palette}, tooltip::tip};
use egui::{pos2, vec2, Align2, Color32, FontId, Rect, RichText, Sense, Stroke, Ui};
use std::{path::{Path, PathBuf}, sync::{Arc, Mutex}};

struct St { tab: u8, zoom: bool, seen: u64 } // tab 0 = chưa mở
static ST: Mutex<St> = Mutex::new(St { tab: 0, zoom: false, seen: 0 });
/// (bài, kết quả): None = đang đo, Some(None) = không đọc được.
static DATA: Mutex<Option<(PathBuf, Option<Option<Arc<Specx>>>)>> = Mutex::new(None);

const BG: Color32 = Color32::from_rgb(43, 45, 54);

fn data(ctx: &egui::Context, f: &Path, bits: u32) -> Option<Option<Arc<Specx>>> {
    let mut d = DATA.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((p, r)) = d.as_ref() { if p == f { return r.clone(); } }
    *d = Some((f.to_path_buf(), None));
    let (p, ctx) = (f.to_path_buf(), ctx.clone());
    std::thread::spawn(move || {
        crate::platform::shell::low_priority();
        let r = std::panic::catch_unwind(|| specx::measure(&p, bits)).ok().flatten().map(Arc::new);
        let mut d = DATA.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(x) = d.as_mut() { if x.0 == p { x.1 = Some(r); } }
        ctx.request_repaint();
    });
    None
}

/// Trả true khi người dùng bấm "Phân tích lại".
pub fn show(ui: &mut Ui, pal: &Palette, f: &Path, r: &Sum, rate: f64, info: &str, cut: f64) -> bool {
    let mut again = false;
    let mut st = ST.lock().unwrap_or_else(|e| e.into_inner());
    ui.add_space(8.0);
    ui.horizontal_wrapped(|ui| {
        for (id, name, help) in [(1u8, "Phổ đồ", "Xem tần số theo thời gian của cả bài. Bấm lại để ẩn."), (2, "Đường cong phổ", "Xem mức âm trung bình theo tần số. Bấm lại để ẩn."), (3, "Phân bổ bit", "Xem từng bit có được dùng hay không. Bấm lại để ẩn.")] {
            let on = st.tab == id;
            let b = egui::Button::new(RichText::new(name).size(fz(13.5)).color(pal.text)).corner_radius(16.0)
                .fill(if on { Color32::from_rgba_unmultiplied(20, 110, 230, 50) } else { Color32::TRANSPARENT })
                .stroke(Stroke::new(1.0, pal.line));
            if tip(ui.add(b), help).clicked() { st.tab = if on { 0 } else { id }; }
        }
        if st.tab == 0 { return; }
        ui.label(RichText::new(match st.tab { 1 => "FFT 1024", 2 => "FFT 8192", _ => "24 cột" }).monospace().size(fz(12.0)).color(pal.dim));
        if tip(ui.add(egui::Button::new(RichText::new("⤢ Phóng to").size(fz(13.5))).corner_radius(16.0)), "Mở biểu đồ lớn toàn cửa sổ").clicked() { st.zoom = true; }
        if tip(ui.add(egui::Button::new(RichText::new("↻ Phân tích lại").size(fz(13.5))).corner_radius(16.0)), "Đọc lại cả file và vẽ lại").clicked() {
            again = true;
            *DATA.lock().unwrap_or_else(|e| e.into_inner()) = None;
            super::loud_view::forget_gram();
        }
    });
    if st.tab == 0 || again { st.zoom = false; return again; }
    // Rời trang khi đang phóng to thì lần sau quay lại không tự mở.
    let now = ui.ctx().cumulative_pass_nr();
    if now > st.seen + 2 { st.zoom = false; }
    st.seen = now;
    ui.add_space(6.0);
    chart(ui, st.tab, f, r, rate, info, cut, 320.0);
    if st.zoom {
        let ctx = ui.ctx().clone();
        let screen = ctx.screen_rect();
        let tab = st.tab;
        let mut close = ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
        egui::Area::new(egui::Id::new("spec_zoom")).order(egui::Order::Foreground).fixed_pos(screen.min).show(&ctx, |ui| {
            ui.allocate_rect(screen, Sense::click_and_drag()); // chặn bấm xuyên xuống dưới
            ui.painter().rect_filled(screen, 0.0, Color32::from_rgb(28, 29, 36));
            let inner = screen.shrink(24.0);
            let mut c = ui.new_child(egui::UiBuilder::new().max_rect(inner));
            if tip(c.button("✕ Thu nhỏ"), "Đóng biểu đồ lớn (Esc)").clicked() { close = true; }
            c.add_space(8.0);
            let h = (inner.bottom() - c.cursor().top() - 12.0).max(200.0);
            chart(&mut c, tab, f, r, rate, info, cut, h);
        });
        if close { st.zoom = false; }
    }
    again
}

fn chart(ui: &mut Ui, tab: u8, f: &Path, r: &Sum, rate: f64, info: &str, cut: f64, h: f32) {
    if tab == 1 { super::loud_view::gram(ui, f, r, rate, info, cut, h); return; }
    match data(ui.ctx(), f, if r.lossy == "found" && r.grade == "basic" { 0 } else { r.bits }) {
        None => { ui.horizontal(|ui| { ui.spinner(); ui.label("Đang đọc cả file..."); }); }
        Some(None) => { ui.label("Không đọc được dữ liệu của file này."); }
        Some(Some(d)) => if tab == 2 { curve(ui, f, &d, info, cut, h) } else { bit_bars(ui, f, &d, info, h) },
    }
}

/// Nền tối + khung + hai dòng đầu (tên file, thông số). Trả vùng vẽ.
fn frame(ui: &mut Ui, f: &Path, info: &str, h: f32) -> (Rect, egui::Response) {
    let (a, resp) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover());
    ui.painter().rect_filled(a, 16.0, BG);
    let plot = Rect::from_min_max(a.min + vec2(52.0, 12.0), a.max - vec2(18.0, 30.0));
    let p = ui.painter();
    p.rect_stroke(plot, 0.0, Stroke::new(1.0, Color32::from_gray(150)), egui::StrokeKind::Inside);
    if let Some(n) = f.file_name() { p.text(plot.left_top() + vec2(8.0, 6.0), Align2::LEFT_TOP, n.to_string_lossy(), FontId::monospace(fz(11.0)), Color32::from_gray(150)); }
    p.text(plot.left_top() + vec2(8.0, 6.0 + fz(15.0)), Align2::LEFT_TOP, info, FontId::monospace(fz(11.0)), Color32::WHITE);
    (plot, resp)
}

fn text(p: &egui::Painter, at: egui::Pos2, al: Align2, s: impl ToString, col: Color32) {
    p.text(at, al, s, FontId::proportional(fz(11.0)), col);
}

fn dashed(p: &egui::Painter, a: egui::Pos2, b: egui::Pos2, col: Color32, dash: f32) {
    p.extend(egui::Shape::dashed_line(&[a, b], Stroke::new(1.1, col), dash, 4.0));
}

fn curve(ui: &mut Ui, f: &Path, d: &Specx, info: &str, cut: f64, h: f32) {
    let (plot, resp) = frame(ui, f, info, h);
    let p = ui.painter();
    let ny = d.rate as f32 / 2.0;
    let n = d.curve.len();
    let fx = |hz: f32| plot.left() + plot.width() * hz / ny;
    let fy = |db: f32| plot.top() + plot.height() * (-db).clamp(0.0, 100.0) / 100.0;
    let gray = Color32::from_gray(190);
    for i in 0..=5 {
        let y = fy(-20.0 * i as f32);
        p.hline(plot.x_range(), y, Stroke::new(1.0, Color32::from_white_alpha(18)));
        text(p, pos2(plot.left() - 6.0, y), Align2::RIGHT_CENTER, format!("{} dB", -20 * i), gray);
    }
    let step = if ny > 48000.0 { 10000.0 } else if ny > 25000.0 { 4000.0 } else { 2000.0 };
    let mut k = 0.0;
    while k < ny - step * 0.4 {
        p.vline(fx(k), plot.y_range(), Stroke::new(1.0, Color32::from_white_alpha(18)));
        text(p, pos2(fx(k), plot.bottom() + 5.0), if k == 0.0 { Align2::LEFT_TOP } else { Align2::CENTER_TOP }, if k == 0.0 { "0 Hz".to_string() } else { format!("{}k", k as u32 / 1000) }, gray);
        k += step;
    }
    // Mỗi điểm ảnh lấy mức cao nhất của các ô tần số rơi vào nó.
    let w = (plot.width() as usize).max(2);
    let pts: Vec<_> = (0..w).map(|x| {
        let a = x * n / w;
        let b = ((x + 1) * n / w).max(a + 1).min(n);
        pos2(plot.left() + x as f32, fy(d.curve[a..b].iter().cloned().fold(-140.0, f32::max)))
    }).collect();
    p.add(egui::Shape::line(pts, Stroke::new(1.4, Color32::from_rgb(30, 170, 240))));
    // Nền nhiễu: trung bình 2% tần số cao nhất.
    let tail = (n / 50).max(1);
    let floor = d.curve[n - tail..].iter().sum::<f32>() / tail as f32;
    let (purple, red, orange) = (Color32::from_rgb(210, 70, 220), Color32::from_rgb(235, 80, 80), Color32::from_rgb(240, 170, 60));
    dashed(p, pos2(plot.left(), fy(floor)), pos2(plot.right(), fy(floor)), purple, 4.0);
    text(p, pos2(plot.left() + 8.0, fy(floor) - 3.0), Align2::LEFT_BOTTOM, "Đường nền nhiễu", purple);
    for hz in [16000.0f32, 20000.0] {
        if hz < ny - 300.0 {
            let top = plot.top() + plot.height() * 0.72;
            dashed(p, pos2(fx(hz), top), pos2(fx(hz), plot.bottom()), Color32::from_white_alpha(150), 2.0);
            text(p, pos2(fx(hz), top - 2.0), Align2::CENTER_BOTTOM, format!("{}k", hz as u32 / 1000), Color32::WHITE);
        }
    }
    p.vline(plot.right() - 1.0, plot.y_range(), Stroke::new(1.4, orange));
    text(p, pos2(plot.right() - 6.0, plot.top() + 5.0), Align2::RIGHT_TOP, format!("Nyquist {:.2}k", ny / 1000.0), orange);
    if cut > 0.0 && (cut as f32) <= ny {
        let x = fx(cut as f32);
        dashed(p, pos2(x, plot.top()), pos2(x, plot.bottom()), red, 6.0);
        text(p, pos2(x - 6.0, plot.top() + plot.height() * 0.1), Align2::RIGHT_TOP, format!("Cutoff: {:.1}kHz", cut / 1000.0), red);
    }
    if let Some(m) = resp.hover_pos().filter(|q| plot.contains(*q)) {
        let t = ((m.x - plot.left()) / plot.width()).clamp(0.0, 0.9999);
        let v = d.curve[(t * n as f32) as usize];
        resp.on_hover_text_at_pointer(format!("{:.1} kHz  ·  {:.0} dB", t * ny / 1000.0, v));
    }
}

fn bit_bars(ui: &mut Ui, f: &Path, d: &Specx, info: &str, h: f32) {
    let (plot, resp) = frame(ui, f, info, h);
    let p = ui.painter();
    let gray = Color32::from_gray(190);
    let bits = d.bits.min(24) as usize;
    if bits == 0 {
        text(p, plot.center(), Align2::CENTER_CENTER, "Định dạng này không lưu độ sâu bit (MP3 / AAC...).", gray);
        return;
    }
    // Chừa phần trên cho chữ: 100% nằm dưới ba dòng tiêu đề.
    let base = plot.bottom();
    let full = (plot.height() - fz(52.0)).max(40.0);
    for i in 0..=4 {
        let y = base - full * i as f32 / 4.0;
        p.hline(plot.x_range(), y, Stroke::new(1.0, Color32::from_white_alpha(18)));
        text(p, pos2(plot.left() - 6.0, y), Align2::RIGHT_CENTER, format!("{}%", i * 25), gray);
    }
    let used = (0..bits).filter(|&i| d.share[i] > 0.0).count();
    let (msg, col) = if used == bits { (format!("Dùng đủ {bits}/{bits} bit (bit 1 → {bits} đều có dữ liệu)"), Color32::from_rgb(110, 220, 140)) }
        else { (format!("Chỉ dùng {used}/{bits} bit, có bit bỏ trống"), Color32::from_rgb(240, 110, 100)) };
    text(p, plot.left_top() + vec2(8.0, 6.0 + fz(30.0)), Align2::LEFT_TOP, msg, col);
    let w = plot.width() / 24.0;
    for c in 0..24 {
        let i = 23 - c; // cột trái là bit 24
        let x = plot.left() + w * c as f32;
        let bar = Rect::from_min_max(pos2(x + 1.5, base - full * (d.share[i] / 100.0).min(1.0)), pos2(x + w - 1.5, base));
        if i < bits {
            if d.share[i] > 0.0 { p.rect_filled(bar, 0.0, Color32::from_rgb(28, 160, 228)); }
            else { p.rect_filled(Rect::from_min_max(pos2(x + 1.5, base - 5.0), pos2(x + w - 1.5, base)), 0.0, Color32::from_rgb(235, 80, 80)); }
        }
        text(p, pos2(x + w / 2.0, base + 5.0), Align2::CENTER_TOP, i + 1, if i < bits { Color32::WHITE } else { Color32::from_gray(110) });
    }
    if let Some(m) = resp.hover_pos().filter(|q| plot.contains(*q)) {
        let i = 23 - (((m.x - plot.left()) / w) as usize).min(23);
        resp.on_hover_text_at_pointer(if i < bits { format!("Bit {}: {:.1}% mẫu bật", i + 1, d.share[i]) } else { format!("Bit {}: ngoài độ sâu khai báo", i + 1) });
    }
}
