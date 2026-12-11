//! Thuộc: trang Đang phát > tab Thông tin. Làm: thẻ "Xác thực Hi-Res" của bài đang phát: nút Kiểm tra (đọc cả file ở luồng nền mức thấp), hiện kết luận tiếng Việt + chi tiết (toàn vẹn MD5, bit thật, cắt tần, dấu vết lossy); kết quả nhớ ra đĩa (library/hirescache.rs). Không làm: thuật toán (audio/hires, chép Mornye), phổ đồ (spec_view.rs).
use crate::library::hirescache::{self, Sum};
use crate::ui::common::{theme::{semi, Palette}, tooltip::tip};
use egui::{Color32, RichText, Ui};
use std::{path::{Path, PathBuf}, sync::Mutex};

#[derive(Default)]
struct St { path: Option<PathBuf>, res: Option<Sum>, busy: bool }
static ST: Mutex<Option<St>> = Mutex::new(None);

fn grade_vi(g: &str) -> (&'static str, Color32) {
    let (r, o, gr) = (Color32::from_rgb(220, 70, 70), Color32::from_rgb(225, 150, 40), Color32::from_rgb(60, 170, 90));
    match g {
        "clean" => ("Sạch: không thấy dấu hiệu giả", gr),
        "limited" => ("Băng tần hẹp (có thể vẫn là bản gốc)", o),
        "suspect" => ("Nghi ngờ: nên nghe / xem phổ thêm", o),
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

fn run(path: PathBuf, ctx: egui::Context) {
    std::thread::spawn(move || {
        crate::platform::shell::low_priority();
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            use crate::audio::hires::{inspect_file, HiResCheckError, HiResCheckOptions};
            let f = std::fs::File::open(&path).map_err(|e| e.to_string())?;
            match inspect_file(f, &path.to_string_lossy(), &HiResCheckOptions::default(), &|| Ok(())) {
                Ok(i) => { let (c, r) = (&i.check, &i.report); Ok(Sum { grade: r.grade.clone(), verdict: c.verdict.clone(), reason: c.reason.clone(), rate: c.declared_sample_rate, bits: c.declared_bit_depth, used_bits: r.bit_depth.used, res_bits: r.bit_depth.resolution_bits, bit_status: r.bit_depth.status.clone(), integrity: r.integrity.status.clone(), lowpass_hz: r.bandwidth.lowpass_hz, lowpass_class: r.bandwidth.lowpass_class.clone(), cutoff_hz: c.cutoff_frequency_hz, lossy: r.lossy.status.clone(), lossy_family: r.lossy.family.clone(), ..Default::default() }) }
                Err(HiResCheckError::Unsupported) => Err("Chỉ kiểm tra được FLAC và WAV.".to_string()),
                Err(HiResCheckError::Failed(m)) => Err(m),
            }
        }));
        let s = match r { Ok(Ok(s)) => s, Ok(Err(e)) => Sum { err: e, ..Default::default() }, Err(_) => Sum { err: "Bộ kiểm tra bị lỗi với file này.".into(), ..Default::default() } };
        if s.err.is_empty() { hirescache::put(&path, s.clone()); }
        if let Ok(mut g) = ST.lock() { if let Some(st) = g.as_mut() { if st.path.as_deref() == Some(path.as_path()) { st.res = Some(s); st.busy = false; } } }
        ctx.request_repaint();
    });
}

/// Vẽ thẻ cho bài `path` (None = chưa phát).
pub fn show(ui: &mut Ui, pal: &Palette, path: Option<&Path>) {
    let Some(path) = path else { return };
    let mut g = ST.lock().unwrap_or_else(|e| e.into_inner());
    let st = g.get_or_insert_with(St::default);
    if st.path.as_deref() != Some(path) { *st = St { path: Some(path.to_path_buf()), res: hirescache::get(path), busy: false }; }
    let local = path.exists() && !path.to_string_lossy().starts_with("gd:");
    egui::Frame::new().stroke(egui::Stroke::new(1.0, pal.line)).corner_radius(10.0).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Xác thực Hi-Res").font(semi(14.0)).color(pal.text));
            if st.busy { ui.spinner(); ui.label(RichText::new("Đang đọc cả file...").size(12.0).color(pal.dim)); }
            else if local {
                let t = if st.res.is_some() { "Kiểm tra lại" } else { "Kiểm tra" };
                if tip(ui.button(t), "Đọc toàn bộ file (FLAC / WAV) để xem có phải Hi-Res / lossless thật: mã MD5, bit thật, điểm cắt tần, dấu vết MP3 / AAC").clicked() { st.busy = true; st.res = None; run(path.to_path_buf(), ui.ctx().clone()); }
            } else { ui.label(RichText::new("Chỉ kiểm tra được bài đã có trên máy.").size(12.0).color(pal.dim)); }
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
    });
    ui.add_space(8.0);
}
