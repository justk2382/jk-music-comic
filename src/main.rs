//! Thuộc: khởi động. Làm: tạo cửa sổ không viền, chạy App. Không làm: vẽ trang, cấu hình (xem app.rs, core/).
mod app;
mod core;
mod input;
mod ui;

fn main() -> eframe::Result<()> {
    let viewport = eframe::egui::ViewportBuilder::default()
        .with_title("just.k")
        .with_decorations(false)
        .with_inner_size([1280.0, 760.0])
        .with_min_inner_size([900.0, 560.0]);
    let opts = eframe::NativeOptions {
        viewport,
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    eframe::run_native("just.k", opts, Box::new(|cc| Ok(Box::new(app::App::new(cc)))))
}
