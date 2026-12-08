//! Thuộc: COMIC > tải sẵn. Làm: (1) nhớ 100 trang truyện gần nhất trong RAM (LRU); (2) tải CHUNG khi nhiều nơi cùng xin một truyện (rê chuột + bấm); (3) sau khi mở trang truyện thì tải sẵn danh sách ảnh + 2 ảnh đầu của chương sắp đọc (Trình đọc lấy ngay). Không làm: mạng chi tiết (api.rs, hvn.rs), vẽ, cache đĩa (cache.rs).
//! Học cách của Kotatsu: cache RAM theo LRU, gộp yêu cầu trùng, tải sẵn ảnh chương đầu sau ~0,24 giây.
use super::api::{self, Detail};
use lru::LruCache;
use std::{collections::{HashMap, HashSet}, num::NonZeroUsize, sync::{atomic::{AtomicBool, Ordering::SeqCst}, Arc, Condvar, Mutex, OnceLock}, time::{Duration, Instant}};

const DET_CAP: usize = 100; // số trang truyện nhớ trong RAM
const IMG_MAX: usize = 4_000_000; // ảnh lớn hơn thì không giữ trong RAM

fn nz(n: usize) -> NonZeroUsize { NonZeroUsize::new(n).unwrap_or(NonZeroUsize::MIN) }
fn lk<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> { m.lock().unwrap_or_else(|e| e.into_inner()) }

// ---- 1. RAM: trang truyện
struct Ent { d: Detail, at: Instant }
fn dram() -> &'static Mutex<LruCache<String, Ent>> { static C: OnceLock<Mutex<LruCache<String, Ent>>> = OnceLock::new(); C.get_or_init(|| Mutex::new(LruCache::new(nz(DET_CAP)))) }

/// Trang truyện trong RAM + tuổi (giây).
pub fn detail_ram(slug: &str) -> Option<(Detail, u64)> { lk(dram()).get(slug).map(|e| (e.d.clone(), e.at.elapsed().as_secs())) }
pub fn detail_ram_put(slug: &str, d: &Detail) { detail_ram_put_aged(slug, d, 0); }
/// Như trên, nhưng bản này đã cũ `age` giây (đọc từ đĩa) để vẫn bị hỏi lại ở nền khi quá 10 phút.
pub fn detail_ram_put_aged(slug: &str, d: &Detail, age: u64) { let at = Instant::now().checked_sub(Duration::from_secs(age)).unwrap_or_else(Instant::now); lk(dram()).put(slug.to_string(), Ent { d: d.clone(), at }); }

// ---- 2. Tải chung
type Slot = Arc<(Mutex<Option<Result<Detail, String>>>, Condvar)>;
fn inflight() -> &'static Mutex<HashMap<String, Slot>> { static M: OnceLock<Mutex<HashMap<String, Slot>>> = OnceLock::new(); M.get_or_init(|| Mutex::new(HashMap::new())) }

/// Tải trang truyện (lưu đĩa + RAM). Nơi khác đang tải đúng truyện này thì chờ chung kết quả, không tải lần hai. `on_head` chỉ được gọi ở nơi tải thật, khi đã có thông tin + thể loại + giới thiệu (chương có thể chưa đủ).
pub fn detail_get(slug: &str, on_head: &dyn Fn(Detail)) -> Result<Detail, String> {
    let (slot, owner) = {
        let mut m = lk(inflight());
        match m.get(slug) { Some(s) => (s.clone(), false), None => { let s: Slot = Arc::new((Mutex::new(None), Condvar::new())); m.insert(slug.to_string(), s.clone()); (s, true) } }
    };
    if owner {
        super::prog::DET.begin(2);
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| api::detail_with(slug, on_head))).unwrap_or_else(|_| Err("Lỗi bất ngờ khi tải truyện".to_string()));
        if let Ok(d) = &r { super::cache::detail_save(slug, d); }
        super::prog::DET.step();
        { *lk(&slot.0) = Some(r.clone()); slot.1.notify_all(); }
        lk(inflight()).remove(slug);
        r
    } else {
        let mut g = lk(&slot.0);
        while g.is_none() {
            match slot.1.wait_timeout(g, Duration::from_secs(45)) {
                Ok((ng, to)) => { g = ng; if to.timed_out() { break; } }
                Err(e) => { g = e.into_inner().0; break; }
            }
        }
        (*g).clone().unwrap_or_else(|| Err("Tải truyện quá lâu, thử lại".to_string()))
    }
}

// ---- 3. Tải sẵn chương sắp đọc
fn pg_cache() -> &'static Mutex<LruCache<String, Vec<String>>> { static C: OnceLock<Mutex<LruCache<String, Vec<String>>>> = OnceLock::new(); C.get_or_init(|| Mutex::new(LruCache::new(nz(16)))) }
fn img_cache() -> &'static Mutex<LruCache<String, Vec<u8>>> { static C: OnceLock<Mutex<LruCache<String, Vec<u8>>>> = OnceLock::new(); C.get_or_init(|| Mutex::new(LruCache::new(nz(6)))) }
fn done_set() -> &'static Mutex<HashSet<String>> { static S: OnceLock<Mutex<HashSet<String>>> = OnceLock::new(); S.get_or_init(|| Mutex::new(HashSet::new())) }
static BUSY: AtomicBool = AtomicBool::new(false);

pub fn pages_get(slug: &str, num: &str) -> Option<Vec<String>> { lk(pg_cache()).get(&format!("{slug}|{num}")).cloned() }
pub fn pages_put(slug: &str, num: &str, v: &[String]) { lk(pg_cache()).put(format!("{slug}|{num}"), v.to_vec()); }
/// Lấy ảnh đã tải sẵn ra (dùng một lần để nhả RAM).
pub fn img_take(url: &str) -> Option<Vec<u8>> { lk(img_cache()).pop(url) }

/// Sau khi mở trang truyện: tải sẵn danh sách ảnh + 2 ảnh đầu của chương đọc dở (nếu có) và chương đầu. Một luồng nền mức thấp, mỗi chương một lần mỗi phiên.
pub fn chapter_prefetch(slug: &str, d: &Detail) {
    if d.chaps.is_empty() || (!super::src::is_hv(slug) && !api::has_access()) || BUSY.swap(true, SeqCst) { return; }
    let (slug, cid, first) = (slug.to_string(), d.id.clone(), d.chaps.iter().map(|c| c.num.clone()).collect::<Vec<_>>());
    std::thread::spawn(move || {
        crate::platform::shell::below_normal();
        let _ = std::panic::catch_unwind(|| {
            let mut nums: Vec<String> = vec![];
            if let Some((n, _, _)) = super::cache::pos_load(&slug) { if first.contains(&n) { nums.push(n); } }
            if let Some(n) = first.first() { if !nums.contains(n) { nums.push(n.clone()); } }
            for num in nums {
                if !lk(done_set()).insert(format!("{slug}|{num}")) { continue; }
                let v = match pages_get(&slug, &num) { Some(v) => v, None => match api::pages_net(&slug, &cid, &num) { Ok(v) => { pages_put(&slug, &num, &v); v } Err(_) => continue } };
                for u in v.iter().take(2) {
                    if lk(img_cache()).contains(u) { continue; }
                    if let Ok(b) = api::page_bytes_net(u) { if b.len() <= IMG_MAX { lk(img_cache()).put(u.clone(), b); } }
                }
            }
        });
        BUSY.store(false, SeqCst);
    });
}
