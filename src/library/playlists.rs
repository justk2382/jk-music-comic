//! Thuộc: Thư viện nhạc. Làm: các danh sách phát (tên + đường dẫn bài) lưu playlists.json cạnh cấu hình, ghi ở luồng nền. Không làm: vẽ UI (ui/library/lib_views.rs), phát nhạc.
use crate::core::paths;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Serialize, Deserialize)]
pub struct Playlist { pub name: String, pub tracks: Vec<PathBuf> }

pub struct Playlists {
    pub items: Vec<Playlist>,
    pub ver: u32, // tăng mỗi khi đổi, để Thư viện dựng lại chữ số bài và lọc lại
}

impl Playlists {
    pub fn load() -> Self {
        let items: Vec<Playlist> = std::fs::read_to_string(paths::playlists_file()).ok()
            .and_then(|s| serde_json::from_str(&crate::core::nfc::nfc_vi(&s)).ok()).unwrap_or_default();
        Self { items, ver: 0 }
    }
    fn changed(&mut self) {
        self.ver += 1;
        let v = self.items.clone();
        std::thread::spawn(move || {
            let p = paths::playlists_file();
            if let Some(d) = p.parent() { let _ = std::fs::create_dir_all(d); }
            if let Ok(s) = serde_json::to_string(&v) {
                let tmp = p.with_extension("json.tmp");
                if std::fs::write(&tmp, s).is_ok() { let _ = std::fs::rename(&tmp, &p); }
            }
        });
    }
    /// Tạo danh sách trống tên "Danh sách N" (không trùng); trả về chỉ số.
    pub fn new_list(&mut self) -> usize {
        let mut n = self.items.len() + 1;
        let name = loop {
            let c = format!("Danh sách {}", n);
            if !self.items.iter().any(|l| l.name == c) { break c; }
            n += 1;
        };
        self.items.push(Playlist { name, tracks: vec![] });
        self.changed();
        self.items.len() - 1
    }
    pub fn add(&mut self, k: usize, path: &Path) {
        if let Some(l) = self.items.get_mut(k) {
            if !l.tracks.iter().any(|x| x == path) { l.tracks.push(path.to_path_buf()); self.changed(); }
        }
    }
    pub fn remove(&mut self, k: usize, path: &Path) {
        if let Some(l) = self.items.get_mut(k) { l.tracks.retain(|x| x != path); self.changed(); }
    }
    /// Dời bài lên (delta < 0) hoặc xuống (delta > 0) một vị trí trong danh sách `k`.
    pub fn move_track(&mut self, k: usize, path: &Path, delta: i32) {
        if let Some(l) = self.items.get_mut(k) {
            if let Some(a) = l.tracks.iter().position(|x| x == path) {
                let b = a as i32 + delta;
                if b >= 0 && (b as usize) < l.tracks.len() { l.tracks.swap(a, b as usize); self.changed(); }
            }
        }
    }
    pub fn rename(&mut self, k: usize, name: &str) {
        let name = name.trim();
        if name.is_empty() { return; }
        if let Some(l) = self.items.get_mut(k) { l.name = name.to_string(); self.changed(); }
    }
    pub fn delete(&mut self, k: usize) {
        if k < self.items.len() { self.items.remove(k); self.changed(); }
    }
}
