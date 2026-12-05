# BẢN ĐỒ APP (JUST.K RS)

Trạng thái: chưa có mã Rust (mốc khởi tạo). Bản đồ này nối chức năng app cũ (web 3.3.11) với module Rust dự kiến, để khi dựng không sót việc. Sau mỗi lượt sửa code phải sinh lại (A6).

| Chức năng | Mã app cũ (tham chiếu) | Module Rust dự kiến | Đợt | Trạng thái |
|---|---|---|---|---|
| Thanh tab, 6 chấm, nút cửa sổ | `web/src/index_shell.html`, `web/js/music/p5.js`, `css/topside/tb_nav.css` | `ui/common/tabbar.rs`, `platform/window.rs` | 0 | Chưa làm |
| Theme xám trong / Tối / Sáng | `css/core/d2.css`, `frame.css`, `js/settings/theme_apply.js` | `ui/common/theme.rs` | 0 | Chưa làm |
| Icon, tooltip | `index.html`, `js/core/tip.js` | `ui/common/icon.rs`, `tooltip.rs` | 0 | Chưa làm |
| Cấu hình, phím tắt | `modules/core/defaults.py`, `js/core/keybind.js`, `keymap.js` | `core/config.rs`, `defaults.rs`, `app.rs` | 0 | Chưa làm |
| Phát nhạc, hàng đợi, ngẫu nhiên thông minh | `modules/music/play_web.py`, `nav_web.py`, `stream_player.py`, `sp_*.py` | `audio/engine.rs`, `decode.rs`, `output.rs` | 1 | Chưa làm |
| Thanh phát | `js/music/barmq.js`, `bar_cover.js` | `ui/common/widgets.rs` (bar) | 1 | Chưa làm |
| Thư viện nhạc (danh sách, cây, album) | `modules/library/*`, `js/library/lib_core.js`, `lib_tree.js`, `lib_albums.js` | `ui/library/*`, `library/scan.rs`, `tags.rs`, `index.rs`, `thumbs.rs` | 1 | Chưa làm |
| Đang phát | `pages/now.html`, `js/player/np_panel.js` | `ui/now/now_page.rs` | 1 | Chưa làm |
| Thiết bị, EQ, ReplayGain, Crossfade, Gapless | `modules/music/sp_dsp.py`, `sp_device.py`, `rg_web.py`, `sp_transport.py`, `js/music/audio_center.js` | `audio/eq.rs`, `replaygain.rs`, `crossfade.rs`, `devices.rs` | 2 | Chưa làm |
| Mini-Player, khay, phím media | `js/music/mini.js`, `modules/music/media_keys_web.py` | `platform/tray.rs`, `media_keys.rs`, `window.rs` | 2 | Chưa làm |
| Danh sách phát, Đã thích, Nghệ sĩ | `modules/library/playlist_web.py`, `modules/artist/*`, `pages/pl.html`, `artist*.html` | `ui/library/playlist.rs`, `artist.rs` | 2 | Chưa làm |
| Tìm nhanh | `modules/music/search_web.py` | `ui/common/widgets.rs` (search) | 2 | Chưa làm |
| Trang chủ | `pages/home.html`, `js/home/*`, `css/home/home_fit.css`, `home_hero.css`, `modules/home/home_web.py` | `ui/home/*` | 3 | Chưa làm |
| COMIC: nguồn, cache, đồng bộ, đăng nhập | `modules/comic/cm_gtt.py`, `cm_lib_web.py`, `cm_cover_web.py`, `cm_meta_web.py`, `cm_push_web.py`, `cm_hist_sync.py`, `cm_mobile_login.py` | `comic/api.rs`, `cache.rs`, `follow.rs`; `auth.rs`, `sync.rs` hoãn | 4 / 4b | Chưa làm |
| COMIC: Khám phá, Theo dõi, truyện, Trình đọc, bình luận | `js/comic/cm_app.js`, `cm_lists.js`, `cm_cmt.js`, `cm_mini.js`, `cm_tune.js`, `modules/comic/cm_cmt.py` | `ui/comic/*` | 4 | Chưa làm |
| Lịch sử, thống kê | `pages/hist.html`, `js/home/home_hist.js` | — | — | **BỎ** (đã chốt) |
| Sửa tag, Soi phổ, Cắt, Ghép, Sắp xếp, Thể loại | `modules/music/spec_*.py`, `modules/lossless/*`, `modules/cut`, `merge`, `organizer`, `genre`, `js/tag/*` | `tools/*` | 5 | Giữ (đã chốt) |
| Lời bài hát, Karaoke | `modules/lyrics/*`, `js/lyrics/*` | `ui/now/lyrics.rs` | 5 | Giữ (đã chốt) |
| Cài đặt, sao lưu | `js/settings/*`, `modules/settings/cfg_backup_web.py` | `ui/settings/*` | 0-5 | Chưa làm |
| Tải nhạc (Telegram) | `modules/telegram/*`, `js/telegram/*` | — | — | **BỎ** |
| Phổ tần trực tiếp, Worker / điện thoại / Android | `modules/music/live_web.py`, `tools/mobile_*`, `web/mobile/` | — | — | **BỎ** (đã chốt) |
| Fluid, 3D, Mica / Kính, hiệu ứng, kéo thả bố cục | `js/core/fluid.js`, `js/music/vfx.js`, `ui_free.js`, `ui_layout_*.js` | — | — | **BỎ** |

## Trạng thái mã hiện tại (v0.0.1, Đợt 0; chưa biên dịch)
| Chức năng | File |
|---|---|
| Khởi động / cửa sổ | src/main.rs |
| Điều hướng, phím, Cài đặt tối thiểu | src/app.rs |
| Cấu hình, mặc định, đường dẫn dữ liệu | src/core/{config,defaults,paths}.rs |
| Phím tắt | src/input/keymap.rs |
| Theme, font | src/ui/common/theme.rs |
| Thanh tab + 6 chấm + nút cửa sổ | src/ui/common/tabbar.rs |
| Icon (vẽ nét), tooltip | src/ui/common/{icon,tooltip}.rs |
Các trang (Trang chủ... Chương đang đọc) mới là khung trống ghi tên trang.

