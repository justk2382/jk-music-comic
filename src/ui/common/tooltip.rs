//! Thuộc: tooltip (A5.1). Làm: gắn tooltip tiếng Việt thống nhất. Không làm: nội dung từng nút (nằm ở nơi dùng, theo DAC_TA_TOOLTIP_ICON).
use eframe::egui::Response;
pub fn tip(r: Response, text: &str) -> Response { r.on_hover_text(text) }
