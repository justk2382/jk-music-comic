//! Thuộc: Kho tiện ích. Làm: kiểm tra địa chỉ (chỉ https, http chỉ cho máy nội bộ), tải văn bản / ảnh / gói có trần dung lượng, băm SHA256 khi tải và băm file. Không làm: lưu trạng thái (store.rs), quyết định cài (hub.rs).
use sha2::{Digest, Sha256};
use std::{fs::{self, File}, io::{Read, Write}, path::Path, sync::atomic::{AtomicU64, Ordering}, time::Duration};

pub const MAX_REGISTRY: u64 = 8 * 1024 * 1024;
pub const MAX_ICON: u64 = 512 * 1024;
pub const MAX_PACKAGE: u64 = 300 * 1024 * 1024;

pub fn hex(b: &[u8]) -> String { let mut s = String::with_capacity(b.len() * 2); for x in b { s.push_str(&format!("{:02x}", x)); } s }
pub fn sha256_hex(b: &[u8]) -> String { let mut h = Sha256::new(); h.update(b); hex(&h.finalize()) }

fn is_local(u: &reqwest::Url) -> bool { matches!(u.host_str(), Some("localhost") | Some("127.0.0.1") | Some("[::1]")) }

/// Địa chỉ hợp lệ để dùng: https (http chỉ cho localhost), không chứa tên đăng nhập / mật khẩu.
pub fn check_url(s: &str) -> Result<reqwest::Url, String> {
    let u = reqwest::Url::parse(s.trim()).map_err(|_| "Địa chỉ không hợp lệ".to_string())?;
    if u.host_str().is_none() { return Err("Địa chỉ thiếu tên máy chủ".into()); }
    if !u.username().is_empty() || u.password().is_some() { return Err("Địa chỉ không được chứa tên đăng nhập / mật khẩu".into()); }
    match u.scheme() {
        "https" => Ok(u),
        "http" if is_local(&u) => Ok(u),
        _ => Err("Chỉ chấp nhận địa chỉ https:// (http chỉ cho localhost)".into()),
    }
}

fn mk(total_secs: u64) -> Result<reqwest::blocking::Client, String> {
    reqwest::blocking::Client::builder()
        .connect_timeout(Duration::from_secs(15)).timeout(Duration::from_secs(total_secs))
        .user_agent(format!("JUST.K-RS/{}", env!("CARGO_PKG_VERSION")))
        .build().map_err(|e| e.to_string())
}

fn err_txt(e: &reqwest::Error) -> String {
    if e.is_timeout() { "Hết thời gian chờ máy chủ".into() } else if e.is_connect() { "Không kết nối được máy chủ".into() } else { e.to_string() }
}

fn open(u: &str, secs: u64) -> Result<reqwest::blocking::Response, String> {
    let url = check_url(u)?;
    let resp = mk(secs)?.get(url).send().map_err(|e| err_txt(&e))?;
    let f = resp.url();
    if !(f.scheme() == "https" || is_local(f)) { return Err("Bị chuyển hướng sang địa chỉ không an toàn (http)".into()); }
    if !resp.status().is_success() { return Err(format!("Máy chủ trả lỗi {}", resp.status().as_u16())); }
    Ok(resp)
}

/// Tải nội dung nhỏ (kho, biểu tượng) vào bộ nhớ, vượt `max` byte thì báo lỗi.
pub fn fetch_bytes(u: &str, max: u64) -> Result<Vec<u8>, String> {
    let resp = open(u, 60)?;
    if let Some(l) = resp.content_length() { if l > max { return Err("Dữ liệu quá lớn".into()); } }
    let mut buf = Vec::new();
    resp.take(max + 1).read_to_end(&mut buf).map_err(|e| format!("Lỗi đọc dữ liệu: {}", e))?;
    if buf.len() as u64 > max { return Err("Dữ liệu quá lớn".into()); }
    Ok(buf)
}

fn pump(resp: &mut reqwest::blocking::Response, f: &mut File, h: &mut Sha256, max: u64, done: &AtomicU64) -> Result<u64, String> {
    let mut buf = vec![0u8; 64 * 1024];
    let mut n: u64 = 0;
    loop {
        let k = resp.read(&mut buf).map_err(|e| format!("Lỗi khi tải: {}", e))?;
        if k == 0 { break; }
        n += k as u64;
        if n > max { return Err("Gói vượt giới hạn dung lượng cho phép".into()); }
        h.update(&buf[..k]);
        f.write_all(&buf[..k]).map_err(|e| format!("Không ghi được file: {}", e))?;
        done.store(n, Ordering::Relaxed);
    }
    f.flush().map_err(|e| e.to_string())?;
    f.sync_all().map_err(|e| e.to_string())?;
    Ok(n)
}

/// Tải gói về `part` (file tạm), băm SHA256 trong lúc tải. Trả (sha256, số byte). Lỗi thì xóa file tạm.
pub fn download_file(u: &str, part: &Path, max: u64, done: &AtomicU64, total: &AtomicU64) -> Result<(String, u64), String> {
    let mut resp = open(u, 1800)?;
    if let Some(l) = resp.content_length() { if l > max { return Err("Gói quá lớn".into()); } total.store(l, Ordering::Relaxed); }
    let mut f = File::create(part).map_err(|e| format!("Không tạo được file tạm: {}", e))?;
    let mut h = Sha256::new();
    let r = pump(&mut resp, &mut f, &mut h, max, done);
    drop(f);
    match r {
        Ok(n) => Ok((hex(&h.finalize()), n)),
        Err(e) => { let _ = fs::remove_file(part); Err(e) }
    }
}

/// Băm một file đã cài (kiểm tra toàn vẹn). Trả (sha256, số byte).
pub fn hash_file(p: &Path) -> Result<(String, u64), String> {
    let mut f = File::open(p).map_err(|e| e.to_string())?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 64 * 1024];
    let mut n: u64 = 0;
    loop {
        let k = f.read(&mut buf).map_err(|e| e.to_string())?;
        if k == 0 { break; }
        n += k as u64;
        h.update(&buf[..k]);
    }
    Ok((hex(&h.finalize()), n))
}
