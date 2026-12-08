//! Thuộc: Thư viện nhạc > ghi tag. Làm: đọc kích thước bìa nhúng, đọc / ghi các ô tag của panel thông tin, xuất / đổi bìa từ file ảnh (tên, nghệ sĩ, album, năm, thể loại, ghi chú, ReplayGain), ghi thể loại / tên bài / bìa vào file nhạc (lofty). Không làm: tìm bìa / thể loại trên mạng (bulk.rs), vẽ giao diện (ui/library/lib_bulk.rs).
use lofty::{config::WriteOptions, picture::{MimeType, Picture, PictureType}, prelude::*, probe::Probe, tag::{ItemKey, Tag}};
use std::{io::Cursor, path::Path};

fn open(p: &Path) -> Result<lofty::file::TaggedFile, String> {
    Probe::open(p).map_err(|e| e.to_string())?.read().map_err(|e| e.to_string())
}

/// Mở file, sửa tag chính (tạo mới nếu chưa có), ghi lại. File đang phát bị khóa thì trả lỗi.
fn edit(p: &Path, f: impl FnOnce(&mut Tag)) -> Result<(), String> {
    let mut tf = open(p)?;
    if tf.primary_tag_mut().is_none() { let tt = tf.primary_tag_type(); tf.insert_tag(Tag::new(tt)); }
    let tag = tf.primary_tag_mut().ok_or("không tạo được tag")?;
    f(tag);
    tf.save_to_path(p, WriteOptions::default()).map_err(|e| e.to_string())
}

pub fn set_genre(p: &Path, g: &str) -> Result<(), String> { edit(p, |t| t.set_genre(g.to_string())) }
pub fn set_title(p: &Path, s: &str) -> Result<(), String> { edit(p, |t| t.set_title(s.to_string())) }

/// Thay bìa nhúng bằng ảnh `data` (JPEG hoặc PNG).
pub fn set_cover(p: &Path, data: Vec<u8>, mime: MimeType) -> Result<(), String> {
    edit(p, |t| {
        while !t.pictures().is_empty() { t.remove_picture(0); }
        t.push_picture(Picture::new_unchecked(PictureType::CoverFront, Some(mime), None, data));
    })
}

/// Kích thước (rộng, cao) của bìa nhúng; None = chưa có bìa. Chỉ đọc đầu ảnh, không giải mã.
pub fn cover_size(p: &Path) -> Option<(u32, u32)> {
    let tf = open(p).ok()?;
    let tag = tf.primary_tag().or_else(|| tf.first_tag())?;
    let pic = tag.pictures().first()?;
    image::ImageReader::new(Cursor::new(pic.data())).with_guessed_format().ok()?.into_dimensions().ok()
}

/// Tag đọc từ file cho panel thông tin (v0.8.17): chữ sẵn để sửa, kích thước bìa nhúng.
#[derive(Clone, Default, PartialEq)]
pub struct Fields { pub title: String, pub artist: String, pub album: String, pub year: String, pub genre: String, pub comment: String, pub rg_gain: String, pub rg_peak: String }
/// Thông số kỹ thuật chỉ đọc (v0.8.26): đuôi file, dung lượng, bit, tần số lấy mẫu (Hz), kbps.
#[derive(Clone, Default)]
pub struct Tech { pub ext: String, pub size: u64, pub bits: Option<u8>, pub hz: Option<u32>, pub kbps: Option<u32> }
#[derive(Clone, Default)]
pub struct Info { pub f: Fields, pub cover: Option<(u32, u32, usize)>, pub tech: Tech } // cover = (rộng, cao, số byte)

/// Đọc tag chính của file (một lần khi chọn bài, chạy luồng nền).
pub fn read_info(p: &Path) -> Result<Info, String> {
    let tf = open(p)?;
    let pr = tf.properties();
    let tech = Tech { ext: p.extension().map(|e| e.to_string_lossy().to_string()).unwrap_or_default(), size: std::fs::metadata(p).map(|m| m.len()).unwrap_or(0), bits: pr.bit_depth(), hz: pr.sample_rate(), kbps: pr.audio_bitrate().or_else(|| pr.overall_bitrate()) };
    let Some(tag) = tf.primary_tag().or_else(|| tf.first_tag()) else { return Ok(Info { tech, ..Info::default() }) };
    let s = |v: Option<std::borrow::Cow<str>>| crate::core::nfc::nfc_vi(v.as_deref().unwrap_or(""));
    let k = |key: ItemKey| crate::core::nfc::nfc_vi(tag.get_string(&key).unwrap_or(""));
    let f = Fields { title: s(tag.title()), artist: s(tag.artist()), album: s(tag.album()), year: tag.year().map(|y| y.to_string()).unwrap_or_default(), genre: s(tag.genre()), comment: s(tag.comment()), rg_gain: k(ItemKey::ReplayGainTrackGain), rg_peak: k(ItemKey::ReplayGainTrackPeak) };
    let cover = tag.pictures().first().map(|pic| {
        let (w, h) = image::ImageReader::new(Cursor::new(pic.data())).with_guessed_format().ok().and_then(|r| r.into_dimensions().ok()).unwrap_or((0, 0));
        (w, h, pic.data().len())
    });
    Ok(Info { f, cover, tech })
}

/// Ghi các ô tag (ô trống = xóa trường đó). Năm phải là số. File đang bị khóa thì trả lỗi.
pub fn write_fields(p: &Path, f: &Fields) -> Result<(), String> {
    let year = f.year.trim();
    let y: Option<u32> = if year.is_empty() { None } else { Some(year.parse().map_err(|_| "Năm phải là số")?) };
    edit(p, |t| {
        let put = |t: &mut Tag, k: ItemKey, v: &str| { let v = v.trim(); if v.is_empty() { t.remove_key(&k); } else { t.insert_text(k, v.to_string()); } };
        put(t, ItemKey::TrackTitle, &f.title); put(t, ItemKey::TrackArtist, &f.artist); put(t, ItemKey::AlbumTitle, &f.album);
        put(t, ItemKey::Genre, &f.genre); put(t, ItemKey::Comment, &f.comment);
        put(t, ItemKey::ReplayGainTrackGain, &f.rg_gain); put(t, ItemKey::ReplayGainTrackPeak, &f.rg_peak);
        match y { Some(v) => t.set_year(v), None => t.remove_year() }
    })
}

/// Bìa nhúng thô + đuôi file ("jpg" / "png"); None = chưa có bìa. Dùng cho nút Xuất file.
pub fn cover_bytes(p: &Path) -> Option<(Vec<u8>, &'static str)> {
    let tf = open(p).ok()?;
    let tag = tf.primary_tag().or_else(|| tf.first_tag())?;
    let pic = tag.pictures().first()?;
    let ext = if pic.mime_type() == Some(&MimeType::Png) { "png" } else { "jpg" };
    Some((pic.data().to_vec(), ext))
}

/// Đặt bìa từ file ảnh người dùng chọn: JPEG / PNG giữ nguyên, định dạng khác đổi sang JPEG (không đổi cỡ).
pub fn set_cover_from_file(p: &Path, img: &Path) -> Result<(), String> {
    let raw = std::fs::read(img).map_err(|e| e.to_string())?;
    let (data, mime) = match image::guess_format(&raw).ok() {
        Some(image::ImageFormat::Jpeg) => (raw, MimeType::Jpeg),
        Some(image::ImageFormat::Png) => (raw, MimeType::Png),
        _ => {
            let rgb = image::load_from_memory(&raw).map_err(|e| e.to_string())?.to_rgb8();
            let mut out = Vec::new();
            image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 92).encode(rgb.as_raw(), rgb.width(), rgb.height(), image::ExtendedColorType::Rgb8).map_err(|e| e.to_string())?;
            (out, MimeType::Jpeg)
        }
    };
    set_cover(p, data, mime)
}
