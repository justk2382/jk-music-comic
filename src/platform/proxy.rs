//! Thuộc: nền tảng (COMIC trên Android). Làm: lấy dữ liệu website truyện qua Cloudflare Worker của người dùng (/api/p cho Góc Truyện, /api/h cho HentaiVN) khi website chặn kết nối trực tiếp (403 / Cloudflare), vì Android không có trình duyệt nhúng WebView2. Địa chỉ Worker: biến GitHub WORKER_URL (lúc dựng APK) hoặc file data/worker_url.txt (ghi đè). Không làm: đăng nhập / cookie (cần trình duyệt nhúng), tải ảnh trang (comic/hvn.rs, covers.rs).
//! v0.8.55: dựng theo cách điện thoại của app cũ (tools/mobile_worker/worker_core.js `proxy`).
use crate::comic::api;

const BUILD_URL: Option<&str> = option_env!("JUSTK_WORKER_URL");

fn worker() -> Result<String, String> {
    let f = std::fs::read_to_string(crate::core::paths::data_dir().join("worker_url.txt")).unwrap_or_default();
    let u = f.trim().trim_end_matches('/').to_string();
    let u = if u.starts_with("https://") { u } else { BUILD_URL.unwrap_or("").trim().trim_end_matches('/').to_string() };
    if u.starts_with("https://") { Ok(u) } else { Err("chưa khai báo địa chỉ Worker (biến WORKER_URL trên GitHub, rồi dựng lại APK)".to_string()) }
}

fn enc(s: &str) -> String { s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{:02X}", b) }).collect() }

/// Gọi từ luồng nền. `path` đặc biệt (__login__, __ls__) cần trình duyệt nhúng nên báo lỗi rõ.
pub fn run(host: &str, path: &str, body: Option<String>) -> Result<String, String> {
    if path.starts_with("__") { return Err("tính năng này cần trình duyệt nhúng (chỉ có trên Windows)".to_string()); }
    let w = worker()?;
    let route = if host.contains("hentaivnx") { "/api/h" } else { "/api/p" };
    let url = format!("{w}{route}?path={}", enc(path));
    let c = api::client();
    let rb = match body { Some(b) => c.post(&url).header("Content-Type", "application/x-www-form-urlencoded; charset=UTF-8").body(b), None => c.get(&url) };
    let r = rb.timeout(std::time::Duration::from_secs(30)).send().map_err(|e| format!("Worker: {}", e.without_url()))?;
    let st = r.status();
    let t = r.text().map_err(|e| format!("Worker: {e}"))?;
    if st.is_success() { Ok(t) } else { Err(format!("Worker mã {}: {}", st.as_u16(), t.chars().take(160).collect::<String>())) }
}

/// v0.8.56: tải ảnh HentaiVN qua Worker (/img, Referer hentaivnx) khi tải thẳng bị chặn. Gọi từ luồng nền.
pub fn img_hvn(u: &str) -> Option<Vec<u8>> {
    let w = worker().ok()?;
    let r = api::client().get(format!("{w}/img?h=hvn&u={}", enc(u))).timeout(std::time::Duration::from_secs(30)).send().ok()?;
    if !r.status().is_success() { return None; }
    let b = r.bytes().ok()?;
    if b.len() > 12_000_000 { None } else { Some(b.to_vec()) }
}
