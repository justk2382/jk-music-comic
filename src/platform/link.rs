//! Thuộc: nền tảng (COMIC). Làm: chuyển đăng nhập website từ PC sang điện thoại bằng MÃ NGẮN 8 số qua Cloudflare Worker của người dùng (/api/link): PC gửi mã đăng nhập (JWT) lên và nhận 8 số; điện thoại nhập 8 số và nhận lại mã đăng nhập (dùng 1 lần, hết hạn sau 10 phút). Địa chỉ Worker: data/worker_url.txt hoặc biến GitHub WORKER_URL lúc dựng APK. Không làm: gọi website (comic/api.rs), vẽ giao diện (ui/comic/phone_login.rs).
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

/// PC: gửi mã đăng nhập lên Worker, nhận về mã 8 số. Gọi từ luồng nền.
pub fn make(jwt: &str) -> Result<String, String> {
    let w = worker()?;
    let r = api::client().post(format!("{w}/api/link")).header("Content-Type", "text/plain").body(jwt.to_string()).timeout(std::time::Duration::from_secs(20)).send().map_err(|e| format!("Worker: {}", e.without_url()))?;
    reply(r)
}

/// Điện thoại: đổi mã 8 số lấy mã đăng nhập. Gọi từ luồng nền.
pub fn redeem(code: &str) -> Result<String, String> {
    let c: String = code.chars().filter(|c| c.is_ascii_digit()).collect();
    if c.len() != 8 { return Err("Mã gồm đúng 8 số".to_string()); }
    let w = worker()?;
    let r = api::client().get(format!("{w}/api/link?c={c}")).timeout(std::time::Duration::from_secs(20)).send().map_err(|e| format!("Worker: {}", e.without_url()))?;
    reply(r)
}
