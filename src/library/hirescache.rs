//! Thuộc: Thư viện nhạc. Làm: nhớ kết quả xác thực Hi-Res của từng bài ra đĩa (hirescache.json, khóa = đường dẫn + cỡ + ngày sửa file, B3.8) để lần sau hiện ngay, không đọc lại cả file. Không làm: phân tích (audio/hires), vẽ (ui/now/hires_view.rs).
use crate::core::paths;
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, path::Path, sync::Mutex};

const VER: u32 = 6;

/// Bản tóm tắt đủ để vẽ thẻ kết quả (không lưu phổ).
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Sum {
    pub sz: u64, pub mt: u64,
    pub grade: String, pub verdict: String, pub reason: String,
    pub rate: u32, pub bits: u32, pub used_bits: u32, pub res_bits: f64, pub bit_status: String,
    pub integrity: String, pub lowpass_hz: f64, pub lowpass_class: String, pub cutoff_hz: f64,
    pub lossy: String, pub lossy_family: String, pub err: String,
    pub step_hz: f64, pub spec: Vec<f32>,
    pub md5: String, pub score: f64, pub lufs: f32, pub tp: f32, pub dur: f32, pub gram_rate: u32, pub ch: Vec<[f32; 4]>, pub codec: String,
}

#[derive(Serialize, Deserialize)]
struct File { ver: u32, map: HashMap<String, Sum> }

static MAP: Mutex<Option<HashMap<String, Sum>>> = Mutex::new(None);

fn stamp(p: &Path) -> Option<(u64, u64)> {
    let m = std::fs::metadata(p).ok()?;
    Some((m.len(), m.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs()))
}

fn with<R>(f: impl FnOnce(&mut HashMap<String, Sum>) -> R) -> R {
    let mut g = MAP.lock().unwrap_or_else(|e| e.into_inner());
    let m = g.get_or_insert_with(|| std::fs::read_to_string(paths::hirescache_file()).ok()
        .and_then(|t| serde_json::from_str::<File>(&t).ok()).filter(|f| f.ver == VER).map(|f| f.map).unwrap_or_default());
    f(m)
}

/// Phổ đồ để riêng mỗi bài một file (khỏi phình hirescache.json).
fn gram_file(p: &Path) -> std::path::PathBuf {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    p.hash(&mut h);
    paths::hirescache_file().with_file_name("gram").join(format!("{:016x}.bin", h.finish()))
}
pub fn gram(p: &Path) -> Option<Vec<u8>> { std::fs::read(gram_file(p)).ok() }
pub fn put_gram(p: &Path, d: &[u8]) {
    let f = gram_file(p);
    if let Some(dir) = f.parent() { let _ = std::fs::create_dir_all(dir); }
    let _ = std::fs::write(f, d);
}

/// Kết quả đã nhớ, chỉ khi file chưa đổi.
pub fn get(p: &Path) -> Option<Sum> {
    let (sz, mt) = stamp(p)?;
    with(|m| m.get(&p.to_string_lossy().to_string()).filter(|s| s.sz == sz && s.mt == mt).cloned())
}

/// Lưu kết quả và ghi đĩa ngay (mỗi lần kiểm tra một bài, ghi ít).
pub fn put(p: &Path, mut s: Sum) {
    let Some((sz, mt)) = stamp(p) else { return };
    s.sz = sz; s.mt = mt;
    let txt = with(|m| { m.insert(p.to_string_lossy().to_string(), s); serde_json::to_string(&File { ver: VER, map: m.clone() }).ok() });
    if let Some(t) = txt { let _ = std::fs::write(paths::hirescache_file(), t); }
}
