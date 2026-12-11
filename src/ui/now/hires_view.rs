//! Thuộc: trang Đang phát > tab Thông tin. Làm: thẻ "Xác thực Hi-Res" của bài đang phát: tự kiểm tra khi mở tab, soi nền cả thư viện (tạm dừng khi đang phát), thông tin tệp, phổ trung bình, hiện kết luận tiếng Việt + chi tiết (toàn vẹn MD5, bit thật, cắt tần, dấu vết lossy); kết quả nhớ ra đĩa (library/hirescache.rs). Không làm: thuật toán (audio/hires, chép Mornye).
use crate::library::hirescache::{self, Sum};
use crate::ui::common::{theme::{semi, Palette}, tooltip::tip};
use egui::{Color32, RichText, Ui};
use std::{path::{Path, PathBuf}, sync::{atomic::{AtomicBool, AtomicU32, Ordering::Relaxed}, Mutex}};

pub static PLAYING: AtomicBool = AtomicBool::new(false);
static SEEN: AtomicU32 = AtomicU32::new(u32::MAX);

#[derive(Default)]
struct St { path: Option<PathBuf>, res: Option<Sum>, busy: bool }
static ST: Mutex<Option<St>> = Mutex::new(None);

fn grade_vi(g: &str) -> (&'static str, Color32) {
    let (r, o, gr) = (Color32::from_rgb(220, 70, 70), Color32::from_rgb(225, 150, 40), Color32::from_rgb(60, 170, 90));
    match g {
        "clean" => ("Sạch: không thấy dấu hiệu giả", gr),
        "limited" => ("Băng tần hẹp (có thể vẫn là bản gốc)", o),
        "suspect" => ("Nghi ngờ: nên nghe kiểm tra thêm", o),
        "upscaled" => ("Hi-Res GIẢ: nâng từ bản chất lượng thấp hơn", r),
        "lossy" => ("Có dấu vết nén mất dữ liệu (MP3 / AAC...)", r),
        "corrupt" => ("File HỎNG", r),
        _ => ("Chưa kết luận được", o),
    }
}
fn integ_vi(s: &str) -> &'static str {
    match s { "verified" => "Khớp mã MD5 gốc", "unverified" => "Không có mã MD5 để so, giải mã trọn vẹn", "checksum_mismatch" => "SAI mã MD5 (dữ liệu bị đổi / hỏng)", "length_mismatch" => "Độ dài không khớp khai báo", "decode_error" => "Lỗi giải mã giữa chừng", _ => "Chưa đo" }
}
fn bit_vi(s: &str) -> &'static str {
    match s { "full" => "đủ bit", "padded" => "độn bit (bit thấp bỏ trống)", "coarse" => "thưa hơn khai báo", "near_16bit" => "gần 16-bit", "float" => "số thực", _ => "chưa đo" }
}
fn lossy_vi(s: &str) -> &'static str {
    match s { "found" => "CÓ", "suspected" => "nghi có", "not_found" => "không thấy", _ => "chưa kiểm" }
}

/// File thật trên máy (bài Drive đã lưu về cũng tính).
fn real(p: &Path) -> Option<PathBuf> {
    let s = p.to_string_lossy();
    match s.strip_prefix("gd:") {
        Some(x) => crate::library::offline::local(x.trim_start_matches('/').split('/').next()?),
        None => p.exists().then(|| p.to_path_buf()),
    }
}

/// Soi nền cả danh sách (gọi lại khi `ver` đổi); bài đã nhớ thì bỏ qua.
pub fn background(ver: u32, list: impl FnOnce() -> Vec<PathBuf>) {
    if SEEN.swap(ver, Relaxed) == ver { return; }
    let list = list();
    std::thread::spawn(move || {
        crate::platform::shell::low_priority();
        for p in list {
            while PLAYING.load(Relaxed) && SEEN.load(Relaxed) == ver { std::thread::sleep(std::time::Duration::from_secs(2)); }
            if SEEN.load(Relaxed) != ver { return; }
            let Some(f) = real(&p) else { continue };
            if hirescache::get(&f).is_none() { hirescache::put(&f, analyze(&f)); }
        }
    });
}

fn analyze(path: &Path) -> Sum {
    let mut s = check(path);
    if let Ok(Some(l)) = std::panic::catch_unwind(|| crate::audio::loud::measure(path)) {
        hirescache::put_gram(path, &l.gram);
        s.tp = l.tp;
        (s.lufs, s.dur, s.gram_rate, s.ch) = (l.lufs, l.dur, l.rate, l.ch);
    }
    s
}

fn check(path: &Path) -> Sum {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            use crate::audio::hires::{inspect_file, HiResCheckError, HiResCheckOptions};
            let f = std::fs::File::open(path).map_err(|e| e.to_string())?;
            match inspect_file(f, &path.to_string_lossy(), &HiResCheckOptions::default(), &|| Ok(())) {
                Ok(i) => { let (c, r) = (&i.check, &i.report); Ok(Sum { grade: r.grade.clone(), verdict: c.verdict.clone(), reason: c.reason.clone(), rate: c.declared_sample_rate, bits: c.declared_bit_depth, used_bits: r.bit_depth.used, res_bits: r.bit_depth.resolution_bits, bit_status: r.bit_depth.status.clone(), integrity: r.integrity.status.clone(), lowpass_hz: r.bandwidth.lowpass_hz, lowpass_class: r.bandwidth.lowpass_class.clone(), cutoff_hz: c.cutoff_frequency_hz, lossy: r.lossy.status.clone(), lossy_family: r.lossy.family.clone(), step_hz: r.spectrum.step_hz, spec: r.spectrum.db.iter().map(|v| *v as f32).collect(), ..Default::default() }) }
                Err(HiResCheckError::Unsupported) => Err("Chỉ kiểm tra được FLAC và WAV.".to_string()),
                Err(HiResCheckError::Failed(m)) => Err(m),
            }
        }));
        let s = match r { Ok(Ok(s)) => s, Ok(Err(e)) => Sum { err: e, ..Default::default() }, Err(_) => Sum { err: "Bộ kiểm tra bị lỗi với file này.".into(), ..Default::default() } };
        s
}

fn run(path: PathBuf, file: PathBuf, ctx: egui::Context) {
    std::thread::spawn(move || {
        crate::platform::shell::low_priority();
        let s = analyze(&file);
        hirescache::put(&file, s.clone()); // lỗi cũng nhớ, khỏi đọc lại
        if let Ok(mut g) = ST.lock() { if let Some(st) = g.as_mut() { if st.path.as_deref() == Some(path.as_path()) { st.res = Some(s); st.busy = false; } } }
        ctx.request_repaint();
    });
}

/// Vẽ thẻ cho bài `path` (None = chưa phát).
pub fn show(ui: &mut Ui, pal: &Palette, path: Option<&Path>) {
    let Some(path) = path else { return };
    let mut g = ST.lock().unwrap_or_else(|e| e.into_inner());
    let st = g.get_or_insert_with(St::default);
    let file = real(path);
    if st.path.as_deref() != Some(path) {
        *st = St { path: Some(path.to_path_buf()), res: file.as_deref().and_then(hirescache::get), busy: false };
        if st.res.is_none() { if let Some(f) = file.clone() { st.busy = true; run(path.to_path_buf(), f, ui.ctx().clone()); } }
    }
    if let Some(f) = file.as_deref() { info(ui, pal, f, st.res.as_ref()); }
    egui::Frame::new().stroke(egui::Stroke::new(1.0, pal.line)).corner_radius(10.0).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Xác thực Hi-Res").font(semi(14.0)).color(pal.text));
            if st.busy { ui.spinner(); ui.label(RichText::new("Đang đọc cả file...").size(12.0).color(pal.dim)); }
            else if let Some(f) = file.clone() {
                if tip(ui.button("Kiểm tra lại"), "Đọc lại toàn bộ file (FLAC / WAV)").clicked() { st.busy = true; st.res = None; run(path.to_path_buf(), f, ui.ctx().clone()); }
            } else { ui.label(RichText::new("Bài chưa lưu về máy nên chưa kiểm tra được.").size(12.0).color(pal.dim)); }
        });
        let Some(r) = st.res.as_ref() else { return };
        if !r.err.is_empty() { ui.label(RichText::new(&r.err).size(12.5).color(pal.dim)); return; }
        let (txt, col) = grade_vi(&r.grade);
        let l = ui.label(RichText::new(txt).font(semi(15.0)).color(col));
        if !r.reason.is_empty() { tip(l, &r.reason); }
        let line = |ui: &mut Ui, s: String| { ui.label(RichText::new(s).size(12.5).color(pal.dim)); };
        line(ui, format!("Khai báo: {:.1} kHz · {}-bit   |   Bit thật: {} ({}{})", r.rate as f64 / 1000.0, r.bits, r.used_bits, bit_vi(&r.bit_status), if r.res_bits > 0.0 { format!(", độ mịn ~{:.1} bit", r.res_bits) } else { String::new() }));
        line(ui, format!("Toàn vẹn: {}", integ_vi(&r.integrity)));
        line(ui, format!("Cắt tần: {}   |   Dấu vết lossy: {}{}", if r.lowpass_hz > 0.0 { format!("{:.1} kHz", r.lowpass_hz / 1000.0) } else if r.cutoff_hz > 0.0 { format!("nội dung tới {:.1} kHz", r.cutoff_hz / 1000.0) } else { "không".into() }, lossy_vi(&r.lossy), if r.lossy_family.is_empty() { String::new() } else { format!(" ({})", r.lossy_family.to_uppercase()) }));
        spectrum(ui, pal, r);
    });
    ui.add_space(8.0);
    if let (Some(f), Some(r)) = (file.as_deref(), st.res.as_ref()) { super::loud_view::show(ui, pal, f, r); }
}

fn card(ui: &mut Ui, pal: &Palette, title: &str, rows: &[(&str, String)]) {
    egui::Frame::new().stroke(egui::Stroke::new(1.0, pal.line)).corner_radius(10.0).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
        ui.label(RichText::new(title).font(semi(14.0)).color(pal.text));
        for (k, v) in rows {
            ui.horizontal(|ui| {
                ui.label(RichText::new(*k).size(12.5).color(pal.dim));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.label(RichText::new(v).size(12.5).color(pal.text)));
            });
        }
    });
    ui.add_space(8.0);
}

/// Thẻ "Tệp nguồn" (như Mornye).
fn info(ui: &mut Ui, pal: &Palette, f: &Path, r: Option<&Sum>) {
    let ext = f.extension().map(|e| e.to_string_lossy().to_uppercase()).unwrap_or_default();
    let size = std::fs::metadata(f).map(|m| m.len()).unwrap_or(0);
    let mut rows = vec![("Định dạng", ext), ("Dung lượng tệp", format!("{:.1} MB", size as f64 / 1_048_576.0))];
    if let Some(r) = r.filter(|r| r.err.is_empty() && r.rate > 0) {
        rows.push(("Tần số lấy mẫu", format!("{:.1} kHz", r.rate as f64 / 1000.0)));
        rows.push(("Độ sâu bit", format!("{}-bit", r.bits)));
        rows.push(("Dải tần số", format!("Tối đa {:.2} kHz (Nyquist)", r.rate as f64 / 2000.0)));
        rows.push(("Dải động lý thuyết", format!("{:.0} dB", r.bits as f64 * 6.02 + 1.76)));
    }
    card(ui, pal, "Tệp nguồn", &rows);
}

/// Phổ trung bình.
fn spectrum(ui: &mut Ui, pal: &Palette, r: &Sum) {
    if r.spec.len() < 2 { return; }
    ui.add_space(6.0);
    ui.label(RichText::new("Phổ trung bình").size(12.5).color(pal.text));
    let (rc, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 90.0), egui::Sense::hover());
    let low = r.spec.iter().copied().filter(|v| v.is_finite()).fold(0.0f32, f32::min).min(-1.0).max(-140.0);
    let n = (r.spec.len() - 1) as f32;
    let pts = r.spec.iter().enumerate().map(|(i, v)| egui::pos2(rc.left() + rc.width() * i as f32 / n, rc.top() + rc.height() * (v.max(low).min(0.0) / low))).collect();
    ui.painter().add(egui::Shape::line(pts, egui::Stroke::new(1.5, pal.text)));
    ui.label(RichText::new(format!("0 - {:.1} kHz", r.step_hz * n as f64 / 1000.0)).size(11.0).color(pal.dim));
}
