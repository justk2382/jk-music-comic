//! Thuộc: cấu hình. Làm: thư mục dữ liệu RIÊNG của app (không đụng data/ app cũ). Không làm: đọc/ghi nội dung.
use std::path::PathBuf;
pub fn data_dir() -> PathBuf {
    directories::ProjectDirs::from("vn", "justk", "JustKRS")
        .map(|d| d.data_dir().to_path_buf())
        .unwrap_or_else(|| PathBuf::from("justk_rs_data"))
}
pub fn config_file() -> PathBuf { data_dir().join("justk_rs.json") }
