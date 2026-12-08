//! Thuộc: cấu hình. Làm: 3 ô lưu trọn bộ cài đặt + giao diện tùy chỉnh (justk_rs_slot1..3.json cạnh file cấu hình), nạp ô, áp ô lên cấu hình hiện tại. Không làm: áp dụng lên app đang chạy (app.rs), vẽ menu (ui/common/top_menus.rs).
use super::{config::Config, paths};
use std::path::PathBuf;

fn file(n: u8) -> PathBuf { paths::config_file().with_file_name(format!("justk_rs_slot{n}.json")) }

pub fn exists(n: u8) -> bool { file(n).is_file() }
pub fn save(n: u8, c: &Config) -> bool { c.save_to(&file(n)).is_ok() }
pub fn load(n: u8) -> Option<Config> { serde_json::from_str(&std::fs::read_to_string(file(n)).ok()?).ok() }

/// Áp ô lên cấu hình hiện tại. Giữ nguyên dữ liệu cá nhân và trạng thái đang nghe: thư mục nhạc, bài / vị trí gần nhất, trang đang xem, âm lượng, trộn / lặp, vị trí cửa sổ đã lưu.
pub fn apply(dst: &mut Config, mut src: Config) {
    src.music_dir = dst.music_dir.clone();
    src.last_track = dst.last_track.clone();
    src.last_pos = dst.last_pos;
    src.page = dst.page;
    src.volume = dst.volume;
    src.shuffle = dst.shuffle;
    src.repeat = dst.repeat;
    src.win_saved = dst.win_saved; src.win_x = dst.win_x; src.win_y = dst.win_y; src.win_w = dst.win_w; src.win_h = dst.win_h;
    src.cur_slot = dst.cur_slot;
    src.slot_on = dst.slot_on; // bật / tắt ô là thiết lập chung, không theo ô
    *dst = src;
}
