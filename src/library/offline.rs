//! Thuộc: Thư viện nhạc Google Drive (chỉ Android). Làm: chép nhạc từ Drive về bộ nhớ điện thoại chạy nền (tiếp tục được nếu bị ngắt), mỗi lần quét Drive thì đồng bộ (bài mới tải thêm, bài bị xóa trên Drive xóa khỏi máy, bài đổi file tải lại), cho biết bài nào đã có trong máy và dòng trạng thái. Không làm: liệt kê Drive / tải từng đoạn (gdrive.rs), phát (audio/), giao diện.
//! File lưu ở `<data>/offline/<id>~<dung lượng>~<ngày sửa>.<đuôi>`; đang tải dở là đuôi `.part`.
use super::gdrive::Item;
use std::{collections::HashMap, fs, io::Write, path::PathBuf, sync::{atomic::{AtomicBool, AtomicU64, Ordering::Relaxed}, Mutex, OnceLock}, time::Duration};

const CHUNK: u64 = 2 * 1024 * 1024;
const PAR: u64 = 6; // v1.2.10: 10 luồng hay bị "error sending request", giảm về 6; // v1.2.5: 10 đoạn song song (v1.2.4: 6) (Drive giới hạn tốc độ mỗi kết nối, nhiều kết nối thì nhanh hơn nhiều)
static RUNNING: AtomicBool = AtomicBool::new(false);
static TOTAL: AtomicU64 = AtomicU64::new(0);   // số bài cần có trong máy
static DONE: AtomicU64 = AtomicU64::new(0);    // số bài đã có trong máy
static B_TOTAL: AtomicU64 = AtomicU64::new(0); // byte cần có
static B_DONE: AtomicU64 = AtomicU64::new(0);  // byte đã có
static T0: Mutex<Option<std::time::Instant>> = Mutex::new(None); // v1.2.5: mốc đo tốc độ thật (tổng các luồng)
static B0: AtomicU64 = AtomicU64::new(0);
static ERR: Mutex<String> = Mutex::new(String::new());
static MAP: OnceLock<Mutex<HashMap<String, PathBuf>>> = OnceLock::new();

fn dir() -> PathBuf { crate::core::paths::data_dir().join("offline") }
fn set_err(s: &str) { if let Ok(mut g) = ERR.lock() { *g = s.to_string(); } }
fn map() -> &'static Mutex<HashMap<String, PathBuf>> {
    MAP.get_or_init(|| {
        let mut m = HashMap::new();
        if let Ok(rd) = fs::read_dir(dir()) {
            for e in rd.flatten() {
                let p = e.path();
                if p.extension().map_or(true, |x| x == "part") { continue; }
                if let Some(id) = p.file_stem().and_then(|s| s.to_str()).and_then(|s| s.split('~').next()) { m.insert(id.to_string(), p.clone()); }
            }
        }
        Mutex::new(m)
    })
}

/// File đã chép về máy của bài Drive `id` (None nếu chưa có).
pub fn local(id: &str) -> Option<PathBuf> {
    if !cfg!(target_os = "android") { return None; }
    map().lock().ok()?.get(id).cloned().filter(|p| p.exists())
}

/// Đang chép nhạc về máy (để giao diện cập nhật dòng trạng thái).
pub fn active() -> bool { RUNNING.load(Relaxed) }
/// v1.2.8: (đã lưu, cần lưu) số bài, cho bảng tiến độ trên màn hình khóa.
pub fn counts() -> (u64, u64) { (DONE.load(Relaxed), TOTAL.load(Relaxed)) }
/// v1.2.9: (byte đã có, byte cần có).
pub fn bytes() -> (u64, u64) { (B_DONE.load(Relaxed), B_TOTAL.load(Relaxed)) }

/// Dòng trạng thái cho danh sách Bài hát (rỗng khi không dùng Drive / chưa có gì).
pub fn status() -> String {
    let (t, d) = (TOTAL.load(Relaxed), DONE.load(Relaxed));
    if t == 0 { return String::new(); }
    let gb = |b: u64| b as f64 / 1e9;
    let e = ERR.lock().map(|g| g.clone()).unwrap_or_default();
    if !e.is_empty() { return format!("Lưu về máy: {d}/{t} bài ({:.1}/{:.1} GB). {e}", gb(B_DONE.load(Relaxed)), gb(B_TOTAL.load(Relaxed))); }
    if d >= t { return format!("Đã lưu đủ {t} bài về máy ({:.1} GB), nghe không cần mạng", gb(B_DONE.load(Relaxed))); }
    let sp = T0.lock().ok().and_then(|g| *g).map(|t0| { let s = t0.elapsed().as_secs_f64().max(1.0); (B_DONE.load(Relaxed).saturating_sub(B0.load(Relaxed))) as f64 / 1e6 / s }).unwrap_or(0.0);
    format!("Đang lưu nhạc về máy: {d}/{t} bài ({:.1}/{:.1} GB), tốc độ thật {:.2} MB/giây", gb(B_DONE.load(Relaxed)), gb(B_TOTAL.load(Relaxed)), sp)
}

/// v1.2.2: mở app bằng danh sách đã lưu (không quét lại Drive) vẫn phải lưu nhạc về máy: dựng danh sách từ các bài `gd://`.
pub fn sync_tracks(ts: &[super::scan::Track]) {
    let items: Vec<Item> = ts.iter().filter_map(|t| {
        let (id, name) = t.path.to_str()?.strip_prefix("gd://")?.split_once('/')?;
        Some(Item { id: id.to_string(), name: name.to_string(), size: t.size, mtime: t.added, album: String::new() })
    }).collect();
    sync(&items);
}

fn ext_of(name: &str) -> String { name.rsplit('.').next().unwrap_or("mp3").to_lowercase() }
fn fname(it: &Item) -> String { format!("{}~{}~{}.{}", it.id, it.size, it.mtime, ext_of(&it.name)) }

/// Gọi sau mỗi lần liệt kê Drive thành công. Chạy nền, mỗi lúc chỉ một luồng. Chỉ Android.
pub fn sync(items: &[Item]) {
    if !cfg!(target_os = "android") || items.is_empty() || RUNNING.swap(true, Relaxed) { return; }
    let want: Vec<(String, String, u64)> = items.iter().filter(|i| i.size > 0).map(|i| (i.id.clone(), fname(i), i.size)).collect();
    std::thread::spawn(move || { run(want); RUNNING.store(false, Relaxed); });
}

fn run(want: Vec<(String, String, u64)>) {
    crate::platform::shell::low_priority();
    let d = dir();
    if fs::create_dir_all(&d).is_err() { set_err("Không tạo được thư mục lưu nhạc."); return; }
    set_err("");
    let names: std::collections::HashSet<&str> = want.iter().map(|w| w.1.as_str()).collect();
    // Xóa bài đã bị xóa / đã đổi file trên Drive (và file tải dở không còn cần).
    if let Ok(rd) = fs::read_dir(&d) {
        for e in rd.flatten() {
            let p = e.path();
            let n = p.file_name().and_then(|s| s.to_str()).unwrap_or("").to_string();
            let base = n.strip_suffix(".part").unwrap_or(&n);
            if !names.contains(base) { let _ = fs::remove_file(&p); if let Some(id) = n.split('~').next() { if let Ok(mut m) = map().lock() { if m.get(id) == Some(&p) { m.remove(id); } } } }
        }
    }
    TOTAL.store(want.len() as u64, Relaxed);
    B_TOTAL.store(want.iter().map(|w| w.2).sum(), Relaxed);
    let (mut done, mut bytes) = (0u64, 0u64);
    for (id, f, size) in &want { if d.join(f).exists() { done += 1; bytes += size; if let Ok(mut m) = map().lock() { m.insert(id.clone(), d.join(f)); } } }
    DONE.store(done, Relaxed); B_DONE.store(bytes, Relaxed);
    B0.store(bytes, Relaxed); if let Ok(mut g) = T0.lock() { *g = Some(std::time::Instant::now()); }
    for pass in 0..3 { // v1.2.9: bài lỗi được thử lại thêm 2 vòng cuối danh sách (mạng chập chờn khi tắt màn hình)
    if pass > 0 { std::thread::sleep(Duration::from_secs(60)); }
    for (id, f, size) in &want {
        let fin = d.join(f);
        if fin.exists() { continue; }
        let part = d.join(format!("{f}.part"));
        let mut ok = false;
        for k in 0..8u64 { // v1.2.9: 8 lần, chờ tăng dần 10 giây -> 2 phút
            match download(id, &part, *size) { Ok(()) => { ok = true; break } Err(m) => { set_err(&m); if m.contains("đầy") { return; } std::thread::sleep(Duration::from_secs((10 * (k + 1)).min(120))); } }
        }
        if !ok { continue; } // bài này lỗi: bỏ qua, vẫn nghe trực tuyến; lần mở app sau thử lại
        if fs::rename(&part, &fin).is_err() { continue; }
        set_err("");
        if let Ok(mut m) = map().lock() { m.insert(id.clone(), fin); }
        DONE.fetch_add(1, Relaxed);
    }
    }
}

/// Tải file về `part` từng đoạn 1 MB, tiếp tục từ chỗ đã có. Tạm nghỉ khi app đang nghe nhạc trực tuyến để không giành mạng.
fn download(id: &str, part: &PathBuf, size: u64) -> Result<(), String> {
    let mut have = fs::metadata(part).map(|m| m.len()).unwrap_or(0);
    if have > size { let _ = fs::remove_file(part); have = 0; }
    let mut f = fs::OpenOptions::new().create(true).append(true).open(part).map_err(|e| format!("Không ghi được file: {e}"))?;
    while have < size {
        while super::gdrive::idle_secs() < 8 { std::thread::sleep(Duration::from_secs(2)); } // đang nghe trực tuyến: nhường mạng
        let mut jobs: Vec<(u64, u64)> = Vec::new();
        let mut off = have;
        while (jobs.len() as u64) < PAR && off < size { let n = CHUNK.min(size - off); jobs.push((off, n)); off += n; }
        let res: Vec<Option<Vec<u8>>> = std::thread::scope(|sc| {
            let hs: Vec<_> = jobs.iter().map(|&(o, n)| sc.spawn(move || super::gdrive::fetch_range(id, o, n))).collect();
            hs.into_iter().map(|h| h.join().ok().flatten()).collect()
        });
        for (&(_, n), r) in jobs.iter().zip(res) { // ghi theo thứ tự; đoạn nào lỗi thì dừng ở đó, lần thử sau tiếp tục từ chỗ đã ghi
            let mut r = r.filter(|b| b.len() as u64 == n);
            for k in 0..5u64 { // v1.2.9: đoạn lỗi tải lại riêng từng đoạn (không bỏ cả lượt 10 đoạn)
                if r.is_some() { break; }
                std::thread::sleep(Duration::from_secs(2 + 3 * k));
                r = super::gdrive::fetch_range(id, have, n).filter(|b| b.len() as u64 == n);
            }
            let Some(b) = r else { return Err(format!("Tải lỗi, sẽ thử lại. {}", super::gdrive::last_err())) };
            f.write_all(&b).map_err(|e| if e.raw_os_error() == Some(28) { "Bộ nhớ điện thoại đầy, dừng lưu nhạc.".to_string() } else { format!("Không ghi được file: {e}") })?;
            have += n;
            B_DONE.fetch_add(n, Relaxed);
        }
    }
    f.flush().map_err(|e| e.to_string())?;
    Ok(())
}
