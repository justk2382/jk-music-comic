//! Thuộc: trang Đang phát > tab Thông tin. Làm: toàn bộ bảng "Thông tin âm thanh" theo mẫu Mornye (nhóm thẻ, phổ đồ có trục, xác thực Hi-Res). Không làm: đo (audio), đọc / lưu (hires_view.rs, library/hirescache.rs).
use crate::library::hirescache::{self, Sum};
use crate::ui::common::{theme::{bold, fz, semi, Palette}, tooltip::tip};
use egui::{pos2, vec2, Align2, Color32, ColorImage, FontId, Rect, RichText, Sense, Stroke, TextureHandle, Ui};
use crate::audio::loud::{H, W};
use std::{path::Path, sync::Mutex};

static TEX: Mutex<Option<(String, TextureHandle, Vec<u8>)>> = Mutex::new(None);
/// Cài đặt âm thanh hiện tại (app.rs cập nhật, chỉ dựng lại khi đổi).
static AUDIO: Mutex<(String, Vec<(&'static str, String)>)> = Mutex::new((String::new(), Vec::new()));
static CMP: Mutex<(String, String)> = Mutex::new((String::new(), String::new())); // (bài, kết quả)

pub fn set_audio(c: &crate::core::config::Config, out_note: &str) {
    let key = format!("{}|{}|{}|{}|{}|{}|{}|{}", c.eq_on, c.replaygain, c.rg_target, c.crossfade, c.gapless, c.crossfeed, c.device, out_note);
    let mut a = AUDIO.lock().unwrap_or_else(|e| e.into_inner());
    if a.0 == key { return; }
    let on = |b: bool| if b { "Bật".to_string() } else { "Tắt".to_string() };
    a.1 = vec![
        ("Trình phát nhạc", "Trình phát tích hợp JUST.K".into()),
        ("Bộ giải mã", "Symphonia · phần mềm".into()),
        ("Bộ chỉnh âm (EQ)", on(c.eq_on)),
        ("Chuẩn hóa âm lượng", if c.replaygain { format!("ReplayGain {} LUFS", c.rg_target) } else { "Tắt".into() }),
        ("Crossfade", if c.crossfade > 0 { format!("{} giây", c.crossfade) } else { "Tắt".into() }),
        ("Gapless", on(c.gapless)),
        ("Crossfeed", on(c.crossfeed)),
        ("Thiết bị", if c.device.is_empty() { "Mặc định của hệ thống".into() } else { c.device.clone() }),
    ];
    if !out_note.is_empty() { a.1.push(("Chế độ đầu ra", out_note.to_string())); }
    a.0 = key;
}

fn compare_ui(ui: &mut Ui, pal: &Palette, f: &Path) {
    if cfg!(target_os = "android") { return; }
    let key = f.display().to_string();
    card(ui, pal, "So sánh hai file", |ui| {
        if tip(ui.button("So sánh với file khác"), "Canh khớp một bản khác của bài này rồi trừ nhau để xem khác ở đâu").clicked() {
            let (a, ctx, k) = (f.to_path_buf(), ui.ctx().clone(), key.clone());
            let (tx, rx) = crossbeam_channel::unbounded();
            crate::platform::filedlg::pick_audio(tx, ctx.clone());
            std::thread::spawn(move || {
                let Ok(Some(b)) = rx.recv() else { return };
                let put = |t: String| { *CMP.lock().unwrap_or_else(|e| e.into_inner()) = (k.clone(), t); ctx.request_repaint(); };
                put("Đang so sánh...".into());
                let res = std::panic::catch_unwind(|| crate::audio::nulltest::compare(&a, &b)).unwrap_or_else(|_| "So sánh bị lỗi với file này.".into());
                put(format!("{}: {res}", b.file_name().unwrap_or_default().to_string_lossy()));
            });
        }
        let c = CMP.lock().unwrap_or_else(|e| e.into_inner());
        if c.0 == key { ui.label(RichText::new(&c.1).size(fz(13.0)).color(pal.text)); }
    });
}

const BLUE: Color32 = Color32::from_rgb(20, 110, 230);

/// Bảng màu phổ đồ app cũ: 0 dB vàng xanh, -24 xanh lá, -48 xanh lam lục, -72 xanh dương, -120 gần đen.
fn heat(t: f32) -> Color32 {
    const S: [(f32, f32, f32); 6] = [(8.0, 10.0, 34.0), (18.0, 32.0, 104.0), (26.0, 80.0, 176.0), (30.0, 150.0, 172.0), (84.0, 200.0, 110.0), (236.0, 250.0, 142.0)];
    let t = t.clamp(0.0, 1.0) * 5.0;
    let i = (t as usize).min(4);
    let (a, b, f) = (S[i], S[i + 1], t - i as f32);
    let m = |x: f32, y: f32| (x + (y - x) * f) as u8;
    Color32::from_rgb(m(a.0, b.0), m(a.1, b.1), m(a.2, b.2))
}

fn grade_text(g: &str) -> (&'static str, &'static str) {
    match g {
        "clean" => ("Không phát hiện vấn đề", "Không thấy dấu hiệu hỏng, nâng khống hay nén mất dữ liệu."),
        "limited" => ("Băng tần hẹp", "Có thể vẫn là bản gốc."),
        "upscaled" => ("Hi-Res giả", "Nâng từ bản chất lượng thấp hơn."),
        "lossy" => ("Có dấu vết nén mất dữ liệu", "Nguồn có vẻ là MP3 / AAC."),
        "corrupt" => ("File hỏng", "Dữ liệu không đúng."),
        "suspect" => ("Nghi ngờ", "Nên nghe kiểm tra thêm."),
        _ => ("Chưa kết luận được", ""),
    }
}

/// Khung xác nhận chất lượng Hi-Res nhỏ (cao 2 dòng) đặt cạnh chữ "Thông tin âm thanh".
fn badge(ui: &mut Ui, pal: &Palette, r: &Sum, rate: f64) {
    let sub = "Xác thực chất lượng Hi-Res";
    let (ok, t, s) = if !r.err.is_empty() { (false, "Chưa xác thực được".to_string(), sub.to_string()) }
        else if r.grade == "basic" {
            if r.lossy == "found" { (false, "Nén mất dữ liệu".to_string(), "Không phải Hi-Res".to_string()) }
            else { (true, (if r.bits > 16 || rate > 44100.0 { "Đạt chuẩn Hi-Res" } else { "Lossless chuẩn CD" }).to_string(), "Theo thông số khai báo".to_string()) }
        } else { (r.grade == "clean", grade_text(&r.grade).0.to_string(), sub.to_string()) };
    let col = if ok { BLUE } else { Color32::from_rgb(220, 130, 30) };
    let resp = egui::Frame::new().fill(col.gamma_multiply(0.14)).stroke(Stroke::new(1.0, col.gamma_multiply(0.5))).corner_radius(12.0).inner_margin(egui::Margin::symmetric(12, 6)).show(ui, |ui| {
        ui.vertical(|ui| {
            ui.label(RichText::new(t).font(semi(14.0)).color(col));
            ui.label(RichText::new(s).size(fz(12.0)).color(pal.dim));
        });
    }).response;
    let _ = tip(resp, "Kết quả xác thực chất lượng Hi-Res của bài này. Chi tiết ở thẻ \"Xác thực chất lượng Hi-Res\" bên dưới.");
}

/// Nội dung thẻ Hi-Res khi file không phải FLAC / WAV (ALAC, AAC, MP3...): chỉ có thông số khai báo.
fn basic_card(ui: &mut Ui, pal: &Palette, r: &Sum, rate: f64) {
    let lossy = r.lossy == "found";
    let (t, s) = if lossy { ("Nén mất dữ liệu", "Định dạng này không phải lossless nên không đạt Hi-Res.") }
        else if r.bits > 16 || rate > 44100.0 { ("Đạt chuẩn Hi-Res theo thông số", "Độ sâu bit hoặc tần số lấy mẫu vượt mức CD.") }
        else { ("Lossless chuẩn CD", "Thông số ở mức CD (16-bit, 44.1 kHz), chưa phải Hi-Res.") };
    head(ui, pal, !lossy, t, s);
    row(ui, pal, "Codec", if r.codec.is_empty() { "-".to_string() } else { r.codec.clone() });
    if r.cutoff_hz > 0.0 { row(ui, pal, "Tần số cắt ước tính", format!("~{}", khz(r.cutoff_hz))); }
    ui.label(RichText::new("Mới đọc thông số khai báo. Kiểm tra sâu (MD5, bit thật, dấu vết nén) chỉ có cho FLAC và WAV.").size(fz(12.0)).color(pal.dim));
}

fn card(ui: &mut Ui, pal: &Palette, title: &str, body: impl FnOnce(&mut Ui)) {
    if !title.is_empty() { ui.add_space(8.0); ui.label(RichText::new(title).font(bold(15.0)).color(pal.dim)); }
    egui::Frame::new().fill(pal.text.gamma_multiply(0.05)).corner_radius(16.0).inner_margin(egui::Margin::symmetric(16, 10)).show(ui, |ui| { ui.set_width(ui.available_width()); body(ui) });
    ui.add_space(6.0);
}
fn row(ui: &mut Ui, pal: &Palette, k: &str, v: impl Into<String>) {
    ui.horizontal(|ui| {
        ui.set_min_height(fz(28.0));
        ui.label(RichText::new(k).size(fz(14.0)).color(pal.text));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.add(egui::Label::new(RichText::new(v.into()).size(fz(14.0)).color(pal.dim)).wrap()));
    });
}
fn pair(ui: &mut Ui, pal: &Palette, k: &str, v: String) {
    ui.horizontal(|ui| { ui.label(RichText::new(k).size(fz(13.0)).color(pal.dim)); ui.label(RichText::new(v).font(semi(13.5)).color(pal.text)); });
}
fn head(ui: &mut Ui, pal: &Palette, ok: bool, t: &str, sub: &str) {
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        let (rc, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
        let col = if ok { BLUE } else { Color32::from_rgb(220, 130, 30) };
        ui.painter().circle_stroke(rc.center(), 8.0, Stroke::new(1.6, col));
        ui.painter().text(rc.center(), Align2::CENTER_CENTER, if ok { "✔" } else { "!" }, FontId::proportional(fz(11.0)), col);
        ui.label(RichText::new(t).font(semi(15.0)).color(pal.text));
    });
    ui.label(RichText::new(sub).size(fz(13.0)).color(pal.dim));
}
fn khz(v: f64) -> String { format!("{:.1} kHz", v / 1000.0) }

/// Trả true khi người dùng bấm "Kiểm tra lại".
pub fn show(ui: &mut Ui, pal: &Palette, f: &Path, r: &Sum) -> bool {
    let mut again = false;
    let ext = f.extension().map(|e| e.to_string_lossy().to_uppercase()).unwrap_or_default();
    let size = std::fs::metadata(f).map(|m| m.len()).unwrap_or(0) as f64;
    let (n, dur) = (r.ch.len(), r.dur as f64);
    let rate = if r.rate > 0 { r.rate } else { r.gram_rate } as f64;
    let time = format!("{}:{:02}", r.dur as u32 / 60, r.dur as u32 % 60);
    let lossless = (matches!(ext.as_str(), "FLAC" | "WAV" | "AIFF") || r.codec == "ALAC") && r.lossy != "found";
    let raw = rate * n as f64 * r.bits as f64;
    let cut = if r.lowpass_hz > 0.0 { r.lowpass_hz } else { r.cutoff_hz };
    let fmt = if r.codec.is_empty() || r.codec == ext { ext.clone() } else { format!("{ext} ({})", r.codec) };
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(RichText::new("Thông tin âm thanh").font(bold(18.0)).color(pal.text));
            ui.label(RichText::new(format!("{fmt}  ·  {}  ·  {}", if r.bits > 0 { format!("{}-bit", r.bits) } else { "-".into() }, khz(rate))).size(fz(13.0)).color(pal.dim));
        });
        ui.add_space(12.0);
        badge(ui, pal, r, rate); // đứng sát tiêu đề, rộng vừa chữ
    });

    card(ui, pal, "Xác thực chất lượng Hi-Res", |ui| {
        if tip(ui.button("Kiểm tra lại"), "Đọc lại toàn bộ file").clicked() { again = true; }
        if !r.err.is_empty() { ui.label(RichText::new(&r.err).color(pal.dim)); return; }
        if r.grade == "basic" { basic_card(ui, pal, r, rate); return; }
        let (t, s) = grade_text(&r.grade);
        head(ui, pal, r.grade == "clean", t, s);
        spectrum(ui, pal, r);
        ui.separator();
        let bad = matches!(r.integrity.as_str(), "checksum_mismatch" | "length_mismatch" | "decode_error");
        head(ui, pal, !bad, "Toàn vẹn", match r.integrity.as_str() { "verified" => "Khớp mã MD5 lưu trong file.", "unverified" => "File không lưu mã để so, giải mã trọn vẹn.", _ => "Dữ liệu không khớp hoặc lỗi giải mã." });
        if !r.md5.is_empty() { pair(ui, pal, "MD5:", r.md5.clone()); }
        ui.separator();
        head(ui, pal, r.used_bits >= r.bits, "Độ sâu bit", if r.used_bits >= r.bits { "Mọi bit đều mang âm thanh." } else { "Một số bit bỏ trống." });
        row(ui, pal, "Bit thực tế / bit lưu trữ", format!("{} / {}", r.used_bits, r.bits));
        ui.separator();
        head(ui, pal, r.lowpass_hz <= 0.0, "Dải tần", if r.lowpass_hz <= 0.0 { "Không có điểm cắt đột ngột trong phổ." } else { "Có điểm cắt tần trong phổ." });
        row(ui, pal, "Tần số Nyquist", khz(rate / 2.0));
        if cut > 0.0 { row(ui, pal, "Tần số cắt ước tính", format!("~{}", khz(cut))); }
        ui.separator();
        let clean = r.lossy == "not_found";
        head(ui, pal, clean, "Nén mất dữ liệu", if clean { "Không thấy mẫu khung của AAC, Vorbis hay MP3. Vẫn không loại trừ hẳn nguồn lossy." } else { "Có hoặc nghi có dấu vết nén, hoặc chưa kiểm được." });
        row(ui, pal, "Độ mạnh mẫu", format!("{:.1}", r.score));
        ui.label(RichText::new(format!("Đã đọc toàn bộ {time}. Không phân tích nào chứng nhận được bản master gốc.")).size(fz(12.0)).color(pal.dim));
    });
    card(ui, pal, "Tệp nguồn", |ui| {
        row(ui, pal, "Chất lượng", if lossless { "Lossless" } else { "Lossy / cần xem" });
        row(ui, pal, "Định dạng", fmt.clone());
        row(ui, pal, "Tần số lấy mẫu", khz(rate));
        if r.bits > 0 { row(ui, pal, "Độ sâu bit", format!("{}-bit", r.bits)); }
        row(ui, pal, "Số kênh", match n { 1 => "Mono".into(), 2 => "Stereo".into(), _ => n.to_string() });
        if dur > 0.0 { row(ui, pal, "Tốc độ bit", format!("{:.0} kbps", size * 8.0 / dur / 1000.0)); row(ui, pal, "Thời lượng", time.clone()); }
        row(ui, pal, "Dung lượng tệp", format!("{:.1} MB", size / 1_048_576.0));
        if raw > 0.0 && dur > 0.0 { row(ui, pal, "Độ nén", format!("{:.0}% so với không nén", size * 800.0 / (raw * dur))); }
        row(ui, pal, "Vị trí", f.parent().map(|p| p.display().to_string()).unwrap_or_default());
    });
    card(ui, pal, "Tín hiệu", |ui| {
        if raw > 0.0 { row(ui, pal, "Tốc độ dữ liệu không nén", format!("{:.0} kbps", raw / 1000.0)); }
        row(ui, pal, "Dải tần số", format!("Tối đa {:.2} kHz (Nyquist)", rate / 2000.0));
        if r.bits > 0 { row(ui, pal, "Dải động lý thuyết", format!("{:.0} dB", r.bits as f64 * 6.02)); }
    });
    card(ui, pal, "Độ lớn âm lượng", |ui| row(ui, pal, "Độ lợi bài hát (tag)", rg_of(f)));
    card(ui, pal, "Đang xử lý và đầu ra", |ui| {
        for (k, v) in AUDIO.lock().unwrap_or_else(|e| e.into_inner()).1.iter() { row(ui, pal, k, v.clone()); }
    });
    if n > 0 {
        let avg = |i: usize| r.ch.iter().map(|c| c[i]).sum::<f32>() / n as f32;
        let peak = r.ch.iter().map(|c| c[0]).fold(-140.0f32, f32::max);
        card(ui, pal, "Phân tích chất lượng âm thanh", |ui| {
            ui.columns(2, |c| {
                pair(&mut c[0], pal, "Dải động:", format!("{:.2} dB", peak - avg(1)));
                pair(&mut c[1], pal, "Đỉnh:", format!("{peak:.2} dB"));
                pair(&mut c[0], pal, "RMS:", format!("{:.2} dB", avg(1)));
                pair(&mut c[1], pal, "LUFS:", format!("{:.1}", r.lufs));
                pair(&mut c[0], pal, "Đỉnh thực:", format!("{:.2} dBTP", r.tp));
                pair(&mut c[1], pal, "Mẫu chạm đỉnh:", format!("{}", r.ch.iter().map(|c| c[3] as u64).sum::<u64>()));
                if cut > 0.0 { pair(&mut c[0], pal, "Ngưỡng cắt tần:", khz(cut)); }
                pair(&mut c[1], pal, "Số lượng mẫu:", format!("{:.1}M", dur * rate / 1e6));
            });
            ui.separator();
            ui.label(RichText::new("Thông số từng kênh").font(semi(13.5)).color(pal.text));
            for (i, c) in r.ch.iter().enumerate() { pair(ui, pal, &format!("Ch {}:", i + 1), format!("P {:.1} / R {:.1} / DR {:.1} / Clip {}", c[0], c[1], c[2], c[3] as u64)); }
        });
        let num = |x: f64| format!("{:.1}", x).trim_end_matches(".0").to_string();
        let info = format!("{}/{}kHz/{}{}ch |Cutoff: {} |{}", if r.codec.is_empty() { ext.clone() } else { r.codec.clone() }, num(rate / 1000.0), if r.bits > 0 { format!("{}bit/", r.bits) } else { String::new() }, n, if cut > 0.0 { format!("{:.1}kHz", cut / 1000.0) } else { "-".into() }, if lossless { "LOSSLESS" } else { "LOSSY" });
        if super::loud_tabs::show(ui, pal, f, r, rate, &info, cut) { again = true; }
    }
    compare_ui(ui, pal, f);
    if ui.add_sized([ui.available_width(), 36.0], egui::Button::new(RichText::new("Sao chép báo cáo").color(BLUE)).corner_radius(18.0)).on_hover_text("Chép toàn bộ thông số thành chữ").clicked() {
        let mut t = format!("{}\n{ext} · {}-bit · {} · {time}\nKết luận: {} · Toàn vẹn: {} · Lossy: {}\nBit thật {}/{} · LUFS {:.1} · Đỉnh thực {:.2} dBTP\n", f.display(), r.bits, khz(rate), r.grade, r.integrity, r.lossy, r.used_bits, r.bits, r.lufs, r.tp);
        for (i, c) in r.ch.iter().enumerate() { t += &format!("Ch {}: P {:.2} / R {:.2} / DR {:.2} / Clip {}\n", i + 1, c[0], c[1], c[2], c[3] as u64); }
        if !crate::platform::clip::write_text(&t) { ui.ctx().copy_text(t); }
    }
    ui.add_space(12.0);
    again
}

/// Bỏ ảnh phổ đồ đang giữ để lần vẽ sau đọc lại (nút "Phân tích lại").
pub(super) fn forget_gram() { *TEX.lock().unwrap_or_else(|e| e.into_inner()) = None; }

/// Tag ReplayGain, đọc file một lần cho mỗi bài (không đọc trong từng khung hình).
fn rg_of(f: &Path) -> String {
    static C: Mutex<Option<(std::path::PathBuf, String)>> = Mutex::new(None);
    let mut c = C.lock().unwrap_or_else(|e| e.into_inner());
    if c.as_ref().map_or(true, |x| x.0 != f) { *c = Some((f.to_path_buf(), crate::audio::dsp::rg_text(f))); }
    c.as_ref().map(|x| x.1.clone()).unwrap_or_default()
}

/// Phổ trung bình tô xanh, có vạch tần số.
fn spectrum(ui: &mut Ui, pal: &Palette, r: &Sum) {
    if r.spec.len() < 2 { return; }
    ui.label(RichText::new("Phổ trung bình").size(fz(13.0)).color(pal.dim));
    let (a, _) = ui.allocate_exact_size(vec2(ui.available_width(), 150.0), Sense::hover());
    let rc = Rect::from_min_max(a.min, pos2(a.right(), a.bottom() - 16.0));
    let p = ui.painter();
    let low = r.spec.iter().copied().filter(|v| v.is_finite()).fold(-1.0f32, f32::min).max(-140.0);
    let n = (r.spec.len() - 1) as f32;
    let pts: Vec<_> = r.spec.iter().enumerate().map(|(i, v)| pos2(rc.left() + rc.width() * i as f32 / n, rc.top() + rc.height() * (v.max(low).min(0.0) / low))).collect();
    for w in pts.windows(2) { p.add(egui::Shape::convex_polygon(vec![w[0], w[1], pos2(w[1].x, rc.bottom()), pos2(w[0].x, rc.bottom())], BLUE.gamma_multiply(0.18), Stroke::NONE)); }
    p.add(egui::Shape::line(pts, Stroke::new(1.6, BLUE)));
    let max = r.step_hz as f32 * n;
    let mut k = 5000.0;
    while k < max { let x = rc.left() + rc.width() * k / max; p.vline(x, rc.y_range(), Stroke::new(1.0, pal.line)); p.text(pos2(x, a.bottom()), Align2::CENTER_BOTTOM, format!("{}k", k as u32 / 1000), FontId::proportional(fz(11.0)), pal.dim); k += 5000.0; }
}

/// Phổ đồ theo mẫu app cũ: nền tối, khung mảnh, vạch Nyquist cam, Cutoff xanh lá nét đứt, mốc 16k / 20k, thang màu bên phải, rê chuột xem thời gian / tần số / dB.
pub(super) fn gram(ui: &mut Ui, f: &Path, r: &Sum, rate: f64, info: &str, cut: f64, height: f32) {
    if rate <= 0.0 { return; }
    let key = format!("{}:{}", f.display(), r.mt);
    let mut g = TEX.lock().unwrap_or_else(|e| e.into_inner());
    if g.as_ref().map_or(true, |t| t.0 != key) {
        let Some(d) = hirescache::gram(f) else { ui.label("Máy này chưa có phổ đồ. Bấm \"Phân tích lại\" để vẽ."); return };
        if d.len() != W * H { return; }
        let mut rgb = Vec::with_capacity(W * H * 3);
        for y in (0..H).rev() { for x in 0..W { let c = heat(d[x * H + y] as f32 / 255.0); rgb.extend([c.r(), c.g(), c.b()]); } }
        let tex = ui.ctx().load_texture("gram", ColorImage::from_rgb([W, H], &rgb), Default::default());
        *g = Some((key, tex, d));
    }
    let Some((_, t, d)) = g.as_ref() else { return };
    ui.add_space(8.0);
    let (a, resp) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let p = ui.painter();
    p.rect_filled(a, 16.0, Color32::from_rgb(43, 45, 54));
    let plot = Rect::from_min_max(a.min + vec2(48.0, 12.0), a.max - vec2(76.0, 30.0));
    let ny = (rate / 2.0) as f32;
    let ymax = ((ny * 1.25 / 5000.0).ceil() * 5000.0).max(ny);
    let fy = |hz: f32| plot.bottom() - plot.height() * hz / ymax;
    let img = Rect::from_min_max(pos2(plot.left(), fy(ny)), plot.right_bottom());
    p.image(t.id(), img, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
    p.rect_stroke(plot, 0.0, Stroke::new(1.0, Color32::from_gray(150)), egui::StrokeKind::Inside);
    let txt = |pos, al, s: String, col: Color32| { p.text(pos, al, s, FontId::proportional(fz(11.0)), col); };
    let gray = Color32::from_gray(190);
    let step = if ymax > 40000.0 { 10000.0 } else { 5000.0 };
    let mut k = 0.0;
    while k <= ymax + 1.0 { txt(pos2(plot.left() - 6.0, fy(k)), Align2::RIGHT_CENTER, if k == 0.0 { "0 Hz".into() } else { format!("{}k", k as u32 / 1000) }, gray); k += step; }
    for i in 0..=5 {
        let sec = (r.dur * i as f32 / 5.0) as u32;
        let al = match i { 0 => Align2::LEFT_TOP, 5 => Align2::RIGHT_TOP, _ => Align2::CENTER_TOP };
        txt(pos2(plot.left() + plot.width() * i as f32 / 5.0, plot.bottom() + 5.0), al, format!("{}:{:02}", sec / 60, sec % 60), gray);
    }
    if let Some(n) = f.file_name() { p.text(plot.left_top() + vec2(8.0, 6.0), Align2::LEFT_TOP, n.to_string_lossy(), FontId::monospace(fz(11.0)), Color32::from_gray(150)); }
    p.text(plot.left_top() + vec2(8.0, 6.0 + fz(15.0)), Align2::LEFT_TOP, info, FontId::monospace(fz(11.0)), Color32::WHITE);
    let (orange, green) = (Color32::from_rgb(240, 170, 60), Color32::from_rgb(40, 200, 120));
    p.hline(plot.x_range(), fy(ny), Stroke::new(1.2, orange));
    txt(pos2(plot.right() - 6.0, fy(ny) - 3.0), Align2::RIGHT_BOTTOM, format!("Nyquist {:.2}k", ny / 1000.0), orange);
    for (hz, from) in [(20000.0f32, 0.5f32), (16000.0, 0.75)] {
        if hz < ny - 300.0 {
            let y = fy(hz);
            p.extend(egui::Shape::dashed_line(&[pos2(plot.left() + plot.width() * from, y), pos2(plot.right(), y)], Stroke::new(1.0, Color32::from_white_alpha(150)), 2.0, 3.0));
            txt(pos2(plot.right() - 6.0, y - 1.0), Align2::RIGHT_BOTTOM, format!("{}k", hz as u32 / 1000), Color32::WHITE);
        }
    }
    if cut > 0.0 {
        let y = fy(cut as f32);
        p.extend(egui::Shape::dashed_line(&[pos2(plot.left(), y), pos2(plot.right(), y)], Stroke::new(1.2, green), 6.0, 4.0));
        txt(pos2(plot.right() - 6.0, y + 3.0), Align2::RIGHT_TOP, format!("Cutoff {:.1} kHz", cut / 1000.0), green);
    }
    let bx = plot.right() + 14.0;
    for i in 0..60 { let h = plot.height() / 60.0; p.rect_filled(Rect::from_min_size(pos2(bx, plot.top() + h * i as f32), vec2(12.0, h + 0.5)), 0.0, heat(1.0 - i as f32 / 59.0)); }
    p.rect_stroke(Rect::from_min_max(pos2(bx, plot.top()), pos2(bx + 12.0, plot.bottom())), 0.0, Stroke::new(1.0, Color32::from_gray(150)), egui::StrokeKind::Inside);
    for db in [0, -24, -48, -72, -96, -120] { txt(pos2(bx + 17.0, plot.top() + plot.height() * (-db) as f32 / 120.0), Align2::LEFT_CENTER, if db == 0 { "0 dB".into() } else { db.to_string() }, gray); }
    if let Some(pp) = resp.hover_pos().filter(|q| img.contains(*q)) {
        let fx = ((pp.x - img.left()) / img.width()).clamp(0.0, 0.9999);
        let fq = ((img.bottom() - pp.y) / img.height()).clamp(0.0, 0.9999);
        let v = d[(fx * W as f32) as usize * H + (fq * H as f32) as usize] as f32 * 120.0 / 255.0 - 120.0;
        let sec = (fx * r.dur) as u32;
        resp.on_hover_text_at_pointer(format!("{}:{:02}  ·  {:.1} kHz  ·  {:.0} dB", sec / 60, sec % 60, fq * ny / 1000.0, v));
    }
    ui.add_space(6.0);
}
