//! Thuộc: Thư viện nhạc. Làm: luồng nền đọc ảnh bìa nhúng trong file nhạc, giải mã + thu nhỏ (B3.3), gửi về dạng ColorImage. Không làm: tạo texture / vẽ (ui/now/), phát nhạc.
use crossbeam_channel::{unbounded, Receiver, Sender};
use egui::ColorImage;
use std::{path::{Path, PathBuf}, thread};
use symphonia::core::{formats::FormatOptions, io::MediaSourceStream, meta::MetadataOptions, probe::Hint};

const MAX_PX: u32 = if cfg!(target_os = "android") { 768 } else { 512 }; // v1.2.15: điện thoại bìa chiếm gần hết bề ngang, 512 px bị mờ

pub type CoverMsg = (PathBuf, Option<ColorImage>);

/// Trả về (gửi đường dẫn bài cần bìa, nhận kết quả). Yêu cầu cũ bị bỏ qua nếu có yêu cầu mới hơn.
pub fn spawn(ctx: egui::Context) -> (Sender<PathBuf>, Receiver<CoverMsg>) {
    let (req_tx, req_rx) = unbounded::<PathBuf>();
    let (res_tx, res_rx) = unbounded::<CoverMsg>();
    thread::spawn(move || {
        while let Ok(mut p) = req_rx.recv() {
            while let Ok(newer) = req_rx.try_recv() { p = newer; }
            let img = std::panic::catch_unwind(|| load_big(&p)).ok().flatten();
            let _ = res_tx.send((p, img));
            ctx.request_repaint();
        }
    });
    (req_tx, res_rx)
}

/// v1.2.15: bìa cho trang Đang phát: bài Drive chưa lưu thì thử đọc bìa gốc ở đầu file trên Drive (nét), không được mới dùng bìa 256 px của danh mục.
fn load_big(p: &Path) -> Option<ColorImage> {
    if super::gdrive::is_gd(p) {
        if let Some(b) = super::gdrive::head_bytes(p).and_then(|b| pic_in(b, p)) {
            if let Ok(im) = image::load_from_memory(&b) { let im = im.thumbnail(MAX_PX, MAX_PX).to_rgba8(); return Some(ColorImage::from_rgba_unmultiplied([im.width() as usize, im.height() as usize], im.as_raw())); }
        }
    }
    load(p, MAX_PX)
}
fn pic_in(b: Vec<u8>, p: &Path) -> Option<Vec<u8>> {
    let mss = MediaSourceStream::new(Box::new(std::io::Cursor::new(b)), Default::default());
    let mut hint = Hint::new();
    if let Some(e) = p.extension().and_then(|e| e.to_str()) { hint.with_extension(e); }
    let mut probed = symphonia::default::get_probe().format(&hint, mss, &FormatOptions::default(), &MetadataOptions::default()).ok()?;
    if let Some(m) = probed.metadata.get() { if let Some(r) = m.current() { if let Some(v) = r.visuals().first() { return Some(v.data.to_vec()); } } }
    let mut fmt = probed.format;
    let r = fmt.metadata().current().and_then(|r| r.visuals().first().map(|v| v.data.to_vec()));
    r
}

pub fn embedded_picture(p: &Path) -> Option<Vec<u8>> {
    if super::gdrive::is_gd(p) {
        // v1.2.8: bài đã lưu về máy thì lấy bìa gốc trong file (nét), chưa lưu mới dùng bìa 256 px của danh mục
        let id = p.to_str().and_then(|s| s.strip_prefix("gd://")).and_then(|s| s.split('/').next()).unwrap_or("");
        match super::offline::local(id) { Some(lp) => { if let Some(b) = embedded_picture(&lp) { return Some(b); } } None => {} }
        return super::musiccat::cover(p);
    } // v1.1.15: bìa bài Drive lấy từ danh mục PC gửi lên, không tải file
    let f = super::gdrive::open_media(p, true).ok()?;
    let mss = MediaSourceStream::new(f, Default::default());
    let mut hint = Hint::new();
    if let Some(e) = p.extension().and_then(|e| e.to_str()) { hint.with_extension(e); }
    let mut probed = symphonia::default::get_probe().format(&hint, mss, &FormatOptions::default(), &MetadataOptions::default()).ok()?;
    let mut data: Option<Vec<u8>> = None;
    if let Some(m) = probed.metadata.get() {
        if let Some(r) = m.current() { if let Some(v) = r.visuals().first() { data = Some(v.data.to_vec()); } }
    }
    if data.is_none() {
        let mut fmt = probed.format;
        if let Some(r) = fmt.metadata().current() { if let Some(v) = r.visuals().first() { data = Some(v.data.to_vec()); } }
    }
    data
}

/// Đọc bìa nhúng và thu nhỏ về tối đa `max` px (không giữ ảnh gốc, B3.3).
pub fn load(p: &Path, max: u32) -> Option<ColorImage> {
    let bytes = embedded_picture(p)?;
    let img = image::load_from_memory(&bytes).ok()?.thumbnail(max, max);
    let rgba = img.to_rgba8();
    Some(ColorImage::from_rgba_unmultiplied([rgba.width() as usize, rgba.height() as usize], rgba.as_raw()))
}
