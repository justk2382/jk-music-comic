pub mod perf;
pub mod media;
pub mod runner;
pub mod tray;
pub mod shell;
pub mod clip;
pub mod filedlg;
pub mod webfetch;
pub mod link; // v1.1.7: đăng nhập điện thoại bằng mã 8 số
#[cfg(not(windows))]
pub mod proxy; // Android: lấy truyện qua Worker (v0.8.55)
#[cfg(target_os = "android")]
pub mod wake; // v1.2.2: giữ CPU thức khi tắt màn hình
#[cfg(target_os = "android")]
pub mod notify; // v1.2.8: bảng nhạc + tiến độ lưu nhạc trên màn hình khóa
#[cfg(target_os = "android")]
pub mod update; // tự cập nhật Android (v0.8.50)
