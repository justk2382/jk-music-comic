//! Thuộc: Thư viện nhạc. Làm: tập bài yêu thích (Thích) lưu favorites.json cạnh cấu hình, ghi ở luồng nền. Không làm: vẽ UI, phát nhạc.
use crate::core::paths;
use std::{collections::HashSet, path::{Path, PathBuf}};

pub struct Favs {
    set: HashSet<PathBuf>,
    pub ver: u32, // tăng mỗi khi đổi, để Thư viện lọc lại khi đang xem "Đã thích"
}

impl Favs {
    pub fn load() -> Self {
        let v: Vec<String> = std::fs::read_to_string(paths::favorites_file()).ok()
            .and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        Self { set: v.into_iter().map(PathBuf::from).collect(), ver: 0 }
    }
    pub fn has(&self, p: &Path) -> bool { self.set.contains(p) }
    pub fn toggle(&mut self, p: &Path) {
        if !self.set.remove(p) { self.set.insert(p.to_path_buf()); }
        self.ver += 1;
        self.save();
    }
    fn save(&self) {
        let mut v: Vec<String> = self.set.iter().map(|p| p.to_string_lossy().into_owned()).collect();
        v.sort();
        std::thread::spawn(move || {
            let p = paths::favorites_file();
            if let Some(d) = p.parent() { let _ = std::fs::create_dir_all(d); }
            if let Ok(s) = serde_json::to_string(&v) {
                let tmp = p.with_extension("json.tmp");
                if std::fs::write(&tmp, s).is_ok() { let _ = std::fs::rename(&tmp, &p); }
            }
        });
    }
}
