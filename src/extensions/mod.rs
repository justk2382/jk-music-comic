//! Thuộc: Kho tiện ích (Extension Repository). Làm: khai báo các phần của bộ máy quản lý kho + tiện ích (đọc kho, cài / gỡ / cập nhật, kiểm tra SHA256, lưu trạng thái). Không làm: chạy mã tiện ích, tiện ích cụ thể nào (giai đoạn này chưa có), vẽ giao diện (ui/settings/ext_view.rs).
//! Độc lập với Thư viện nhạc / COMIC: không đọc ghi dữ liệu của chức năng khác, dữ liệu nằm trong thư mục `extensions/` của app (core/paths.rs `ext_dir`).
pub mod hub;
pub mod model;
pub mod net;
pub mod store;
pub mod ver;
