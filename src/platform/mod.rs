pub mod perf;
pub mod media;
pub mod runner;
pub mod tray;
pub mod shell;
pub mod clip;
pub mod filedlg;
pub mod webfetch;
#[cfg(not(windows))]
pub mod proxy; // Android: lấy truyện qua Worker (v0.8.55)
#[cfg(target_os = "android")]
pub mod update; // tự cập nhật Android (v0.8.50)
