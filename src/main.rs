//! Thuộc: khởi động bản PC. Làm: chạy khung chạy cửa sổ; không mở cửa sổ cmd đen kèm app (v1.2.20); lỗi giải mã đã được bắt lại thì không in ra. Không làm: vẽ trang, cấu hình (xem lib.rs, platform/, app.rs, core/).
#![cfg_attr(windows, windows_subsystem = "windows")]
fn main() {
    // v1.2.20: rodio panic khi tua lúc mở file (symphonia.rs "Seek errors should not occur during initialization"); engine.rs đã bắt lại và chuyển sang symsrc nên chỉ bỏ dòng báo, lỗi khác vẫn in như cũ.
    let def = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |i| {
        let m = i.payload().downcast_ref::<String>().map(|s| s.as_str()).or_else(|| i.payload().downcast_ref::<&str>().copied()).unwrap_or("");
        if m.contains("Seek errors should not occur") || i.location().map_or(false, |l| l.file().contains("rodio")) { return; }
        def(i);
    }));
    justk_rs::platform::runner::run();
}
