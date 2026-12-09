//! Thuộc: cấu hình. Làm: đọc/ghi justk_rs.json. Không làm: giá trị mặc định (defaults.rs), vẽ UI.
use super::{defaults, paths};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::Path};

/// Bố cục tùy chỉnh trang Đang phát: mã khối -> [dời x, dời y, cỡ %]; vạch căn chỉnh; lưới.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct NowUi { pub layout: BTreeMap<String, [f32; 3]>, pub guides: bool, pub grid: u8, pub ly_rules: String, pub ly_del: String }
impl Default for NowUi { fn default() -> Self { Self { layout: BTreeMap::new(), guides: defaults::NOW_GUIDES, grid: defaults::NOW_GRID, ly_rules: defaults::LY_RULES.into(), ly_del: defaults::LY_DEL.into() } } }

/// v0.6.15: Tùy chỉnh giao diện COMIC (Khám phá + cửa sổ truyện), theo cm_tune.js app cũ (G.list, G.detail).
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct ComicUi { pub cw: f32, pub ar: f32, pub gap: f32, pub hv: u8, pub fs: u16, pub dw: f32, pub dh: u8, pub dcv: f32, pub rw: u8, pub rwf: u8, pub dfs: u16, pub rg: u8, pub rb: u8, pub rbg: u8, pub rc: bool, pub chw: f32, pub cfs: u16, pub rs: u16, pub rfs: u16 }
impl ComicUi {
    /// v0.7.0: mặc định riêng của Theo dõi (app cũ cm_tune.js G.lib = G.list: bìa cao 150%, khoảng cách 14 px).
    pub fn lib() -> Self { Self { ar: 150.0, gap: 14.0, ..Self::default() } }
}
impl Default for ComicUi { fn default() -> Self { Self { cw: defaults::COMIC_CW, ar: defaults::COMIC_AR, gap: defaults::COMIC_GAP, hv: defaults::COMIC_HV, fs: defaults::COMIC_FS, dw: defaults::COMIC_DW, dh: defaults::COMIC_DH, dcv: defaults::COMIC_DCV, rw: defaults::COMIC_RW, rwf: defaults::COMIC_RWF, dfs: defaults::COMIC_DFS, rg: defaults::COMIC_RG, rb: defaults::COMIC_RB, rbg: defaults::COMIC_RBG, rc: defaults::COMIC_RC, chw: defaults::COMIC_CHW, cfs: defaults::COMIC_CFS, rs: defaults::COMIC_RS, rfs: defaults::COMIC_RFS } } }

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Config {
    pub cm_ui: ComicUi, // Tùy chỉnh giao diện COMIC
    pub cm_fl: ComicUi, // Tùy chỉnh lưới trang Theo dõi (chỉ dùng cw, ar, gap, hv, fs)
    pub theme: String,
    pub ui_scale: f32,
    pub page: usize,
    pub music_dir: String,
    pub drive_folder: String, // v0.8.59: liên kết / mã thư mục Google Drive (rỗng = dùng biến lúc dựng APK hoặc nhạc trên máy)
    pub drive_key: String,    // khóa Drive API (rỗng = dùng biến lúc dựng APK)
    pub volume: f32,
    pub shuffle: bool,
    pub repeat: u8,
    pub thumb_cap: usize,
    pub cover_px: u16,
    pub show_year: bool,
    pub device: String,
    pub eq_on: bool,
    pub crossfeed: bool, // trộn nhẹ hai kênh cho tai nghe
    pub eq_gains: [i32; 10],
    pub eq_pre: i32,
    pub replaygain: bool,
    pub rg_mode: u8,    // 0 Track / 1 Album / 2 Auto
    pub rg_target: i32, // mức mục tiêu LUFS: -23 / -18 / -16 / -14
    pub rg_pre: f32,    // pre-amp dB (-6..6)
    pub rg_clip: bool,  // chống vỡ tiếng
    pub gapless: bool,
    pub crossfade: u8, // giây chồng bài (0 = tắt)
    pub cf_len: u8,    // số giây nhớ để bật lại Crossfade (mặc định 4 như app cũ)
    pub tray_close: bool,
    pub fps_cap: bool, // tự giới hạn 60 khung/giây (áp dụng ngay)
    pub mica: bool, // nền Mica xám trong suốt nhẹ (áp dụng khi mở lại app)
    pub glass_veil: u8, // độ phủ tối của kính 0-60 (%), như app cũ --glass-veil
    pub dens_tab: u8, // độ đậm nền thanh tab (% so với mặc định, chỉ khi nền kính)
    pub dens_page: u8, // độ đậm khung trang (%)
    pub dens_bar: u8, // độ đậm khung thanh phát (%)
    pub show_times: bool, // hiện hai số thời gian đầu / cuối thanh tua
    pub seek_color: bool, // thanh tua theo màu bìa
    pub cover_tint: bool, // màu nền ngả theo bìa bài đang phát
    pub now_ui: NowUi,
    pub audio_mode: u8, // chế độ đầu ra: 0 Exclusive (Bit-Perfect) / 1 Exclusive + DSP / 2 Shared (mặc định)
    pub fs_bar: u16, // cỡ chữ vùng Thanh phát (%)
    pub fs_now: u16, // cỡ chữ vùng trang Đang phát (%, không gồm lời)
    pub last_pos: f32, // giây đã nghe của bài gần nhất (lưu mỗi ~5 giây)
    pub win_lock: bool, // khóa cửa sổ: không di chuyển / đổi cỡ (Cài đặt > Cửa sổ)
    pub win_saved: bool, // đã bấm "Lưu kích thước & vị trí cửa sổ" (Cài đặt)
    pub win_x: i32,
    pub win_y: i32,
    pub win_w: u32,
    pub win_h: u32,
    pub cur_slot: u8, // ô Cấu hình đang dùng (0 = chưa chọn); mở app lên theo ô này (cỡ + vị trí cửa sổ)
    pub slot_on: [bool; 3], // ô Cấu hình nào đang BẬT (tắt thì không Dùng / không chuyển bằng PageUp-PageDown)
    pub last_track: String, // đường dẫn bài nghe gần nhất (mở app lên chọn sẵn, bấm Phát là nghe)
}
impl Default for Config {
    fn default() -> Self {
        Self { cm_ui: ComicUi::default(), cm_fl: ComicUi::lib(), audio_mode: 2, theme: defaults::THEME.into(), ui_scale: defaults::UI_SCALE, page: defaults::PAGE, music_dir: defaults::MUSIC_DIR.into(), drive_folder: String::new(), drive_key: String::new(), volume: defaults::VOLUME, shuffle: defaults::SHUFFLE, repeat: defaults::REPEAT, thumb_cap: defaults::THUMB_CAP, cover_px: defaults::COVER_PX, show_year: defaults::SHOW_YEAR, device: defaults::DEVICE.into(), eq_on: false, crossfeed: false, eq_gains: [0; 10], eq_pre: 0, replaygain: defaults::REPLAYGAIN, rg_mode: defaults::RG_MODE, rg_target: defaults::RG_TARGET, rg_pre: 0.0, rg_clip: defaults::RG_CLIP, gapless: defaults::GAPLESS, crossfade: defaults::CROSSFADE, cf_len: defaults::CF_LEN, tray_close: defaults::TRAY_CLOSE, fps_cap: defaults::FPS_CAP, mica: defaults::MICA, glass_veil: defaults::GLASS_VEIL, show_times: defaults::SHOW_TIMES, dens_tab: defaults::DENS, dens_page: defaults::DENS, dens_bar: defaults::DENS, seek_color: defaults::SEEK_COLOR, cover_tint: defaults::COVER_TINT, now_ui: NowUi::default(), fs_bar: defaults::FS_ZONE, fs_now: defaults::FS_ZONE, last_pos: 0.0, win_lock: defaults::WIN_LOCK, win_saved: false, win_x: defaults::WIN_X, win_y: defaults::WIN_Y, win_w: defaults::WIN_W as u32, win_h: defaults::WIN_H as u32, last_track: String::new(), slot_on: [true; 3], cur_slot: 0 }
    }
}
impl Config {
    pub fn load() -> Self { Self::load_from(&paths::config_file()) }
    pub fn load_from(p: &Path) -> Self {
        let mut c: Self = std::fs::read_to_string(p).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        if cfg!(target_os = "android") && c.music_dir.is_empty() { c.music_dir = "/storage/emulated/0/Music".into(); } // v0.8.58: điện thoại không có ô nhập đường dẫn
        c
    }
    pub fn save(&self) { let _ = self.save_to(&paths::config_file()); }
    pub fn save_to(&self, p: &Path) -> std::io::Result<()> {
        if let Some(d) = p.parent() { std::fs::create_dir_all(d)?; }
        std::fs::write(p, serde_json::to_string_pretty(self).unwrap_or_default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip_and_default() {
        let p = std::env::temp_dir().join("justk_rs_test_cfg.json");
        let mut c = Config::default();
        c.theme = "toi".into();
        c.save_to(&p).unwrap();
        assert_eq!(Config::load_from(&p), c);
        std::fs::write(&p, "{hong").unwrap();
        assert_eq!(Config::load_from(&p), Config::default());
        let _ = std::fs::remove_file(&p);
    }
}
