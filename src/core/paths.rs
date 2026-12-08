//! Thuộc: cấu hình. Làm: thư mục dữ liệu RIÊNG của app (không đụng data/ app cũ). Không làm: đọc/ghi nội dung.
use std::path::PathBuf;
pub fn data_dir() -> PathBuf {
    directories::ProjectDirs::from("vn", "justk", "JustKRS")
        .map(|d| d.data_dir().to_path_buf())
        .unwrap_or_else(|| PathBuf::from("justk_rs_data"))
}
pub fn config_file() -> PathBuf { data_dir().join("justk_rs.json") }
pub fn favorites_file() -> PathBuf { data_dir().join("favorites.json") }
pub fn playlists_file() -> PathBuf { data_dir().join("playlists.json") }
pub fn techcache_file() -> PathBuf { data_dir().join("techcache.json") }
pub fn library_cache_file() -> PathBuf { data_dir().join("library_cache.json") }
pub fn comic_dir() -> PathBuf { data_dir().join("comic_cache") }
