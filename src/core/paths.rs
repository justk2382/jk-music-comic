//! Thuộc: cấu hình. Làm: thư mục dữ liệu RIÊNG của app (không đụng data/ app cũ). Không làm: đọc/ghi nội dung.
use std::path::PathBuf;
pub fn data_dir() -> PathBuf {
    #[cfg(target_os = "android")]
    { return PathBuf::from("/data/data/com.justk.rs/files/justk_rs"); } // Android: thư mục riêng của app (v0.8.41)
    #[cfg(not(target_os = "android"))]
    directories::ProjectDirs::from("vn", "justk", "JustKRS")
        .map(|d| d.data_dir().to_path_buf())
        .unwrap_or_else(|| PathBuf::from("justk_rs_data"))
}
pub fn config_file() -> PathBuf { data_dir().join("justk_rs.json") }
pub fn favorites_file() -> PathBuf { data_dir().join("favorites.json") }
pub fn playlists_file() -> PathBuf { data_dir().join("playlists.json") }
pub fn hirescache_file() -> PathBuf { data_dir().join("hirescache.json") } // v1.3.0: kết quả xác thực Hi-Res
pub fn library_cache_file() -> PathBuf { data_dir().join("library_cache.json") }
pub fn comic_dir() -> PathBuf { data_dir().join("comic_cache") }
pub fn ext_dir() -> PathBuf { data_dir().join("extensions") } // v1.3.12: Kho tiện ích (state.json, registry/, icons/, installed/)
