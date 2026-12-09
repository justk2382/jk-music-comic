//! Thuộc: COMIC. Làm: nạp ảnh bìa truyện: luồng nền tải + thu nhỏ (rộng tối đa COMIC_COVER_W) + lưu đĩa (khóa theo địa chỉ ảnh, nên bìa đổi thì địa chỉ đổi), texture trong LRU có trần, xếp hàng chờ mới-nhất-trước, tối đa vài ảnh lên GPU mỗi khung. Không làm: vẽ thẻ (ui/comic/explore.rs), danh sách truyện (api.rs).
//! Cách làm theo library/thumbs.rs (LRU + hàng chờ LIFO + cache đĩa) và modules/comic/cm_cover_web.py (cache bìa 2 GB, địa chỉ khớp thì không dùng mạng).
use super::{api, cache};
use crate::core::defaults;
use crossbeam_channel::{unbounded, Receiver};
use egui::{ColorImage, Context, TextureHandle, TextureOptions};
use lru::LruCache;
use std::{collections::{HashMap, HashSet, VecDeque}, num::NonZeroUsize, sync::{atomic::{AtomicUsize, Ordering}, Arc, Condvar, Mutex}, thread, time::{Duration, Instant}};

/// Hàng chờ: `hot` = ô đang nhìn thấy (mới nhất làm trước), `warm` = bìa nạp sẵn phía dưới (chỉ lưu đĩa, làm khi hot rỗng).
#[derive(Default)]
struct Qs { hot: Vec<(u64, String)>, warm: VecDeque<(u64, String)> }
type Queue = Arc<(Mutex<Qs>, Condvar)>;
type Done = (u64, Option<ColorImage>);

const WORKERS: usize = 2; // v0.5.14: 3 -> 2 (v0.5.10: 4 -> 3; đo 0.5.8: phần nền 6,9% CPU khi cuộn)
const MAX_QUEUE: usize = 36; // hàng chờ tối đa; ô đã cuộn qua bị bỏ, cuộn lại sẽ xin lại
const PER_FRAME: usize = 3; // số ảnh tối đa đưa lên GPU mỗi khung (tránh khựng; v0.6.1: 2 -> 3 để hàng đầu hiện nhanh hơn)
const RETRY: Duration = Duration::from_secs(30); // ảnh lỗi mạng: 30 giây sau mới thử lại
static WRITES: AtomicUsize = AtomicUsize::new(0);
static DISK_OK: AtomicUsize = AtomicUsize::new(0); // v0.5.21: bộ đếm chẩn đoán (hiện ở tooltip nút Kết nối)
static NET_OK: AtomicUsize = AtomicUsize::new(0);
static FAILS: AtomicUsize = AtomicUsize::new(0);

/// Chữ chẩn đoán: số bìa đọc từ đĩa / tải từ mạng / lỗi kể từ lúc mở app.
pub fn stat() -> String { format!("Bìa: từ đĩa {}, tải mạng {}, lỗi {}", DISK_OK.load(Ordering::Relaxed), NET_OK.load(Ordering::Relaxed), FAILS.load(Ordering::Relaxed)) }

/// Khóa ổn định (FNV-1a) của địa chỉ ảnh.
pub fn key_of(url: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in url.as_bytes() { h ^= *b as u64; h = h.wrapping_mul(0x100000001b3); }
    h
}

pub struct Covers {
    pub hold: bool, // v0.6.4: đang kéo / cuộn rất nhanh: chưa xin bìa mới (tránh giải mã hàng loạt ô chỉ lướt qua), dừng lại mới tải
    q: Queue,
    rx: Receiver<Done>,
    cache: LruCache<u64, TextureHandle>,
    inflight: HashSet<u64>,
    failed: HashMap<u64, Instant>,
    warmed: HashSet<u64>, // bìa đã xin nạp sẵn (v0.6.1)
}

impl Covers {
    pub fn new(ctx: &Context, cap: usize) -> Self {
        let q: Queue = Arc::new((Mutex::new(Qs::default()), Condvar::new()));
        let (tx, rx) = unbounded::<Done>();
        for _ in 0..WORKERS {
            let (q, tx, ctx) = (q.clone(), tx.clone(), ctx.clone());
            thread::spawn(move || { crate::platform::shell::below_normal(); loop {
                let (k, url, warm) = { // lấy yêu cầu MỚI NHẤT: ô đang nhìn thấy làm trước; hết thì mới làm bìa nạp sẵn
                    let (m, cv) = &*q;
                    let mut g = m.lock().unwrap_or_else(|e| e.into_inner());
                    loop {
                        if let Some((k, u)) = g.hot.pop() { break (k, u, false); }
                        if let Some((k, u)) = g.warm.pop_front() { break (k, u, true); }
                        g = cv.wait(g).unwrap_or_else(|e| e.into_inner());
                    }
                };
                if warm { let _ = std::panic::catch_unwind(|| prefetch(k, &url)); continue; } // chỉ lưu đĩa, không gửi ảnh về giao diện
                let img = std::panic::catch_unwind(|| load(k, &url)).ok().flatten();
                let _ = tx.send((k, img));
                ctx.request_repaint();
            } });
        }
        let cap = NonZeroUsize::new(cap.max(96)).unwrap_or(NonZeroUsize::MIN);
        Self { hold: false, q, rx, cache: LruCache::new(cap), inflight: HashSet::new(), failed: HashMap::new(), warmed: HashSet::new() }
    }

    /// Gọi đầu mỗi khung hình: đưa vài ảnh đã giải mã lên GPU.
    pub fn poll(&mut self, ctx: &Context) {
        for _ in 0..PER_FRAME {
            let Ok((k, img)) = self.rx.try_recv() else { return };
            self.inflight.remove(&k);
            match img {
                Some(im) => { self.failed.remove(&k); self.cache.put(k, ctx.load_texture("comic_cover", im, TextureOptions::LINEAR)); }
                None => { self.failed.insert(k, Instant::now()); }
            }
        }
        if !self.rx.is_empty() { ctx.request_repaint(); }
    }

    /// Trả texture nếu đã có; chưa có thì xin nạp nền và trả None.
    pub fn get(&mut self, url: &str) -> Option<TextureHandle> {
        if url.is_empty() { return None; }
        self.get_k(key_of(url), url.to_string())
    }

    /// v0.7.11: bìa LỚN cho cửa sổ truyện (lưu đĩa riêng, rộng tối đa COMIC_BIG_W); khóa khác bìa lưới nên không lẫn.
    pub fn get_big(&mut self, url: &str) -> Option<TextureHandle> {
        if url.is_empty() { return None; }
        self.get_k(key_of(url) ^ 0x0B16_B16B_16B1_6B16, format!("\u{1}{url}"))
    }

    fn get_k(&mut self, k: u64, url: String) -> Option<TextureHandle> {
        if let Some(t) = self.cache.get(&k) { return Some(t.clone()); }
        if self.failed.get(&k).map_or(false, |t| t.elapsed() < RETRY) { return None; }
        if self.hold { return None; }
        if !self.inflight.contains(&k) {
            self.inflight.insert(k);
            let (m, cv) = &*self.q;
            let mut g = m.lock().unwrap_or_else(|e| e.into_inner());
            g.hot.push((k, url));
            while g.hot.len() > MAX_QUEUE { let old = g.hot.remove(0); self.inflight.remove(&old.0); }
            cv.notify_one();
        }
        None
    }

    /// v0.6.1: xin nạp sẵn bìa (tải + thu nhỏ + lưu đĩa ở nền, KHÔNG dựng texture). Đã xin rồi thì bỏ qua; ô đang nhìn thấy luôn được làm trước.
    pub fn warm(&mut self, url: &str) {
        if url.is_empty() { return; }
        let k = key_of(url);
        if !self.warmed.insert(k) { return; } // đã có trên đĩa thì luồng nền bỏ qua (không đọc đĩa ở luồng giao diện)
        let (m, cv) = &*self.q;
        m.lock().unwrap_or_else(|e| e.into_inner()).warm.push_back((k, url.to_string()));
        cv.notify_one();
    }

    /// Bỏ các yêu cầu đang chờ (bìa ô đã lướt qua, bìa nạp sẵn): gọi khi bắt đầu kéo / cuộn rất nhanh.
    pub fn cancel(&mut self) {
        let (m, _) = &*self.q;
        let mut g = m.lock().unwrap_or_else(|e| e.into_inner());
        for (k, _) in g.hot.drain(..) { self.inflight.remove(&k); }
        for (k, _) in g.warm.drain(..) { self.warmed.remove(&k); }
    }

    /// Xả texture (chỉ khi ẩn cửa sổ / thu nhỏ, B3.9). Bìa trên đĩa giữ nguyên.
    pub fn clear(&mut self) { self.cache.clear(); self.failed.clear(); self.warmed.clear(); }
}

fn decode(b: &[u8]) -> Option<ColorImage> {
    let r = image::load_from_memory(b).ok()?.to_rgba8(); // v0.5.14: RGBA ngay ở luồng nền, luồng giao diện không đổi định dạng
    Some(ColorImage::from_rgba_unmultiplied([r.width() as usize, r.height() as usize], r.as_raw()))
}

fn download(url: &str) -> Option<Vec<u8>> {
    if !url.starts_with("https://") { return None; }
    let r = api::get_req(url).header("Referer", format!("{}/", if url.starts_with(super::src::HVN_HOST) { super::src::HVN_HOST.to_string() } else { api::host() })).header("Accept", "image/jpeg,image/png,image/webp,*/*;q=0.5").timeout(Duration::from_secs(20)).send().ok();
    let b = match r { Some(r) if r.status().is_success() => r.bytes().ok()?.to_vec(), _ => via_worker(url)? }; // v0.8.56: Android: bìa HentaiVN qua Worker
    if b.len() > 12_000_000 { return None; }
    Some(b)
}

#[cfg(not(windows))]
fn via_worker(url: &str) -> Option<Vec<u8>> { crate::platform::proxy::img_hvn(url) } // bìa HentaiVN có thể ở máy chủ ảnh riêng nên không lọc theo tên miền
#[cfg(windows)]
fn via_worker(_url: &str) -> Option<Vec<u8>> { None }

/// v0.6.1: nạp sẵn: chưa có trên đĩa thì tải + thu nhỏ + lưu, không trả ảnh.
fn prefetch(key: u64, url: &str) { if !cache::cover_file(key).exists() { let _ = fetch_save(key, url); } }

/// Đọc từ cache đĩa; chưa có thì tải, thu nhỏ, lưu rồi trả.
fn load(key: u64, url: &str) -> Option<ColorImage> {
    let path = cache::cover_file(key);
    if let Ok(b) = std::fs::read(&path) { if let Some(ci) = decode(&b) { DISK_OK.fetch_add(1, Ordering::Relaxed); return Some(ci); } }
    fetch_save(key, url)
}

/// Tải bìa, thu nhỏ, lưu đĩa, trả ảnh đã thu nhỏ.
fn fetch_save(key: u64, url: &str) -> Option<ColorImage> {
    let path = cache::cover_file(key);
    let (url, w) = match url.strip_prefix('\u{1}') { Some(u) => (u, defaults::COMIC_BIG_W), None => (url, defaults::COMIC_COVER_W) };
    let Some(b) = download(url) else { FAILS.fetch_add(1, Ordering::Relaxed); return None };
    NET_OK.fetch_add(1, Ordering::Relaxed);
    let im = image::load_from_memory(&b).ok()?;
    let im = if im.width() > w { im.resize(w, w * 3, image::imageops::FilterType::Triangle) } else { im };
    let rgb = im.to_rgb8();
    let rgba = im.to_rgba8();
    let (iw, ih) = (rgb.width(), rgb.height());
    let mut out = Vec::new();
    if image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 85).encode(rgb.as_raw(), iw, ih, image::ExtendedColorType::Rgb8).is_ok() {
        if let Some(d) = path.parent() { let _ = std::fs::create_dir_all(d); }
        if std::fs::write(&path, out).is_ok() && WRITES.fetch_add(1, Ordering::Relaxed) % 40 == 39 { cache::prune_covers(); }
    }
    Some(ColorImage::from_rgba_unmultiplied([iw as usize, ih as usize], rgba.as_raw()))
}
