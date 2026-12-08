//! Thuộc: COMIC. Làm: cache đĩa của Khám phá: danh sách trang đầu (recent.json), tên miền chạy được (host.txt), ảnh bìa đã thu nhỏ (covers/<khóa>.jpg, trần 2 GB, xóa file cũ nhất). Không làm: mạng (api.rs), giải mã ảnh (covers.rs).
use super::api::Item;
use crate::core::{defaults, paths};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, path::PathBuf, sync::Mutex, time::{SystemTime, UNIX_EPOCH}};

fn now() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) }

#[derive(Deserialize)]
struct ListIn { ts: u64, items: Vec<Item>, #[serde(default)] next: u32 }
#[derive(Serialize)]
struct ListOut<'a> { ts: u64, items: &'a [Item], next: u32 }

/// v0.6.1: danh sách đã nhớ (nhiều trang, không chỉ trang đầu) + tuổi (giây) + số trang đã nạp. None nếu chưa có.
pub fn load_list() -> Option<(Vec<Item>, u64, u32)> {
    let f: ListIn = serde_json::from_str(&fs::read_to_string(paths::comic_dir().join(format!("recent{}.json", super::src::sfx()))).ok()?).ok()?;
    if f.items.is_empty() { return None; }
    Some((f.items, now().saturating_sub(f.ts), f.next.max(1)))
}

/// Lưu tối đa LIST_KEEP truyện đầu (số trang `next` thu theo tỉ lệ khi cắt bớt).
pub fn save_list(items: &[Item], next: u32) {
    let keep = defaults::COMIC_LIST_KEEP;
    let n = items.len().min(keep);
    let next = if items.len() > keep { ((next as usize * keep / items.len()) as u32).max(1) } else { next.max(1) };
    let d = paths::comic_dir();
    let _ = fs::create_dir_all(&d);
    if let Ok(s) = serde_json::to_string(&ListOut { ts: now(), items: &items[..n], next }) {
        let rf = format!("recent{}.json", super::src::sfx()); let tmp = d.join(format!("{rf}.tmp")); // ghi file tạm rồi đổi tên: mất điện / ghi chồng không làm hỏng danh sách
        if fs::write(&tmp, s).is_ok() { let _ = fs::rename(&tmp, d.join(&rf)); }
    }
}

pub fn host_load() -> Option<String> {
    let s = fs::read_to_string(paths::comic_dir().join("host.txt")).ok()?;
    let s = s.trim().to_string();
    if s.starts_with("https://") { Some(s) } else { None }
}

pub fn host_save(h: &str) {
    let d = paths::comic_dir();
    let _ = fs::create_dir_all(&d);
    let _ = fs::write(d.join("host.txt"), h);
}

pub fn cover_file(key: u64) -> PathBuf { paths::comic_dir().join("covers").join(format!("{key:016x}.jpg")) }

/// Tổng dung lượng bìa vượt trần thì xóa file ghi cũ nhất đến khi còn 90%.
pub fn prune_covers() {
    let max = defaults::COMIC_DISK_MAX;
    let Ok(rd) = fs::read_dir(paths::comic_dir().join("covers")) else { return };
    let mut v: Vec<(SystemTime, PathBuf, u64)> = vec![];
    let mut tot = 0u64;
    for e in rd.flatten() {
        if let Ok(m) = e.metadata() { if m.is_file() { tot += m.len(); v.push((m.modified().unwrap_or(UNIX_EPOCH), e.path(), m.len())); } }
    }
    if tot <= max { return; }
    v.sort_by_key(|x| x.0);
    for (_, p, n) in v {
        if tot <= max / 10 * 9 { break; }
        if fs::remove_file(&p).is_ok() { tot -= n; }
    }
}

// ---- v0.5.3: thông tin truy cập website, trang truyện đã xem, danh sách theo dõi (cục bộ)

pub fn access_load() -> Option<super::api::Access> {
    let a: super::api::Access = serde_json::from_str(&fs::read_to_string(paths::comic_dir().join("access.json")).ok()?).ok()?;
    if a.cookie.is_empty() { None } else { Some(a) }
}

pub fn access_save(a: &super::api::Access) {
    let d = paths::comic_dir();
    let _ = fs::create_dir_all(&d);
    if let Ok(s) = serde_json::to_string(a) { let _ = fs::write(d.join("access.json"), s); }
}

#[derive(Deserialize)]
struct DetIn { ts: u64, d: super::api::Detail }
#[derive(Serialize)]
struct DetOut<'a> { ts: u64, d: &'a super::api::Detail }

fn det_file(slug: &str) -> PathBuf {
    let k: String = slug.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').take(120).collect();
    paths::comic_dir().join("detail").join(format!("{k}.json"))
}

/// Trang truyện đã nhớ + tuổi (giây). Mở lại cửa sổ truyện hiện ngay, quá 10 phút thì hỏi lại ở nền.
pub fn detail_load(slug: &str) -> Option<(super::api::Detail, u64)> {
    if let Some(r) = super::pf::detail_ram(slug) { return Some(r); } // v0.8.5: 100 truyện gần nhất nằm trong RAM, khỏi đọc đĩa
    let f: DetIn = serde_json::from_str(&fs::read_to_string(det_file(slug)).ok()?).ok()?;
    let mut d = f.d; // bản nhớ cũ có thể còn dấu rời (trước v0.5.9): ghép lại khi đọc
    let n = crate::core::nfc::nfc_vi;
    d.title = n(&d.title); d.desc = n(&d.desc);
    for t in d.tags.iter_mut() { *t = n(t); }
    for c in d.chaps.iter_mut() { c.title = n(&c.title); }
    let age = now().saturating_sub(f.ts);
    super::pf::detail_ram_put_aged(slug, &d, age);
    Some((d, age))
}

pub fn detail_save(slug: &str, d: &super::api::Detail) {
    super::pf::detail_ram_put(slug, d);
    let p = det_file(slug);
    if let Some(dir) = p.parent() { let _ = fs::create_dir_all(dir); }
    if let Ok(s) = serde_json::to_string(&DetOut { ts: now(), d }) { let _ = fs::write(p, s); }
}

pub fn follows_load() -> Vec<Item> {
    let v: Vec<Item> = fs::read_to_string(paths::comic_dir().join(format!("follows{}.json", super::src::sfx()))).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    let hv = super::src::cur() == super::src::Src::Hvn;
    v.into_iter().filter(|i| super::src::is_hv(&i.id) == hv).collect() // v0.8.9: mỗi nguồn chỉ giữ truyện của nguồn đó (dọn danh sách bị lẫn)
}

pub fn follows_save(v: &[Item]) {
    let d = paths::comic_dir();
    let _ = fs::create_dir_all(&d);
    let hv = super::src::cur() == super::src::Src::Hvn;
    let v: Vec<&Item> = v.iter().filter(|i| super::src::is_hv(&i.id) == hv).collect();
    if let Ok(s) = serde_json::to_string(&v) { let _ = fs::write(d.join(format!("follows{}.json", super::src::sfx())), s); }
}

// v0.6.8 / v0.8.5: tải sẵn trang truyện khi rê chuột lên thẻ ~0,15 giây (mở truyện hiện ngay). Tối đa 2 truyện cùng lúc, luồng mức thấp, mỗi truyện chỉ thử một lần mỗi phiên; truyện đã nhớ trong 10 phút gần đây thì bỏ qua. Nếu người dùng bấm mở trong lúc đang tải thì cửa sổ truyện CHỜ CHUNG kết quả (pf::detail_get), không tải lần hai.
static PF_BUSY: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static PF_OFF: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false); // v0.8.5: website chặn (403) / hết phiên khi tải sẵn thì thôi tải sẵn trang truyện tới khi mở lại app (không bật trình duyệt nhúng chỉ vì rê chuột)
fn pf_set() -> &'static std::sync::Mutex<std::collections::HashSet<String>> {
    static S: std::sync::OnceLock<std::sync::Mutex<std::collections::HashSet<String>>> = std::sync::OnceLock::new();
    S.get_or_init(|| std::sync::Mutex::new(std::collections::HashSet::new()))
}
pub fn detail_prefetch(slug: &str) {
    use std::sync::atomic::Ordering::SeqCst;
    if slug.is_empty() || PF_BUSY.load(SeqCst) >= 2 || PF_OFF.load(SeqCst) { return; } // v0.8.5: trang truyện là trang công khai nên không cần đăng nhập mới tải sẵn (trước: thiếu Cookie dán tay thì KHÔNG tải sẵn => mở truyện rất chậm)
    {
        let mut s = pf_set().lock().unwrap_or_else(|e| e.into_inner());
        if s.contains(slug) { return; }
        s.insert(slug.to_string());
        if super::pf::detail_ram(slug).map_or(false, |(_, age)| age < 600) { return; }
        if let Ok(m) = fs::metadata(det_file(slug)) { if m.modified().ok().and_then(|t| t.elapsed().ok()).map_or(false, |e| e.as_secs() < 600) { return; } }
    }
    PF_BUSY.fetch_add(1, SeqCst);
    let slug = slug.to_string();
    std::thread::spawn(move || {
        crate::platform::shell::below_normal();
        if let Err(e) = super::pf::detail_get(&slug, &|_| {}) { if super::api::is_blocked(&e) { PF_OFF.store(true, SeqCst); } }
        PF_BUSY.fetch_sub(1, SeqCst);
    });
}

/// v0.7.8: vị trí đọc dở của từng truyện (số chương, trang, phần trang đã cuộn qua 0..1). Mở lại đúng chương đó thì cuộn về chỗ cũ.
#[derive(Serialize, Deserialize)]
struct Pos { n: String, p: usize, f: f32 }
static POS_LOCK: Mutex<()> = Mutex::new(());

pub fn pos_load(slug: &str) -> Option<(String, usize, f32)> {
    let m: BTreeMap<String, Pos> = serde_json::from_str(&fs::read_to_string(paths::comic_dir().join("read_pos.json")).ok()?).ok()?;
    m.get(slug).map(|p| (p.n.clone(), p.p, p.f))
}

/// Ghi vị trí (gọi từ luồng nền). Giữ tối đa 400 truyện.
pub fn pos_save(slug: &str, num: &str, page: usize, frac: f32) {
    let _g = POS_LOCK.lock();
    let d = paths::comic_dir();
    let f = d.join("read_pos.json");
    let mut m: BTreeMap<String, Pos> = fs::read_to_string(&f).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    m.insert(slug.to_string(), Pos { n: num.to_string(), p: page, f: frac });
    while m.len() > 400 { let Some(k) = m.keys().next().cloned() else { break }; m.remove(&k); }
    let _ = fs::create_dir_all(&d);
    if let Ok(s) = serde_json::to_string(&m) {
        let tmp = d.join("read_pos.json.tmp");
        if fs::write(&tmp, s).is_ok() { let _ = fs::rename(&tmp, &f); }
    }
}
