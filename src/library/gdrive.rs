//! Thuộc: Thư viện nhạc (Google Drive). Làm: liệt kê thư mục Drive chia sẻ công khai (Drive API v3 + khóa API), mở bài nhạc như một nguồn đọc-tua-được qua HTTP Range (nghe trực tuyến, không lưu file về máy). Không làm: đọc tag (scan.rs), giải mã / phát (audio/), giao diện.
//! Đường dẫn bài Drive trong Track.path có dạng `gd://<fileId>/<tên file>`; thư viện Drive có "thư mục nhạc" dạng `gd:<folderId>`.
use std::{io::{self, Read, Seek, SeekFrom}, path::Path, sync::{Mutex, OnceLock}, thread::JoinHandle, time::Duration};
use reqwest::blocking::Client;
use symphonia::core::io::MediaSource;

const EXTS: [&str; 6] = ["mp3", "flac", "m4a", "aac", "wav", "ogg"];
const B_KEY: Option<&str> = option_env!("JUSTK_DRIVE_KEY");       // GitHub Secret DRIVE_KEY (dựng APK)
const B_DIR: Option<&str> = option_env!("JUSTK_DRIVE_FOLDER");    // GitHub Variable DRIVE_FOLDER (dựng APK)

static KEY: Mutex<String> = Mutex::new(String::new());
static ERR: Mutex<String> = Mutex::new(String::new());
static CLI: OnceLock<Client> = OnceLock::new();

fn cli() -> Client { CLI.get_or_init(|| Client::builder().timeout(Duration::from_secs(30)).build().unwrap_or_else(|_| Client::new())).clone() }
/// v0.8.61: lý do Thư viện trống, dạng câu dễ hiểu (rỗng nếu Drive ổn / không dùng Drive).
pub fn status() -> String {
    let e = last_err();
    if !e.is_empty() { return format!("Không tải được nhạc từ Google Drive. {e}"); }
    if cfg!(target_os = "android") && key().is_empty() && B_KEY.unwrap_or("").trim().is_empty() { return "App chưa có khóa Google Drive (bản APK dựng thiếu Secret DRIVE_KEY / Variable DRIVE_FOLDER trên GitHub).".to_string(); }
    String::new()
}
pub fn last_err() -> String { ERR.lock().map(|g| g.clone()).unwrap_or_default() }
fn set_err(s: &str) { if let Ok(mut g) = ERR.lock() { *g = s.to_string(); } }
fn key() -> String { KEY.lock().map(|g| g.clone()).unwrap_or_default() }

/// Nhận liên kết thư mục hoặc mã thư mục, trả về mã thư mục (rỗng nếu không có).
pub fn folder_id(s: &str) -> String {
    let s = s.trim();
    let rest = if let Some(i) = s.find("/folders/") { &s[i + 9..] } else if let Some(i) = s.find("id=") { &s[i + 3..] } else { s };
    rest.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_').collect()
}

/// "Thư mục nhạc" của thư viện: `gd:<mã>` khi đã có thư mục + khóa Drive (ô Cài đặt hoặc biến lúc dựng APK), ngược lại là thư mục nhạc trên máy. Cũng nhớ khóa cho lúc phát.
pub fn lib_dir(folder: &str, key_in: &str, music: &str) -> String {
    let k = if key_in.trim().is_empty() { B_KEY.unwrap_or("").trim().to_string() } else { key_in.trim().to_string() };
    if let Ok(mut g) = KEY.lock() { *g = k.clone(); }
    let id = folder_id(if folder.trim().is_empty() { B_DIR.unwrap_or("") } else { folder });
    if !id.is_empty() && !k.is_empty() { format!("gd:{id}") } else { music.trim().to_string() }
}

pub fn is_gd(p: &Path) -> bool { p.to_str().map_or(false, |s| s.starts_with("gd://")) }
fn file_id(p: &Path) -> Option<String> { let s = p.to_str()?.strip_prefix("gd://")?; let id = s.split('/').next()?; if id.is_empty() { None } else { Some(id.to_string()) } }

pub struct Item { pub id: String, pub name: String, pub size: u64, pub mtime: u64, pub album: String }

/// "2024-05-01T12:34:56.789Z" -> giây từ 1970 (0 nếu không đọc được).
fn parse_time(s: &str) -> u64 {
    let b: Vec<i64> = s.split(|c: char| !c.is_ascii_digit()).filter(|x| !x.is_empty()).take(6).filter_map(|x| x.parse().ok()).collect();
    if b.len() < 6 { return 0; }
    let (y, m, d) = (b[0], b[1], b[2]);
    let y2 = if m <= 2 { y - 1 } else { y };
    let era = y2.div_euclid(400);
    let yoe = y2 - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146097 + doe - 719468;
    (days * 86400 + b[3] * 3600 + b[4] * 60 + b[5]).max(0) as u64
}

/// Liệt kê toàn bộ file nhạc trong thư mục (kể cả thư mục con). Gọi từ luồng nền.
pub fn list(folder: &str) -> Result<Vec<Item>, String> {
    let k = key();
    if k.is_empty() { let m = "Chưa có khóa Drive API".to_string(); set_err(&m); return Err(m); }
    let c = cli();
    let mut out = Vec::new();
    let mut stack = vec![(folder.to_string(), String::new())];
    while let Some((fid, album)) = stack.pop() {
        let mut tok = String::new();
        loop {
            let q = format!("'{}' in parents and trashed=false", fid);
            let mut req = c.get("https://www.googleapis.com/drive/v3/files").query(&[("q", q.as_str()), ("fields", "nextPageToken,files(id,name,mimeType,size,modifiedTime)"), ("pageSize", "1000"), ("key", k.as_str())]);
            if !tok.is_empty() { req = req.query(&[("pageToken", tok.as_str())]); }
            let r = req.send().map_err(|e| { let m = format!("Drive: {}", e.without_url()); set_err(&m); m })?;
            let st = r.status();
            let t = r.text().map_err(|e| { let m = format!("Drive: {e}"); set_err(&m); m })?;
            if !st.is_success() { let m = format!("Drive mã {}: {}", st.as_u16(), t.chars().take(160).collect::<String>()); set_err(&m); return Err(m); }
            let v: serde_json::Value = serde_json::from_str(&t).map_err(|e| { let m = format!("Drive: {e}"); set_err(&m); m })?;
            for f in v["files"].as_array().into_iter().flatten() {
                let id = f["id"].as_str().unwrap_or("").to_string();
                let name = f["name"].as_str().unwrap_or("").replace('/', "_");
                if id.is_empty() { continue; }
                if f["mimeType"].as_str() == Some("application/vnd.google-apps.folder") { stack.push((id, name)); continue; }
                let ext = name.rsplit('.').next().unwrap_or("").to_lowercase();
                if !EXTS.contains(&ext.as_str()) { continue; }
                let size = f["size"].as_str().and_then(|s| s.parse().ok()).unwrap_or(0);
                out.push(Item { id, name, size, mtime: parse_time(f["modifiedTime"].as_str().unwrap_or("")), album: album.clone() });
            }
            tok = v["nextPageToken"].as_str().unwrap_or("").to_string();
            if tok.is_empty() { break; }
        }
    }
    set_err("");
    Ok(out)
}

pub fn track_path(it: &Item) -> std::path::PathBuf { std::path::PathBuf::from(format!("gd://{}/{}", it.id, it.name)) }

/// v1.1.4: đọc lý do lỗi từ thân trả lời của Drive ("reason: message"), vd downloadQuotaExceeded, rateLimitExceeded, cannotDownloadFile.
fn why(r: reqwest::blocking::Response) -> (String, bool) {
    let st = r.status().as_u16();
    let body = r.text().unwrap_or_default();
    let v: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
    let reason = v["error"]["errors"][0]["reason"].as_str().unwrap_or("").to_string();
    let mut msg = v["error"]["message"].as_str().unwrap_or("").chars().take(120).collect::<String>();
    if reason.is_empty() && msg.is_empty() { msg = body.chars().map(|c| if c.is_control() { ' ' } else { c }).collect::<String>().trim().chars().take(90).collect(); } // v1.1.14: Drive không nói lý do thì hiện đoạn nội dung nó trả về
    let rate = reason.to_lowercase().contains("ratelimit") || st == 429;
    (format!("Drive mã {st}: {} {}", if reason.is_empty() { "(không rõ lý do)" } else { &reason }, msg).trim().to_string(), rate)
}

fn urls_of(id: &str, k: &str) -> Vec<String> { vec![format!("https://www.googleapis.com/drive/v3/files/{id}?alt=media&key={k}"), format!("https://drive.usercontent.google.com/download?id={id}&export=download&confirm=t"), format!("https://drive.google.com/uc?export=download&confirm=t&id={id}")] }
/// v1.2.1: tải một đoạn [start, start+n) của file Drive để chép về máy (offline.rs).
/// v1.2.14: tải LIỀN MỘT MẠCH từ byte `start` tới hết file (một kết nối, như trình duyệt tải trực tiếp từ Drive), ghi dần vào `w`, mỗi khối gọi `got(n)`. Trả số byte đã ghi; đứt giữa chừng thì trả lỗi kèm số đã ghi để lần sau tải tiếp.
pub fn stream_to(id: &str, start: u64, size: u64, w: &mut dyn std::io::Write, got: &mut dyn FnMut(u64)) -> Result<u64, String> {
    use std::sync::atomic::Ordering::Relaxed;
    let urls = urls_of(id, &key());
    let from = GOOD.load(Relaxed);
    let c = Client::builder().connect_timeout(Duration::from_secs(20)).timeout(Duration::from_secs(120 + (size - start.min(size)) / 40_000)).build().map_err(|e| e.to_string())?;
    let mut last = String::from("Drive: không tải được.");
    for off in 0..urls.len() {
        let ui = (from + off) % urls.len();
        let r = match c.get(&urls[ui]).header("Range", format!("bytes={start}-")).header("Accept-Encoding", "identity").send() { Ok(r) => r, Err(e) => { last = format!("Drive: {}", e.without_url()); continue; } };
        let st = r.status().as_u16();
        if !(st == 206 || (st == 200 && start == 0)) { last = why(r).0; continue; }
        let mut r = r;
        let mut buf = vec![0u8; 256 * 1024];
        let mut done = 0u64;
        let t0 = std::time::Instant::now();
        loop {
            let n = match r.read(&mut buf) { Ok(0) => break, Ok(n) => n, Err(e) => { set_err(&format!("Drive: {e}")); return if done > 0 { Ok(done) } else { Err(format!("Drive: {e}")) }; } };
            if start == 0 && done == 0 { if let Some(m) = bad_head(&buf[..n]) { last = m; break; } }
            w.write_all(&buf[..n]).map_err(|e| if e.raw_os_error() == Some(28) { "Bộ nhớ điện thoại đầy, dừng lưu nhạc.".to_string() } else { format!("Không ghi được file: {e}") })?;
            done += n as u64; got(n as u64);
        }
        if done > 0 { GOOD.store(ui, Relaxed); REQ.fetch_add(1, Relaxed); BYTES.fetch_add(done, Relaxed); MILLIS.fetch_add(t0.elapsed().as_millis() as u64, Relaxed); return Ok(done); }
    }
    set_err(&last);
    Err(last)
}

/// v1.2.15: bìa NÉT cho trang Đang phát khi bài Drive chưa lưu về máy: tải phần đầu file (thẻ ID3 của MP3 / khối PICTURE của FLAC), không tải cả bài. M4A (bìa ở cuối file) và loại khác trả None.
pub fn head_bytes(p: &Path) -> Option<Vec<u8>> {
    let id = file_id(p)?;
    if super::offline::local(&id).is_some() { return None; }
    let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    let n = match ext.as_str() {
        "mp3" => { let h = fetch_range(&id, 0, 10)?; if h.len() < 10 || &h[0..3] != b"ID3" { return None; } 10 + (((h[6] as u64 & 0x7f) << 21) | ((h[7] as u64 & 0x7f) << 14) | ((h[8] as u64 & 0x7f) << 7) | (h[9] as u64 & 0x7f)) + 8192 }
        "flac" => 3_000_000,
        _ => return None,
    };
    fetch_range(&id, 0, n.min(12_000_000))
}

static PLAYING: Mutex<String> = Mutex::new(String::new());
/// v1.2.14: id bài Drive đang mở nghe trực tuyến (offline.rs tải bài này về máy TRƯỚC các bài khác).
pub fn playing_id() -> String { PLAYING.lock().map(|g| g.clone()).unwrap_or_default() }

pub fn fetch_range(id: &str, start: u64, n: u64) -> Option<Vec<u8>> {
    let urls = urls_of(id, &key());
    let (d, u) = fetch(&cli(), &urls, GOOD.load(std::sync::atomic::Ordering::Relaxed), start, n)?;
    GOOD.store(u, std::sync::atomic::Ordering::Relaxed);
    Some(d)
}
static LAST_STREAM: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// v1.2.1: số giây từ lần nghe trực tuyến tải đoạn nhạc gần nhất (offline.rs nghỉ tải khi < 8 giây).
pub fn idle_secs() -> u64 {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
    now.saturating_sub(LAST_STREAM.load(std::sync::atomic::Ordering::Relaxed)) / 1000
}

static REQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static BYTES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static MILLIS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static GOOD: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0); // đường tải đã dùng được gần nhất (các bài sau bắt đầu từ đường này)
/// v1.1.18: số liệu tải nhạc Drive từ lúc mở app (hiện ở Cài đặt) để biết mạng / Drive chậm hay app chậm; rỗng nếu chưa tải gì.
pub fn stats() -> String {
    use std::sync::atomic::Ordering::Relaxed;
    let (n, b, ms) = (REQ.load(Relaxed), BYTES.load(Relaxed), MILLIS.load(Relaxed));
    if n == 0 { return String::new(); }
    format!("Drive: {n} lượt tải, {:.1} MB, trung bình {:.1} giây/lượt, {:.2} MB/giây mỗi luồng", b as f64 / 1e6, ms as f64 / 1000.0 / n as f64, b as f64 / 1e6 / (ms.max(1) as f64 / 1000.0))
}

fn fetch_one(c: &Client, url: &str, start: u64, n: u64) -> Option<Vec<u8>> {
    let t0 = std::time::Instant::now();
    for i in 0..4u64 {
        match c.get(url).header("Range", format!("bytes={}-{}", start, start + n - 1)).header("Accept-Encoding", "identity").send() {
            Ok(r) => {
                let st = r.status().as_u16();
                if st == 206 || (st == 200 && start == 0) {
                    if let Ok(b) = r.bytes() { let mut v = b.to_vec(); v.truncate(n as usize); if !v.is_empty() { use std::sync::atomic::Ordering::Relaxed; REQ.fetch_add(1, Relaxed); BYTES.fetch_add(v.len() as u64, Relaxed); MILLIS.fetch_add(t0.elapsed().as_millis() as u64, Relaxed); return Some(v); } }
                } else {
                    let (m, rate) = why(r);
                    set_err(&m);
                    if !rate { return None; } // lỗi hạn mức / quyền: thử lại vô ích
                    std::thread::sleep(Duration::from_millis(800 * (i + 1))); // quá nhanh: nghỉ rồi thử lại
                }
            }
            Err(e) => set_err(&format!("Drive: {}", e.without_url())),
        }
    }
    None
}

/// v1.1.14: thử lần lượt các đường tải (API có khóa, rồi đường tải công khai của Drive); bị chặn (403...) thì sang đường kế. Trả (dữ liệu, đường đã dùng được).
fn fetch(c: &Client, urls: &[String], from: usize, start: u64, n: u64) -> Option<(Vec<u8>, usize)> {
    for off in 0..urls.len() {
        let ui = (from + off) % urls.len();
        if let Some(d) = fetch_one(c, &urls[ui], start, n) {
            if start == 0 { if let Some(m) = bad_head(&d) { set_err(&m); continue; } } // trang báo lỗi / cảnh báo thay vì nhạc: thử đường khác
            return Some((d, ui));
        }
    }
    None
}

/// v1.1.3: đầu file có đúng là nhạc không (fLaC, ID3, OggS, RIFF, ftyp, khung MP3 / AAC...). Sai thì trả đoạn chữ Drive gửi về (thường là báo lỗi) để người dùng thấy lý do.
fn bad_head(b: &[u8]) -> Option<String> {
    let h = &b[..b.len().min(12)];
    let ok = h.starts_with(b"fLaC") || h.starts_with(b"ID3") || h.starts_with(b"OggS") || h.starts_with(b"RIFF") || h.starts_with(b"FORM") || h.starts_with(b"wvpk") || h.starts_with(b"MAC ")
        || (h.len() >= 8 && &h[4..8] == b"ftyp") || h.first() == Some(&0xFF);
    if ok { return None; }
    let s: String = String::from_utf8_lossy(&b[..b.len().min(90)]).chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    Some(format!("Drive trả dữ liệu không phải nhạc: {} ({} byte)", s.trim(), b.len()))
}

/// Nguồn đọc + tua được qua HTTP Range: giữ MỘT đoạn trong RAM (256 KB khi quét tag, 1 MB khi phát) và tải trước đoạn kế khi phát.
pub struct HttpRange { cache: Vec<(u64, Vec<u8>)>, tails: Vec<(u64, JoinHandle<Option<(Vec<u8>, usize)>>)>, c: Client, urls: Vec<String>, ui: usize, skip: u64, len: u64, pos: u64, start: u64, buf: Vec<u8>, chunk: u64, pre: bool, ahead: Vec<(u64, JoinHandle<Option<(Vec<u8>, usize)>>)> }

impl HttpRange {
    /// `mp3`: bài MP3 khi PHÁT (không phải quét): bỏ qua thẻ ID3 đầu file (thường chứa bìa vài MB) để bắt đầu phát ngay; `at` = tỉ lệ 0..1 để bắt đầu từ giữa bài (tua nhanh, không phải tải từ đầu). Dung lượng lấy từ danh mục PC nếu có (đỡ một lượt hỏi Drive).
    fn open(id: &str, scan: bool, name: &str, mp3: bool, at: Option<f32>) -> io::Result<Self> {
        let k = key();
        let c = cli();
        let bad = |m: &str| io::Error::new(io::ErrorKind::Other, m.to_string());
        let mut len: u64 = super::musiccat::size_of(name).unwrap_or(0);
        if len == 0 {
            let r = c.get(format!("https://www.googleapis.com/drive/v3/files/{id}")).query(&[("fields", "size"), ("key", k.as_str())]).send().map_err(|e| bad(&format!("Drive: {}", e.without_url())))?;
            if !r.status().is_success() { let (m, _) = why(r); set_err(&m); return Err(bad(&m)); }
            let t = r.text().map_err(|e| bad(&e.to_string()))?;
            let v: serde_json::Value = serde_json::from_str(&t).map_err(|e| bad(&e.to_string()))?;
            len = v["size"].as_str().and_then(|s| s.parse().ok()).unwrap_or(0);
        }
        if len == 0 { return Err(bad("Drive: không biết dung lượng file")); }
        let urls = urls_of(id, &k);
        let mut s = Self { cache: Vec::new(), tails: Vec::new(), c, urls, ui: GOOD.load(std::sync::atomic::Ordering::Relaxed), skip: 0, len, pos: 0, start: 0, buf: Vec::new(), chunk: if scan { 256 * 1024 } else { 512 * 1024 }, pre: !scan, ahead: Vec::new() };
        if !scan && mp3 {
            if let Some((h, ui)) = fetch(&s.c, &s.urls, 0, 0, 10.min(len)) {
                s.ui = ui;
                if h.len() >= 10 && &h[..3] == b"ID3" { s.skip = (10 + ((h[6] as u64 & 0x7f) << 21 | (h[7] as u64 & 0x7f) << 14 | (h[8] as u64 & 0x7f) << 7 | (h[9] as u64 & 0x7f)) + if h[5] & 0x10 != 0 { 10 } else { 0 }).min(len.saturating_sub(1)); }
            }
            if let Some(f) = at { let body = len - s.skip; s.skip += (body as f64 * f.clamp(0.0, 0.97) as f64) as u64; }
            s.len = len - s.skip;
        }
        if !scan && at.is_none() { if let Some(w) = take_warm(id) { s.cache = w; } } // v1.1.20: đoạn đã tải sẵn từ lúc bài trước đang phát
        if !scan && !mp3 && s.cache.is_empty() && len > 2 * s.chunk && { let ln = name.to_lowercase(); ln.ends_with(".m4a") || ln.ends_with(".mp4") || ln.ends_with(".m4b") } {
            // v1.1.18: M4A hay để bảng chỉ mục (moov) ở cuối file: tải song song phần cuối ngay khi mở, khỏi chờ lần lượt
            let last = (len - 1) / s.chunk * s.chunk;
            let mut starts = vec![last];
            if len - last < 300 * 1024 && last >= s.chunk { starts.push(last - s.chunk); }
            for st in starts {
                let (c, u, n, f) = (s.c.clone(), s.urls.clone(), s.chunk.min(len - st), s.ui);
                s.tails.push((st, std::thread::spawn(move || fetch(&c, &u, f, st, n))));
            }
        }
        s.load(0).map_err(|e| bad(&format!("{e} ({})", last_err())))?; // v1.1.3: đoạn đầu dùng luôn cho đọc tag / phát, không tải thêm
        Ok(s)
    }

    fn load(&mut self, at: u64) -> io::Result<()> {
        LOADING.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        LAST_STREAM.store(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64), std::sync::atomic::Ordering::Relaxed);
        let r = self.load_inner(at);
        LOADING.fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
        r
    }

    fn load_inner(&mut self, at: u64) -> io::Result<()> {
        let st = at / self.chunk * self.chunk;
        let want = self.chunk.min(self.len - st);
        let mut got = None;
        if let Some(i) = self.ahead.iter().position(|(s, _)| *s == st) { got = self.ahead.remove(i).1.join().ok().flatten(); }
        if got.is_none() {
            if let Some(i) = self.cache.iter().position(|(s, _)| *s == st) { let (_, d) = self.cache.remove(i); got = Some((d, self.ui)); } // đoạn đã tải (tua lại / nhảy giữa đầu và cuối file / tải sẵn)
            else if let Some(i) = self.tails.iter().position(|(s, _)| *s == st) { got = self.tails.remove(i).1.join().ok().flatten(); }
        }
        let (data, ui) = match got { Some((d, u)) if !d.is_empty() => (d, u), _ => fetch(&self.c, &self.urls, self.ui, st + self.skip, want).ok_or_else(|| io::Error::new(io::ErrorKind::Other, "Drive: không tải được đoạn nhạc"))? };
        self.ui = ui;
        GOOD.store(ui, std::sync::atomic::Ordering::Relaxed);
        if !self.buf.is_empty() { let old = (self.start, std::mem::take(&mut self.buf)); self.cache.push(old); if self.cache.len() > 12 { self.cache.remove(0); } }
        self.start = st;
        self.buf = data;
        if self.pre {
            // v1.1.20: tải trước PREFETCH đoạn kế SONG SONG (Drive giới hạn tốc độ mỗi kết nối, nhiều kết nối thì nhanh hơn nhiều) để phát liền mạch, không khựng
            self.ahead.retain(|(s, _)| *s >= st);
            for k in 1..=PREFETCH {
                let ns = st + k * self.chunk;
                if ns >= self.len { break; }
                if self.ahead.iter().any(|(s, _)| *s == ns) || self.cache.iter().any(|(s, _)| *s == ns) { continue; }
                let (c, u, n, f, sk) = (self.c.clone(), self.urls.clone(), self.chunk.min(self.len - ns), self.ui, self.skip);
                self.ahead.push((ns, std::thread::spawn(move || fetch(&c, &u, f, ns + sk, n))));
            }
        }
        Ok(())
    }

    /// Gom mọi đoạn đã tải (đang tải thì chờ xong) để cất vào kho "tải sẵn".
    fn harvest(mut self) -> Vec<(u64, Vec<u8>)> {
        let mut out = Vec::new();
        for (s, h) in self.ahead.drain(..) { if let Some((d, _)) = h.join().ok().flatten() { out.push((s, d)); } }
        for (s, h) in self.tails.drain(..) { if let Some((d, _)) = h.join().ok().flatten() { out.push((s, d)); } }
        if !self.buf.is_empty() { out.push((self.start, std::mem::take(&mut self.buf))); }
        out.extend(self.cache.drain(..));
        out
    }
}

const PREFETCH: u64 = 5;
static LOADING: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
/// v1.2.0: đang chờ tải một đoạn nhạc (không phải lỗi thiết bị âm thanh): bộ canh âm thanh Android không được coi là hỏng.
pub fn busy() -> bool { LOADING.load(std::sync::atomic::Ordering::Relaxed) > 0 }
static WARM: Mutex<Vec<(String, Vec<(u64, Vec<u8>)>)>> = Mutex::new(Vec::new());
fn take_warm(id: &str) -> Option<Vec<(u64, Vec<u8>)>> {
    let mut w = WARM.lock().ok()?;
    let i = w.iter().position(|(k, v)| k == id && !v.is_empty())?;
    Some(w.remove(i).1)
}
/// v1.1.20: tải sẵn đầu bài kế (vài MB đầu + phần cuối nếu là M4A) khi bài hiện tại đang phát, để chuyển bài gần như tức thì. Không làm gì với file trên máy. Giữ tối đa 2 bài.
pub fn warm(p: &Path) {
    let Some(id) = file_id(p) else { return };
    if super::offline::local(&id).is_some() { return; } // đã có trong máy: không cần tải sẵn
    {
        let Ok(mut w) = WARM.lock() else { return };
        if w.iter().any(|(k, _)| *k == id) { return; }
        w.push((id.clone(), Vec::new()));
        if w.len() > 2 { w.remove(0); }
    }
    let (name, mp3) = (name_of(p), is_mp3(p));
    std::thread::spawn(move || {
        if let Ok(r) = HttpRange::open(&id, false, &name, mp3, None) {
            let ch = r.harvest();
            if let Ok(mut w) = WARM.lock() { if let Some(e) = w.iter_mut().find(|(k, _)| *k == id) { e.1 = ch; } }
        }
    });
}

impl Read for HttpRange {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if self.pos >= self.len || out.is_empty() { return Ok(0); }
        if !(self.pos >= self.start && self.pos < self.start + self.buf.len() as u64) { self.load(self.pos)?; }
        if self.pos < self.start || self.pos >= self.start + self.buf.len() as u64 { return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "Drive: đoạn nhạc bị thiếu")); }
        let off = (self.pos - self.start) as usize;
        let n = out.len().min(self.buf.len() - off);
        out[..n].copy_from_slice(&self.buf[off..off + n]);
        self.pos += n as u64;
        Ok(n)
    }
}

impl Seek for HttpRange {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        let np = match to { SeekFrom::Start(n) => n as i64, SeekFrom::Current(d) => self.pos as i64 + d, SeekFrom::End(d) => self.len as i64 + d };
        if np < 0 { return Err(io::Error::new(io::ErrorKind::InvalidInput, "tua về trước đầu file")); }
        self.pos = (np as u64).min(self.len);
        Ok(self.pos)
    }
}

impl MediaSource for HttpRange {
    fn is_seekable(&self) -> bool { true }
    fn byte_len(&self) -> Option<u64> { Some(self.len) }
}

/// Mở bài nhạc: file trên máy hoặc bài Drive (`gd://`). `scan` = true: đoạn nhỏ, không tải trước (đọc tag / bìa); false: để phát.
pub fn open_media(p: &Path, scan: bool) -> io::Result<Box<dyn MediaSource>> {
    if let Some(id) = file_id(p) {
        if let Some(lp) = super::offline::local(&id) { if let Ok(f) = std::fs::File::open(&lp) { return Ok(Box::new(f) as Box<dyn MediaSource>); } } // v1.2.1: bài đã lưu về máy: phát từ máy
        if !scan { if let Ok(mut g) = PLAYING.lock() { *g = id.clone(); } } // v1.2.14
        return HttpRange::open(&id, scan, &name_of(p), is_mp3(p), None).map(|r| Box::new(r) as Box<dyn MediaSource>); }
    std::fs::File::open(p).map(|f| Box::new(f) as Box<dyn MediaSource>)
}

fn name_of(p: &Path) -> String { p.to_str().and_then(|s| s.strip_prefix("gd://")).and_then(|s| s.split_once('/')).map_or(String::new(), |x| x.1.to_string()) }
fn is_mp3(p: &Path) -> bool { p.extension().and_then(|e| e.to_str()).map_or(false, |e| e.eq_ignore_ascii_case("mp3")) }
/// v1.1.17: bài MP3 trên Drive tua bằng cách mở lại từ vị trí byte ước tính (không giải mã từ đầu, không tải từ đầu).
pub fn fast_seek(p: &Path) -> bool { is_gd(p) && is_mp3(p) && file_id(p).map_or(true, |id| super::offline::local(&id).is_none()) } // bài đã lưu về máy thì tua bình thường
/// Mở bài MP3 Drive bắt đầu từ giây `secs` (ước tính theo tỉ lệ dung lượng; cần biết thời lượng từ danh mục). Lỗi thì người gọi dùng cách cũ.
pub fn open_media_seek(p: &Path, secs: f32) -> io::Result<Box<dyn MediaSource>> {
    let (id, d) = (file_id(p).ok_or_else(|| io::Error::new(io::ErrorKind::Other, "không phải bài Drive"))?, super::musiccat::dur_of(p));
    if d <= 1.0 { return Err(io::Error::new(io::ErrorKind::Other, "chưa biết thời lượng")); }
    HttpRange::open(&id, false, &name_of(p), true, Some(secs / d)).map(|r| Box::new(r) as Box<dyn MediaSource>)
}
