//! Thuộc: nền tảng (COMIC). Làm: chuyển đăng nhập website từ PC sang điện thoại bằng MÃ NGẮN 8 số qua Cloudflare Worker của người dùng (/api/link): PC gửi mã đăng nhập (JWT) lên và nhận 8 số; điện thoại nhập 8 số MỘT lần, nhớ khóa liên kết; sau đó tự lấy mã đăng nhập mới từ Worker (PC chỉ cần mở app đã đăng nhập, không nhập mã nữa). Mã 8 số dùng 1 lần, hết hạn sau 1 giờ. Địa chỉ Worker: data/worker_url.txt hoặc biến GitHub WORKER_URL lúc dựng APK. Không làm: gọi website (comic/api.rs), vẽ giao diện (ui/comic/phone_login.rs).
use crate::comic::api;

const BUILD_URL: Option<&str> = option_env!("JUSTK_WORKER_URL");

fn file() -> std::path::PathBuf { crate::core::paths::data_dir().join("worker_url.txt") }

/// Địa chỉ Worker đã lưu trong máy (rỗng nếu chưa có).
pub fn saved_url() -> String { std::fs::read_to_string(file()).unwrap_or_default().trim().to_string() }

/// Lưu địa chỉ Worker (PC nhập một lần).
pub fn save_url(u: &str) { let _ = std::fs::write(file(), u.trim().trim_end_matches('/')); }

pub fn worker() -> Result<String, String> {
    let u = saved_url().trim_end_matches('/').to_string();
    let u = if u.starts_with("https://") { u } else { BUILD_URL.unwrap_or("").trim().trim_end_matches('/').to_string() };
    if u.starts_with("https://") { Ok(u) } else { Err("chưa khai báo địa chỉ Worker (PC: nhập ở hộp Kết nối website; điện thoại: biến WORKER_URL trên GitHub rồi dựng lại APK)".to_string()) }
}

fn reply(r: reqwest::blocking::Response) -> Result<String, String> {
    let st = r.status();
    let t = r.text().map_err(|e| format!("Worker: {e}"))?;
    if st.is_success() { Ok(t.trim().to_string()) } else { Err(format!("Worker mã {}: {}", st.as_u16(), t.chars().take(160).collect::<String>())) }
}

fn key_file() -> std::path::PathBuf { crate::core::paths::data_dir().join("link_key.txt") }
fn key() -> String { std::fs::read_to_string(key_file()).unwrap_or_default().trim().to_string() }
fn key_ok(k: &str) -> bool { k.len() >= 24 && k.len() <= 64 && k.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()) }

/// Khóa liên kết của máy này (PC tự tạo một lần, lưu data/link_key.txt).
fn key_or_new() -> String {
    let k = key();
    if key_ok(&k) { return k; }
    use std::hash::{BuildHasher, Hasher};
    let mut s = String::new();
    for _ in 0..3 { let mut h = std::collections::hash_map::RandomState::new().build_hasher(); h.write_u128(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0)); s.push_str(&format!("{:016x}", h.finish())); }
    let _ = std::fs::write(key_file(), &s);
    s
}

/// Khóa liên kết nếu máy này đã liên kết (PC đã tạo mã điện thoại / điện thoại đã nhập mã).
pub fn linked_key() -> Option<String> { let k = key(); if key_ok(&k) { Some(k) } else { None } }

/// PC: đẩy im lặng mã đăng nhập mới nhất lên Worker (chỉ khi đã từng tạo mã điện thoại). Gọi từ luồng nền.
pub fn push(jwt: &str) {
    let k = key(); if !key_ok(&k) { return; }
    let Ok(w) = worker() else { return };
    let _ = api::client().post(format!("{w}/api/link?k={k}&s=1")).header("Content-Type", "text/plain").body(jwt.to_string()).timeout(std::time::Duration::from_secs(20)).send();
}

/// Điện thoại: lấy mã đăng nhập mới nhất theo khóa đã liên kết (không cần nhập mã). Gọi từ luồng nền.
pub fn renew() -> Result<String, String> {
    let k = key(); if !key_ok(&k) { return Err("Chưa liên kết: nhập mã 8 số tạo từ PC một lần".to_string()); }
    let w = worker()?;
    let r = api::client().get(format!("{w}/api/link?k={k}")).timeout(std::time::Duration::from_secs(20)).send().map_err(|e| format!("Worker: {}", e.without_url()))?;
    reply(r)
}

/// PC: gửi mã đăng nhập lên Worker, nhận về mã 8 số. Gọi từ luồng nền.
pub fn make(jwt: &str) -> Result<String, String> {
    let w = worker()?;
    let k = key_or_new();
    let r = api::client().post(format!("{w}/api/link?k={k}")).header("Content-Type", "text/plain").body(jwt.to_string()).timeout(std::time::Duration::from_secs(20)).send().map_err(|e| format!("Worker: {}", e.without_url()))?;
    reply(r)
}

/// Điện thoại: đổi mã 8 số lấy mã đăng nhập (và nhớ khóa liên kết). Gọi từ luồng nền.
pub fn redeem(code: &str) -> Result<String, String> {
    let c: String = code.chars().filter(|c| c.is_ascii_digit()).collect();
    if c.len() != 8 { return Err("Mã gồm đúng 8 số".to_string()); }
    let w = worker()?;
    let r = api::client().get(format!("{w}/api/link?c={c}")).timeout(std::time::Duration::from_secs(20)).send().map_err(|e| format!("Worker: {}", e.without_url()))?;
    let t = reply(r)?;
    match t.split_once('\n') { Some((k, j)) if key_ok(k.trim()) => { let _ = std::fs::write(key_file(), k.trim()); Ok(j.trim().to_string()) } _ => Err("Worker trả sai dạng: dán lại worker.js mới lên Cloudflare (đẩy GitHub)".to_string()) }
}
