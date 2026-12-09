//! Thuộc: phím tắt. Làm: khai báo phím MỘT nơi. Không làm: xử lý hành động (app.rs).
use egui::Key;
/// Phím 1-4 theo 4 chấm = trang 1-4 (Trang chủ, trang 5 đã bỏ). Khớp DAC_TA_TINH_NANG mục Phím tắt.
pub const PAGE_KEYS: [Key; 4] = [Key::Num1, Key::Num2, Key::Num3, Key::Num4];
pub const SETTINGS_KEY: Key = Key::Backtick;
pub const EDIT_UI_KEY: Key = Key::Backtick; // Shift + `: bật / tắt Tùy chỉnh giao diện (trang Đang phát)
pub const PLAY_PAUSE_KEY: Key = Key::Space;
pub const CLOSE_KEY: Key = Key::Escape;
pub const BACK_KEY: Key = Key::BrowserBack; // v1.1.10: nút Back của Android = Esc (đóng bảng mở sau cùng) rồi Backspace (về trang trước)
pub const MINI_KEY: Key = Key::M; // M: bật / tắt Mini-Player
pub const SEEK_BACK_KEY: Key = Key::ArrowLeft; // ←: lùi 5 giây
pub const SEEK_FWD_KEY: Key = Key::ArrowRight; // →: tới 5 giây
pub const SEEK_STEP: f32 = 5.0;
pub const PERF_KEY: Key = Key::P; // Ctrl+Shift+P: bật / tắt khung đo CPU + thời gian khung hình
pub const SLOT_PREV_KEY: Key = Key::PageUp; // PageUp: chuyển sang ô Cấu hình đang bật phía trước
pub const SLOT_NEXT_KEY: Key = Key::PageDown; // PageDown: chuyển sang ô Cấu hình đang bật kế tiếp
pub const READER_FULL_KEY: Key = Key::F; // v0.7.2: trong Trình đọc COMIC, F = bật / tắt toàn màn hình CẢ DESKTOP (mở chương KHÔNG tự toàn màn hình)
pub const REFRESH_KEY: Key = Key::F5; // F5: làm mới trang COMIC đang mở (Khám phá, Theo dõi) như trình duyệt
pub const SRC_KEY: Key = Key::Tab; // v0.8.5: Tab (trang Khám phá / Theo dõi): đổi qua lại nguồn Góc Truyện <-> HentaiVnx
pub const QUICK_KEY: Key = Key::K; // Ctrl+K: Tìm nhanh

#[cfg(test)]
mod tests {
    #[test]
    fn four_keys() { assert_eq!(super::PAGE_KEYS.len(), 4); }
}
