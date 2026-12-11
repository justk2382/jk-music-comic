//! Thuộc: gốc thư viện (dùng chung bản PC + Android). Làm: khai báo module; điểm vào Android `android_main`. Không làm: vẽ trang, cấu hình (xem platform/, app.rs, core/).
pub mod app;
pub mod audio;
pub mod comic;
pub mod core;
pub mod extensions;
pub mod input;
pub mod library;
pub mod platform;
pub mod player;
pub mod ui;

/// Điểm vào Android (NativeActivity). Chỉ biên dịch khi build Android; bản PC dùng src/main.rs.
#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: android_activity::AndroidApp) {
    platform::runner::run_android(app);
}
