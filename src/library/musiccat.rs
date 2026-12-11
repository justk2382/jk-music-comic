//! Thuộc: Thư viện nhạc (danh mục dùng chung PC -> điện thoại). Làm: PC đọc tag + bìa nhỏ của thư viện rồi gửi lên Worker (/api/cat, khóa liên kết); điện thoại tải danh mục về và dùng thay cho việc dò từng bài trên Drive. Không làm: quét / phát Drive (gdrive.rs), vẽ giao diện.
use super::{hirescache::{self, Sum}, scan::Track};
use crate::{comic::api, platform::link};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, path::Path, sync::{atomic::{AtomicBool, Ordering::Relaxed}, Mutex}, time::Duration};

/// Một bài trong danh mục: n = tên file, s = dung lượng, c = số thứ tự bìa (-1: không có).
#[derive(Serialize, Deserialize, Clone)]
pub struct E { pub n: String, pub s: u64, pub t: String, pub a: String, pub al: String, pub d: f32, pub y: u16, pub g: String, pub f: String, pub i: String, pub l: bool, pub c: i32, #[serde(default)] pub q: Option<Sum> }
#[derive(Serialize, Deserialize, Default)]
struct Cat { #[serde(default)] e: Vec<E>, #[serde(default)] c: Vec<String>, #[serde(default)] p: HashMap<String, String>, #[serde(default)] i: HashMap<String, String> } // c: bìa JPEG 256 px mã base64; p (v1.2.3): ảnh nghệ sĩ JPEG 192 px, khóa = artist_store::photo_key

static LOADED: Mutex<Option<(Cat, HashMap<String, usize>)>> = Mutex::new(None);
static BUSY: AtomicBool = AtomicBool::new(false);
static FORCE: AtomicBool = AtomicBool::new(false);
static STATUS: Mutex<String> = Mutex::new(String::new());
fn st(s: impl Into<String>) { if let Ok(mut g) = STATUS.lock() { *g = s.into(); } }
/// v1.1.15: dòng trạng thái gửi danh mục (hiện ở Cài đặt > Thư viện nhạc); rỗng = chưa chạy lần nào.
pub fn status() -> String { STATUS.lock().map(|g| g.clone()).unwrap_or_default() }
/// Người dùng bấm "Gửi danh mục ngay": bỏ chữ ký cũ, app.rs thấy cờ này thì gọi `kick`.
pub fn force() { let _ = std::fs::remove_file(sig_file()); FORCE.store(true, Relaxed); }
pub fn take_force() -> bool { FORCE.swap(false, Relaxed) }

const A: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
fn b64enc(d: &[u8]) -> String {
    let mut o = String::with_capacity(d.len() * 4 / 3 + 4);
    for c in d.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        o.push(A[(n >> 18 & 63) as usize] as char); o.push(A[(n >> 12 & 63) as usize] as char);
        o.push(if c.len() > 1 { A[(n >> 6 & 63) as usize] as char } else { '=' });
        o.push(if c.len() > 2 { A[(n & 63) as usize] as char } else { '=' });
    }
    o
}
fn b64dec(s: &str) -> Vec<u8> {
    let (mut o, mut acc, mut bits) = (Vec::new(), 0u32, 0u32);
    for b in s.bytes() {
        let v = match b { b'A'..=b'Z' => b - b'A', b'a'..=b'z' => b - b'a' + 26, b'0'..=b'9' => b - b'0' + 52, b'+' => 62, b'/' => 63, _ => continue };
        acc = (acc << 6 | v as u32) & 0xFF_FFFF; bits += 6;
        if bits >= 8 { bits -= 8; o.push((acc >> bits & 0xff) as u8); }
    }
    o
}

fn file() -> std::path::PathBuf { crate::core::paths::data_dir().join("musiccat.json") }
fn sig_file() -> std::path::PathBuf { crate::core::paths::data_dir().join("musiccat_sig.txt") }

fn install(body: &str) {
    if let Ok(c) = serde_json::from_str::<Cat>(body) {
        let idx = c.e.iter().enumerate().map(|(i, e)| (e.n.clone(), i)).collect();
        if let Ok(mut g) = LOADED.lock() { *g = Some((c, idx)); }
    }
}
/// v1.1.17: nạp bản danh mục đã lưu NGAY khi mở app (trước khi vẽ danh sách) để bìa có sẵn, không bị ghi nhầm là "không có bìa".
pub fn load_saved() { if let Ok(b) = std::fs::read_to_string(file()) { install(&b); } }
fn name_of(p: &Path) -> Option<String> { Some(p.to_str()?.strip_prefix("gd://")?.split_once('/')?.1.to_string()) }
/// Dung lượng bài Drive theo danh mục (khỏi hỏi Drive một lần nữa khi mở bài).
pub fn size_of(name: &str) -> Option<u64> { let g = LOADED.lock().ok()?; let (c, idx) = g.as_ref()?; c.e.get(*idx.get(name)?).map(|e| e.s).filter(|&s| s > 0) }
/// Thời lượng (giây) của bài Drive theo danh mục; 0 nếu không biết.
pub fn dur_of(p: &Path) -> f32 { let Some(n) = name_of(p) else { return 0.0 }; let Ok(g) = LOADED.lock() else { return 0.0 }; g.as_ref().and_then(|(c, idx)| c.e.get(*idx.get(&n)?)).map_or(0.0, |e| e.d) }

/// Điện thoại: lấy danh mục từ Worker (lỗi mạng thì dùng bản đã lưu). Gọi từ luồng nền, trước khi quét Drive.
pub fn refresh() {
    let net = (|| {
        let (k, w) = (link::linked_key()?, link::worker().ok()?);
        let r = api::client().get(format!("{w}/api/cat?k={k}")).timeout(Duration::from_secs(60)).send().ok()?;
        if r.status().is_success() { r.text().ok() } else { None }
    })();
    let body = match net { Some(b) if b.len() > 2 => { let _ = std::fs::write(file(), &b); b } _ => std::fs::read_to_string(file()).unwrap_or_default() };
    install(&body);
}

/// Bài có trong danh mục (đúng tên file và dung lượng) thì trả thông tin, khỏi dò trên Drive.
pub fn find(name: &str, size: u64) -> Option<E> {
    let g = LOADED.lock().ok()?;
    let (c, idx) = g.as_ref()?;
    c.e.get(*idx.get(name)?).filter(|e| e.s == size).cloned()
}

/// Kết quả chất lượng PC đã quét cho bài Drive này (khớp tên file + dung lượng).
pub fn quality(p: &Path, size: u64) -> Option<Sum> { find(&name_of(p)?, size)?.q }

/// Bản gọn để gửi: phổ trung bình giảm còn tối đa 200 điểm.
fn slim(p: &Path) -> Option<Sum> {
    let mut s = hirescache::get(p).filter(|s| s.err.is_empty())?;
    let k = s.spec.len().div_ceil(200).max(1);
    if k > 1 { s.spec = s.spec.chunks(k).map(|c| c.iter().cloned().fold(f32::MIN, f32::max)).collect(); s.step_hz *= k as f64; }
    Some(s)
}

/// Bìa của bài Drive (`gd://<id>/<tên>`) lấy từ danh mục; None nếu không có.
pub fn cover(p: &Path) -> Option<Vec<u8>> {
    let name = p.to_str()?.strip_prefix("gd://")?.split_once('/')?.1.to_string();
    let g = LOADED.lock().ok()?;
    let (c, idx) = g.as_ref()?;
    let i = c.e.get(*idx.get(&name)?)?.c;
    if i < 0 { return None; }
    Some(b64dec(c.c.get(i as usize)?)).filter(|v| !v.is_empty())
}

/// v1.2.3: ảnh nghệ sĩ (do PC lưu) gửi kèm danh mục; điện thoại lấy ra đây.
/// v1.2.15: thông tin nghệ sĩ (JSON như artist_store) PC gửi lên; điện thoại dùng khi máy chưa có.
pub fn artist_info(name: &str) -> Option<String> { let g = LOADED.lock().ok()?; let (c, _) = g.as_ref()?; c.i.get(&super::artist_store::photo_key(name)).cloned() }

pub fn artist_pic(name: &str) -> Option<Vec<u8>> {
    let g = LOADED.lock().ok()?;
    let (c, _) = g.as_ref()?;
    Some(b64dec(c.p.get(&super::artist_store::photo_key(name))?)).filter(|v| !v.is_empty())
}

fn photo_thumb(name: &str) -> Option<String> {
    let rgb = super::artist_store::read_photo(name)?.thumbnail(192, 192).to_rgb8();
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 80).encode(rgb.as_raw(), rgb.width(), rgb.height(), image::ExtendedColorType::Rgb8).ok()?;
    Some(b64enc(&out))
}

fn thumb(p: &Path) -> Option<String> {
    let bytes = super::cover::embedded_picture(p)?;
    let rgb = image::load_from_memory(&bytes).ok()?.thumbnail(256, 256).to_rgb8();
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 75).encode(rgb.as_raw(), rgb.width(), rgb.height(), image::ExtendedColorType::Rgb8).ok()?;
    Some(b64enc(&out))
}

/// PC: gửi danh mục lên Worker khi thư viện đổi (so chữ ký tên + dung lượng + ngày sửa; không đổi thì không làm gì). Chạy luồng nền mức thấp. Chỉ khi đã liên kết điện thoại.
pub fn kick(tracks: Vec<Track>) {
    if cfg!(target_os = "android") { return; }
    if tracks.is_empty() { st("Chưa gửi: thư viện nhạc đang trống"); return; }
    if link::linked_key().is_none() { st("Chưa gửi: PC chưa có khóa liên kết (Khám phá > Kết nối website > Tạo mã điện thoại)"); return; }
    if BUSY.swap(true, Relaxed) { return; }
    std::thread::spawn(move || {
        crate::platform::shell::low_priority();
        let _ = std::panic::catch_unwind(|| publish(&tracks));
        BUSY.store(false, Relaxed);
    });
}

fn publish(tracks: &[Track]) {
    use std::hash::{Hash, Hasher};
    let loc: Vec<&Track> = tracks.iter().filter(|t| !super::gdrive::is_gd(&t.path)).collect();
    let mut h = std::collections::hash_map::DefaultHasher::new();
    let mut keys: Vec<(String, u64, u64)> = loc.iter().map(|t| (t.path.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string(), t.size, t.added)).collect();
    keys.sort();
    keys.hash(&mut h);
    loc.iter().filter(|t| hirescache::get(&t.path).is_some()).count().hash(&mut h); // có thêm kết quả quét thì gửi lại
    let mut arts: Vec<String> = Vec::new(); // v1.2.3: nghệ sĩ có ảnh (đổi ảnh thì gửi lại)
    for t in &loc { for a in super::artists::split_artists(&t.artist) { if (super::artist_store::has_photo(&a) || super::artist_store::has_info(&a)) && !arts.contains(&a) { arts.push(a); } } }
    for a in &arts { (super::artist_store::photo_key(a), std::fs::metadata(super::artist_store::photo_path(a)).ok().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs())).hash(&mut h); super::artist_store::info_text(a).hash(&mut h); } // v1.2.15: đổi thông tin nghệ sĩ thì gửi lại
    let sig = format!("{:016x}", h.finish());
    if loc.is_empty() { st("Chưa gửi: thư viện đang là Google Drive, cần thư mục nhạc trên máy (Cài đặt > Thư viện nhạc)"); return; }
    if std::fs::read_to_string(sig_file()).map_or(false, |s| s.trim() == sig) { st(format!("Đã gửi {} bài, không có gì mới", loc.len())); return; }
    let Some(k) = link::linked_key() else { return };
    let w = match link::worker() { Ok(w) => w, Err(e) => { st(format!("Lỗi: {e}")); return; } };
    let total = loc.len();
    st(format!("Đang đọc bìa: 0 / {total} bài"));
    let (mut cat, mut seen) = (Cat::default(), HashMap::<String, i32>::new());
    let mut qs: Vec<Option<Sum>> = loc.iter().map(|t| slim(&t.path)).collect();
    let mut bytes: usize = qs.iter().flatten().filter_map(|s| serde_json::to_string(s).ok()).map(|s| s.len()).sum(); // tính trước để bìa không làm vượt giới hạn
    for (done, t) in loc.into_iter().enumerate() {
        if done % 10 == 0 { st(format!("Đang đọc bìa: {done} / {total} bài")); }
        let n = t.path.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
        if n.is_empty() { continue; }
        let ck = if t.album.is_empty() { t.path.to_string_lossy().to_string() } else { format!("{}|{}", t.path.parent().map(|d| d.to_string_lossy().to_string()).unwrap_or_default(), t.album) };
        let c = match seen.get(&ck) {
            Some(&c) => c,
            None => {
                let c = match thumb(&t.path) { Some(b) if bytes + b.len() < 18_000_000 => { bytes += b.len(); cat.c.push(b); cat.c.len() as i32 - 1 } _ => -1 };
                seen.insert(ck, c);
                c
            }
        };
        cat.e.push(E { n, s: t.size, t: t.title.clone(), a: t.artist.clone(), al: t.album.clone(), d: t.dur, y: t.year, g: t.genre.clone(), f: t.fmt.clone(), i: t.info.clone(), l: t.lossless, c, q: qs[done].take() });
    }
    for a in &arts { if let Some(j) = super::artist_store::info_text(a) { bytes += j.len(); cat.i.insert(super::artist_store::photo_key(a), j); } } // v1.2.15: thông tin nghệ sĩ (tiểu sử, sự nghiệp...) cho điện thoại
    for a in &arts { if let Some(b) = photo_thumb(a) { if bytes + b.len() < 20_000_000 { bytes += b.len(); cat.p.insert(super::artist_store::photo_key(a), b); } } }
    let Ok(body) = serde_json::to_string(&cat) else { st("Lỗi: không đóng gói được danh mục"); return };
    st(format!("Đang gửi lên Worker ({:.1} MB)...", body.len() as f32 / 1e6));
    match api::client().post(format!("{w}/api/cat?k={k}")).header("Content-Type", "text/plain").body(body).timeout(Duration::from_secs(180)).send() {
        Ok(r) if r.status().is_success() => { let _ = std::fs::write(sig_file(), sig); st(format!("Đã gửi {} bài lên Worker", cat.e.len())); }
        Ok(r) => { let c = r.status().as_u16(); let t = r.text().unwrap_or_default(); st(format!("Lỗi Worker mã {c}: {}", t.chars().take(120).collect::<String>())); }
        Err(e) => st(format!("Lỗi mạng khi gửi: {}", e.without_url())),
    }
}

/// Dựng Track từ danh mục (không đụng tới Drive). `added` = ngày sửa trên Drive (để so tăng dần như quét thường).
pub fn track(p: &Path, e: &E, added: u64) -> Track {
    let (title, artist, album) = (crate::core::nfc::nfc_vi(&e.t), crate::core::nfc::nfc_vi(&e.a), crate::core::nfc::nfc_vi(&e.al));
    let search = crate::core::fold::fold(&format!("{} {} {}", title, artist, album));
    Track { size: e.s, path: p.to_path_buf(), dur_text: super::scan::fmt_time(e.d.round()), title, artist, album, dur: e.d, search, fmt: e.f.clone(), info: e.i.clone(), year: e.y, genre: e.g.clone(), lossless: e.l, added }
}
