//! Thuộc: Thư viện nhạc. Làm: nhớ Cutoff / DR / ReplayGain của từng bài đã soi phổ (techcache.json, khóa theo đường dẫn + cỡ + ngày sửa file) để lần sau hiện ngay, không phải chờ. Không làm: soi phổ (audio/analyze.rs), vẽ chip (ui/now/now_page.rs).
use crate::audio::analyze::{Report, Verdict};
use crate::core::paths;
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, path::Path};

const VER: u32 = 1;

#[derive(Clone, Serialize, Deserialize)]
pub struct Tech { pub sz: u64, pub mt: u64, pub cutoff: f32, pub dr: Option<f32>, pub rg_db: Option<f32>, pub rg_peak: Option<f32> }

impl Tech {
    /// "22.1 kHz"
    pub fn cutoff_text(&self) -> String { format!("{:.1} kHz", self.cutoff / 1000.0) }
}

#[derive(Serialize, Deserialize)]
struct File { ver: u32, map: HashMap<String, Tech> }

#[derive(Default)]
pub struct TechCache { map: HashMap<String, Tech>, dirty: bool }

/// (cỡ file, ngày sửa tính bằng giây) để biết file có bị đổi không.
fn stamp(p: &Path) -> Option<(u64, u64)> {
    let m = std::fs::metadata(p).ok()?;
    let mt = m.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs();
    Some((m.len(), mt))
}

impl TechCache {
    pub fn load() -> Self {
        let map = std::fs::read_to_string(paths::techcache_file()).ok()
            .and_then(|s| serde_json::from_str::<File>(&s).ok())
            .filter(|f| f.ver == VER).map(|f| f.map).unwrap_or_default();
        Self { map, dirty: false }
    }

    /// Thông số đã nhớ của bài (chỉ khi file chưa bị đổi). Có đọc thông tin file: chỉ gọi khi đổi bài, không gọi mỗi khung hình.
    pub fn get(&self, p: &Path) -> Option<Tech> {
        let t = self.map.get(p.to_string_lossy().as_ref())?;
        let (sz, mt) = stamp(p)?;
        if t.sz == sz && t.mt == mt { Some(t.clone()) } else { None }
    }

    /// Nhớ kết quả soi phổ (bỏ qua bài soi lỗi).
    pub fn put(&mut self, p: &Path, r: &Report) {
        if r.verdict == Verdict::Err { return; }
        let Some((sz, mt)) = stamp(p) else { return };
        self.map.insert(p.to_string_lossy().to_string(), Tech { sz, mt, cutoff: r.cutoff, dr: r.dr, rg_db: r.rg_db, rg_peak: r.rg_peak });
        self.dirty = true;
    }

    /// Bài này đã có thông số hợp lệ (file chưa đổi)?
    pub fn has(&self, p: &Path) -> bool { self.get(p).is_some() }

    /// Ghi ra đĩa (gộp với mục người khác đã ghi); gọi trong luồng nền.
    pub fn save_now(&mut self) {
        self.dirty = false;
        let p = paths::techcache_file();
        if let Some(d) = p.parent() { let _ = std::fs::create_dir_all(d); }
        let mut map = std::fs::read_to_string(&p).ok().and_then(|s| serde_json::from_str::<File>(&s).ok()).filter(|f| f.ver == VER).map(|f| f.map).unwrap_or_default();
        for (k, v) in &self.map { map.insert(k.clone(), v.clone()); }
        if let Ok(s) = serde_json::to_string(&File { ver: VER, map }) {
            let tmp = p.with_extension("json.tmp");
            if std::fs::write(&tmp, s).is_ok() { let _ = std::fs::rename(&tmp, &p); }
        }
    }

    /// Ghi ra đĩa ở luồng nền khi có thay đổi (gọi lúc rảnh).
    pub fn save_if_dirty(&mut self) {
        if !self.dirty { return; }
        let mut c = TechCache { map: self.map.clone(), dirty: true };
        self.dirty = false;
        std::thread::spawn(move || c.save_now());
    }
}
