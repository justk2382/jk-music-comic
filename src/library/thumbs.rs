//! Thuộc: Thư viện nhạc. Làm: ảnh bìa nhỏ (200 px) cho danh sách và thanh phát: 2 luồng nền giải mã, cache LRU có trần, giới hạn số yêu cầu đang chờ. Không làm: bìa lớn trang Đang phát (cover.rs), vẽ UI.
//! v0.0.90: thêm cache ĐĨA (data/thumbs/*.jpg ~10 KB/bìa): cuộn lại không giải mã lại ảnh gốc to trong file nhạc => CPU thấp.
//! Cách làm học từ MotlySCL artwork/mod.rs (LRU texture + inflight + failed); mã viết lại, không chép.
use super::cover;
use crossbeam_channel::{unbounded, Receiver};
use egui::{Color32, ColorImage, Context, TextureHandle, TextureOptions};
use lru::LruCache;
use std::{collections::HashSet, num::NonZeroUsize, path::{Path, PathBuf}, sync::{Arc, Condvar, Mutex}, thread};

const THUMB_PX: u32 = if cfg!(target_os = "android") { 400 } else { 200 }; // v1.2.8: màn điện thoại mật độ điểm cao, 200 px bị mờ; // đủ nét cho bìa lớn 184 px; 200x200x4 = 160 KB / ảnh
const MAX_QUEUE: usize = 40; // hàng chờ tối đa; bài cũ (đã cuộn qua) bị bỏ, bài mới nhất được giải mã trước
const BLUR_PX: usize = 24; // ảnh nền mờ đầu trang album: 24x24 (trung bình vùng) rồi phóng to nội suy => mịn, không vỡ hạt
const WORKERS: usize = 3;
const MIN_CAP: usize = 160; // phải >= số ô nhìn thấy cùng lúc (Bìa nhỏ ~66), nếu không LRU xóa ảnh đang hiện => chớp

type Queue = Arc<(Mutex<Vec<PathBuf>>, Condvar)>;
type Done = (PathBuf, Option<ColorImage>, Option<ColorImage>); // (bài, bìa 200 px, nền mờ 24 px)

pub struct Thumbs {
    q: Queue,
    rx: Receiver<Done>,
    blur: LruCache<PathBuf, TextureHandle>,
    /// None = file không có bìa (nhớ lại để không thử lại).
    cache: LruCache<PathBuf, Option<TextureHandle>>,
    inflight: HashSet<PathBuf>,
    accent: LruCache<PathBuf, Color32>, // màu chủ đạo của bìa (cho thanh tua), tính 1 lần khi bìa về
}

impl Thumbs {
    pub fn new(ctx: &Context, cap: usize) -> Self {
        let q: Queue = Arc::new((Mutex::new(Vec::new()), Condvar::new()));
        let (res_tx, rx) = unbounded::<Done>();
        for _ in 0..WORKERS {
            let (q, res_tx, ctx) = (q.clone(), res_tx.clone(), ctx.clone());
            thread::spawn(move || loop {
                let p = { // lấy yêu cầu MỚI NHẤT (LIFO): ô đang nhìn thấy được làm trước, ô đã cuộn qua nằm cuối hàng
                    let (m, cv) = &*q;
                    let mut g = m.lock().unwrap_or_else(|e| e.into_inner());
                    while g.is_empty() { g = cv.wait(g).unwrap_or_else(|e| e.into_inner()); }
                    g.pop().unwrap()
                };
                let img = std::panic::catch_unwind(|| load_cached(&p)).ok().flatten();
                let bl = img.as_ref().map(blur_of);
                let _ = res_tx.send((p, img, bl));
                ctx.request_repaint();
            });
        }
        let cap = NonZeroUsize::new(cap.clamp(MIN_CAP, 512)).unwrap_or(NonZeroUsize::new(64).unwrap());
        Self { q, rx, blur: LruCache::new(NonZeroUsize::new(16).unwrap()), cache: LruCache::new(cap), inflight: HashSet::new(), accent: LruCache::new(NonZeroUsize::new(64).unwrap()) }
    }

    /// Gọi đầu mỗi khung hình: nhận bìa đã giải mã, tạo texture.
    pub fn poll(&mut self, ctx: &Context) {
        while let Ok((p, img, bl)) = self.rx.try_recv() {
            self.inflight.remove(&p);
            if let Some(b) = bl { self.blur.put(p.clone(), ctx.load_texture("thumb_blur", b, TextureOptions::LINEAR)); }
            if let Some(im) = &img { self.accent.put(p.clone(), accent_of(im)); }
            let tex = img.map(|im| ctx.load_texture("thumb", im, TextureOptions::LINEAR));
            self.cache.put(p, tex);
        }
    }

    /// Trả texture nếu đã có; chưa có thì xin nạp nền (tối đa MAX_INFLIGHT yêu cầu cùng lúc) và trả None.
    pub fn get(&mut self, path: &Path) -> Option<TextureHandle> {
        if let Some(v) = self.cache.get(path) { return v.clone(); }
        if !self.inflight.contains(path) {
            self.inflight.insert(path.to_path_buf());
            let (m, cv) = &*self.q;
            let mut g = m.lock().unwrap_or_else(|e| e.into_inner());
            g.push(path.to_path_buf());
            while g.len() > MAX_QUEUE { let old = g.remove(0); self.inflight.remove(&old); } // bỏ yêu cầu cũ nhất (ô đã cuộn qua), sau này cuộn lại sẽ xin lại
            cv.notify_one();
        }
        None
    }

    /// Ảnh nền mờ (24x24) của bài `path`; chỉ có sau khi bìa bài đó đã về (gọi `get` trước để xin nạp).
    pub fn blur(&mut self, path: &Path) -> Option<TextureHandle> {
        if let Some(b) = self.blur.get(path) { return Some(b.clone()); }
        // Bìa đã có nhưng ảnh nền mờ đã bị đẩy khỏi LRU (cuộn lưới Album nạp nhiều bìa): xin nạp lại (từ cache đĩa, rất nhẹ).
        if !self.inflight.contains(path) {
            self.inflight.insert(path.to_path_buf());
            let (m, cv) = &*self.q;
            m.lock().unwrap_or_else(|e| e.into_inner()).push(path.to_path_buf());
            cv.notify_one();
        }
        None
    }

    /// Màu chủ đạo của bìa bài `path` (None nếu chưa có bìa / bài không có bìa).
    pub fn accent(&mut self, path: &Path) -> Option<Color32> { self.accent.get(path).copied() }

    /// Bài này đã xác nhận KHÔNG có ảnh bìa.
    pub fn no_cover(&self, path: &Path) -> bool { matches!(self.cache.peek(path), Some(None)) }

    /// Xả toàn bộ texture (dùng khi quét lại / ẩn cửa sổ).
    pub fn clear(&mut self) { self.cache.clear(); self.blur.clear(); }

    /// Xả hết bìa trừ bìa của bài đang phát (mở lại từ khay không bị chớp bìa).
    pub fn clear_keep(&mut self, keep: Option<&Path>) {
        let k = keep.and_then(|p| self.cache.pop(p).map(|v| (p.to_path_buf(), v)));
        self.cache.clear();
        self.blur.clear();
        if let Some((p, v)) = k { self.cache.put(p, v); }
    }
}

/// Màu chủ đạo: trung bình các điểm ảnh có độ bão hòa cao (lấy mẫu thưa), pha thêm trắng để thanh tua luôn dễ thấy.
fn accent_of(im: &ColorImage) -> Color32 {
    let (mut r, mut g, mut b, mut w) = (0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32);
    for px in im.pixels.iter().step_by(7) {
        let (pr, pg, pb) = (px.r() as f32, px.g() as f32, px.b() as f32);
        let mx = pr.max(pg).max(pb);
        let mn = pr.min(pg).min(pb);
        let wt = 0.05 + (mx - mn) / 255.0 * (mx / 255.0);
        r += pr * wt; g += pg * wt; b += pb * wt; w += wt;
    }
    if w <= 0.0 { return Color32::from_rgb(235, 235, 240); }
    let mix = |c: f32| (c / w * 0.55 + 255.0 * 0.45).clamp(0.0, 255.0) as u8;
    Color32::from_rgb(mix(r), mix(g), mix(b))
}

/// Nền mờ: thu nhỏ bằng trung bình vùng về BLUR_PX x BLUR_PX (tự là một lần làm mờ), rồi làm mịn thêm 1 lượt 3x3. Chạy ở luồng nền.
fn blur_of(im: &ColorImage) -> ColorImage {
    let (w, h) = (im.size[0].max(1), im.size[1].max(1));
    let n = BLUR_PX;
    let mut acc = vec![[0.0_f32; 4]; n * n];
    for ty in 0..n {
        for tx in 0..n {
            let (x0, x1) = (tx * w / n, ((tx + 1) * w / n).max(tx * w / n + 1).min(w));
            let (y0, y1) = (ty * h / n, ((ty + 1) * h / n).max(ty * h / n + 1).min(h));
            let (mut s, mut c) = ([0.0_f32; 4], 0.0_f32);
            for y in y0..y1 { for x in x0..x1 { let px = im.pixels[y * w + x]; s[0] += px.r() as f32; s[1] += px.g() as f32; s[2] += px.b() as f32; s[3] += px.a() as f32; c += 1.0; } }
            if c > 0.0 { acc[ty * n + tx] = [s[0] / c, s[1] / c, s[2] / c, s[3] / c]; }
        }
    }
    let mut out: Vec<u8> = Vec::with_capacity(n * n * 4);
    for y in 0..n {
        for x in 0..n {
            let (mut s, mut c) = ([0.0_f32; 4], 0.0_f32);
            for dy in -1_i32..=1 { for dx in -1_i32..=1 {
                let (xx, yy) = ((x as i32 + dx).clamp(0, n as i32 - 1) as usize, (y as i32 + dy).clamp(0, n as i32 - 1) as usize);
                let a = acc[yy * n + xx]; for k in 0..4 { s[k] += a[k]; } c += 1.0;
            } }
            out.extend_from_slice(&[(s[0] / c) as u8, (s[1] / c) as u8, (s[2] / c) as u8, 255]);
        }
    }
    ColorImage::from_rgba_unmultiplied([n, n], &out)
}

/// Cache đĩa: khóa = đường dẫn + dung lượng + ngày sửa file nhạc (đổi file thì tự làm lại). Có file .jpg = dùng ngay; .none = bài không có bìa.
fn load_cached(p: &Path) -> Option<ColorImage> {
    use std::hash::{Hash, Hasher};
    let md = std::fs::metadata(p).ok();
    let mut h = std::collections::hash_map::DefaultHasher::new();
    p.hash(&mut h);
    if let Some(m) = &md { m.len().hash(&mut h); if let Ok(t) = m.modified() { t.hash(&mut h); } }
    if cfg!(target_os = "android") { // v1.2.8: khóa mới cho bìa 400 px; bài Drive vừa lưu về máy thì tạo lại bìa từ file gốc
        THUMB_PX.hash(&mut h);
        if let Some(id) = p.to_str().and_then(|s| s.strip_prefix("gd://")).and_then(|s| s.split('/').next()) { super::offline::local(id).hash(&mut h); if let Some(n) = p.to_str().and_then(|s| s.split_once('/').map(|x| x.1)).and_then(|s| s.split_once('/').map(|x| x.1)).and_then(|s| s.split_once('/').map(|x| x.1)) { super::musiccat::size_of(n).hash(&mut h); } } // v1.2.15: sửa tag trên PC (file Drive đổi) thì bìa nhỏ tự làm lại
    }
    let dir = crate::core::paths::data_dir().join("thumbs");
    let base = dir.join(format!("{:016x}", h.finish()));
    let (jp, no) = (base.with_extension("jpg"), base.with_extension("none"));
    let gd = super::gdrive::is_gd(p); // v1.1.17: bài Drive không ghi nhớ "không có bìa" (danh mục có thể chưa nạp kịp)
    if no.exists() && !gd { return None; }
    if let Ok(b) = std::fs::read(&jp) {
        if let Ok(im) = image::load_from_memory(&b) {
            let r = im.to_rgba8();
            return Some(ColorImage::from_rgba_unmultiplied([r.width() as usize, r.height() as usize], r.as_raw()));
        }
    }
    let _ = std::fs::create_dir_all(&dir);
    match cover::load(p, THUMB_PX) {
        Some(ci) => {
            let rgb: Vec<u8> = ci.pixels.iter().flat_map(|c| [c.r(), c.g(), c.b()]).collect();
            let mut out = Vec::new();
            if image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 88).encode(&rgb, ci.size[0] as u32, ci.size[1] as u32, image::ExtendedColorType::Rgb8).is_ok() { let _ = std::fs::write(&jp, out); }
            Some(ci)
        }
        None => { if !gd { let _ = std::fs::write(&no, b""); } None }
    }
}
