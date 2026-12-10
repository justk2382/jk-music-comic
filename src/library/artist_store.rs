//! Thuộc: Nghệ sĩ (dữ liệu). Làm: đọc / ghi thông tin nghệ sĩ (giới thiệu, thông tin cơ bản, hành trình sự nghiệp) và ảnh nghệ sĩ trong `artists/` của thư mục dữ liệu riêng; tách chữ người dùng dán theo 3 mục. Không làm: vẽ (ui/artist/), clipboard (platform/clip.rs), tra mạng.
//! Dựng lại từ modules/artist/artist_core.py (parse_paste, view, store_photo) của app cũ.
use crate::core::{fold::fold, paths};
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf, sync::atomic::{AtomicU32, Ordering}};

/// Tăng mỗi khi ảnh nghệ sĩ đổi / xóa / cắt: lưới Nghệ sĩ chỉ nạp lại ảnh khi số này đổi (không xả ảnh mỗi lần vào tab - v0.4.15).
static PHOTO_VER: AtomicU32 = AtomicU32::new(0);
/// v1.2.3: báo lưới Nghệ sĩ nạp lại ảnh (điện thoại vừa nhận danh mục mới).
pub fn bump_photo_ver() { PHOTO_VER.fetch_add(1, Ordering::Relaxed); }
pub fn photo_ver() -> u32 { PHOTO_VER.load(Ordering::Relaxed) }

#[derive(Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Rec {
    #[serde(default)] pub bio: String,
    #[serde(default)] pub career: String,
    #[serde(default)] pub facts: Vec<(String, String)>,
    #[serde(default)] pub paste: bool, // nhập từ kết quả tìm Google (đủ 3 mục)
}

impl Rec {
    pub fn is_empty(&self) -> bool { self.bio.is_empty() && self.career.is_empty() && self.facts.is_empty() }
    /// Dòng nhỏ dưới phần giới thiệu (như app cũ).
    pub fn note(&self) -> &'static str {
        if self.bio.is_empty() { "" } else if self.paste { "Nội dung do bạn nhập từ kết quả tìm Google" } else { "Nội dung do bạn chỉnh sửa" }
    }
    pub fn fact(&self, label: &str) -> String { self.facts.iter().find(|f| f.0 == label).map(|f| f.1.clone()).unwrap_or_default() }
}

fn key(name: &str) -> String {
    let k: String = fold(name.trim()).chars().map(|c| if c.is_alphanumeric() { c } else { '_' }).take(80).collect();
    if k.is_empty() { "_".into() } else { k }
}
fn dir() -> PathBuf { paths::data_dir().join("artists") }
fn json_path(name: &str) -> PathBuf { dir().join(format!("{}.json", key(name))) }
pub fn photo_path(name: &str) -> PathBuf { dir().join(format!("{}.jpg", key(name))) }
pub fn photo_key(name: &str) -> String { key(name) }

pub fn has_info(name: &str) -> bool { json_path(name).exists() }
/// v1.2.15: nội dung JSON thông tin nghệ sĩ trên máy (PC gửi kèm danh mục).
pub fn info_text(name: &str) -> Option<String> { fs::read_to_string(json_path(name)).ok().filter(|s| s.len() > 2) }
pub fn load(name: &str) -> Rec { fs::read_to_string(json_path(name)).ok().or_else(|| super::musiccat::artist_info(name)).and_then(|s| serde_json::from_str(&crate::core::nfc::nfc_vi(&s)).ok()).unwrap_or_default() }
pub fn save(name: &str, r: &Rec) -> bool {
    let _ = fs::create_dir_all(dir());
    match serde_json::to_string(r) { Ok(s) => fs::write(json_path(name), s).is_ok(), Err(_) => false }
}
pub fn has_photo(name: &str) -> bool { photo_path(name).exists() }
pub fn remove_photo(name: &str) { let _ = fs::remove_file(photo_path(name)); PHOTO_VER.fetch_add(1, Ordering::Relaxed); }
pub fn read_photo(name: &str) -> Option<image::DynamicImage> { image::open(photo_path(name)).ok() }

pub fn photo_dim(name: &str) -> Option<(u32, u32)> { image::image_dimensions(photo_path(name)).ok() }
/// Cắt ảnh nghệ sĩ theo khung [x, y, w, h] (tỉ lệ 0..1 so với ảnh) rồi ghi đè.
pub fn crop_photo(name: &str, r: [f32; 4]) -> Result<(), String> {
    let im = read_photo(name).ok_or_else(|| "Nghệ sĩ này chưa có ảnh".to_string())?;
    let (w, h) = (im.width() as f32, im.height() as f32);
    let x = (r[0].clamp(0.0, 1.0) * w).round() as u32;
    let y = (r[1].clamp(0.0, 1.0) * h).round() as u32;
    let cw = ((r[2] * w).round() as u32).clamp(1, im.width().saturating_sub(x).max(1));
    let ch = ((r[3] * h).round() as u32).clamp(1, im.height().saturating_sub(y).max(1));
    write_jpeg(name, im.crop_imm(x, y, cw, ch))
}

/// Lưu ảnh (JPG / PNG / BMP) làm ảnh nghệ sĩ: thu nhỏ tối đa 1024 px, ghi JPEG.
pub fn store_photo(name: &str, bytes: &[u8]) -> Result<(), String> {
    let im = image::load_from_memory(bytes).map_err(|_| "Không đọc được ảnh (chỉ nhận JPG, PNG, BMP)".to_string())?;
    write_jpeg(name, im)
}
pub fn store_rgba(name: &str, w: u32, h: u32, px: Vec<u8>) -> Result<(), String> {
    let im = image::RgbaImage::from_raw(w, h, px).ok_or_else(|| "Ảnh trong clipboard bị lỗi".to_string())?;
    write_jpeg(name, image::DynamicImage::ImageRgba8(im))
}
fn write_jpeg(name: &str, im: image::DynamicImage) -> Result<(), String> {
    use image::ImageEncoder;
    let im = if im.width() > 1024 || im.height() > 1024 { im.thumbnail(1024, 1024) } else { im };
    let rgb = im.to_rgb8();
    let mut buf: Vec<u8> = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut buf, 90)
        .write_image(rgb.as_raw(), rgb.width(), rgb.height(), image::ExtendedColorType::Rgb8)
        .map_err(|_| "Không lưu được ảnh".to_string())?;
    let _ = fs::create_dir_all(dir());
    let tmp = photo_path(name).with_extension("tmp");
    fs::write(&tmp, buf).map_err(|_| "Không ghi được ảnh".to_string())?;
    fs::rename(&tmp, photo_path(name)).map_err(|_| "Không ghi được ảnh".to_string())?;
    PHOTO_VER.fetch_add(1, Ordering::Relaxed);
    Ok(())
}

// ---------- Tách chữ dán theo 3 mục (GIỚI THIỆU / THÔNG TIN CƠ BẢN / HÀNH TRÌNH SỰ NGHIỆP) ----------
const HEADS: [(&str, u8); 3] = [("gioi thieu", 0), ("thong tin co ban", 1), ("hanh trinh su nghiep", 2)];
const LABELS: [(&str, &str); 5] = [("nghe danh khac", "Nghệ danh khác"), ("ten that", "Tên thật"), ("ngay sinh", "Ngày sinh"), ("que quan", "Quê quán"), ("the loai", "Thể loại")];

/// Bỏ dấu trích dẫn kiểu [1], [1.2.2, 1.4.1].
fn strip_cites(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < c.len() {
        if c[i] == '[' {
            let mut j = i + 1;
            let mut digit = false;
            while j < c.len() && (c[j].is_ascii_digit() || matches!(c[j], ' ' | '.' | ',' | ';' | '-' | '–')) { if c[j].is_ascii_digit() { digit = true; } j += 1; }
            if digit && j < c.len() && c[j] == ']' {
                while out.ends_with(' ') || out.ends_with('\t') { out.pop(); }
                i = j + 1;
                continue;
            }
        }
        out.push(c[i]);
        i += 1;
    }
    out
}

fn head_of(s: &str) -> Option<u8> { let f = fold(s); HEADS.iter().find(|h| h.0 == f.trim()).map(|h| h.1) }

/// Tách chữ dán. Mục nào không có thì để trống; giá trị "Không rõ" bị bỏ. None nếu không nhận ra mục nào.
pub fn parse_paste(text: &str) -> Option<Rec> {
    let txt = strip_cites(&text.replace('\r', ""));
    let (mut sec, mut found): (Option<u8>, bool) = (None, false);
    let (mut bio, mut career): (Vec<String>, Vec<String>) = (vec![], vec![]);
    let mut facts: Vec<(String, String)> = vec![];
    for raw in txt.split('\n') {
        let t = raw.trim();
        if t.starts_with("```") { continue; }
        let mut line = t.trim_start_matches(|c: char| c.is_whitespace() || matches!(c, '#' | '*' | '_' | '>')).trim_end_matches(|c: char| c.is_whitespace() || matches!(c, '*' | '_' | ':')).to_string();
        if let Some(pos) = line.find(':') {
            if let Some(h) = head_of(&line[..pos]) {
                let rest = line[pos + 1..].trim_start_matches(|c: char| c.is_whitespace() || matches!(c, '*' | '_')).trim().to_string();
                if !rest.is_empty() { sec = Some(h); found = true; line = rest; }
            }
        }
        let f = fold(&line);
        if let Some(h) = HEADS.iter().find(|h| f == h.0 || (f.starts_with(&format!("{} ", h.0)) && f.chars().count() <= h.0.chars().count() + 4)) { sec = Some(h.1); found = true; continue; }
        let Some(s) = sec else { continue };
        if line.trim().is_empty() { continue; }
        let body = line.trim_start_matches(|c: char| matches!(c, '-' | '*' | '•')).trim().to_string();
        if body.is_empty() { continue; }
        match s {
            1 if body.contains(':') => {
                let (lab, val) = body.split_once(':').unwrap_or((body.as_str(), ""));
                let val = val.trim().trim_matches('*').trim().to_string();
                if val.is_empty() || matches!(fold(&val).as_str(), "khong ro" | "khong co" | "chua ro") { continue; }
                let fl = fold(lab.trim());
                let lab = LABELS.iter().find(|l| l.0 == fl).map(|l| l.1.to_string()).unwrap_or_else(|| lab.trim().to_string());
                facts.push((lab, val));
            }
            0 => bio.push(body),
            2 => career.push(body),
            _ => {}
        }
    }
    if !found { return None; }
    let mut ordered: Vec<(String, String)> = vec![];
    for l in LABELS.iter() { for f in facts.iter().filter(|f| f.0 == l.1) { ordered.push(f.clone()); } }
    for f in facts.iter() { if !LABELS.iter().any(|l| l.1 == f.0) { ordered.push(f.clone()); } }
    ordered.truncate(20);
    let cut = |v: Vec<String>| v.join("\n").trim().chars().take(6000).collect::<String>();
    Some(Rec { bio: cut(bio), career: cut(career), facts: ordered, paste: true })
}

/// Một dòng hành trình "Năm: sự kiện" -> (mốc, nội dung); dòng khác -> (None, cả dòng).
pub fn career_line(l: &str) -> (Option<String>, String) {
    for (i, ch) in l.char_indices() {
        if ch != ':' && ch != '：' { continue; }
        let pre = l[..i].trim_end();
        let n = pre.chars().count();
        if n < 2 { continue; }
        if n > 48 { break; }
        let rest = l[i + ch.len_utf8()..].trim_start();
        if pre.chars().any(|c| c.is_ascii_digit()) && !rest.is_empty() { return (Some(pre.to_string()), rest.to_string()); }
        break;
    }
    (None, l.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn paste_three_sections() {
        let t = "GIỚI THIỆU: Là rapper [1].\n\nTHÔNG TIN CƠ BẢN:\n- Tên thật: Nguyễn A\n- Quê quán: Không rõ\n- Thể loại: Rap, R&B\n\nHÀNH TRÌNH SỰ NGHIỆP:\n- 2009: Bắt đầu\n";
        let r = parse_paste(t).unwrap();
        assert_eq!(r.bio, "Là rapper.");
        assert_eq!(r.facts.len(), 2);
        assert_eq!(career_line(&r.career).0.as_deref(), Some("2009"));
    }
}
