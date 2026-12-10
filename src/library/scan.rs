//! Thuộc: Thư viện nhạc. Làm: quét thư mục ở luồng nền, đọc tag + thời lượng (symphonia), gửi từng lô. Không làm: phát nhạc, vẽ UI.
use crossbeam_channel::{unbounded, Receiver};
use serde::{Deserialize, Serialize};
use std::{fs::File, path::{Path, PathBuf}, thread};
use symphonia::core::{codecs::{CODEC_TYPE_ALAC, CODEC_TYPE_FLAC}, formats::FormatOptions, io::{MediaSource, MediaSourceStream}, meta::{MetadataOptions, StandardTagKey}, probe::Hint};

#[derive(Clone, Serialize, Deserialize)]
pub struct Track {
    pub path: PathBuf,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub dur: f32,
    pub dur_text: String, // định dạng sẵn, không format trong vòng vẽ (B3.4)
    pub search: String,   // chữ thường, dùng cho ô tìm
    pub fmt: String,      // định dạng viết hoa (FLAC, MP3...)
    pub info: String,     // "16 bit · 44.1 kHz · 935 kbps" (định dạng sẵn)
    #[serde(default)] pub year: u16,       // năm phát hành từ tag (0 = không rõ)
    #[serde(default)] pub genre: String,   // thể loại từ tag (rỗng = không rõ); bài đã quét trước 0.0.38 cần quét lại
    #[serde(default)] pub added: u64,      // ngày sửa file (giây từ 1970) cho sắp xếp "Mới thêm"; bài quét trước 0.0.82 = 0, cần Làm mới
    #[serde(default)] pub size: u64,       // dung lượng file (byte): cùng ngày sửa + cùng dung lượng = file chưa đổi, quét lại không đọc tag nữa (v0.4.15)
    #[serde(default)] pub lossless: bool,  // FLAC / ALAC / WAV (nhận theo codec, không theo đuôi .m4a)
}

/// Batch/Done: quét lần đầu (chưa có gì, hiện dần). Full: quét lại tăng dần, gửi MỘT lần; `changed` = false thì danh sách y nguyên (app không làm gì).
pub enum ScanMsg { Batch(Vec<Track>), Done, Full(Vec<Track>, bool) }

const EXTS: [&str; 6] = ["mp3", "flac", "m4a", "aac", "wav", "ogg"];

pub fn fmt_time(s: f32) -> String {
    let t = s.max(0.0) as u32;
    format!("{}:{:02}", t / 60, t % 60)
}

/// `known` = danh sách đang có: file chưa đổi (cùng ngày sửa + dung lượng) dùng lại nguyên, chỉ đọc tag file mới / đã đổi. Rỗng = quét lần đầu.
pub fn spawn(dir: PathBuf, ctx: egui::Context, known: Vec<Track>) -> Receiver<ScanMsg> {
    if let Some(fid) = dir.to_str().and_then(|s| s.strip_prefix("gd:")) { return spawn_drive(fid.to_string(), ctx, known); } // v0.8.59: thư viện Google Drive
    let (tx, rx) = unbounded();
    thread::spawn(move || {
        crate::platform::shell::low_priority(); // quét nền không tranh CPU với giao diện / nhạc
        let first = known.is_empty();
        let old_n = known.len();
        let mut old: std::collections::HashMap<PathBuf, Track> = known.into_iter().map(|t| (t.path.clone(), t)).collect();
        let (mut stack, mut out, mut batch) = (vec![dir], Vec::<Track>::new(), Vec::<Track>::new());
        let mut changed = false;
        while let Some(d) = stack.pop() {
            let Ok(rd) = std::fs::read_dir(&d) else { continue };
            for e in rd.flatten() {
                let p = e.path();
                let Ok(md) = e.metadata() else { continue }; // Windows: lấy kèm lúc liệt kê, không tốn thêm lần đọc đĩa
                if md.is_dir() { stack.push(p); continue; }
                let ext = p.extension().and_then(|x| x.to_str()).unwrap_or("").to_lowercase();
                if !EXTS.contains(&ext.as_str()) { continue; }
                let (sz, mt) = (md.len(), md.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs()));
                let t = match old.remove(&p) {
                    Some(mut t) if t.added == mt && (t.size == 0 || t.size == sz) => { if t.size == 0 { t.size = sz; changed = true; } t } // bản lưu cũ chưa có dung lượng: điền, không đọc tag
                    _ => { changed = true; read_track(&p) }
                };
                if first { batch.push(t); if batch.len() >= 200 { let _ = tx.send(ScanMsg::Batch(std::mem::take(&mut batch))); ctx.request_repaint(); } } else { out.push(t); }
            }
        }
        if first {
            if !batch.is_empty() { let _ = tx.send(ScanMsg::Batch(batch)); }
            let _ = tx.send(ScanMsg::Done);
        } else {
            if !old.is_empty() || out.len() != old_n { changed = true; } // có file bị xóa / thêm
            let _ = tx.send(ScanMsg::Full(if changed { out } else { Vec::new() }, changed));
        }
        ctx.request_repaint();
    });
    rx
}

/// v0.8.59: quét thư mục Google Drive (library/gdrive.rs): liệt kê qua Drive API, đọc tag bằng đoạn đầu / cuối file (HTTP Range), không tải file về máy. Cùng cách tăng dần như quét máy: bài chưa đổi (cùng ngày sửa + dung lượng) dùng lại nguyên.
fn spawn_drive(fid: String, ctx: egui::Context, known: Vec<Track>) -> Receiver<ScanMsg> {
    let (tx, rx) = unbounded();
    thread::spawn(move || {
        crate::platform::shell::low_priority();
        let first = known.is_empty();
        let old_n = known.len();
        let mut old: std::collections::HashMap<PathBuf, Track> = known.into_iter().map(|t| (t.path.clone(), t)).collect();
        super::musiccat::refresh(); // v1.1.15: danh mục tag + bìa do PC gửi lên Worker
        let items = match super::gdrive::list(&fid) {
            Ok(v) => v,
            Err(_) => { let _ = tx.send(if first { ScanMsg::Done } else { ScanMsg::Full(Vec::new(), false) }); ctx.request_repaint(); return; } // lỗi: giữ danh sách đang có, lý do hiện ở Cài đặt
        };
        super::offline::sync(&items); // v1.2.1: chép nhạc về máy (Android), chạy nền
        let (mut out, mut batch, mut changed) = (Vec::<Track>::new(), Vec::<Track>::new(), false);
        for it in items {
            let p = super::gdrive::track_path(&it);
            if let Some(e) = super::musiccat::find(&it.name, it.size) { // có trong danh mục PC: dùng luôn, không dò Drive
                let mut n = super::musiccat::track(&p, &e, it.mtime);
                if n.album.is_empty() && !it.album.is_empty() { n.album = crate::core::nfc::nfc_vi(&it.album); n.search = crate::core::fold::fold(&format!("{} {} {}", n.title, n.artist, n.album)); }
                match old.remove(&p) { Some(o) if o.title == n.title && o.artist == n.artist && o.album == n.album && o.dur == n.dur && o.added == n.added && o.size == n.size => {} _ => changed = true }
                if first { batch.push(n); if batch.len() >= 5 { let _ = tx.send(ScanMsg::Batch(std::mem::take(&mut batch))); ctx.request_repaint(); } } else { out.push(n); }
                continue;
            }
            let t = match old.remove(&p) {
                Some(t) if t.added == it.mtime && t.size == it.size && t.dur > 0.0 => t, // v1.1.14: bài chưa đọc được (thời lượng 0, do Drive từng chặn) thì quét lại, không nhớ mãi là "không tag"
                _ => {
                    changed = true;
                    let mut t = read_track_src(&p, super::gdrive::open_media(&p, true).ok(), it.size, it.mtime);
                    if t.album.is_empty() && !it.album.is_empty() { t.album = crate::core::nfc::nfc_vi(&it.album); t.search = crate::core::fold::fold(&format!("{} {} {}", t.title, t.artist, t.album)); }
                    t
                }
            };
            if first { batch.push(t); if batch.len() >= 5 { let _ = tx.send(ScanMsg::Batch(std::mem::take(&mut batch))); ctx.request_repaint(); } } else { out.push(t); } // v0.8.63: 5 bài / gói để thấy nhạc sớm
        }
        if first {
            if !batch.is_empty() { let _ = tx.send(ScanMsg::Batch(batch)); }
            let _ = tx.send(ScanMsg::Done);
        } else {
            if !old.is_empty() || out.len() != old_n { changed = true; }
            let _ = tx.send(ScanMsg::Full(if changed { out } else { Vec::new() }, changed));
        }
        ctx.request_repaint();
    });
    rx
}

fn read_track(p: &Path) -> Track {
    let md = std::fs::metadata(p).ok();
    let size = md.as_ref().map_or(0, |m| m.len());
    let added = md.and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
    read_track_src(p, File::open(p).ok().map(|f| Box::new(f) as Box<dyn MediaSource>), size, added)
}

/// v1.1.14: MP3 không khai thời lượng: đọc khung nhạc đầu tiên (sau thẻ ID3) lấy bitrate, thời lượng ~ (dung lượng - phần đầu) x 8 / bitrate. Đúng với CBR, gần đúng với VBR. 0 nếu không đọc được.
fn mp3_estimate(p: &Path, size: u64) -> f32 {
    use std::io::{Read, Seek, SeekFrom};
    let Ok(mut f) = super::gdrive::open_media(p, true) else { return 0.0 };
    let mut h = [0u8; 10];
    if f.read_exact(&mut h).is_err() { return 0.0; }
    let mut at = 0u64;
    if &h[..3] == b"ID3" { at = 10 + (((h[6] & 0x7f) as u64) << 21 | ((h[7] & 0x7f) as u64) << 14 | ((h[8] & 0x7f) as u64) << 7 | (h[9] & 0x7f) as u64) + if h[5] & 0x10 != 0 { 10 } else { 0 }; }
    if at >= size || f.seek(SeekFrom::Start(at)).is_err() { return 0.0; }
    let mut b = vec![0u8; 4096];
    let n = f.read(&mut b).unwrap_or(0);
    const V1L3: [u32; 15] = [0, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320];
    const V2L3: [u32; 15] = [0, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160];
    for i in 0..n.saturating_sub(4) {
        if b[i] != 0xFF || b[i + 1] & 0xE0 != 0xE0 { continue; }
        let (ver, layer, bi, sri) = ((b[i + 1] >> 3) & 3, (b[i + 1] >> 1) & 3, (b[i + 2] >> 4) as usize, (b[i + 2] >> 2) & 3);
        if ver == 1 || layer != 1 || bi == 0 || bi >= 15 || sri == 3 { continue; } // chỉ MPEG layer III
        let kbps = if ver == 3 { V1L3[bi] } else { V2L3[bi] };
        return ((size.saturating_sub(at + i as u64)) as f32 * 8.0 / (kbps as f32 * 1000.0)).max(0.0);
    }
    0.0
}

fn read_track_src(p: &Path, src: Option<Box<dyn MediaSource>>, size: u64, added: u64) -> Track {
    let (mut title, mut artist, mut album, mut dur) = (String::new(), String::new(), String::new(), 0.0_f32);
    let (mut bits, mut sr, mut nom) = (0_u32, 0_u32, 0_u32);
    let (mut year, mut lossless) = (0_u16, false);
    let mut genre = String::new();
    if let Some(f) = src {
        let mss = MediaSourceStream::new(f, Default::default());
        let mut hint = Hint::new();
        if let Some(e) = p.extension().and_then(|e| e.to_str()) { hint.with_extension(e); }
        if let Ok(mut probed) = symphonia::default::get_probe().format(&hint, mss, &FormatOptions::default(), &MetadataOptions::default()) {
            let mut fmt = probed.format;
            if let Some(t) = fmt.default_track() {
                bits = t.codec_params.bits_per_sample.unwrap_or(0);
                sr = t.codec_params.sample_rate.unwrap_or(0);
                // Một số file ALAC (M4A) khai tần số lấy mẫu sai ở phần đầu (vd. 1 Hz): lấy lại từ "magic cookie" (byte 20-23, big-endian) -> hết thời lượng khổng lồ làm hỏng thanh tua.
                if t.codec_params.codec == CODEC_TYPE_ALAC && !(8000..=768000).contains(&sr) {
                    if let Some(ed) = &t.codec_params.extra_data { if ed.len() >= 24 { let c = u32::from_be_bytes([ed[20], ed[21], ed[22], ed[23]]); if (8000..=768000).contains(&c) { sr = c; } } }
                }
                // ALAC (M4A): symphonia không báo bit -> lấy từ "magic cookie" (byte 5 = độ sâu bit); kbps hiển thị = danh nghĩa như app cũ (tần số x bit x số kênh)
                if bits == 0 && t.codec_params.codec == CODEC_TYPE_ALAC {
                    if let Some(ed) = &t.codec_params.extra_data { if ed.len() >= 24 { bits = ed[5] as u32; } }
                }
                if t.codec_params.codec == CODEC_TYPE_ALAC && bits > 0 {
                    nom = sr * bits * t.codec_params.channels.map_or(2, |c| c.count() as u32) / 1000;
                }
                lossless = t.codec_params.codec == CODEC_TYPE_FLAC || t.codec_params.codec == CODEC_TYPE_ALAC;
                if let (Some(n), true) = (t.codec_params.n_frames, sr >= 8000) { dur = n as f32 / sr as f32; }
            }
            let mut grab = |tags: &[symphonia::core::meta::Tag]| {
                for t in tags {
                    let v = crate::core::nfc::nfc_vi(&t.value.to_string()); // ghép dấu tiếng Việt rời
                    match t.std_key {
                        Some(StandardTagKey::TrackTitle) if title.is_empty() => title = v,
                        Some(StandardTagKey::Artist) if artist.is_empty() => artist = v,
                        Some(StandardTagKey::Album) if album.is_empty() => album = v,
                        Some(StandardTagKey::Genre) if genre.is_empty() => genre = v.trim().to_string(),
                        Some(StandardTagKey::Date) | Some(StandardTagKey::ReleaseDate) | Some(StandardTagKey::OriginalDate) if year == 0 => {
                            year = v.trim().get(..4).and_then(|y| y.parse::<u16>().ok()).filter(|y| (1900..=2100).contains(y)).unwrap_or(0);
                        }
                        _ => {}
                    }
                }
            };
            if let Some(r) = fmt.metadata().current() { grab(r.tags()); }
            if let Some(m) = probed.metadata.get() { if let Some(r) = m.current() { grab(r.tags()); } }
        }
    }
    if dur <= 0.0 && size > 0 && p.extension().and_then(|e| e.to_str()).map_or(false, |e| e.eq_ignore_ascii_case("mp3")) { dur = mp3_estimate(p, size); } // v1.1.14: MP3 không có Xing: ước tính theo dung lượng / bitrate
    if dur > 43200.0 { dur = 0.0; } // thời lượng > 12 giờ là dữ liệu hỏng: coi như không rõ
    if sr < 8000 { sr = 0; }
    if title.is_empty() { title = crate::core::nfc::nfc_vi(p.file_stem().and_then(|s| s.to_str()).unwrap_or("?")); }
    if artist.is_empty() { artist = "Không rõ nghệ sĩ".into(); }
    let search = crate::core::fold::fold(&format!("{} {} {}", title, artist, album)); // không dấu, chữ thường
    let fmt = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_uppercase();
    if fmt == "WAV" || fmt == "FLAC" { lossless = true; } // dự phòng khi codec không đọc được
    let mut parts: Vec<String> = Vec::new();
    if bits > 0 { parts.push(format!("{} bit", bits)); }
    if sr > 0 { parts.push(if sr % 1000 == 0 { format!("{} kHz", sr / 1000) } else { format!("{:.1} kHz", sr as f32 / 1000.0) }); }
    if nom > 0 { parts.push(format!("{} kbps", nom)); }
    else if dur > 1.0 {
        if size > 0 { parts.push(format!("{} kbps", (size as f32 * 8.0 / dur / 1000.0).round() as u32)); }
    }
    let info = parts.join(" · ");
    Track { size, path: p.to_path_buf(), dur_text: fmt_time(dur.round()), title, artist, album, dur, search, fmt, info, year, genre, lossless, added }
}
