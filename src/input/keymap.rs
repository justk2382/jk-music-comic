//! Thuộc: phím tắt. Làm: khai báo phím MỘT nơi. Không làm: xử lý hành động (app.rs).
use eframe::egui::Key;
/// Phím 1-6 theo 6 chấm. (Phím 7 = Công cụ: làm ở Đợt 5.) Khớp DAC_TA_TINH_NANG mục Phím tắt.
pub const PAGE_KEYS: [Key; 6] = [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6];
pub const SETTINGS_KEY: Key = Key::Backtick;
pub const CLOSE_KEY: Key = Key::Escape;

#[cfg(test)]
mod tests {
    #[test]
    fn six_keys() { assert_eq!(super::PAGE_KEYS.len(), 6); }
}
