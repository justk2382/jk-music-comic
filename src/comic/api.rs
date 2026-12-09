//! Thuộc: COMIC. Làm: gọi website goctruyentranh lấy danh sách "Cập nhật gần đây" (API /api/v2/home/filter, lỗi thì đọc HTML trang chủ), đọc thành thẻ truyện, nhớ tên miền chạy được. Không làm: ảnh bìa (covers.rs), cache đĩa (cache.rs), vẽ giao diện.
//! Dựng lại từ modules/comic/cm_gtt.py (HOSTS, _req, _item, _filter, _cards, recent, _raw, _info, chapters). v0.5.3: thêm Access (Cookie + UA dán từ trình duyệt để qua Cloudflare 403, thay cho "Mở website để xác minh" của app cũ) và detail() (trang truyện + danh sách chương). CHƯA xác minh trên mạng thật: app cũ ghi website có lúc chặn client ngoài (Cloudflare 403); nếu gặp, báo lỗi rõ ràng, không đoán.
use super::cache;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{sync::{Mutex, OnceLock}, time::Duration};

pub const HOSTS: [&str; 4] = ["https://goctruyentranhvui41.com", "https://goctruyentranhvui31.com", "https://goctruyentranhvui30.com", "https://goctruyentranhvui24.com"];
const UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0 Safari/537.36";

/// Một thẻ truyện. `chap` đã là chữ hiển thị dưới bìa ("Chương 32"), rỗng nếu website không trả.
#[derive(Clone, Serialize, Deserialize, Default, Debug, PartialEq)]
pub struct Item {
    pub id: String, pub title: String, pub cover: String, pub chap: String,
    /// v0.7.0: tối đa 2 chương mới nhất (số chương, giờ đăng như website trả: "2 ngày trước" hoặc ngày cụ thể), dùng ở thẻ Theo dõi (cm_app.js card, cm_gtt.py _filter).
    #[serde(default)] pub lat: Vec<(String, String)>,
    /// Giây (Unix) lúc lấy `lat`, để tính lại "N ngày trước" theo thời gian đã trôi qua (cm_app.js ago).
    #[serde(default)] pub latts: u64,
    /// v0.7.15: chương đã đọc MÀ SERVER website trả kèm (đọc ở trình duyệt thường cũng có), rỗng nếu không có (cm_gtt.py `_readnum`).
    #[serde(default)] pub rd: String,
    /// v0.8.34: lượt xem (chữ đã chấm phẩy nghìn, vd "621,121") nếu website trả kèm; rỗng nếu không có.
    #[serde(default)] pub vw: String,
}

pub struct Page { pub items: Vec<Item>, pub more: bool }

/// Thông tin lấy từ trình duyệt của người dùng để website (Cloudflare) cho app đi qua: Cookie + User-Agent của đúng trình duyệt đó.
#[derive(Clone, Default, Serialize, Deserialize, Debug)]
pub struct Access { pub cookie: String, pub ua: String, #[serde(default)] pub auth: String }

fn acc() -> &'static Mutex<Access> {
    static A: OnceLock<Mutex<Access>> = OnceLock::new();
    A.get_or_init(|| Mutex::new(cache::access_load().unwrap_or_default()))
}

pub fn has_access() -> bool { acc().lock().map_or(false, |a| !a.cookie.is_empty()) }

pub fn set_access(a: Access) { if let Ok(mut g) = acc().lock() { *g = a.clone(); } cache::access_save(&a); }

/// Lỗi do website chặn (mã 403).
pub fn is_blocked(msg: &str) -> bool { msg.contains("403") || msg.contains("hết hạn") || msg.contains("đăng nhập") }

fn clean(s: &str) -> String { s.chars().filter(|c| !c.is_control()).collect::<String>().trim().to_string() }

/// Đọc lệnh "Copy as cURL (bash)" dán từ trình duyệt: lấy Cookie (-b hoặc -H 'cookie: ...') và User-Agent (-H 'user-agent: ...').
/// Dán riêng một dòng cookie (dạng a=b; c=d) cũng được.
pub fn parse_curl(t: &str) -> Option<Access> {
    let t = t.replace("\\\n", " ").replace(['\r', '\n'], " ");
    let lo = t.to_ascii_lowercase();
    let find = |keys: &[&str]| -> String {
        for k in keys {
            if let Some(i) = lo.find(k) {
                let r = &t[i + k.len()..];
                let end = r.find(|c: char| c == '\'' || c == '"').unwrap_or(r.len());
                let v = clean(&r[..end]);
                if !v.is_empty() { return v; }
            }
        }
        String::new()
    };
    let cookie = find(&["cookie: ", "-b '", "-b \""]);
    let ua = find(&["user-agent: "]);
    if cookie.is_empty() {
        let one = clean(&t);
        if one.contains('=') && !one.contains("curl ") && !one.contains("http") { return Some(Access { cookie: one, ua: String::new(), auth: String::new() }); }
        return None;
    }
    let mut auth = find(&["authorization: "]);
    if auth.is_empty() { // app cũ: không có thì tìm mã JWT (eyJ...) trong cookie
        if let Some(i) = cookie.find("eyJ") {
            let tok: String = cookie[i..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_' || *c == '.').collect();
            if tok.len() > 20 { auth = format!("Bearer {tok}"); }
        }
    }
    Some(Access { cookie, ua, auth })
}

/// Gắn UA + Cookie (nếu có). Cookie chỉ gửi cho chính website (không gửi sang máy chủ ảnh khác).
fn dress(rb: reqwest::blocking::RequestBuilder, same_site: bool) -> reqwest::blocking::RequestBuilder { dress2(rb, same_site, true) }

fn has_auth() -> bool { acc().lock().map_or(false, |a| !a.auth.is_empty()) }

/// Tóm tắt những gì đọc được từ chỗ người dùng dán (để biết thiếu gì).
pub fn describe(a: &Access) -> String {
    format!("Cookie {} ký tự ({} cf_clearance), User-Agent {}, mã đăng nhập {}", a.cookie.len(), if a.cookie.contains("cf_clearance") { "có" } else { "THIẾU" }, if a.ua.is_empty() { "THIẾU" } else { "có" }, if a.auth.is_empty() { "không".to_string() } else { format!("có ({})", jwt_text(&a.auth)) })
}

/// Dòng cURL mới không có mã đăng nhập thì giữ mã đang lưu (nếu có).
pub fn merge_auth(a: &mut Access) {
    if a.auth.is_empty() { if let Ok(g) = acc().lock() { a.auth = g.auth.clone(); } }
}

/// v1.1.7: mã JWT đăng nhập đang lưu (không có chữ Bearer); rỗng nếu chưa có.
pub fn jwt() -> String { acc().lock().map(|a| a.auth.trim().trim_start_matches("Bearer ").trim().to_string()).unwrap_or_default() }
/// Có mã đăng nhập và chưa hết hạn (không đọc được hạn thì coi là còn).
pub fn jwt_ok() -> bool { let j = jwt(); !j.is_empty() && jwt_left(&j).map_or(true, |s| s > 0) }
pub fn jwt_status() -> String { jwt_text(&jwt()) }
pub fn set_jwt(j: &str) { let t = format!("Bearer {}", j.trim()); update_access(|a| { a.auth = t.clone(); true }); }
pub fn clear_jwt() { update_access(|a| { a.auth.clear(); true }); }

/// Chữ ngắn cho nút Kết nối ở trang Khám phá: còn bao lâu hết hạn đăng nhập.
pub fn status_label() -> String {
    if WEB_OK.load(std::sync::atomic::Ordering::Relaxed) { return "Tự động (trình duyệt nhúng)".to_string(); }
    let a = acc().lock().map(|g| g.clone()).unwrap_or_default();
    if a.cookie.is_empty() { "Chưa kết nối".to_string() } else if a.auth.is_empty() { "Thiếu mã đăng nhập".to_string() } else { format!("Đăng nhập: {}", jwt_text(&a.auth)) }
}

/// Tóm tắt thông tin đang lưu (hiện trong hộp Kết nối website).
pub fn current_summary() -> Option<String> {
    let a = acc().lock().ok()?.clone();
    if a.cookie.is_empty() { None } else { Some(describe(&a)) }
}

fn b64u(s: &str) -> Vec<u8> {
    let (mut out, mut buf, mut bits) = (vec![], 0u32, 0u32);
    for c in s.bytes() {
        let v = match c { b'A'..=b'Z' => c - b'A', b'a'..=b'z' => c - b'a' + 26, b'0'..=b'9' => c - b'0' + 52, b'-' | b'+' => 62, b'_' | b'/' => 63, _ => continue };
        buf = (buf << 6) | v as u32;
        bits += 6;
        if bits >= 8 { bits -= 8; out.push((buf >> bits) as u8); buf &= (1u32 << bits) - 1; }
    }
    out
}

/// Số giây còn lại của mã JWT (trường exp); None nếu không đọc được.
fn jwt_left(auth: &str) -> Option<i64> {
    let tok = auth.trim().trim_start_matches("Bearer ").trim();
    let body = String::from_utf8_lossy(&b64u(tok.split('.').nth(1)?)).to_string();
    let r = &body[body.find("\"exp\"")? + 5..];
    let digits: String = r.trim_start_matches(|c: char| c == ':' || c == ' ').chars().take_while(|c| c.is_ascii_digit()).collect();
    let exp: i64 = digits.parse().ok()?;
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?.as_secs() as i64;
    Some(exp - now)
}

fn jwt_text(auth: &str) -> String {
    match jwt_left(auth) {
        Some(s) if s > 0 => format!("còn {} giờ {} phút", s / 3600, s % 3600 / 60),
        Some(_) => "ĐÃ hết hạn".to_string(),
        None => "không rõ hạn".to_string(),
    }
}

fn dress2(rb: reqwest::blocking::RequestBuilder, same_site: bool, auth: bool) -> reqwest::blocking::RequestBuilder {
    let a = acc().lock().map(|g| g.clone()).unwrap_or_default();
    let ua = if a.ua.is_empty() { UA.to_string() } else { clean(&a.ua) };
    let mut rb = rb.header("User-Agent", ua);
    if same_site && !a.cookie.is_empty() { rb = rb.header("Cookie", clean(&a.cookie)); }
    if same_site && auth && !a.auth.is_empty() { rb = rb.header("Authorization", clean(&a.auth)); }
    rb
}

/// GET có gắn Cookie / UA nếu `url` thuộc website (dùng cho tải ảnh bìa).
pub fn get_req(url: &str) -> reqwest::blocking::RequestBuilder {
    let same = HOSTS.iter().any(|h| url.starts_with(h)) || url.starts_with(&host());
    dress(client().get(url), same)
}

pub fn client() -> &'static reqwest::blocking::Client {
    static C: OnceLock<reqwest::blocking::Client> = OnceLock::new();
    C.get_or_init(|| reqwest::blocking::Client::builder().user_agent(UA).connect_timeout(Duration::from_secs(6)).timeout(Duration::from_secs(14)).build().unwrap_or_else(|_| reqwest::blocking::Client::new()))
}

fn cur() -> &'static Mutex<Option<String>> {
    static H: OnceLock<Mutex<Option<String>>> = OnceLock::new();
    H.get_or_init(|| Mutex::new(cache::host_load()))
}

/// Tên miền chạy được gần nhất (hoặc tên miền đầu danh sách).
/// v0.7.14: tên miền TÀI KHOẢN = luôn HOSTS[0] (goctruyentranhvui41.com, nơi người dùng đăng nhập). Đăng nhập, đã đọc, theo dõi, bình luận, localStorage chỉ đi qua tên miền này; tên miền khác (30 / 24) chỉ dùng dự phòng khi ĐỌC (hosts()).
pub fn host() -> String { HOSTS[0].to_string() }

/// v0.8.7 (người dùng yêu cầu): CHỈ dùng goctruyentranhvui41.com (HOSTS[0]) cho mọi yêu cầu, không tự thử 31 / 30 / 24 và không dùng tên miền cũ nhớ trong host.txt.
fn hosts() -> Vec<String> { vec![HOSTS[0].to_string()] }

fn remember(h: &str) {
    if let Ok(mut g) = cur().lock() { if g.as_deref() != Some(h) { *g = Some(h.to_string()); cache::host_save(h); } }
}

fn short_host(h: &str) -> String { h.trim_start_matches("https://").replace("goctruyentranh", "") }

/// GET một đường dẫn, thử lần lượt các tên miền. Trả (tên miền, nội dung).
pub fn get(path: &str) -> Result<(String, String), String> {
    let r = get1(path)?;
    if path.starts_with("/api/") && need_web(&r.1) { // phiên hết hạn: làm mới như trình duyệt rồi thử lại một lần
        refresh(&r.0);
        let r2 = get1(path)?;
        if !need_web(&r2.1) { return Ok(r2); }
        // v0.6.0: vẫn hết hạn (thiếu mã đăng nhập mới) => nhờ trình duyệt nhúng: trang website tự có mã mới (mở khi cần, rảnh tự đóng)
        if let Ok(t) = crate::platform::webfetch::fetch(&r.0, path) {
            if !need_web(&t) { WEB_OK.store(true, std::sync::atomic::Ordering::Relaxed); return Ok((r.0, t)); }
        }
        return Ok(r2);
    }
    Ok(r)
}

/// Sửa Access rồi lưu nếu có thay đổi (f trả true khi đã đổi).
fn update_access(f: impl FnOnce(&mut Access) -> bool) {
    let snap = acc().lock().ok().and_then(|mut g| if f(&mut *g) { Some((*g).clone()) } else { None });
    if let Some(a) = snap { cache::access_save(&a); }
}

/// Nhận cookie mới website gửi về (Set-Cookie) như trình duyệt: cùng tên thì thay, mã JWT (eyJ...) thì đặt làm mã đăng nhập.
fn merge_cookies(h: &reqwest::header::HeaderMap) {
    for n in ["authorization", "x-token", "x-auth-token", "token"] { // website có thể gửi mã mới ở đầu đề phản hồi
        if let Some(v) = h.get(n).and_then(|v| v.to_str().ok()).map(|v| v.trim().to_string()) {
            if v.starts_with("Bearer eyJ") || v.starts_with("eyJ") {
                let tok = if v.starts_with("Bearer") { v } else { format!("Bearer {v}") };
                update_access(|a| if a.auth != tok { a.auth = tok.clone(); true } else { false });
            }
        }
    }
    let news: Vec<(String, String)> = h.get_all(reqwest::header::SET_COOKIE).iter().filter_map(|v| v.to_str().ok()).filter_map(|c| {
        let pair = c.split(';').next()?;
        let (n, v) = pair.split_once('=')?;
        let dead = c.to_ascii_lowercase().contains("max-age=0");
        if n.trim().is_empty() || v.is_empty() || dead { None } else { Some((n.trim().to_string(), v.trim().to_string())) }
    }).collect();
    if news.is_empty() { return; }
    update_access(|a| {
        let mut jar: Vec<(String, String)> = a.cookie.split(';').filter_map(|p| p.trim().split_once('=').map(|(n, v)| (n.to_string(), v.to_string()))).collect();
        let before = a.cookie.clone();
        for (n, v) in news {
            if v.starts_with("eyJ") { a.auth = format!("Bearer {v}"); }
            match jar.iter_mut().find(|x| x.0 == n) { Some(x) => x.1 = v, None => jar.push((n, v)) }
        }
        a.cookie = jar.iter().map(|(n, v)| format!("{n}={v}")).collect::<Vec<_>>().join("; ");
        a.cookie != before
    });
}

/// Mở trang chủ để website cấp lại phiên (cookie mới; mã JWT nằm trong trang thì lấy luôn).
fn refresh(host: &str) {
    let Ok(r) = dress(client().get(format!("{host}/")), true).header("Accept", "text/html,application/xhtml+xml,*/*;q=0.8").send() else { return };
    merge_cookies(r.headers());
    if let Ok(t) = r.text() {
        if let Some(i) = t.find("eyJ") {
            let tok: String = t[i..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_' || *c == '.').collect();
            if tok.len() > 40 { update_access(|a| { a.auth = format!("Bearer {tok}"); true }); }
        }
    }
}

/// v0.8.6: website vừa chặn hết (403 / không phản hồi) thì trong 20 giây báo lỗi NGAY, không thử lại từng địa chỉ nữa (trước: mỗi yêu cầu chờ tới ~1 phút, đồng bộ kẹt). F5 / vào trang xóa mốc này (`clear_down`).
static DOWN: Mutex<Option<(std::time::Instant, String)>> = Mutex::new(None);
pub fn clear_down() { if let Ok(mut g) = DOWN.lock() { *g = None; } }
fn down_err() -> Option<String> {
    let g = DOWN.lock().ok()?;
    let (t, e) = g.as_ref()?;
    if t.elapsed().as_secs() < 20 { Some(format!("{e} (vừa thử, bấm F5 để thử lại)")) } else { None }
}

/// Một tên miền: thử kèm mã đăng nhập, bị 403 thì thử lại không kèm. Trả nội dung hoặc (lỗi, có phải 403).
fn one_host(h: &str, path: &str) -> Result<String, (String, bool)> {
    let build = |auth: bool| dress2(client().get(format!("{h}{path}")), true, auth).header("Accept", if path.starts_with("/api/") { "application/json, text/plain, */*" } else { "text/html,application/json,*/*;q=0.8" }).header("X-Requested-With", "XMLHttpRequest").header("Accept-Language", "vi,en;q=0.8").header("Referer", format!("{h}/")).header("Sec-Fetch-Dest", "empty").header("Sec-Fetch-Mode", "cors").header("Sec-Fetch-Site", "same-origin").send();
    let mut r = build(true);
    if matches!(&r, Ok(x) if x.status().as_u16() == 403) && has_auth() { r = build(false); } // mã đăng nhập cũ có thể làm bị chặn: thử lại không kèm
    match r {
        Ok(r) => {
            merge_cookies(r.headers());
            let st = r.status();
            if st.is_success() { r.text().map_err(|e| (format!("{}: {}", short_host(h), e), false)) }
            else { Err((format!("{}: mã {}", short_host(h), st.as_u16()), st.as_u16() == 403)) }
        }
        Err(e) => Err((format!("{}: {}", short_host(h), e.without_url()), false)),
    }
}

/// v0.8.6: lần trước website chặn yêu cầu trực tiếp (403) mà khung nhúng lấy được => lần này đi thẳng khung nhúng (khung giữ mở 180 giây), không thử 4 tên miền trước. Khung nhúng lỗi thì tắt chế độ này.
static PREFER_WEB: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn get1(path: &str) -> Result<(String, String), String> {
    if let Some(e) = down_err() { return Err(e); }
    if PREFER_WEB.load(std::sync::atomic::Ordering::Relaxed) {
        let h = hosts().into_iter().next().unwrap_or_else(host);
        match crate::platform::webfetch::fetch(&h, path) {
            Ok(t) => { WEB_OK.store(true, std::sync::atomic::Ordering::Relaxed); return Ok((h, t)); }
            Err(_) => { PREFER_WEB.store(false, std::sync::atomic::Ordering::Relaxed); crate::platform::webfetch::keep_alive(false); }
        }
    }
    // v0.8.6: như Kotatsu, không thử từng tên miền nối tiếp: tên miền chạy được gần nhất đi trước; chưa xong sau 2,5 giây (hoặc lỗi) thì CÁC TÊN MIỀN CÒN LẠI chạy cùng lúc, cái nào về trước thắng.
    let hs = hosts();
    let (tx, rx) = std::sync::mpsc::channel::<(String, Result<String, (String, bool)>)>();
    let launch = |h: &String| { let (tx, h, p) = (tx.clone(), h.clone(), path.to_string()); std::thread::spawn(move || { let r = std::panic::catch_unwind(|| one_host(&h, &p)).unwrap_or_else(|_| Err((format!("{}: lỗi bất ngờ", short_host(&h)), false))); let _ = tx.send((h, r)); }); };
    let (mut errs, mut blocked, mut got, mut started) = (Vec::<String>::new(), false, 0usize, 1usize);
    if let Some(h) = hs.first() { launch(h); }
    let mut first_wait = true;
    while got < started || started < hs.len() {
        let msg = if first_wait && started < hs.len() { first_wait = false; rx.recv_timeout(Duration::from_millis(2500)).ok() } else if got < started { rx.recv().ok() } else { None };
        match msg {
            Some((h, Ok(t))) => { remember(&h); PREFER_WEB.store(false, std::sync::atomic::Ordering::Relaxed); crate::platform::webfetch::keep_alive(false); return Ok((h, t)); }
            Some((_, Err((e, b)))) => { got += 1; errs.push(e); blocked |= b; if started < hs.len() { for h in &hs[started..] { launch(h); } started = hs.len(); } }
            None => { if started < hs.len() { for h in &hs[started..] { launch(h); } started = hs.len(); } else if got >= started { break; } }
        }
    }
    if blocked { // v0.5.16: bị chặn (403) thì thử qua trình duyệt nhúng (mở khi cần, rảnh tự đóng)
        for h in hosts().into_iter().take(1) {
            match crate::platform::webfetch::fetch(&h, path) {
                Ok(t) => { WEB_OK.store(true, std::sync::atomic::Ordering::Relaxed); PREFER_WEB.store(true, std::sync::atomic::Ordering::Relaxed); crate::platform::webfetch::keep_alive(true); remember(&h); return Ok((h, t)); }
                Err(e) => { errs.push(format!("trình duyệt nhúng: {e}")); }
            }
        }
    }
    let msg = format!("Không kết nối được website ({}){}", errs.join("; "), if blocked { ". Website có thể đang chặn ứng dụng (403)" } else { "" });
    if let Ok(mut g) = DOWN.lock() { *g = Some((std::time::Instant::now(), msg.clone())); }
    Err(msg)
}

static WEB_OK: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false); // lần gần nhất lấy được qua trình duyệt nhúng

fn abs(host: &str, u: &str) -> String {
    if u.starts_with("//") { format!("https:{u}") } else if u.starts_with('/') { format!("{host}{u}") } else { u.to_string() }
}

fn vstr(v: &Value) -> String {
    match v {
        Value::String(s) => crate::core::nfc::nfc_vi(s.trim()),
        Value::Number(n) => match (n.as_i64(), n.as_f64()) { (Some(i), _) => i.to_string(), (None, Some(f)) if f.fract() == 0.0 => format!("{}", f as i64), (None, Some(f)) => f.to_string(), _ => n.to_string() },
        _ => String::new(),
    }
}

fn truthy(v: &Value) -> bool {
    match v { Value::Null => false, Value::Bool(b) => *b, Value::Number(n) => n.as_f64().map_or(true, |f| f != 0.0), Value::String(s) => !s.is_empty(), _ => true }
}

/// v0.7.15: khóa + mẫu của mục đầu tiên website trả (để xem tên trường chương đã đọc), ghi vào sync_debug.json.
pub static LAST_KEYS: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

/// cm_gtt.py `_readnum`: tìm trường số chương đã đọc (tên dạng chapterRead / lastReadChapter...); không có thì rỗng.
/// v0.8.34: "621121" / "621,121" / 621121 -> "621,121" (chữ có K / M giữ nguyên).
fn fmt_views(t: &str) -> String {
    let t = t.trim();
    if t.is_empty() || t.chars().count() > 14 { return String::new(); }
    if t.chars().any(|c| c.is_ascii_alphabetic()) { return t.to_string(); }
    let d: String = t.chars().filter(|c| c.is_ascii_digit()).collect();
    if d.is_empty() { return String::new(); }
    let mut out = String::new();
    for (i, c) in d.chars().enumerate() { if i > 0 && (d.len() - i) % 3 == 0 { out.push(','); } out.push(c); }
    out
}

/// v0.8.34: lượt xem trong JSON một truyện: khóa có chữ "view" (không phải chương / đã đọc / theo dõi), giá trị số hoặc chữ số.
fn view_json(d: &Value) -> String {
    let Some(o) = d.as_object() else { return String::new() };
    for (k, v) in o {
        let k = k.to_lowercase();
        if !k.contains("view") || ["chap", "read", "seen", "last", "current", "follow", "viewer"].iter().any(|x| k.contains(x)) { continue; }
        if v.is_boolean() || v.is_array() || v.is_object() || v.is_null() { continue; }
        let t = fmt_views(&vstr(v));
        if !t.is_empty() { return t; }
    }
    String::new()
}

/// v0.8.34: lượt xem trong HTML thẻ truyện: số đầu tiên đứng sau icon mắt (chữ "eye" trong class).
fn view_html(seg: &str) -> String {
    let Some(i) = seg.find("eye") else { return String::new() };
    let r: String = seg[i..].chars().take(300).collect();
    let (mut txt, mut inside) = (String::new(), false);
    for c in r.chars() { match c { '<' => { inside = true; txt.push(' '); } '>' if inside => inside = false, _ if !inside => txt.push(c), _ => {} } }
    for w in txt.split_whitespace().skip(1) {
        if w.chars().next().map_or(false, |c| c.is_ascii_digit()) && w.chars().all(|c| c.is_ascii_digit() || c == ',' || c == '.') { return fmt_views(w); }
    }
    String::new()
}

fn read_num(d: &Value) -> String {
    let Some(o) = d.as_object() else { return String::new() };
    for (k, v) in o {
        let k = k.to_lowercase();
        let has = |a: &[&str]| a.iter().any(|x| k.contains(x));
        let pos = |a: &[&str]| a.iter().filter_map(|x| k.find(x)).min();
        let ok = match (pos(&["chapter", "chap", "last", "current"]), pos(&["read", "seen", "view"])) { (Some(a), Some(b)) if b > a => true, _ => false }
            || match (pos(&["read", "seen"]), pos(&["chapter", "chap", "num"])) { (Some(a), Some(b)) if b > a => true, _ => false };
        if !ok || !has(&["read", "seen", "view"]) { continue; }
        if v.is_boolean() || v.is_array() || v.is_object() || v.is_null() { continue; }
        let t = vstr(v); let t = t.trim();
        if !t.is_empty() && t.chars().all(|c| c.is_ascii_digit() || c == '.') && t.chars().next().map_or(false, |c| c.is_ascii_digit()) { return t.chars().take(20).collect(); }
    }
    String::new()
}

fn chap_text(n: &str) -> String { if n.is_empty() { String::new() } else { format!("Chương {}", n.chars().take(20).collect::<String>()) } }

fn parse_filter(host: &str, text: &str) -> Result<Page, String> {
    let j: Value = serde_json::from_str(text).map_err(|_| "Website không trả dữ liệu (có thể bị chặn hoặc đổi tên miền)".to_string())?;
    if !j.get("status").map_or(false, truthy) {
        let m = j.get("messages").and_then(|m| m.get(0)).and_then(Value::as_str).unwrap_or("Website từ chối (có thể chưa đăng nhập)");
        return Err(m.to_string());
    }
    let r = j.get("result");
    let more = r.and_then(|r| r.get("next")).map_or(false, truthy);
    let mut items: Vec<Item> = vec![];
    for d in r.and_then(|r| r.get("data")).and_then(Value::as_array).map(|a| a.as_slice()).unwrap_or(&[]) {
        let id = d.get("nameEn").map(vstr).unwrap_or_default();
        if id.is_empty() { continue; }
        let title = d.get("name").map(vstr).filter(|s| !s.is_empty()).unwrap_or_else(|| "(không tên)".to_string());
        let cover = abs(host, &d.get("photo").map(vstr).unwrap_or_default());
        let chap = chap_text(&d.get("chapterLatest").and_then(|c| c.get(0)).map(vstr).unwrap_or_default());
        let nums: Vec<String> = d.get("chapterLatest").and_then(Value::as_array).map(|a| a.iter().map(|v| vstr(v).chars().take(20).collect()).collect()).unwrap_or_default();
        let dates: Vec<String> = d.get("chapterLatestDate").and_then(Value::as_array).map(|a| a.iter().map(|v| vstr(v).chars().take(30).collect()).collect()).unwrap_or_default();
        let lat: Vec<(String, String)> = nums.into_iter().enumerate().take(2).map(|(k, n)| (n, dates.get(k).cloned().unwrap_or_default())).collect();
        let latts = if lat.is_empty() { 0 } else { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |t| t.as_secs()) };
        let rd = read_num(d);
        if items.is_empty() { if let Some(o) = d.as_object() { let t: Vec<String> = o.iter().map(|(k, v)| format!("{k}={}", vstr(v).chars().take(24).collect::<String>())).collect(); *LAST_KEYS.lock().unwrap_or_else(|e| e.into_inner()) = t.join(" | "); } }
        let vw = view_json(d);
        items.push(Item { id, title, cover, chap, lat, latts, rd, vw });
    }
    Ok(Page { items, more })
}

pub fn unesc(s: &str) -> String {
    if !s.contains('&') { return s.to_string(); }
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        if let Some(j) = rest.as_bytes().iter().take(12).position(|b| *b == b';') {
            if let Some(c) = rest.get(1..j).and_then(ent) { out.push(c); rest = &rest[j + 1..]; continue; }
        }
        out.push('&');
        rest = &rest[1..];
    }
    out.push_str(rest);
    out
}

/// Một thực thể HTML (không có & ;): số (&#7843; / &#x1EA3;) hoặc tên (quot, amp, agrave, eacute...). Tên Latin-1 là các chữ có dấu thường gặp (à á â ã è é ê ì í ò ó ô õ ù ú ý).
fn ent(n: &str) -> Option<char> {
    if let Some(h) = n.strip_prefix('#') {
        let v = if let Some(x) = h.strip_prefix('x').or_else(|| h.strip_prefix('X')) { u32::from_str_radix(x, 16).ok()? } else { h.parse::<u32>().ok()? };
        return char::from_u32(v);
    }
    match n {
        "nbsp" => return Some(' '), "quot" => return Some('"'), "amp" => return Some('&'), "lt" => return Some('<'), "gt" => return Some('>'), "apos" => return Some('\''), "lacute" => return Some('ĺ'), "Lacute" => return Some('Ĺ'),
        _ => {}
    }
    const L: [&str; 96] = ["nbsp", "iexcl", "cent", "pound", "curren", "yen", "brvbar", "sect", "uml", "copy", "ordf", "laquo", "not", "shy", "reg", "macr", "deg", "plusmn", "sup2", "sup3", "acute", "micro", "para", "middot", "cedil", "sup1", "ordm", "raquo", "frac14", "frac12", "frac34", "iquest",
        "Agrave", "Aacute", "Acirc", "Atilde", "Auml", "Aring", "AElig", "Ccedil", "Egrave", "Eacute", "Ecirc", "Euml", "Igrave", "Iacute", "Icirc", "Iuml", "ETH", "Ntilde", "Ograve", "Oacute", "Ocirc", "Otilde", "Ouml", "times", "Oslash", "Ugrave", "Uacute", "Ucirc", "Uuml", "Yacute", "THORN", "szlig",
        "agrave", "aacute", "acirc", "atilde", "auml", "aring", "aelig", "ccedil", "egrave", "eacute", "ecirc", "euml", "igrave", "iacute", "icirc", "iuml", "eth", "ntilde", "ograve", "oacute", "ocirc", "otilde", "ouml", "divide", "oslash", "ugrave", "uacute", "ucirc", "uuml", "yacute", "thorn", "yuml"];
    L.iter().position(|x| *x == n).and_then(|i| char::from_u32(160 + i as u32))
}

fn attr<'a>(s: &'a str, key: &str) -> &'a str {
    match s.find(key) { Some(i) => { let r = &s[i + key.len()..]; &r[..r.find('"').unwrap_or(r.len())] } None => "" }
}

/// Đọc các thẻ truyện trong HTML trang chủ (mỗi thẻ có data-card="<mã>" title="<tên>" và data-original="<bìa>").
fn parse_cards(host: &str, t: &str) -> Vec<Item> {
    let key = "data-card=\"";
    let mut starts: Vec<usize> = t.match_indices(key).map(|(i, _)| i).collect();
    starts.push(t.len());
    let mut out: Vec<Item> = vec![];
    for w in starts.windows(2) {
        let seg = &t[w[0]..w[1]];
        let id = attr(seg, key).trim().to_string();
        if id.is_empty() || out.iter().any(|x| x.id == id) { continue; }
        let title = unesc(attr(seg, "title=\""));
        let cover = abs(host, &unesc(attr(seg, "data-original=\"")));
        let num = match seg.find("/chuong-") { Some(i) => { let r = &seg[i + 8..]; unesc(&r[..r.find(|c: char| c == '\'' || c == '"' || c == '/' || c == '<').unwrap_or(r.len())]) } None => String::new() };
        out.push(Item { id, title: if title.is_empty() { "(không tên)".to_string() } else { title }, cover, chap: chap_text(&num), vw: view_html(seg), ..Default::default() });
    }
    out
}

/// v0.6.9: tìm truyện theo tên (trang 0; /api/v2/search như cm_gtt.py của app cũ).
pub fn search(q: &str) -> Result<Page, String> {
    if super::src::cur() == super::src::Src::Hvn { return super::hvn::search(q); }
    let enc: String = q.trim().bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{:02X}", b) }).collect();
    let (h, t) = get(&format!("/api/v2/search?p=0&searchValue={enc}"))?;
    parse_filter(&h, &t)
}

/// v0.6.18: Theo dõi của tài khoản website, trang `p` (value=follow, cần đăng nhập; như cm_gtt.py `follows`).
pub fn follows_page(p: u32) -> Result<Page, String> {
    let (h, t) = get(&format!("/api/v2/home/filter?p={p}&value=follow&extraData="))?;
    parse_filter(&h, &t)
}

/// v0.7.20: bộ lọc `history` của website (app cũ cm_lib_web.py `pull(mod, "history")`): truyện đã đọc của tài khoản, kèm chương đã đọc nếu server trả.
pub fn history_page(p: u32) -> Result<Page, String> {
    if super::src::cur() == super::src::Src::Hvn { return Ok(Page { items: vec![], more: false }); }
    let (h, t) = get(&format!("/api/v2/home/filter?p={p}&value=history&extraData="))?;
    parse_filter(&h, &t)
}

/// v0.6.20: website báo cần đăng nhập / phiên hết hạn (trả 200 kèm status=false).
fn need_web(t: &str) -> bool { t.contains("hết hạn") || t.contains("cần đăng nhập") }

fn check_status(t: &str) -> Result<String, String> {
    if let Ok(j) = serde_json::from_str::<Value>(t) {
        if j.get("status").map_or(false, |s| !truthy(s)) {
            return Err(j.get("messages").and_then(|m| m.get(0)).and_then(Value::as_str).unwrap_or("Website từ chối").to_string());
        }
    }
    Ok(t.to_string()) // v0.7.3: trả đủ nội dung (trước cắt 200 ký tự làm hỏng JSON loadAll)
}

/// v0.6.18: POST dạng form tới website (như cm_gtt.py `_req(post=...)`). v0.6.20: có mã đăng nhập dán sẵn thì gửi thẳng; không có / lỗi thì gửi trong khung website nhúng (đã đăng nhập sẵn như app cũ). Website báo status=false thì trả lỗi.
pub fn post_form(path: &str, form: &[(&str, &str)]) -> Result<String, String> {
    let enc = |s: &str| -> String { s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{:02X}", b) }).collect() };
    let body = form.iter().map(|(k, v)| format!("{}={}", enc(k), enc(v))).collect::<Vec<_>>().join("&");
    let h = host();
    if has_auth() {
        let r = dress2(client().post(format!("{h}{path}")), true, true)
            .header("Accept", "application/json, text/plain, */*").header("Accept-Language", "vi,en;q=0.8")
            .header("Content-Type", "application/x-www-form-urlencoded; charset=UTF-8").header("X-Requested-With", "XMLHttpRequest")
            .header("Origin", h.clone()).header("Referer", format!("{h}/"))
            .body(body.clone()).send();
        if let Ok(r) = r {
            merge_cookies(r.headers());
            let ok = r.status().is_success();
            let t = r.text().unwrap_or_default();
            if ok && !need_web(&t) { return check_status(&t); }
        }
    }
    let t = crate::platform::webfetch::post(&h, path, &body)?;
    if need_web(&t) { return Err("Bạn cần đăng nhập website (bấm Đăng nhập website ở trang Theo dõi)".to_string()); }
    check_status(&t)
}

/// v0.7.2: địa chỉ ảnh các trang của một chương (cm_gtt.py pages: POST /api/chapter/loadAll). Chương cần đăng nhập / khóa thì báo lỗi rõ.
pub fn pages(slug: &str, comic_id: &str, num: &str) -> Result<Vec<String>, String> {
    if let Some(v) = super::pf::pages_get(slug, num) { return Ok(v); } // v0.8.5: đã tải sẵn khi mở trang truyện
    let r = pages_net(slug, comic_id, num);
    if let Ok(v) = &r { super::pf::pages_put(slug, num, v); }
    r
}

pub(super) fn pages_net(slug: &str, comic_id: &str, num: &str) -> Result<Vec<String>, String> {
    if super::src::is_hv(slug) { return super::hvn::pages(slug, num); }
    let t = post_form("/api/chapter/loadAll", &[("comicId", comic_id), ("chapterNumber", num), ("nameEn", slug)])?;
    let j: Value = serde_json::from_str(&t).map_err(|_| "Website trả dữ liệu lạ, thử lại sau".to_string())?;
    let r = j.get("result").cloned().unwrap_or(Value::Null);
    if r.get("state") == Some(&Value::Bool(false)) { return Err(r.get("message").map(vstr).filter(|m| !m.is_empty()).unwrap_or_else(|| "Website không trả ảnh chương".to_string())); }
    match r.get("codeState").map(vstr).as_deref() {
        Some("01") => return Err("Chương này cần đăng nhập: bấm Đăng nhập website ở trang Theo dõi".to_string()),
        Some("02") => return Err("Chương này cần tài khoản cấp 2+ trên website".to_string()),
        Some("03") => return Err(r.get("message").map(vstr).unwrap_or_else(|| "Chương bị khóa".to_string())),
        _ => {}
    }
    let h = host();
    let v: Vec<String> = r.get("data").and_then(Value::as_array).map(|a| a.iter().map(vstr).filter(|u| !u.is_empty()).map(|u| abs(&h, &u.replace("/c/code", "/c/web"))).collect()).unwrap_or_default();
    if v.is_empty() { Err("Chương chưa có ảnh".to_string()) } else { Ok(v) }
}

/// v0.7.2: tải một ảnh trang (gắn Referer của website như cm_gtt.py img), tối đa 12 MB.
pub fn page_bytes(url: &str) -> Result<Vec<u8>, String> {
    if let Some(b) = super::pf::img_take(url) { return Ok(b); } // v0.8.5: ảnh đầu chương đã tải sẵn
    page_bytes_net(url)
}

pub(super) fn page_bytes_net(url: &str) -> Result<Vec<u8>, String> {
    if !url.starts_with("https://") { return Err("Địa chỉ ảnh không hợp lệ".to_string()); }
    if super::hvn::is_img(url) { return super::hvn::page_bytes(url); }
    // v0.7.16: thử lần lượt Referer của các tên miền website (máy chủ ảnh có thể chỉ nhận một tên miền), như app cũ dùng tên miền chạy được; ghi rõ lỗi cuối.
    let mut last = String::new();
    for h in hosts().into_iter().take(4) {
        let r = match client().get(url).header("Referer", format!("{h}/")).header("Accept", "image/avif,image/webp,image/*,*/*;q=0.8").timeout(Duration::from_secs(25)).send() { Ok(r) => r, Err(e) => { last = format!("{}: {e}", short_host(&h)); continue; } };
        if !r.status().is_success() { last = format!("{}: HTTP {}", short_host(&h), r.status().as_u16()); continue; }
        let ct = r.headers().get("content-type").and_then(|v| v.to_str().ok()).unwrap_or("").to_lowercase();
        let b = match r.bytes() { Ok(b) => b, Err(e) => { last = format!("{}: {e}", short_host(&h)); continue; } };
        if b.len() > 12_000_000 { return Err("Ảnh quá lớn".to_string()); }
        if !ct.starts_with("image/") && ct.contains("text") { last = format!("{}: không phải ảnh ({ct})", short_host(&h)); continue; }
        return Ok(b.to_vec());
    }
    Err(last)
}

/// v0.7.2: báo website đã đọc chương (cm_gtt.py track: POST /api/user/tracking) để lịch sử đọc đồng bộ. Lỗi bỏ qua (chạy nền).
pub fn track(slug: &str, num: &str) -> Result<String, String> {
    if super::src::is_hv(slug) { return Ok("hv: chỉ lưu trong máy (chưa biết địa chỉ báo đã đọc của HentaiVnx)".to_string()); }
    let sl: String = slug.to_lowercase().chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').collect();
    let _ = get(&format!("/truyen/{sl}")); // v0.7.15: như app cũ `track` gọi `_raw(mid)` trước (mở trang truyện qua đúng phiên đăng nhập) rồi mới báo; lỗi bước này để POST tự báo
    post_form("/api/user/tracking", &[("width", "1904"), ("name", &format!("false|{slug}")), ("number", num), ("direct", "false")])
}

/// "Cập nhật gần đây" trang `p` (0, 1, 2...). Trang 0 lỗi API thì đọc HTML trang chủ.
pub fn recent(p: u32) -> Result<Page, String> {
    let r = recent_net(p);
    super::prog::LIST.step(); // v0.8.5: bước 2/2 của trang này (xong); bước 1/2 = mạng đã trả lời
    r
}

fn recent_net(p: u32) -> Result<Page, String> {
    if super::src::cur() == super::src::Src::Hvn { return super::hvn::recent(p); }
    let api = get(&format!("/api/v2/home/filter?p={p}&value=all&extraData=")).map(|r| { super::prog::LIST.step(); r }).and_then(|(h, t)| parse_filter(&h, &t));
    match api {
        Ok(pg) if !pg.items.is_empty() => Ok(pg),
        other => {
            if p > 0 { return other; }
            let (h, t) = get("/")?;
            let items = parse_cards(&h, &t);
            if items.is_empty() {
                return Err(match other { Err(e) => e, Ok(_) => "Không đọc được danh sách cập nhật ở trang chủ (có thể bị chặn hoặc đổi giao diện website)".to_string() });
            }
            Ok(Page { items, more: true })
        }
    }
}

/// v0.6.1: tải `n` trang liền nhau (p, p+1...) CÙNG LÚC rồi nối theo thứ tự (như app cũ 2.7.7: nạp 3 trang một lượt). Trang đầu lỗi thì báo lỗi; trang sau lỗi / rỗng thì dừng ở đó. Trả (kết quả, số trang đã nối).
pub fn recent_multi(p: u32, n: u32) -> Result<(Page, u32), String> {
    let hs: Vec<_> = (0..n).map(|i| std::thread::spawn(move || std::panic::catch_unwind(|| recent(p + i)).unwrap_or_else(|_| Err("Lỗi bất ngờ khi tải danh sách".to_string())))).collect();
    let mut out: Option<Page> = None;
    let mut np = 0u32;
    for (i, h) in hs.into_iter().enumerate() {
        let r = h.join().unwrap_or_else(|_| Err("Lỗi bất ngờ khi tải danh sách".to_string()));
        let pg = match r { Ok(pg) => pg, Err(e) => { if out.is_none() { return Err(e); } break; } };
        if out.is_none() { out = Some(pg); np = 1; }
        else if let Some(o) = out.as_mut() { if pg.items.is_empty() { break; } o.items.extend(pg.items); o.more = pg.more; np = i as u32 + 1; }
    }
    out.map(|o| (o, np)).ok_or_else(|| "Không tải được danh sách".to_string())
}

// ---------------------------------------------------------------- Trang truyện (cửa sổ truyện, v0.5.3)

/// Một chương (num là số chương như website trả, date đã cắt 10 ký tự, có thể rỗng).
#[derive(Clone, Serialize, Deserialize, Default, Debug, PartialEq)]
pub struct Chap { pub num: String, pub title: String, pub date: String }

/// Thông tin một truyện. `chaps` xếp từ chương nhỏ đến lớn.
#[derive(Clone, Serialize, Deserialize, Default, Debug, PartialEq)]
pub struct Detail { pub id: String, pub title: String, pub cover: String, pub status: String, pub author: String, pub desc: String, pub tags: Vec<String>, pub chaps: Vec<Chap> }

/// Bỏ thẻ HTML, giải mã ký tự đặc biệt, gộp khoảng trắng (cm_gtt.py _txt).
pub fn html_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut inside = false;
    for c in s.chars() {
        match c { '<' => { inside = true; out.push(' '); } '>' if inside => inside = false, _ if !inside => out.push(c), _ => {} }
    }
    let mut t = unesc(&out).replace("&nbsp;", " ");
    while let Some(i) = t.find("&#") { // &#NNN; hoặc &#xHH;
        let Some(e) = t[i..].find(';').filter(|e| *e <= 8) else { break };
        let num = &t[i + 2..i + e];
        let ch = if let Some(h) = num.strip_prefix('x') { u32::from_str_radix(h, 16).ok() } else { num.parse::<u32>().ok() }.and_then(char::from_u32);
        t.replace_range(i..i + e + 1, &ch.map(|c| c.to_string()).unwrap_or_default());
    }
    crate::core::nfc::nfc_vi(&t.split_whitespace().collect::<Vec<_>>().join(" "))
}

fn comic_id(t: &str) -> Option<String> {
    let i = t.find("const comic = {")? + "const comic = {".len();
    let r = t[i..].trim_start().strip_prefix("id:")?.trim_start();
    let r = r.strip_prefix(|c: char| c == '"' || c == '\'' || c == '`')?;
    let d: String = r.chars().take_while(|c| c.is_ascii_digit()).collect();
    if d.is_empty() { None } else { Some(d) }
}

/// Chữ trong <span> đứng ngay sau nhãn (ví dụ "Trạng thái:").
fn span_after(t: &str, key: &str) -> String {
    for (i, _) in t.match_indices(key) {
        let r = t[i + key.len()..].trim_start();
        if !r.starts_with("<span") { continue; }
        let Some(g) = r.find('>') else { continue };
        let r = &r[g + 1..];
        return html_text(&r[..r.find("</span>").unwrap_or(r.len())]);
    }
    String::new()
}

fn desc_of(t: &str) -> String {
    for (i, _) in t.match_indices("<div class=\"v-card-text") {
        let r = &t[i + "<div class=\"".len()..];
        let Some(q) = r.find('"') else { continue };
        if !r[..q].contains("text-secondary") || !r[q..].starts_with("\">") { continue; }
        let r = &r[q + 2..];
        return html_text(&r[..r.find("</div>").unwrap_or(r.len())]).replace("**", "").chars().take(900).collect();
    }
    String::new()
}

fn tags_of(t: &str) -> Vec<String> {
    let key = "href=\"/danh-sach?category=";
    let mut starts: Vec<usize> = t.match_indices(key).map(|(i, _)| i).collect();
    starts.push(t.len());
    let mut out = vec![];
    for w in starts.windows(2) {
        let seg = &t[w[0]..w[1]];
        let Some(i) = seg.find("<span>") else { continue };
        let r = &seg[i + 6..];
        let v = html_text(&r[..r.find('<').unwrap_or(r.len())]);
        if !v.is_empty() { out.push(v); }
        if out.len() >= 12 { break; }
    }
    out
}

fn num_key(c: &Chap) -> (u8, f64) { match c.num.parse::<f64>() { Ok(f) => (0, f), Err(_) => (1, 0.0) } }

fn sort_chaps(v: &mut Vec<Chap>) {
    v.sort_by(|a, b| { let (x, y) = (num_key(a), num_key(b)); x.0.cmp(&y.0).then(x.1.partial_cmp(&y.1).unwrap_or(std::cmp::Ordering::Equal)) });
}

/// Trang truyện + danh sách chương (cm_gtt.py _raw / _info / chapters). `slug` là mã truyện (nameEn).
pub fn detail(slug: &str) -> Result<Detail, String> { detail_with(slug, &|_| {}) }

/// Như `detail`, nhưng gọi `on_head` ngay khi trang truyện đầu tiên về (tên, bìa, tác giả, giới thiệu, thể loại), không chờ danh sách chương (v0.8.5: thấy thông tin sớm).
pub fn detail_with(slug: &str, on_head: &dyn Fn(Detail)) -> Result<Detail, String> {
    if super::src::is_hv(slug) { return super::hvn::detail(slug); }
    let slug: String = slug.to_lowercase().chars().filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '-').collect();
    if slug.is_empty() { return Err("Thiếu mã truyện".to_string()); }
    let (h, t) = get(&format!("/truyen/{slug}"))?;
    let id = comic_id(&t).ok_or("Không đọc được trang truyện (có thể bị chặn hoặc đổi giao diện website)")?;
    let title = { let a = attr(&t, "itemprop=\"name\" content=\""); if a.is_empty() { slug.clone() } else { crate::core::nfc::nfc_vi(&unesc(a)) } };
    let cover = { let a = attr(&t, "property=\"og:image\" content=\""); if a.is_empty() { String::new() } else { abs(&h, &unesc(a)) } };
    let lkey = format!("href=\"/truyen/{slug}/chuong-");
    let mut links: Vec<String> = vec![];
    for (i, _) in t.match_indices(&lkey) {
        let r = &t[i + lkey.len()..];
        let n = r[..r.find(|c: char| c == '"' || c == '/').unwrap_or(r.len())].to_string();
        if !n.is_empty() && !links.contains(&n) { links.push(n); }
    }
    let au = html_text(&span_after(&t, "Tác giả:"));
    let author = if au.to_lowercase() == "updating" || au.to_lowercase() == "đang cập nhật" { String::new() } else { au };
    let mut chaps: Vec<Chap> = vec![];
    { // phần đầu: chương tạm lấy từ các liên kết trong trang
        let mut hc: Vec<Chap> = links.iter().map(|n| Chap { num: n.clone(), ..Default::default() }).collect();
        sort_chaps(&mut hc);
        on_head(Detail { id: id.clone(), title: title.clone(), cover: cover.clone(), status: span_after(&t, "Trạng thái:"), author: author.clone(), desc: desc_of(&t), tags: tags_of(&t), chaps: hc });
        super::prog::DET.step();
    }
    let api = get(&format!("/api/comic/{id}/chapter?offset=0&limit=-1")).and_then(|(_, b)| serde_json::from_str::<Value>(&b).map_err(|e| e.to_string()));
    if let Ok(j) = api {
        for c in j.get("result").and_then(|r| r.get("chapters")).and_then(Value::as_array).map(|a| a.as_slice()).unwrap_or(&[]) {
            if c.get("display") == Some(&Value::Bool(false)) { continue; }
            let num = c.get("numberChapter").map(vstr).unwrap_or_default();
            if num.is_empty() { continue; }
            let nm = c.get("name").map(vstr).unwrap_or_default();
            let date = ["updatedAt", "createdAt", "date"].iter().filter_map(|k| c.get(*k).filter(|v| truthy(v)).map(vstr)).next().unwrap_or_default();
            chaps.push(Chap { num, title: if nm == "N/A" { String::new() } else { nm }, date: date.chars().take(10).collect() });
        }
    }
    if chaps.is_empty() { chaps = links.iter().map(|n| Chap { num: n.clone(), ..Default::default() }).collect(); }
    sort_chaps(&mut chaps);
    Ok(Detail { id, title, cover, status: span_after(&t, "Trạng thái:"), author, desc: desc_of(&t), tags: tags_of(&t), chaps })
}
