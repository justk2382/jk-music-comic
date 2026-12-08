//! Thuộc: Thư viện nhạc. Làm: NHỚ kết quả soi phổ từng bài ra đĩa (data/specs/<mã>.json + <mã>.png cho phổ đồ), khóa theo đường dẫn + dung lượng + ngày sửa file; lần sau mở bài đó hiện ngay, không giải mã / tính FFT lại (v0.4.18). Không làm: soi phổ (audio/analyze.rs), vẽ (ui/now/spec_view.rs).
use crate::audio::analyze::{self, Report, Verdict};
use std::{hash::{Hash, Hasher}, path::{Path, PathBuf}};

const VER: u32 = 1; // tăng khi đổi cách tính / cấu trúc Report để bỏ bản nhớ cũ

fn base(p: &Path) -> Option<PathBuf> {
    let m = std::fs::metadata(p).ok()?;
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (VER, p, m.len(), m.modified().ok()).hash(&mut h);
    Some(crate::core::paths::data_dir().join("specs").join(format!("{:016x}", h.finish())))
}

fn load(p: &Path, want_img: bool) -> Option<Report> {
    let b = base(p)?;
    let mut r: Report = serde_json::from_str(&std::fs::read_to_string(b.with_extension("json")).ok()?).ok()?;
    if want_img {
        let im = image::open(b.with_extension("png")).ok()?.to_rgba8();
        r.spg = Some((im.width() as usize, im.height() as usize, im.into_raw()));
        r.spg_dur = r.dur;
    }
    Some(r)
}

fn save(p: &Path, r: &Report) {
    if r.verdict == Verdict::Err { return; }
    let Some(b) = base(p) else { return };
    if let Some(d) = b.parent() { let _ = std::fs::create_dir_all(d); }
    if let Ok(s) = serde_json::to_string(r) { let _ = std::fs::write(b.with_extension("json"), s); }
    if let Some((w, h, px)) = &r.spg {
        if let Some(im) = image::RgbaImage::from_raw(*w as u32, *h as u32, px.clone()) { let _ = im.save(b.with_extension("png")); }
    }
}

/// Bài đã có bản nhớ (phần chữ / số; chưa chắc có phổ đồ)?
pub fn has(p: &Path) -> bool { base(p).map_or(false, |b| b.with_extension("json").exists()) }

/// Xóa bản nhớ của bài (nút "Soi lại").
pub fn forget(p: &Path) { if let Some(b) = base(p) { let _ = std::fs::remove_file(b.with_extension("json")); let _ = std::fs::remove_file(b.with_extension("png")); } }

/// Như `analyze::analyze` nhưng có bản nhớ đĩa: có rồi thì trả ngay; chưa có thì soi rồi nhớ. Bản nhớ chưa có phổ đồ mà cần phổ đồ thì soi lại (một lần).
pub fn analyze_cached(p: &Path, want_img: bool, bg: bool) -> Report {
    if let Some(r) = load(p, want_img) { return r; }
    let r = analyze::analyze(p, want_img, bg);
    save(p, &r);
    r
}
