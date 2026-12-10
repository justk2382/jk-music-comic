//! Thuộc: trang Nghệ sĩ. Làm: nạp ảnh nghệ sĩ ở luồng nền thành texture (tối đa 512 px, cache LRU có trần) cho ảnh lớn và ảnh tròn nghệ sĩ liên quan. Không làm: lưu / đổi ảnh (library/artist_store.rs), vẽ (artist_view.rs).
use crate::library::artist_store as store;
use crossbeam_channel::{unbounded, Receiver, Sender};
use egui::{ColorImage, Context, TextureHandle, TextureOptions};
use lru::LruCache;
use std::{collections::HashSet, num::NonZeroUsize, thread};

static FALLBACK: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<String, std::path::PathBuf>>> = std::sync::OnceLock::new();
fn fallback() -> &'static std::sync::Mutex<std::collections::HashMap<String, std::path::PathBuf>> { FALLBACK.get_or_init(Default::default) }
/// Bài dùng làm ảnh thay thế cho nghệ sĩ chưa có ảnh (chỉ Android).
pub fn set_fallback(name: &str, p: &std::path::Path) { if let Ok(mut m) = fallback().lock() { m.insert(store::photo_key(name), p.to_path_buf()); } }

pub struct Photos {
    tx: Sender<(String, String)>, // (khóa, tên)
    rx: Receiver<(String, Option<ColorImage>)>,
    cache: LruCache<String, Option<TextureHandle>>, // None = chưa có ảnh (nhớ để không hỏi lại)
    asked: HashSet<String>,
}

fn mtime(p: &std::path::Path) -> Option<std::time::SystemTime> { std::fs::metadata(p).ok()?.modified().ok() }

/// v0.4.17: ảnh nhỏ (<= 256 px, lưới) có cache ĐĨA data/artthumbs/<khóa>_<px>.jpg (~10 KB): cuộn lại không giải mã ảnh gốc 1024 px nữa. Ảnh gốc mới hơn bản nhỏ thì làm lại.
fn load(name: &str, px: u32) -> Option<ColorImage> {
    let small = px <= 256;
    let tp = crate::core::paths::data_dir().join("artthumbs").join(format!("{}_{}.jpg", store::photo_key(name), px));
    if small && mtime(&tp) >= mtime(&store::photo_path(name)) && mtime(&tp).is_some() {
        if let Ok(im) = image::open(&tp) { let im = im.to_rgba8(); return Some(ColorImage::from_rgba_unmultiplied([im.width() as usize, im.height() as usize], im.as_raw())); }
    }
    let Some(im0) = store::read_photo(name) else {
        if let Some(b) = crate::library::musiccat::artist_pic(name) { // v1.2.3: ảnh nghệ sĩ từ PC (qua danh mục)
            let im = image::load_from_memory(&b).ok()?.thumbnail(px, px).to_rgba8();
            return Some(ColorImage::from_rgba_unmultiplied([im.width() as usize, im.height() as usize], im.as_raw()));
        } // v1.2.2: không có ảnh nghệ sĩ (điện thoại) thì dùng bìa bài đầu tiên của nghệ sĩ
        let p = fallback().lock().ok()?.get(&store::photo_key(name)).cloned()?;
        return crate::library::cover::load(&p, px);
    };
    let th = im0.thumbnail(px, px);
    if small { if let Some(d) = tp.parent() { let _ = std::fs::create_dir_all(d); } let _ = th.to_rgb8().save(&tp); }
    let im = th.to_rgba8();
    Some(ColorImage::from_rgba_unmultiplied([im.width() as usize, im.height() as usize], im.as_raw()))
}

impl Photos {
    pub fn new(ctx: &Context) -> Self { Self::with_cap(ctx, 24, 512) }

    /// `cap` = số ảnh giữ tối đa; `px` = cạnh dài tối đa của texture.
    pub fn with_cap(ctx: &Context, cap: usize, px: u32) -> Self {
        let (tx, req_rx) = unbounded::<(String, String)>();
        let (res_tx, rx) = unbounded::<(String, Option<ColorImage>)>();
        let ctx = ctx.clone();
        thread::spawn(move || {
            while let Ok((k, name)) = req_rx.recv() {
                let img = std::panic::catch_unwind(|| load(&name, px)).ok().flatten();
                let _ = res_tx.send((k, img));
                ctx.request_repaint();
            }
        });
        Self { tx, rx, cache: LruCache::new(NonZeroUsize::new(cap.max(1)).unwrap()), asked: HashSet::new() }
    }

    pub fn poll(&mut self, ctx: &Context) {
        while let Ok((k, img)) = self.rx.try_recv() {
            self.asked.remove(&k);
            let tex = img.map(|im| ctx.load_texture("artist", im, TextureOptions::LINEAR));
            self.cache.put(k, tex);
        }
    }

    /// Texture ảnh nghệ sĩ nếu đã nạp; chưa thì xin nạp nền và trả None.
    pub fn get(&mut self, name: &str) -> Option<TextureHandle> {
        let k = store::photo_key(name);
        if let Some(v) = self.cache.get(&k) { return v.clone(); }
        if self.asked.insert(k.clone()) { let _ = self.tx.send((k, name.to_string())); }
        None
    }

    /// Ảnh vừa đổi / xóa: bỏ bản nhớ để nạp lại.
    pub fn invalidate(&mut self, name: &str) { let k = store::photo_key(name); self.cache.pop(&k); }

    /// Ẩn cửa sổ / rời trang: xả texture.
    pub fn clear(&mut self) { self.cache.clear(); }
}
