//! Thuộc: Thư viện nhạc. Làm: lưu / nạp danh sách bài đã quét (library_cache.json) để mở app là có ngay. Không làm: quét (scan.rs), vẽ UI.
use super::scan::Track;
use crate::core::paths;
use serde::{Deserialize, Serialize};

const CACHE_VER: u32 = 2; // tăng khi đổi cấu trúc Track

#[derive(Serialize, Deserialize)]
struct CacheFile { ver: u32, dir: String, tracks: Vec<Track> }

/// Nạp danh sách đã lưu nếu đúng thư mục nhạc đang chọn; sai / hỏng / khác phiên bản thì trả None (sẽ quét lại).
pub fn load(dir: &str) -> Option<Vec<Track>> {
    let s = std::fs::read_to_string(paths::library_cache_file()).ok()?;
    let c: CacheFile = serde_json::from_str(&s).ok()?;
    if c.ver != CACHE_VER || c.dir != dir || c.tracks.is_empty() { return None; }
    let mut v = c.tracks;
    for t in v.iter_mut() { let n = crate::core::nfc::nfc_vi; t.title = n(&t.title); t.artist = n(&t.artist); t.album = n(&t.album); t.genre = n(&t.genre); t.search = crate::core::fold::fold(&t.search); } // bản lưu cũ còn dấu: chuẩn hóa để gõ không dấu vẫn ra
    Some(v)
}

/// Ghi ở luồng nền (không chặn giao diện). Nhận bản sao danh sách.
pub fn save_async(dir: String, tracks: Vec<Track>) {
    std::thread::spawn(move || {
        let p = paths::library_cache_file();
        if let Some(d) = p.parent() { let _ = std::fs::create_dir_all(d); }
        let c = CacheFile { ver: CACHE_VER, dir, tracks };
        if let Ok(s) = serde_json::to_string(&c) {
            let tmp = p.with_extension("json.tmp");
            if std::fs::write(&tmp, s).is_ok() { let _ = std::fs::rename(&tmp, &p); }
        }
    });
}
