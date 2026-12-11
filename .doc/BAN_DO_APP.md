# BẢN ĐỒ APP (JUST.K RS)

Trạng thái: chưa có mã Rust (mốc khởi tạo). Bản đồ này nối chức năng app cũ (web 3.3.11) với module Rust dự kiến, để khi dựng không sót việc. Sau mỗi lượt sửa code phải sinh lại (A6).

| Chức năng | Mã app cũ (tham chiếu) | Module Rust dự kiến | Đợt | Trạng thái |
|---|---|---|---|---|
| Thanh tab, 6 chấm, nút cửa sổ | `web/src/index_shell.html`, `web/js/music/p5.js`, `css/topside/tb_nav.css` | `ui/common/tabbar.rs`, `platform/window.rs` | 0 | Chưa làm |
| Theme xám trong / Tối / Sáng | `css/core/d2.css`, `frame.css`, `js/settings/theme_apply.js` | `ui/common/theme.rs` | 0 | Chưa làm |
| Ảnh bìa làm nền cửa sổ | — | — | — | — | **BỎ** (v0.0.66, theo yêu cầu người dùng; đã xóa cover_bg.rs và bản mờ 48x48 ở thumbs.rs) |
| Icon, tooltip | `index.html`, `js/core/tip.js` | `ui/common/icon.rs`, `tooltip.rs` | 0 | Chưa làm |
| Cấu hình, phím tắt | `modules/core/defaults.py`, `js/core/keybind.js`, `keymap.js` | `core/config.rs`, `defaults.rs`, `app.rs` | 0 | Chưa làm |
| Phát nhạc, hàng đợi, ngẫu nhiên thông minh | `modules/music/play_web.py`, `nav_web.py`, `stream_player.py`, `sp_*.py` | `audio/engine.rs`, `decode.rs`, `output.rs` | 1 | Chưa làm |
| Thanh phát | `js/music/barmq.js`, `bar_cover.js` | `ui/common/widgets.rs` (bar) | 1 | Chưa làm |
| Thư viện nhạc (danh sách, cây, album) | `modules/library/*`, `js/library/lib_core.js`, `lib_tree.js`, `lib_albums.js` | `ui/library/*`, `library/scan.rs`, `tags.rs`, `index.rs`, `thumbs.rs` | 1 | Chưa làm |
| Đang phát | `pages/now.html`, `js/player/np_panel.js` | `ui/now/now_page.rs` | 1 | Chưa làm |
- `src/ui/now/phone_now.rs` (v1.2.12, chỉ Android): trang Đang phát điện thoại theo ảnh mẫu: tiêu đề, bìa giữa (hé bìa trước / kế, chạm để chuyển), tên bài, thanh tua, 5 nút, nút Lời bài hát (lời thay chỗ bìa).
| Thiết bị, EQ, ReplayGain, Crossfade, Gapless | `modules/music/sp_dsp.py`, `sp_device.py`, `rg_web.py`, `sp_transport.py`, `js/music/audio_center.js` | `audio/eq.rs`, `replaygain.rs`, `crossfade.rs`, `devices.rs` | 2 | Chưa làm |
| Mini-Player, khay, phím media | `js/music/mini.js`, `modules/music/media_keys_web.py` | `platform/tray.rs`, `media_keys.rs`, `window.rs` | 2 | Chưa làm |
| Danh sách phát, Đã thích, Nghệ sĩ | `modules/library/playlist_web.py`, `modules/artist/*`, `pages/pl.html`, `artist*.html` | `ui/library/playlist.rs`; Nghệ sĩ: `ui/artist/*` | 2 | Nghệ sĩ: v0.0.75 phần 1 (chưa biên dịch); Danh sách phát / Đã thích: xem Thư viện |
| Tìm nhanh | `modules/music/search_web.py` | `ui/common/widgets.rs` (search) | 2 | Chưa làm |
| Trang chủ | `pages/home.html`, `js/home/*`, `css/home/home_fit.css`, `home_hero.css`, `modules/home/home_web.py` | — | — | **BỎ** (2026-12-07, QUY_TAC B12) |
| COMIC: nguồn, cache, đồng bộ, đăng nhập | `modules/comic/cm_gtt.py`, `cm_lib_web.py`, `cm_cover_web.py`, `cm_meta_web.py`, `cm_push_web.py`, `cm_hist_sync.py`, `cm_mobile_login.py` | `comic/api.rs` (mạng, `recent_multi` tải 3 trang song song v0.6.1; cache danh sách 240 truyện ở `comic/cache.rs`; nạp sẵn bìa `covers.rs::warm`; Cookie dán từ trình duyệt, trang truyện), `cache.rs` (recent / host / access / detail / follows), `covers.rs`, `follow.rs`; `auth.rs`, `sync.rs` hoãn | 4 / 4b | Một phần (v0.5.2): api.rs (Cập nhật gần đây), cache.rs (danh sách, tên miền, bìa đĩa), webfetch.rs (platform: trình duyệt nhúng khi bị 403, v0.5.16), covers.rs (nạp bìa nền 2 luồng + LRU; bìa lưu rộng ≤220 px, v0.5.14); còn chi tiết truyện, chương, theo dõi, đăng nhập |
| COMIC: Khám phá, Theo dõi, truyện, Trình đọc, bình luận | `js/comic/cm_app.js`, `cm_lists.js`, `cm_cmt.js`, `cm_mini.js`, `cm_tune.js`, `modules/comic/cm_cmt.py` | `ui/comic/*` (v0.6.3: `comments.rs` khung bình luận; `comic/cmt.rs` mạng bình luận) | 4 | Một phần (v0.5.3): `ui/comic/detail.rs` (cửa sổ truyện: bìa, thể loại, giới thiệu, lưới chương, Theo dõi cục bộ, Esc; bình luận + trình đọc chưa có) và `ui/comic/explore.rs` (bấm thẻ mở cửa sổ, hộp "Kết nối website" khi 403; v0.5.2: (lưới Khám phá, trang 4 / phím 4); còn cửa sổ truyện, bình luận, Theo dõi, Trình đọc |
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
| Thứ tự Esc (bảng mở sau cùng đóng trước) | src/input/esc.rs (đăng ký ở src/app.rs) |
| Theme, font | src/ui/common/theme.rs |
| Thanh tab + 5 chấm (trang 1-5) + nút cửa sổ | src/ui/common/tabbar.rs |
| Icon (vẽ nét), tooltip | src/ui/common/{icon,tooltip}.rs |
Các trang (Trang chủ... Chương đang đọc) mới là khung trống ghi tên trang.

## Cập nhật v0.0.2 (Đợt 1.1; chưa biên dịch)
| Chức năng | File |
|---|---|
| Luồng âm thanh (rodio) | src/audio/engine.rs |
| Quét thư mục + tag + thời lượng | src/library/scan.rs |
| Trạng thái phát, danh sách bài | src/player.rs |
| Thanh phát (đáy) | src/ui/common/playbar.rs |
| Trang Thư viện nhạc (phím 3) | src/ui/library/lib_page.rs |

## Cập nhật v0.0.4
| Khung chạy cửa sổ (winit + glutin + egui_glow) | src/platform/runner.rs |
| Khởi động | src/main.rs (chỉ gọi runner) |
| Android: đóng app thì tắt hẳn tiến trình (tránh màn trắng, v1.2.19) | java/com/justk/rs/KeepAlive.java (`watch`), src/platform/wake.rs (`watch_close`), runner.rs |

## Cập nhật v0.0.6 (chưa biên dịch)
| Chức năng | File | Ghi chú |
|---|---|---|
| Danh sách quét lưu sẵn | src/library/cache.rs | nạp lúc mở app, ghi nền khi quét xong |
| Bìa nhúng (đọc + thu nhỏ, luồng nền) | src/library/cover.rs | dùng cho trang Đang phát |
| Trang Đang phát (phím 2) | src/ui/now/now_page.rs | chưa có lời / Tiếp theo / Xem phổ |
| Trộn / Lặp / lịch sử bài | src/player.rs, ui/common/playbar.rs, icon.rs | lưu trong cấu hình |
| Mở File Explorer tại file | src/platform/shell.rs | chỉ Windows |
Trạng thái dòng "Phát nhạc, hàng đợi, ngẫu nhiên" ở bảng trên: đã làm một phần (phát, Trộn, Lặp); hàng đợi / ngẫu nhiên thông minh chưa làm. Dòng "Đang phát": đã làm một phần (bìa, thông tin).

## Cập nhật v0.0.7 (chưa biên dịch)
| Chức năng | File | Ghi chú |
|---|---|---|
| Bìa nhỏ (LRU, luồng nền) | src/library/thumbs.rs | dùng cho danh sách Thư viện + thanh phát |
| Danh sách Thư viện có bìa | src/ui/library/lib_page.rs | hàng 56 px |
| Bìa nhỏ ở thanh phát | src/ui/common/playbar.rs | bài đang phát |

## Cập nhật v0.0.8 (chưa biên dịch)
| Chức năng | File | Ghi chú |
|---|---|---|
| Thư viện: Album / Bài hát, cây Thư mục, lưới Album, trang album | src/ui/library/lib_page.rs | thiếu Phát / Trộn, lọc, A-Z, chuột phải |

## Cập nhật v0.0.10 (chưa biên dịch)
| Chức năng | File | Ghi chú |
|---|---|---|
| Hàng đợi (phát theo danh sách đang xem; Bài kế / Trước / Trộn / Lặp trong hàng đợi) | src/player.rs | `queue`, `qpos`, `play_in`, `play_list`; chưa có danh sách "Tiếp theo" hiển thị |
| Nút Phát / Trộn theo danh sách đang xem | src/ui/library/lib_page.rs | hàng đầu trang Thư viện |
Trạng thái dòng "Phát nhạc, hàng đợi, ngẫu nhiên thông minh": đã có hàng đợi theo danh sách đang xem; ngẫu nhiên thông minh, thêm vào hàng chờ, xem hàng đợi chưa làm.

## Cập nhật v0.0.12 (chưa biên dịch)
| Chức năng | File | Ghi chú |
|---|---|---|
| Tiếp theo (5 bài sắp phát, bấm để phát ngay) | src/ui/now/now_page.rs, src/player.rs (`upcoming`, `pending`) | khớp với Bài kế khi Trộn |
| Chuột phải bài: Phát tiếp theo / Thêm vào hàng chờ / Hiện trong thư mục | src/ui/library/lib_page.rs, src/player.rs (`queue_next`, `queue_add`) | chỉ ở danh sách bài, chưa ở lưới Album |
Dòng "Phát nhạc, hàng đợi": hàng đợi có hiển thị (Tiếp theo) và thêm vào hàng chờ; ngẫu nhiên thông minh chưa làm.

## Cập nhật v0.0.13 (chưa biên dịch)
| Chức năng | File | Ghi chú |
|---|---|---|
| Sắp xếp album (ô chọn), bài hát (mặc định ca sĩ -> album -> tên bài, đổi bằng bấm tiêu đề cột), cột A-Z, chuột phải album (Phát / Trộn album) | src/ui/library/lib_page.rs | chưa có thập niên, chất lượng, Năm trên bìa, Cỡ bìa, Bài trùng |

## Cập nhật v0.0.14 (chưa biên dịch)
| Chức năng | File | Ghi chú |
|---|---|---|
| Thích (lưu favorites.json) | src/library/favs.rs, src/core/paths.rs, src/player.rs (`favs`) | khóa = đường dẫn file |
| Tim: thanh phát, Đang phát, hàng bài Thư viện | src/ui/common/{icon,playbar}.rs, src/ui/now/now_page.rs, src/ui/library/lib_page.rs | |
| Bộ lọc "Đã thích" | src/ui/library/lib_page.rs | chưa có trang Đã thích riêng |
| Cỡ cửa sổ mặc định 1866x983 | src/core/defaults.rs, src/platform/runner.rs | chưa nhớ cỡ giữa các lần mở |

## Cập nhật v0.0.15 (chưa biên dịch)
| Chức năng | File | Ghi chú |
|---|---|---|
| Đọc tag năm + nhận lossless (codec) | src/library/scan.rs (`Track.year`, `Track.lossless`), src/library/cache.rs (`CACHE_VER` 2) | quét lại một lần sau khi cập nhật |
| Lọc Thập niên / Chất lượng | src/ui/library/lib_page.rs (`sort_row`, `refilter`) | còn thiếu Năm trên bìa, Cỡ bìa, Bài trùng |

## Cập nhật v0.0.16 (chưa biên dịch)
| Chức năng | File | Ghi chú |
|---|---|---|
| Lọc Bài trùng, Năm trên bìa, Cỡ bìa | src/ui/library/lib_page.rs | cỡ bìa chưa lưu giữa các lần mở |
| Đọc lời .lrc | src/library/lyrics.rs | cùng tên, cùng thư mục với bài |
| Tab Lời bài hát \| Tiếp theo (Đang phát) | src/ui/now/now_page.rs | bấm dòng để tua; chưa có Karaoke, Sửa lời, Xem phổ |

## Cập nhật v0.0.17 (chưa biên dịch)
| Chức năng | File | Ghi chú |
|---|---|---|
| Nguồn âm dự phòng khi rodio lỗi | src/audio/symsrc.rs, src/audio/engine.rs | dùng symphonia trực tiếp, có tua |
| Bìa nhỏ 200 px, trần LRU >= 160 | src/library/thumbs.rs, src/core/defaults.rs | sửa mờ + chớp |
| Lời nhúng trong tag (nạp nền) | src/library/lyrics.rs, src/ui/now/now_page.rs | rồi mới .lrc |

## Cập nhật v0.0.18 (chưa biên dịch)
| Chức năng | File | Ghi chú |
|---|---|---|
| Lưu danh sách phát (playlists.json) | src/library/playlists.rs, src/core/paths.rs, src/player.rs (`lists`, `list_indices`) | khóa = đường dẫn file |
| Tab Danh sách phát + trang danh sách (tạo, đổi tên, xóa, Phát / Trộn) | src/ui/library/lib_views.rs (`lists_view`), lib_page.rs (chế độ `Lists`) | |
| Menu chuột phải: Thêm vào / Bỏ khỏi danh sách phát | src/ui/library/lib_views.rs (`song_list`) | |
| Nút + Danh sách phát (Đang phát, thanh phát) | src/ui/now/now_page.rs, src/ui/common/playbar.rs | v0.0.19: đã có ở thanh phát |
| Vẽ lưới / danh sách / cây / A-Z (tách khỏi lib_page.rs) | src/ui/library/lib_views.rs | module con của lib_page |

## Cập nhật v0.0.19 (chưa biên dịch)
- Thanh phát thêm nút + (menu chọn danh sách phát / Danh sách mới) cạnh tim: src/ui/common/playbar.rs.

## Cập nhật v0.0.20 (chưa biên dịch)
- Thư viện: tab Đã thích (Mode::Liked, dùng lại danh sách bài, lọc tim): src/ui/library/lib_page.rs. Esc hủy đổi tên danh sách: lib_views.rs.
- Cỡ bìa + Năm trên bìa được lưu trong cấu hình (cover_sz, show_year): src/core/{config,defaults}.rs, src/app.rs.

## Cập nhật v0.0.21 (chưa biên dịch)
- Tìm nhanh Ctrl+K (ô gõ đè đúng chỗ ô tìm trên thanh tab, khung kết quả bung dưới ô: bìa, chip, LOSSLESS, thời lượng; tối đa 12 kết quả, Enter phát bài đầu; v0.0.45): src/ui/common/quick.rs; phím khai báo ở src/input/keymap.rs (QUICK_KEY); nối ở src/app.rs.
- Thiết bị âm thanh: chọn trong Cài đặt (src/app.rs), lưu `device` ở src/core/{config,defaults}.rs; mở thiết bị ở src/audio/engine.rs (`output_devices`, `open_stream`, Cmd::Device: đang nghe thì dựng lại Sink trên thiết bị mới ngay, giữ bài / vị trí / tạm dừng; chưa nghe thì áp dụng từ bài sau), `Player::set_device`.

## Cập nhật v0.0.22 (chưa biên dịch)
- Equalizer 10 băng + tiền khuếch đại, ReplayGain: src/audio/dsp.rs (EqSource bọc nguồn âm; đọc tag); lệnh ở src/audio/engine.rs (Cmd::Eq, Cmd::ReplayGain); giao diện trong Cài đặt (src/app.rs: ReplayGain, Equalizer, Phím tắt); lưu ở src/core/{config,defaults}.rs (eq_on, eq_gains, eq_pre, replaygain).
- Cài đặt > Phím tắt (chỉ xem, khớp src/input/keymap.rs): src/app.rs.

## Cập nhật v0.0.23 (chưa biên dịch)
- Cài đặt đã TÁCH khỏi app.rs: src/ui/settings/settings_win.rs (kiểu giao diện, cỡ, thư mục nhạc, khay, Phím tắt; từ v0.0.30 phần âm thanh đã chuyển sang ui/audio/). app.rs chỉ gọi `settings_win::show`.
- Gapless: src/audio/engine.rs (Cmd::Preload, Evt::Advanced, `append_src`), src/player.rs (`maybe_preload`, `enter`, trường gapless / preloaded); cấu hình `gapless` (core/{config,defaults}.rs).

## Cập nhật v0.0.24 (chưa biên dịch)
- Crossfade: src/audio/engine.rs (`Cmd::Cross`, struct `Fade` = Sink thứ hai, tăng / giảm âm lượng mỗi ~40 ms, qua nửa chặng thì `Evt::Advanced` (giao diện đổi bài / bìa ngay; `Fade.sw`, `settle_fade`), src/player.rs (`maybe_preload` gửi Cross khi còn <= số giây chồng), Cài đặt (thanh trượt 0-12 giây); cấu hình `crossfade` (core/{config,defaults}.rs). Bật Crossfade thì thay Gapless.
- Danh sách phát: chuột phải bài trong danh sách > Chuyển lên / Chuyển xuống (src/library/playlists.rs `move_track`, ui/library/{lib_views,lib_page}.rs `PlAct::Move`).

## Cập nhật v0.0.25 (chưa biên dịch)
- Phím media: src/platform/media.rs (souvlaki, luồng riêng; chỉ Windows), src/app.rs (`background()` nhận phím + sự kiện phát nhạc + báo tên bài), src/platform/runner.rs (`UserEvent::Media`, lấy HWND, thu nhỏ vẫn gọi `background()` nhưng không vẽ).

## Cập nhật v0.0.26 (chưa biên dịch)
- Mini-Player: src/ui/mini/mini_page.rs (giao diện), src/app.rs (`set_mini`: đổi cỡ cửa sổ + luôn trên cùng), icon Mini (ui/common/icon.rs), nút ở tabbar.rs, phím M (input/keymap.rs).
- Khay hệ thống: src/platform/tray.rs, src/app.rs (`WinReq`, `hidden`, `close_to_tray`), src/platform/runner.rs (`apply_win`: ẩn / hiện / thoát); cấu hình `tray_close`.
- Sửa lời + Karaoke: src/ui/now/now_page.rs, src/library/lyrics.rs (`to_text`, `save`; .lrc ưu tiên).
- Nhớ bài cuối: cấu hình `last_track`, `Player::select`, `App::restore_last`.

## Cập nhật v0.0.27 (chưa biên dịch)
- Tua dự phòng: src/audio/engine.rs (`append_from`, nhánh `Cmd::Seek`, `base`, `cur_path`). Tua / nhớ vị trí: src/player.rs (`seek`, `seek_by`, `select_at`, `resume`, `resume_pos`). Phím ← →: src/input/keymap.rs + src/app.rs. Nhớ vị trí giây: src/core/config.rs (`last_pos`), src/app.rs (`restore_last`, `background`).

## Cập nhật v0.0.28 (chưa biên dịch)
- Trang Đang phát viết lại theo app cũ: src/ui/now/now_page.rs. Mã app cũ tham chiếu: web/pages/now.html, web/js/player/np_panel.js, web/js/lyrics/*, web/js/lossless/spec_panel.js, web/css/music/{p2,p2b,np_sep,lyr_tweaks,lc}.css; phân tích phổ: modules/lossless/lc_*.py, modules/music/spec_*.py; lời: modules/lyrics/*.

## Cập nhật v0.0.29 (chưa biên dịch)
- Icon SVG: src/ui/common/svg.rs + icon.rs. Thanh trên: src/ui/common/tabbar.rs. Thanh phát: src/ui/common/playbar.rs. Font đậm: src/ui/common/theme.rs. Mã app cũ tham chiếu: web/index.html (symbol i-*), web/css/core/app.css (.ic), web/css/topside/*, web/css/music/bar_*.css.

## Cập nhật v0.0.30
| Chức năng | File | Ghi chú |
|---|---|---|
| Lời có mốc: mờ dần theo khoảng cách (1 / .32 / .2 / .15), neo 38%, cuộn mượt 0,65 giây, mờ mép trên / dưới, bấm dòng để tua | src/ui/now/lyric_view.rs (mới), now_page.rs | Lời không mốc: cuộn thường trong now_page.rs |
| Bấm ca sĩ / album / năm (tên bài trang Đang phát + nhãn năm) -> mở Thư viện đã lọc | src/ui/now/now_page.rs (`link`, `split_artists`), src/ui/library/lib_page.rs (`open_meta`, `meta`), src/app.rs | Ca sĩ + năm: Bài hát có chip lọc, nút ‹ Bài hát bỏ lọc; album: mở trang album. Thể loại: chưa làm (Track chưa có tag thể loại) |
| Chuột phải nút mixer ở thanh phát: menu thiết bị / chế độ đầu ra / Crossfade, Gapless / ReplayGain | src/ui/audio/quick_menu.rs, actions.rs, ui/common/playbar.rs | Chế độ đầu ra chỉ có Shared (đang dùng); ReplayGain chỉ Tắt / Track |
| Bấm trái nút mixer: bảng Trung tâm âm thanh (01 Thiết bị & đường tín hiệu, 02 Chế độ đầu ra, 03 EQ / Crossfade / Gapless, 04 ReplayGain) | src/ui/audio/audio_center.rs, app.rs | Thay phần âm thanh trong Cài đặt |

## Cập nhật v0.0.32 (chưa biên dịch)
| Chức năng | File | Ghi chú |
|---|---|---|
| Thanh EQ tự vẽ (rãnh dày, núm lớn, bấm đúp về 0) | src/ui/audio/audio_center.rs (`eq_slider`) | Thay `egui::Slider` ở thẻ 03 |
| Bỏ đường kẻ thanh trên / thanh phát; khung theo app cũ (thanh trên 47, thanh phát 84, lề trang 7) | src/app.rs (`show_separator_line(false)`, `Margin`) | Số đo ở cỡ giao diện 1.0 |
| Bố cục thanh phát theo ảnh app cũ | src/ui/common/playbar.rs | Bìa cách mép 38, nút cách 74, nhóm phải cách 52 |
| Cỡ + vị trí cửa sổ lúc mở (mặc định (33, 20), 1866×983; hoặc đã lưu) | src/platform/runner.rs (`create_gl`, `apply_win`), src/core/{config,defaults}.rs | `WinReq::SaveGeom / ClearGeom` |
| (ĐÃ BỎ v0.8.30) Nút Công cụ trên thanh tab (icon hộp công cụ, cạnh nút Cấu hình): menu thả xuống Sửa tag & Soi phổ, Cắt & Ghép nhạc, Sắp xếp thư viện (đang tắt, "chưa làm"); thay icon mixer cũ (Cài đặt) | src/ui/common/tabbar.rs (`Acts.tools`), src/ui/common/top_menus.rs, icon.rs (`Icon::Tool`) | Các trang công cụ chưa có |
| Nút Cấu hình (icon lớp xếp, kế Mini-Player): 3 ô lưu / dùng trọn bộ cài đặt + giao diện tùy chỉnh, áp dụng ngay; có mục Mở Cài đặt | src/ui/common/top_menus.rs, src/core/slots.rs (file justk_rs_slot1..3.json cạnh justk_rs.json), src/app.rs (`load_slot`), icon.rs (`Icon::Slots`) | Mỗi ô lưu cả cỡ + VỊ TRÍ cửa sổ (app.rs `geom`, runner `WinReq::Geom`); có ô tích bật / tắt từng ô (cfg.slot_on); PageUp / PageDown đổi ô (app.rs `cycle_slot`, keymap.rs). Giữ nguyên: thư mục nhạc, bài / vị trí gần nhất, trang, âm lượng, trộn / lặp, ô bật / tắt, vị trí cửa sổ đã lưu của Cài đặt. Kiểu nền kính áp dụng khi mở lại app |
| Xả bộ nhớ khi ẩn / thu nhỏ > 20 giây (cache bìa, dữ liệu trang Đang phát, working set) | src/platform/runner.rs (`about_to_wait`), shell.rs (`trim_memory`), app.rs (`release_memory`) | Chưa đo |
| Nút Tải lại trên thanh tab | — | **BỎ** v0.0.66 (quét lại: nút Quét lại ở trang Thư viện nhạc, hoặc Cài đặt > Thư viện nhạc) |
| Phóng to: nút hệ thống DWM chồng lên nút app | src/platform/shell.rs (`hide_sys_buttons` gọi lại mỗi lần đổi cỡ), runner.rs (`Resized`) | Chưa xác minh trên máy người dùng |
| Cài đặt > Cửa sổ: Lưu kích thước & vị trí cửa sổ | src/ui/settings/settings_win.rs | Không lưu khi đang phóng to / thu nhỏ |
| Cài đặt > Cửa sổ: Khóa cửa sổ (không kéo, không đổi cỡ, không phóng to, không Mini-Player) | src/ui/settings/settings_win.rs, ui/common/tabbar.rs (kéo thanh tab, bấm đúp, nút phóng to / Mini), platform/runner.rs (viền đổi cỡ), app.rs (phím M, Mini); cấu hình `win_lock` | Vẫn thu nhỏ và đóng được |
| Ảnh bìa lớn trang Đang phát hiện ngay: bản nhỏ có sẵn trong bộ nhớ (thumbs) hiện trước, bản 512 px thay sau không hòa dần; nạp sẵn bìa bài kế khi Gapless / Crossfade | src/ui/now/now_page.rs (`ph`, `none_ok`), src/app.rs (`preloaded_path`), src/player.rs | Đổi bài vẫn hòa dần 0,8 giây; quay lại trang thì hiện liền |
| Tiêu đề bài trang Đang phát 60 px | src/ui/now/now_page.rs | Khớp chữ hoa cao 42 px của app cũ |

## Cập nhật v0.0.33 (chưa biên dịch)
| Chức năng | File | Ghi chú |
|---|---|---|
| Khung bo góc thanh phát (cao 91 = 84 + lề 7) | src/app.rs (`exact_height(91.0)`, `Margin`), src/ui/common/playbar.rs | Nền pha 12% màu bìa khi bật màu thanh tua |
| Ca sĩ / album / năm bấm được ở thanh phát | src/ui/common/playbar.rs (`links`), src/library/artists.rs (`split_artists`) | Bấm = mở Thư viện đã lọc (`meta_go` ở app.rs) |
| Thanh tua có màu bìa + đổi màu mượt | src/ui/common/playbar.rs (`bar`, `smooth`), src/library/thumbs.rs (`accent_of`, `accent`) | Cài đặt: "Thanh tua theo màu bìa bài hát" (cfg.seek_color) |
| Soi phổ (tính toán) | src/audio/analyze.rs | Luồng nền; port rút gọn lc_core.py / lc_spec.py |
| Tab Xem phổ: kết luận, 10 ô thông số, Phổ đồ / Đường cong phổ / Phân bổ bit | src/ui/now/spec_view.rs, src/ui/now/now_page.rs | Kết quả giữ 4 bài gần nhất |
| Chip Cutoff / DR + dòng RG / Peak | src/ui/now/now_page.rs, src/audio/analyze.rs (`rg_tags`) | Hiện sau khi soi xong |

## Cập nhật v0.0.34 (chưa biên dịch)
| Chức năng | File | Ghi chú |
|---|---|---|
| Viền kéo giãn cửa sổ (mép 6 px) | src/platform/runner.rs (`window_event`) | Không áp dụng khi phóng to |

## Cập nhật v0.0.35 (chưa biên dịch)
| Chức năng | File | Ghi chú |
|---|---|---|
| Khe 8 px giữa khung trang và thanh phát | src/app.rs (`bm`) | Như app cũ (--gap 8) |
| Bỏ vệt bóng quanh bìa lớn | src/ui/now/now_page.rs | Đã xóa 4 lớp bóng |
| Bảng màu Xám trong theo app cũ + chip FLAC xanh bạc hà | src/ui/common/theme.rs (`palette`), now_page.rs (chip) | Số đo từ ảnh app cũ |
| Nền ngả theo màu bìa (đổi mượt) | src/app.rs (`update`), theme.rs (`tinted`) | Cài đặt: "Nền ngả theo màu bìa bài hát" (cfg.cover_tint) |
| Tùy chỉnh giao diện trang Đang phát | src/ui/now/free_layout.rs, now_page.rs (`xf`, `xf_frame`, `overlay`) | Shift + ` hoặc Cài đặt > Trang Đang phát; lưu ở cfg.now_ui |
| Khối chỉnh được | now_page.rs | n.art, n.sep, n.spec, n.act, 4 tab (n.t.lyr, n.t.up, n.t.spec, n.edit), 4 nút lời (n.ly.*), khung lời n.lyr (+ f.lyr rộng / cao) |


## Cập nhật v0.0.36 (chưa biên dịch)
- Crossfeed: src/audio/dsp.rs (EqSource, `EqShared::set_cf`), lệnh `Cmd::Feed` (engine.rs), `Player::set_crossfeed`, `actions::set_crossfeed`, công tắc ở src/ui/audio/audio_center.rs mục 03, cấu hình `crossfeed` (core/config.rs).
- Xem phổ: biểu đồ ẩn mặc định (`chart` = 3) ở src/ui/now/spec_view.rs; tooltip 10 ô + 3 dòng chi tiết cùng file.
- Chữ dài cắt bằng "…": src/ui/common/text.rs (`ellipsize`), dùng ở spec_view.rs và now_page.rs.
- Bo góc cửa sổ: src/platform/shell.rs (`round_corners`), gọi ở src/platform/runner.rs.

## Cập nhật v0.0.37
- Trang Đang phát: ô thông số dưới bìa (src/ui/now/now_page.rs, vòng `for (ri, row)`) chỉ cắt "…" khi chữ dài hơn ô; tên bài tô màu `pal.text`.

## Cập nhật v0.0.38
- Trang Đang phát (now_page.rs): chip thể loại (Track.genre, library/scan.rs), dòng RG hai màu, cửa sổ Sửa lời có X / Esc / bấm lại tab; ô Tìm nhanh nền trắng (ui/common/tabbar.rs); màu chữ phụ trong ui/common/theme.rs.

## Cập nhật v0.0.39
- Chỉnh khung (Tùy chỉnh trang Đang phát): src/ui/now/free_layout.rs (`frames`, `frame_of`, tay kéo bước 1b, nút "Chỉnh khung" trên thanh công cụ); mã f.art / f.spec lưu ở cfg.now_ui.layout dạng [chênh rộng, 0, 100]; đọc ở src/ui/now/now_page.rs (`side`, `row_w`). Code cũ tham chiếu: web/js/settings/ui_free.js (mảng FR, frApply, frDraw).

## Cập nhật v0.0.40
- f.col (ranh giới hai cột) và f.bar (độ cao Thanh phát): src/ui/now/free_layout.rs (bước 1c), now_page.rs (`left_w`), src/app.rs (`exact_height`); lưu ở cfg.now_ui.layout. Code cũ: web/js/settings/ui_free.js (FR, f.bar), ui_layout_drag.js.

## Cập nhật v0.0.41
- Cỡ chữ vùng: ui/common/theme.rs (`set_fs`, `fz`, `plain`), app.rs (đặt quanh Thanh phát và trang Đang phát), core/config.rs (`fs_bar`, `fs_now`), ui/settings/settings_win.rs (thanh trượt). Code cũ: web/js/settings/ui_fs_bar.js.

## Cập nhật v0.0.42
- Sửa lời (cửa sổ, Chuẩn hóa lời, Quy tắc & Từ thay đổi, Xóa timestamp, dải phát thử): src/ui/now/lyric_edit.rs (MỚI); gọi từ now_page.rs (`edit: Option<LyEdit>`); quy tắc lưu ở cfg.now_ui.ly_rules / ly_del (defaults.rs LY_RULES, LY_DEL). Code cũ: web/js/lyrics/lyric_editor.js, modules/lyrics/lyrics_core.py.

## Cập nhật v0.0.43
- Tìm lời LRCLIB: bảng ở src/ui/now/lyric_find.rs (`Find`), gọi mạng ở src/library/lrclib.rs (`search`, luồng nền, reqwest blocking); lời trong tag lấy qua src/library/lyrics.rs (`embedded_text`). Code cũ: web/js/lyrics/lyric_editor.js + modules/lyrics/{ly_web,lyrics_core}.py (lrclib_search).
- Chế độ Timestamp / Chạy thử / mẹo phím: src/ui/now/lyric_edit.rs (`enter_ts`, `stamp`, `try_run`, `lines_view`, `window`); `LyEdit::new(text, đường dẫn, tên, nghệ sĩ, album)` gọi từ now_page.rs; độ trễ lời (`off`) truyền vào `window`.

## Cập nhật v0.0.44
- Cỡ chữ nghệ sĩ (26) / album (18) trang Đang phát: src/ui/now/now_page.rs. Code cũ: web/css/core/app.css (.np-head, .np-artist, .np-album).

## Cập nhật v0.0.45
- Tìm nhanh làm lại giống app cũ: src/ui/common/quick.rs (`Quick::show` nhận thêm `thumbs`); nối ở src/app.rs. Code cũ: web/js/music/p5.js (qRow) + web/css/music/p5.css (.p5-quick-res, .p5-q-*).

## Cập nhật v0.0.46
- Font dự phòng Hàn / Nhật / Hoa: src/ui/common/theme.rs (`load_fonts`). ALAC bit / kbps + làm tròn thời lượng: src/library/scan.rs (`read_track`). Chiều cao khung Tìm nhanh: src/ui/common/quick.rs.

## Cập nhật v0.0.47
- Chỉnh chữ / màu / khoảng cách theo ảnh app cũ: src/ui/now/now_page.rs (bố cục cột trái, tiêu đề, tab), lyric_view.rs (cách dòng), common/{theme,tabbar,playbar,quick}.rs, app.rs (cao thanh tab 50).


## Cập nhật v0.0.48
- theme.rs: `tinted` (chỉ đổi màu nhấn), `cover_wash` + `glow` (pha màu bìa trong khung trang Đang phát). app.rs gọi `cover_wash` đầu khung trang khi page == 1; thanh tab cao 42.
- tabbar.rs: logo 13.5, viên thuốc 121 x 26, nút phải cách 33 / 35 / 33 / 37 / 30. now_page.rs: gạch chân tab sát đường kẻ, cụm công cụ lời icon 15 px.
- free_layout.rs: thanh công cụ Tùy chỉnh ở đầu khung trang; khung nét đứt + nhãn; chế độ `cols` (`cols_mode`) chỉnh độ rộng cột (mã f.col).

## Cập nhật v0.0.52
| Thanh tua / âm lượng kiểu app cũ (rãnh 4 -> 6 px khi rê, núm trắng 12 px, bong bóng thời gian) | src/ui/common/playbar.rs (`slider`) | Tra app.css `.slider` (.trk, .knob, .tip); quầng màu chỉ khi bật "Thanh tua theo màu bìa" |
| Khối kéo thả của Thanh phát (b.cover, b.meta, b.shuf, b.prev, b.play, b.next, b.rep, b.seek, b.tcur, b.tdur, b.volbar, b.vol, b.audio, b.fav) | src/ui/common/playbar.rs (`blk_btn`), src/ui/now/free_layout.rs (`xf`, `xf_w`, `run`) | Bật bằng Shift + `; chỉ trang Đang phát; kéo chấm góc thanh tua / âm lượng = đổi dài ngắn (f.seek, f.vol) |
| Khung Thanh phát: cao (f.bar), hẹp ngang (f.barw) | src/ui/now/free_layout.rs (mục Chỉnh khung), src/app.rs (`exact_height`, `bw`) | Tay kéo cạnh trên (cao) và cạnh phải (hẹp) |
| Lớp Tùy chỉnh phủ cả cửa sổ (kể cả Thanh phát) | src/app.rs (`fr.begin()` trước Thanh phát, `fr.run()` sau khung trang), free_layout.rs (`run`, `bar`, `page`) | Trước đây overlay chạy trong khung trang nên không với tới Thanh phát |
| Cutoff / DR / RG nhớ trên đĩa (techcache.json) + soi sẵn 5 bài sắp phát | src/library/techcache.rs, src/ui/now/now_page.rs (`techs`, `tech`, `look`) | Bài soi trước không giữ phổ đồ (nhẹ RAM); xin soi lại kèm phổ đồ khi mở tab Xem phổ |
| Bóng bìa lớn nhẹ hơn | src/ui/now/now_page.rs (`shd`) | 2 lớp: 12 px / 30 mờ / 48 và 2 px / 8 mờ / 34 |

## Cập nhật v0.0.53
| Tính năng | File | Ghi chú |
|---|---|---|
| Số thời gian đầu / đuôi tách khỏi thanh tua | src/ui/common/playbar.rs (`nat_sr`) | Bám vị trí tự nhiên; dời riêng bằng b.tcur / b.tdur |
| Soi phổ nhẹ nền: không soi lại bài đã nhớ, soi sau 3 giây, soi sẵn <= 3 bài sau 8 giây, luồng mức nền | src/ui/now/now_page.rs, src/audio/analyze.rs (`analyze(.., bg)`), src/platform/shell.rs (`low_priority`) | Cutoff / DR / RG lưu techcache.json |
| Gạch mờ dọc giữa ảnh bìa và khung phải (n.vdiv, f.vdiv) | src/ui/now/now_page.rs, src/ui/now/free_layout.rs (`xf_wh`) | Tùy chỉnh: dời, to nhỏ, dài ngắn, rộng hẹp |
| Thanh tìm kiếm dời / to nhỏ / dài ngắn / rộng hẹp (t.search, f.srch) | src/ui/common/tabbar.rs, free_layout.rs (`top`, `grp`), app.rs (`fr.begin()` trước thanh tab) | Chỉnh ở Tùy chỉnh trang Đang phát; áp dụng mọi trang |

## Cập nhật v0.0.54
| Tính năng | File | Ghi chú |
|---|---|---|
| Quét thông số cả thư viện MỘT lần, nhớ vào techcache.json | src/library/techscan.rs, src/app.rs (`start_tech`), src/library/techcache.rs | Hết soi bài đang phát / bài kế khi nghe; v0.0.53 "soi nền theo bài" và gạch dọc n.vdiv đã bỏ |

## Cập nhật v0.0.55
| Tính năng | File | Ghi chú |
|---|---|---|
| Chữ tiến độ "Quét thông số x/y" trên thanh tab | src/ui/common/tabbar.rs, src/library/techscan.rs (`Progress`), src/app.rs (`tech_pg`) | Tự ẩn khi xong |
| Quét nền nghỉ theo thời gian làm việc (4 khi rảnh, 20 khi đang phát) | src/audio/analyze.rs (`rest`, `set_bg_factor`) | |

## Cập nhật v0.0.56
| Tính năng | File | Ghi chú |
|---|---|---|
| Sửa tần số / thời lượng sai của ALAC (M4A) | src/library/scan.rs, src/app.rs (bỏ cache hỏng) | Hết thanh tua 225173:20 |
| Hộp Tìm nhanh (Ctrl + K) trùng đúng ô trên thanh tab | src/ui/common/quick.rs, tabbar.rs, free_layout.rs (`search`) | Theo cả khi đã dời / đổi cỡ |
| Quét nền nghỉ gộp (`Pace`) | src/audio/analyze.rs | Rảnh 2 / đang phát 10 |
| Bấm loa tắt / bật tiếng | src/ui/common/playbar.rs, src/player.rs (`toggle_mute`) | |
| Crossfeed trong menu chuột phải Trung tâm âm thanh | src/ui/audio/quick_menu.rs | |

## Cập nhật v0.0.57
| Tính năng | File | Ghi chú |
|---|---|---|
| Nền Mica xám trong suốt nhẹ | src/platform/shell.rs (`mica_supported`, `enable_mica`: Acrylic kiểu 3, lùi Mica 2), src/platform/runner.rs (`create_gl` thử Mica rồi lùi nền đặc), src/ui/common/theme.rs (`bg_fill`, `frame_fill`, `set_mica`, `Palette.mica`), src/app.rs (nền thanh tab; khung trang dùng `frame_fill` trong suốt ~66%), src/ui/common/playbar.rs (khung thanh phát trong suốt khi Mica) | Cài đặt: "Nền Mica xám trong suốt nhẹ (Windows 11)" (cfg.mica). Nguồn: app cũ modules/window/win_backdrop.py, web/css/core/d3.css |
| Độ phủ tối của kính; ẩn / hiện số thời gian thanh tua; ♪ dòng lời trống; gỡ nút hệ thống chồng | src/ui/common/theme.rs (`set_veil`, `with_veil`, `set_times`), src/ui/settings/settings_win.rs, src/ui/common/playbar.rs, src/ui/now/lyric_view.rs, src/platform/shell.rs (`hide_sys_buttons`) | Cài đặt: "Độ phủ tối của kính", "Hiện số thời gian hai đầu thanh tua" (cfg.glass_veil, cfg.show_times) |
| Trang Cài đặt chia mục (NHẠC / CHUNG) | src/ui/settings/settings_win.rs (`NAV`, `SEL`) | Quy tắc: QUY_TAC B9 |
| Tìm kiếm không dấu; độ đậm / cỡ chữ khung trong Tùy chỉnh giao diện | src/core/fold.rs, src/library/scan.rs, src/library/cache.rs, src/ui/library/lib_page.rs, src/ui/common/quick.rs; src/ui/now/free_layout.rs (`run`, tham số z), src/ui/common/theme.rs (`set_dens`, `tab_fill`) | cfg.dens_tab / dens_page / dens_bar |

## Cập nhật v0.0.70
- ReplayGain đầy đủ như app cũ (chế độ Track / Album / Auto, mục tiêu LUFS, Pre-amp, Chống vỡ tiếng): đọc thẻ + công thức ở src/audio/dsp.rs (`RgCfg`, `replaygain_lin`); lệnh Cmd::ReplayGain(RgCfg) ở engine.rs; cấu hình rg_mode / rg_target / rg_pre / rg_clip ở core/config.rs, defaults.rs; UI ở ui/audio/audio_center.rs (thẻ 04) và quick_menu.rs; actions.rs `rg_cfg`, `apply_rg`.
- Equalizer: khi tắt, Preset / Đặt lại / 10 băng / Tiền khuếch đại bị khóa (audio_center.rs thẻ 03).
- Thanh tab (tabbar.rs): bỏ chữ logo just.k; số phiên bản đứng ngay sau viên thuốc 6 chấm.

## Cập nhật v0.0.72
- Thanh tab (tabbar.rs): 3 icon Mini-Player / Cấu hình / Công cụ gộp thành viên thuốc 3 chấm màu (vàng / xanh dương / xanh lá) nằm trước nút thu nhỏ.
- Lời có mốc (ui/now/lyric_view.rs): hàm `entries` chèn dòng ♫ ảo khi một câu hát xong mà dòng kế (hoặc hết bài) còn cách >= 4 giây; dòng đang hát tính trong lyric_view từ `pos`, `off`, `dur`.
- Tìm lời (library/lrclib.rs): LRCLIB tối đa 5 cách hỏi song song (`clean`, `first_artist`) + NetEase (`netease`) + lời trong tag; v0.8.24: `relevant` lọc bỏ bài sai tên / nghệ sĩ (hiện "đã ẩn N bài").

## Cập nhật v0.0.74
- Cửa sổ: nút phóng to / khôi phục và nhấp đúp thanh tab -> `Acts.toggle_max` (tabbar.rs) -> `WinReq::ToggleMax` (app.rs) -> runner.rs `apply_win` -> `shell::toggle_max`. Dùng ô cấu hình -> `WinReq::Size` (cỡ điểm ảnh thật, không vượt màn hình).

## Trang Nghệ sĩ (v0.0.75, phần 1)
- Mở bằng bấm tên ca sĩ ở trang Đang phát / Thanh phát (app.rs `meta_go` kind 0). Đóng: Quay lại, Esc, Backspace, hoặc đổi trang.
- Dữ liệu: src/library/artist_store.rs (data/artists/<tên>.json + .jpg; `parse_paste` tách 3 mục GIỚI THIỆU / THÔNG TIN CƠ BẢN / HÀNH TRÌNH SỰ NGHIỆP).
- Giao diện: src/ui/artist/artist_page.rs (trạng thái, Ctrl+V, ảnh), artist_view.rs (vẽ), artist_photo.rs (nạp ảnh nền).
- Clipboard ảnh / chữ: src/platform/clip.rs; hộp chọn ảnh: src/platform/filedlg.rs.
- Code cũ: web/js/artist/*.js, web/css/artist/artist.css, modules/artist/*.py.

## Cập nhật v0.0.76: Cắt ảnh / Xem cách hiển thị nghệ sĩ
- Hộp Cắt ảnh + Xem cách hiển thị: src/ui/artist/artist_crop.rs (`Crop`, `View`, hàm `drag`). Mở từ menu chuột phải ảnh (artist_view.rs `photo`) -> `PhotoAct::Crop / View` -> artist_page.rs `photo_act` / `dialogs`. Cắt thật: library/artist_store.rs `crop_photo`, `photo_dim`. Esc: app.rs dùng `ArtistPage::modal()` để Esc chỉ đóng hộp.
- Code cũ: web/js/tag/tag_cover_crop.js (cropBox, viewBox, VIEW_ARTIST), web/css/tag/tag_cover_crop.css, web/js/artist/artist_photo_menu.js.

## Cập nhật v0.0.77: lưới Nghệ sĩ, Tìm nhanh nghệ sĩ, prompt
- Lưới: src/ui/artist/artists_grid.rs (`ArtistsGrid`), gắn vào ui/library/lib_page.rs (`Mode::Artist`, `open_artist`) -> app.rs mở ArtistPage. Ảnh: artist_photo.rs `Photos::with_cap(cap, px)` (lưới 64 ảnh x 192 px).
- Tìm nhanh nghệ sĩ: ui/common/quick.rs (`arts`, `art_row`, `pick_artist`) -> app.rs.
- Nút prompt: ui/artist/artist_view.rs `main_card`. Code cũ: web/js/artist/artists_grid.js, web/css/artist/artist.css, pages/artists.html.

## Cập nhật v0.0.78
- Bấm bìa nhỏ thanh phát: ui/common/playbar.rs (gửi meta kind 9) -> app.rs `meta_go` (k == 9: page = 1). Hàng nghệ sĩ Tìm nhanh: ui/common/quick.rs `art_row` (ảnh 56).

## Cập nhật v0.0.79
- Tùy chỉnh giao diện (Shift + `) giờ bật được ở MỌI trang có Thanh phát (Đang phát, Thư viện, Nghệ sĩ...): app.rs (`fr.begin()` khi page != 0, `fr.now_pg`, `fr.page` = khung trang hiện tại), ui/now/free_layout.rs (`now_pg`: ẩn "Chỉnh độ rộng cột" và cỡ chữ "Trang" khi không ở trang Đang phát). Ở Thư viện hiện chỉnh được thanh tab + Thanh phát; khối riêng của Thư viện (cây thư mục, nút Chọn nhiều / Phát / Trộn) CHƯA làm.
- Trang Nghệ sĩ: 3 khối kéo / đổi cỡ được (a.back, a.play, a.shuf, như ui_free.js app cũ): ui/artist/artist_view.rs (`back_btn`, `pill` dùng `Free::xf`), tham số `fr` + `nu` truyền từ app.rs qua artist_page.rs `ui` -> `draw` -> `body` -> `hero` -> `info`.
- Bìa nhỏ thanh phát: ui/common/playbar.rs (tham số `open_ok` = không ở trang Đang phát): rê chuột = viền sáng + phóng 1,06 (code cũ: css/music/hover.css), tooltip, bấm mở Đang phát.
- Nút "Sao chép prompt": artist_view.rs `main_card` (vùng chuột phải đăng ký TRƯỚC khung, `r_main`); ghi clipboard bằng platform/clip.rs `write_text`.

## Cập nhật v0.0.80
- Bảng Tùy chỉnh giao diện đổi theo trang: ui/now/free_layout.rs (`art_pg`, `now_pg`). Trang Nghệ sĩ: cỡ chữ riêng (khóa layout `f.fsart`, áp bằng `theme::set_fs` ở app.rs; code cũ ui_fs.js vùng `artist`) + độ rộng hai cột riêng (`f.acol`, đọc ở artist_view.rs `body`, đặt `fr.split_x`; code cũ ui_layout_drag.js `ly-art`) + 3 khối a.back / a.play / a.shuf.

## Cập nhật v0.0.81 (Thư viện, đợt 1)
- Nút / nhóm chuyển / ô tìm kiểu app cũ: src/ui/library/lib_widgets.rs (`pill`, `seg`, `search`, `pill_style`); code cũ: web/pages/lib.html (.lib-top), css/core/app.css (.pill, .search), css/library/lib_albums.css (.lib-vtog, .alb-tools).
- Thanh trên + hàng lọc: lib_page.rs `ui` (thanh trên), `sort_row` (hàng lọc), `sort_combo`, `set_mode`.

## Cập nhật v0.0.82 (Thư viện, đợt 2)
- Sắp xếp / tiêu đề cột: `ui/library/lib_page.rs` (`sort_song`, `sort_desc`, `sort_album`, hằng `ALBUM_SORTS`, `refilter`: nhánh `_` = sắp xếp mặc định ca sĩ -> album -> tên bài, v0.8.28; ô chọn sắp xếp bài đã bỏ), `ui/library/lib_views.rs` (`SongCols`, `song_head`, `song_list`), chip định dạng `ui/library/lib_widgets.rs::fmt_color`; trường `added` ở `library/scan.rs::Track`.

## Cập nhật v0.0.86 (Thư viện đợt 3 cuối + đợt 4)
- Mũi tên chuyển trang ở hai mép: `ui/common/edge_nav.rs` (`show`), gọi ở `app.rs`; code cũ: css/home/home_dots.css (.tb-edge), js/home/home_dots.js.
- Lưới Album: `ui/library/lib_views.rs` (`album_grid`, `letter_bar`); code cũ: css/library/lib_albums.css, js/library/lib_albums.js.
- Đầu trang một album: `lib_views.rs` (`album_hero`), `lib_page.rs` (`Hero`, `make_hero`, trường `hero`); code cũ: css/library/lib_albhero.css, js/library/lib_albhero.js.
- Cỡ bìa lưu trong cấu hình là `cover_px` (110-260, mặc định 150), thay `cover_sz` (đính chính dòng "cover_sz" ở trên). Hàng lọc chỉ vẽ ở lưới Album (`sort_row`).

## Cập nhật v0.0.89
- Nền đầu trang album: library/thumbs.rs `blur()` + ui/library/lib_views.rs `album_hero`. Nút năm / lọc năm: lib_views.rs (lưới Album), lib_page.rs (`year_f`, sort_row). Bấm riêng nghệ sĩ: lib_widgets.rs `artist_parts`, lib_views.rs `song_list`. Tốc độ lăn: app.rs đầu `update`. Hàng chờ bìa LIFO: library/thumbs.rs.

- (v0.0.90) library/thumbs.rs: cache bìa 200 px trên đĩa data/thumbs/*.jpg (load_cached); ui/library/lib_widgets.rs: soft_toggle (nút bật/tắt nhẹ, dùng cho Năm trên bìa).

- (v0.0.91) Tùy chỉnh giao diện Thư viện: ui/library/lib_page.rs (cây thư mục n.libtree / f.libtree), lib_views.rs album_hero + hpill (l.back, l.cov, l.play, l.shuf); cỡ chữ f.fslib / f.fsart ở ui/settings/settings_win.rs fs_row.

- (v0.0.92) Chế độ đầu ra: ui/audio/audio_center.rs mục 02 + actions.rs set_mode + player.rs `locked` (Bit-Perfect khóa DSP).

- (v0.4.9) Nền hero album: lib_views.rs album_hero (mesh); nút mềm: lib_widgets.rs soft_alpha / pill_pad; bảng chỉnh kéo được: free_layout.rs np_free_bar.

- (v0.4.10) Gạch ngăn Thư viện n.libdiv: lib_page.rs; chip tổng + seg nút mềm: lib_widgets.rs; đếm nghệ sĩ: artists_grid.rs counts().
- (v0.4.11) Tùy chỉnh giao diện Thư viện, nút hàng đầu (l.psl, l.fav, l.cnt, l.shuf, l.play, l.rf, l.dup, l.sort, l.q) và hàng lọc (l.asort, l.dec, l.qual, l.year, l.csz): ui/library/lib_page.rs (`ui`, `sort_row`), hàm vẽ *_at trong lib_widgets.rs; khai báo mã f.* ở ui/now/free_layout.rs (frame_of, wh_key, no_wheel).
- (v0.4.12) Cỡ chữ riêng từng khu Thư viện (f.fslrow, f.fsltree, f.fslist): ui/library/lib_page.rs (`zone`), ô chỉnh ở ui/settings/settings_win.rs (Thư viện nhạc), `theme::fs_get`.
- (v0.4.13) Cỡ chữ khu: Đang phát (f.fsnspec, f.fsntitle, f.fsntab) ở ui/now/now_page.rs; Thanh phát (f.fsbmeta, f.fsbtime) ở ui/common/playbar.rs; `theme::set_zone`; ô chỉnh ở ui/settings/settings_win.rs.
- (v0.4.14) Cỡ chữ khu Nghệ sĩ (f.fsahero, f.fsamain, f.fsaside): ui/artist/artist_view.rs `body`; thanh tab (f.fstab): app.rs + ui/common/tabbar.rs.
- (v0.4.15) Quét lại tăng dần: src/library/scan.rs (`spawn(dir, ctx, known)`, `ScanMsg::Full`, `Track.size`), src/app.rs (`start_scan`, nhận `Full`), src/player.rs (`replace_tracks`). Lưới Nghệ sĩ giữ ảnh: src/ui/artist/artists_grid.rs + src/library/artist_store.rs (`photo_ver`). Khung nút Album / Bài hát / Nghệ sĩ: src/ui/library/lib_widgets.rs (`seg`), gắn ở lib_page.rs (`ui`). Bỏ: nút Danh sách phát / Đã thích / ô tổng.
- (v0.4.18) Nhớ kết quả soi phổ từng bài: src/library/speccache.rs (data/specs/*.json + *.png), gọi từ ui/now/now_page.rs, library/techscan.rs.
- (v0.4.19) Khung đo CPU / khung hình (Ctrl+Shift+P): src/platform/perf.rs, đo ở src/platform/runner.rs (`redraw`), vẽ ở src/app.rs (`meter`).
- (v0.5.1) Giới hạn 60 khung/giây (cfg.fps_cap, Cài đặt > Cửa sổ): src/platform/runner.rs (`redraw`, `set_fps_cap`).
- (v0.5.0) Khung đo nay đếm chu kỳ CPU, tách "giao diện" / "nền" (perf.rs). Soi phổ cuốn chiếu `Stream` + khóa `FG` nhường soi tay: src/audio/analyze.rs.

| COMIC: Tìm truyện (Ctrl+K / ô Tìm nhanh khi ở trang COMIC, trang >= 4): gõ tên, kết quả bìa + tên + chương mới nhất, bấm mở cửa sổ truyện | src/ui/comic/search.rs, src/comic/api.rs (`search`), src/app.rs (`toggle_search`, `csearch`) | Enter xem tất cả ở trang chủ (cm_search.js) CHƯA làm; Theo dõi / Chương đang đọc chưa có trang riêng |
- (v0.6.10) Backspace lùi trang + dọn tiêu điểm phím: src/app.rs (`hist`, khối "Dọn tiêu điểm"), src/ui/comic/explore.rs (`close_detail`).
- (v0.6.13) Độ đậm chữ riêng từng khu: src/ui/common/theme.rs (`set_page`, `weight_of`, plain/bold/semi), src/ui/now/free_layout.rs (`wsel`), src/app.rs (đặt độ đậm cả trang). Mã lưu: f.fs* phần tử [1].
- (v0.6.14) Vùng "Chữ của trang này / Chung" trong Tùy chỉnh: src/ui/now/free_layout.rs (`Misc`, `fsel`, `wsel`), src/app.rs (ghi ngược cfg). Khu chữ Đang phát: f.fsntitle / f.fsnartist / f.fsnalbum riêng (now_page.rs). Cài đặt chỉ còn thiết lập hệ thống.
- (v0.6.15) Tùy chỉnh giao diện COMIC (Shift + ` ở Khám phá): src/ui/comic/tune.rs (bảng), cấu hình `cfg.cm_ui` (core/config.rs `ComicUi`), áp dụng ở ui/comic/explore.rs (`cu`) và ui/comic/detail.rs. Nguồn app cũ: js/comic/cm_tune.js.
- (v0.6.16) Theo dõi: src/ui/comic/follow.rs (lưới + cửa sổ truyện), dữ liệu comic/cache.rs `follows_load/save`; chuẩn hóa dấu NFC ở library/{scan,cache,lyrics,artist_store,playlists}.rs qua core/nfc.rs.
- (v0.6.18) COMIC đồng bộ Theo dõi với website: src/comic/sync.rs (`pull`, `on_toggle`), src/comic/api.rs (`follows_page`, `post_form`), nút + trạng thái ở src/ui/comic/follow.rs; app cũ: modules/comic/cm_lib_web.py (cm_fav_sync, cm_lib_follow), cm_gtt.py (follows, follow_set), cm_push_web.py. Tiến độ đọc (cm_web_sync): chưa làm.
- (v0.7.0) COMIC > Theo dõi thẻ giống app cũ (bìa + tim + 2 hàng chương, giờ đăng "N ngày trước"): src/ui/comic/follow.rs (`card_fav`, `ago`), dữ liệu src/comic/api.rs (`Item.lat`, `Item.latts` từ chapterLatest / chapterLatestDate), src/comic/sync.rs. Bảng Tùy chỉnh COMIC theo trang đang mở (Theo dõi / Khám phá / Trang truyện): src/ui/comic/tune.rs; mặc định Theo dõi `ComicUi::lib()` (core/config.rs). App cũ: cm_app.js (card, ago), cm_tune.js, cm_tune.css.
- (v0.7.1) COMIC chương đã đọc (chấm xám ở thẻ Theo dõi): src/comic/sync.rs (`pull_read`, `read_load`, `pull_all`), src/platform/webfetch.rs (`storage` đọc localStorage), src/ui/comic/follow.rs; dữ liệu data/comic_cache/read_web.json. App cũ: cm_gtt.py `webread`, cm_lib_web.py `cm_web_sync`, host_fetch.py `storage`.
- (v0.6.19) Làm mới COMIC kiểu trình duyệt: src/ui/comic/explore.rs (`start` + `leave` + F5), src/ui/comic/follow.rs (đồng bộ khi vào trang + F5), src/input/keymap.rs `REFRESH_KEY`; nút Đồng bộ ở follow.rs đã bỏ.
- (v0.6.20) Đăng nhập COMIC qua khung nhúng: src/platform/webfetch.rs (`fetch`, `post`, `login`), src/comic/api.rs (`need_web`, `post_form`), nút ở src/ui/comic/follow.rs; app cũ: modules/comic/host_fetch.py, comic_core.py (khung website nhúng).
- (v0.7.2) COMIC Trình đọc (cuộn dọc, phím F toàn màn hình, ← → chương, bảng Tùy chỉnh): src/ui/comic/reader.rs; mở từ detail.rs (bấm chương / Đọc từ đầu); mạng src/comic/api.rs (`pages`, `page_bytes`, `track`); toàn màn hình src/platform/runner.rs (`WinReq::Fullscreen`); phím src/input/keymap.rs `READER_FULL_KEY`.
- (v0.7.4) Trình đọc v2: src/ui/comic/reader.rs (khung trang `page_rect` từ src/app.rs, đọc liên tục, nút tròn, chấm chọn chương), tune.rs (nền Mica / Sáng / Tối), comments.rs (khung trả lời).
- (v0.7.5) Bình luận theo chương trong Trình đọc: src/ui/comic/reader.rs (`cmt_req`, khối dưới mỗi chương), dùng `comments::one`; mạng src/comic/cmt.rs `comments`.
- (v0.7.6) Trình đọc toàn màn hình / toàn app + tốc độ cuộn: src/ui/comic/reader.rs (`fs` = F, `fa` = Shift + F, `rs` nhân cuộn), phím src/input/keymap.rs `READER_APP_KEY`, cấu hình src/core/config.rs `ComicUi.rs` (mặc định defaults.rs `COMIC_RS`), thanh trượt ở src/ui/settings/settings_win.rs mục 7 (nhóm COMIC).
- (v0.7.7) Đính chính v0.7.6: bỏ `fa` / `READER_APP_KEY`; reader.rs đọc thường phủ kín khung (page_rect + khe viền app.rs), F = toàn màn hình desktop.
- (v0.7.8) Bỏ trang 5: src/ui/common/tabbar.rs, src/input/keymap.rs (`PAGE_KEYS`), src/app.rs. Nhớ vị trí đọc: src/comic/cache.rs (`pos_load`, `pos_save` -> read_pos.json), src/ui/comic/reader.rs (`pend`, `top`, `save_pos`); tải trước chương sau cũng ở reader.rs.
- (v0.7.9) Gửi bình luận: src/comic/cmt.rs `send`; khung nhập `compose` + sửa bố cục trả lời ở src/ui/comic/comments.rs (CmtPanel: `send`); từng chương trong Trình đọc: src/ui/comic/reader.rs (`send_cmt`, `drafts`, `Msg::Sent`).

## Ghi chú v0.7.10
- Gõ bình luận: ui/comic/comments.rs `compose` + app.rs (bỏ tiêu điểm ma, giữ ô "cm_compose_focus"). Độ rộng riêng toàn màn hình: ComicUi.rwf (core/config.rs, ui/comic/tune.rs, ui/comic/reader.rs). Đổi trang đóng Trình đọc: app.rs `reader_page`. Màu thẻ Theo dõi: ui/comic/follow.rs `card_fav`.

## Ghi chú v0.7.11
- Bìa lớn cửa sổ truyện: comic/covers.rs `get_big`; cỡ chữ: ComicUi.dfs (tune.rs, detail.rs); nút X: comments.rs.

## Ghi chú v0.7.12
- Tiến độ đọc: comic/readstate.rs (v0.7.15: import_last) (mark / state), gọi từ ui/comic/reader.rs `track`, vẽ ở ui/comic/follow.rs (chấm) và ui/comic/detail.rs (chương).
- (v0.7.20) COMIC chương đã đọc từ bộ lọc `history` của website: src/comic/api.rs (`history_page`), src/comic/sync.rs (`pull_hist`, gọi trong `pull_all`). App cũ: cm_lib_web.py `cm_fav_sync` (pull "history").
- (v0.8.0) F5 Theo dõi chẩn đoán + chạy lại khi treo: src/ui/comic/follow.rs (`start_sync`, `busy_at`, khóa f5 / sync_bat_dau / sync_xong), src/comic/sync.rs (`now_s`, `DUMP_LOCK`, `dump`); dữ liệu data/comic_cache/sync_debug.json.

- (v0.8.1) src/comic/brread.rs: đọc localStorage `read_chapter` từ thư mục LevelDB của trình duyệt thường; gọi bởi src/comic/sync.rs `pull_read`.
- (v0.8.2) brread.rs đọc thêm Zen/Firefox/LibreWolf/Waterfox (SQLite).

- (v0.8.3) Nguồn truyện HentaiVnx: src/comic/src.rs (chọn nguồn, `sfx`), src/comic/hvn.rs (đọc HTML: recent / search / follows / detail / pages / page_bytes), rẽ nhánh ở src/comic/api.rs; 2 nút chọn nguồn ở src/ui/common/tabbar.rs; nạp lại khi đổi nguồn: src/app.rs (`last_src`), explore.rs / follow.rs (`reset`).
- (v0.8.5) Mở truyện nhanh: src/comic/pf.rs (RAM 100 truyện LRU `detail_ram`, tải chung `detail_get`, tải sẵn danh sách ảnh + 2 ảnh đầu `chapter_prefetch`; `api::pages` / `api::page_bytes` hỏi pf trước, `pages_net` / `page_bytes_net` là bản gọi mạng), src/comic/prog.rs (% tải: LIST Khám phá, FOL Theo dõi, DET cửa sổ truyện), `api::detail_with` (phần đầu về sớm), src/comic/cache.rs `detail_prefetch` (rê chuột 150 ms, tối đa 2 truyện); phím Tab đổi nguồn: src/input/keymap.rs `SRC_KEY` + src/app.rs (cạnh phím 1-4); hiện % ở src/ui/comic/explore.rs, follow.rs, detail.rs.
- (v0.8.6) Mạng website: src/comic/api.rs `get1` / `one_host` (đua tên miền song song, `DOWN` / `clear_down`, `PREFER_WEB`), src/platform/webfetch.rs `keep_alive`, src/comic/sync.rs `web_list` (song song 3 trang).

- (v0.8.8) COMIC > khung website nhúng: `platform/webfetch.rs` `pump` tự mở lại khung khi đổi nguồn G <-> H (tránh gọi nhầm website cũ).
- (v0.8.9) COMIC > HentaiVnx Theo dõi: `comic/hvn.rs` `follows` đọc bảng trang /Secure/ComicFollowed.aspx.
- (v0.8.10) COMIC > Theo dõi: `comic/cache.rs` follows_load/save lọc theo nguồn; `comic/sync.rs` follow_meta tách theo nguồn (follow_meta_hv.json).
- (v0.8.11) COMIC > HentaiVnx Theo dõi: chỉ cục bộ (follows_hv.json); `sync.rs` pull_all bỏ qua mạng cho H; `hvn::follows` đã xóa.
- (v0.8.13) COMIC > bình luận: `comic/cmt.rs` `act` (xóa / báo cáo / cảm xúc), `ui/comic/comments.rs` hàng nút dưới mỗi bình luận (dùng chung khung bình luận và Trình đọc).
- (v0.8.14) COMIC > bình luận: `ui/comic/react_icon.rs` (icon cảm xúc vẽ, nút + chip), `core/nfc.rs` `clean_name` (làm sạch tên người dùng), `comic/cmt.rs` `nshort`.
- (v0.8.15) Âm thanh > đầu ra: `audio/wasapi_x.rs` (WASAPI Exclusive), `audio/engine.rs` `Out` / `open_out` (Shared hoặc Exclusive), dòng báo ở `ui/audio/audio_center.rs`.
- (v0.8.16) Thư viện > Công cụ hàng loạt (Tải bìa / Điền thể loại / Xóa cụm chữ; app cũ: `modules/tag/tag_bulk_cover_web.py`, `modules/genre/*`, `tag_text_web.py` `p2b_cut_text`, `web/js/tag/tag_bulk_cover.js`): `ui/library/lib_bulk.rs` (cửa sổ), `library/bulk.rs` (mạng + việc nền), `library/tagwrite.rs` (ghi tag), nút "Hàng loạt" ở `ui/library/lib_page.rs`. COMIC mặc định Góc Truyện khi vào Khám phá / Theo dõi: `app.rs` `cm_in`.
| Panel thông tin bài (Thư viện, bên phải danh sách bài): bìa + cỡ bìa, ô tag sửa được, Lưu tag, Xóa bài (Thùng rác) | src/ui/library/lib_info.rs, lib_page.rs (chia cột, `info`), lib_views.rs (`song_list` bỏ cột Định dạng / Thời gian / Tim), library/tagwrite.rs (`read_info`, `write_fields`), platform/shell.rs (`recycle`) | v0.8.17, chưa biên dịch; khối n.libinfo / f.libinfo trong Tùy chỉnh giao diện |
| Bấm 1 chọn / bấm 2 phát; nút Đổi ảnh, Xuất file, Tìm Online ở panel | src/ui/library/lib_views.rs (`song_list`), lib_info.rs, library/tagwrite.rs (`cover_bytes`, `set_cover_from_file`), platform/filedlg.rs | v0.8.18, chưa biên dịch |
| Hỏi Lưu / Bỏ / Ở lại khi sửa dở rồi bấm bài khác | src/ui/library/lib_info.rs (`ask`) | v0.8.19, chưa biên dịch |
| Bảng Tìm ảnh bìa Online của 1 bài (nút Tìm Online ở panel): lọc rác, lưới ảnh, Dùng ảnh này | src/ui/library/lib_cover.rs, library/covsearch.rs (mạng), lib_info.rs (`cov`, `cover_ui`), lib_page.rs, input/esc.rs (`Ov::Cover`) | v0.8.20, chưa biên dịch; app cũ: `modules/tag/tag_cover_web.py` `p4_cover_search` |
| Chọn nhiều bài (Ctrl / Shift + bấm) + panel "Đã chọn N bài"; bảng Tải bìa hàng loạt có bìa Hiện tại / Đề xuất, bấm tên bài chọn ảnh khác | src/ui/library/lib_views.rs (`song_list`), lib_page.rs (`multi`, `multi_panel`, `open_bulk`), lib_bulk.rs, lib_cover.rs (`open_pick`), library/bulk.rs (`Row.before`), library/covsearch.rs (`thumb_of`) | v0.8.21, chưa biên dịch |
| Bảng Điền thể loại 2 phần (Tìm thấy / Không tìm thấy gom theo nghệ sĩ, gán tay) | src/ui/library/lib_bulk.rs (`genre_rows`, `build_groups`) | v0.8.22, chưa biên dịch |
| Bảng Xóa cụm chữ xem trước tức thì (cũ → mới, tick từng bài) | src/ui/library/lib_bulk.rs (`cut_changed`, hàng `bulk_cut_rows`), library/bulk.rs (`cut_rows`) | v0.8.23, chưa biên dịch |
| Panel thông tin bài: bìa bo góc, chip thông số (định dạng / bit / kHz / kbps / dung lượng), nút lưới 2x2, thanh Lưu tag cố định đáy, ô tag căn giữa, nút Tìm lyric, gạch dọc ngăn danh sách | src/ui/library/lib_info.rs (`style`, `chips`, `centered`, `lyric_ui`), lib_page.rs (gạch dọc khối n.libdiv2, kéo được), library/tagwrite.rs (`Tech`), ui/now/lyric_find.rs (dùng lại) | v0.8.26, chưa biên dịch |
- (v0.8.30) Thanh tab (tabbar.rs): viên thuốc 2 chấm (vàng Mini-Player, xanh dương Cấu hình) nằm TRƯỚC viên thuốc 4 chấm trang; bỏ chấm Công cụ (`Acts.tools`, nhánh Công cụ của top_menus.rs). Bình luận: `comic/cmt.rs` `clean` đánh dấu #tên bằng U+E000..U+E001, `ui/comic/comments.rs` `text_job` tô xanh #tên, `one_s` + `body` nhận hệ số cỡ chữ; icon cảm xúc đã chọn thay chữ; cỡ chữ bình luận Trình đọc: ComicUi.rfs (core/config.rs, defaults.rs `COMIC_RFS`, ui/comic/tune.rs, ui/comic/reader.rs).
- (v0.8.32) Nút nguồn truyện: 1 icon vẽ của web đang dùng kế nút thu nhỏ: src/ui/common/tabbar.rs (cuối hàm `show`), bấm -> comic/src.rs `set`.
- (v0.8.33) Icon nguồn truyện vẽ theo logo Góc Truyện Tranh / HentaiVN (cuối `show` trong tabbar.rs).
- (v0.8.34) Lượt xem trên bìa: comic/api.rs (`Item.vw`, `view_json`, `view_html`, `fmt_views`), ui/comic/explore.rs (`views`, `card`), ui/comic/follow.rs (`card_fav`).
- (v0.8.35) Logo nguồn truyện trên thanh tab (COMIC): ẢNH logo thật src/ui/common/logos/{goc,hvn}.png (nhúng exe), nạp texture một lần ở src/ui/common/src_logo.rs; vẽ / bấm đổi nguồn ở tabbar.rs.

- (v0.8.37) Android: src/lib.rs (android_main), platform/runner.rs `run_android`, .github/workflows/android.yml, Cargo.toml [package.metadata.android].

- (v0.8.38) Lượt xem: src/ui/comic/explore.rs (`poll` bổ sung `vw`, `start` tải lại nếu cache lẫn), src/ui/comic/detail.rs (khung Lượt xem dưới bìa, `VW_H`); logo trong suốt: src/ui/common/logos/*.png + tabbar.rs.
- (v0.8.55) COMIC trên Android (Khám phá / Theo dõi báo lỗi 403): `src/platform/proxy.rs` (gọi Worker /api/p, /api/h), `src/platform/webfetch.rs` (bản không-Windows gọi proxy), Worker: `tools/mobile_worker/worker_core.js` (`hvn`), `.github/workflows/android.yml` (env JUSTK_WORKER_URL).

- (v0.8.56) `.github/workflows/android.yml`: sửa cú pháp YAML dòng 17 (tên bước có dấu hai chấm, nay để trong nháy kép).

- (v0.8.57) HentaiVN Android: `src/comic/hvn.rs` (`get` kiểm tra nội dung, `page_bytes` lùi Worker), `src/comic/covers.rs` (`via_worker`), `src/platform/proxy.rs` (`img_hvn`), Worker `/api/h` + `/img?h=hvn`.

- (v0.8.58) Android: nhãn Kết nối ẩn (ui/comic/explore.rs); thư mục nhạc mặc định (core/config.rs `load_from`).

- (v0.8.59) Nhạc Google Drive: liệt kê + phát qua HTTP Range = src/library/gdrive.rs; quét Drive = `spawn_drive` trong src/library/scan.rs; nguồn thư viện chọn ở `App::lib_dir()` (src/app.rs); ô nhập Drive ở src/ui/settings/settings_win.rs (mục Thư viện nhạc).
- (v0.8.61) Lý do Thư viện trống: src/library/gdrive.rs `status()` hiện ở src/ui/library/lib_page.rs; Theo dõi Android báo chưa đồng bộ: src/comic/sync.rs `pull_all`.
- (v1.1.3) Nhạc Drive: src/library/gdrive.rs `bad_head` (kiểm đầu file nhạc), `fetch` (nhớ lý do lỗi), `HttpRange::open` (tải đoạn đầu + kiểm tra ngay).
- (v1.1.4) Lý do lỗi Drive (403...): src/library/gdrive.rs `why`; thử lại khi quá nhanh trong `fetch`.
- (v1.1.5-1.1.6) Cửa sổ truyện: src/ui/comic/detail.rs, `narrow` (< 560): bìa + tên, giới thiệu ngang, hàng nút (lượt xem + Theo dõi / Đọc từ đầu / Bình luận), chương 1 cột; PC giữ cột trái 272. Icon + số lượt xem: explore.rs `views_c`.
- (v1.1.7) Đăng nhập điện thoại bằng mã 8 số: src/platform/link.rs (Worker /api/link), src/ui/comic/phone_login.rs (PC `pc_box` trong hộp Kết nối website; Android `phone_box` đầu trang Theo dõi), comic/api.rs `jwt*`, platform/proxy.rs (header x-auth), tools/mobile_worker/worker_core.js `link`. Chương trong cửa sổ truyện màn hẹp: 3 cột (detail.rs).

- (v1.1.8) Liên kết điện thoại MỘT lần: platform/link.rs `key_or_new` / `push` (PC đẩy im lặng mã mới, gọi từ comic/sync.rs `pull_all`) / `renew` (Android tự lấy mã mới, gọi từ sync.rs và phone_login.rs); Worker /api/link giữ `sess:<khóa>` 90 ngày.
- (v1.1.9) Android: reader.rs `list_tog` (chạm chấm mở / đóng chương), `pw` khít màn hình; explore.rs / follow.rs `cols` = 3.
- (v1.1.10) Android: input/keymap.rs `BACK_KEY` + input/esc.rs `hit` + app.rs (`bs`) = nút Back; input/hold.rs `tick` (đè giữ 3 giây = F5) gọi từ ui/comic/explore.rs, follow.rs.
- (v1.1.11) Đồng bộ PC <-> điện thoại: comic/devsync.rs (`run`, `kick`, `bump`), Worker /api/dsync; readstate.rs `export` / `merge_remote`. Android bìa to: explore.rs `LM` / `RM` / `PHONE_GAP`.

- (v1.1.12) Thanh tab PC: src/ui/common/tabbar.rs (4 chấm đầu thanh, nguồn truyện sau chấm, phiên bản bên phải). Mini-Player: icon `b.mini` ở src/ui/common/playbar.rs (tham số `mini`), xử lý `mini_req` ở src/app.rs. Cấu hình: src/ui/settings/settings_win.rs (mục 8, `take_slots`) -> app.rs mở `menus.toggle(2, ...)`.
- (v1.1.12) Nút Đã đọc / Đọc từ đầu / đọc tiếp: src/ui/comic/detail.rs (`Act::Done`, `done_menu`, `pick_done`, `mark_done`, `open_resume`, `auto`), src/comic/readstate.rs (`mark_many`, `last_idx`), src/ui/comic/follow.rs (Android gọi `open_resume`). Đè giữ 1,5 giây: src/input/hold.rs `HOLD_MS`; gọi ở reader.rs, lib_views.rs (`hold_rescan` -> lib_page.rs `rescan`), explore.rs, follow.rs.
- (v1.1.13) Khung đăng nhập điện thoại: src/ui/comic/phone_login.rs (`phone_box`, `showing`) gọi từ explore.rs `body` và follow.rs `body`. Chương chưa / đã đọc: detail.rs (lưới chương, `readstate::state`).

- (v1.1.14) Nhạc Drive: `src/library/gdrive.rs` thử 3 đường tải (API khóa, drive.usercontent, drive.google.com/uc), nhớ đường dùng được; `src/library/scan.rs` quét lại bài Drive có thời lượng 0 và ước tính thời lượng MP3 (`mp3_estimate`); thanh tua: `Player::frac()` (src/player.rs), playbar.rs, mini_page.rs (chưa biết thời lượng: thanh ở 0, số cuối `--:--`, không tua).

- (v1.1.15) Danh mục nhạc PC -> điện thoại: `src/library/musiccat.rs` (PC gửi, điện thoại nhận), Worker `/api/cat` (tools/mobile_worker/worker_core.js), gọi từ `scan.rs spawn_drive`, `cover.rs embedded_picture`, `app.rs` (sau quét).
- (v1.2.1) Nhạc lưu về máy (Android): src/library/offline.rs (`sync`, `local`, `status`, `download`); hook ở src/library/scan.rs `spawn_drive`, src/library/gdrive.rs `open_media` / `fast_seek` / `warm` / `fetch_range` / `idle_secs`; dòng trạng thái ở src/ui/library/lib_views.rs `song_list`. Lưới Nghệ sĩ 3 cột trên điện thoại: src/ui/artist/artists_grid.rs (`NARROW`, `row_h`).
- (v1.2.2) Tắt màn hình vẫn phát: src/platform/wake.rs `set` (gọi ở src/app.rs `update`). Ảnh nghệ sĩ Android = bìa bài đầu: src/ui/artist/artist_photo.rs `set_fallback`. Lưu nhạc khi mở bằng danh sách đã lưu: src/library/offline.rs `sync_tracks`.
- (v1.2.3) Ảnh nghệ sĩ PC -> điện thoại: src/library/musiccat.rs (`photo_thumb`, `artist_pic`, trường `p`), nạp ở src/ui/artist/artist_photo.rs `load`.
- (v1.2.4) Trang Đang phát điện thoại: src/ui/now/now_page.rs biến `phone` (bìa trái, tên bài phải, tab 3 mục, không Sửa lời). Tải nhạc về máy song song: src/library/offline.rs `download` (`PAR`, `CHUNK`).

- (v1.2.8) Màn hình khóa Android (bảng nhạc + tiến độ lưu nhạc): src/platform/notify.rs `set_now` (gọi ở src/app.rs `update`), giữ Wi-Fi: wake.rs. Thanh phát điện thoại 3 nhóm: ui/common/playbar.rs `compact`. Thư viện điện thoại chỉ Năm trên bìa: ui/library/lib_page.rs `sort_row`. Bìa nét: library/thumbs.rs THUMB_PX, library/cover.rs `embedded_picture`.
- (v1.2.10) Nút màn hình khóa: java/com/justk/rs/MediaCb.java -> src/platform/notify.rs `load_cb`, `set_ctl` (src/platform/media.rs) -> app.rs `background`. Gắn Java vào APK: .github/workflows/android.yml. Quét lại Drive khi mở app: app.rs (nạp cache).
- (v1.2.11) Android: Đang phát không có 3 nút (now_page.rs `if !phone`); chặn tràn khung trang (app.rs CentralPanel); lưới Nghệ sĩ không thanh công cụ (artists_grid.rs).
| Android: luồng ra bộ đệm nhỏ, Dừng tắt tiếng ngay (v1.2.17) | src/audio/android_out.rs, src/audio/engine.rs (`Out::A`, `hold`) | |
| Android: mở lại app không bị màn trắng (v1.2.18) | src/platform/runner.rs (`run_android`) | |

- (v1.2.20) Tìm lời thêm Lời Việt: src/library/loiviet.rs (`search`), gọi từ lrclib.rs `search`. Bảng âm thanh điện thoại: ui/audio/audio_center.rs `phone`, mở bằng nút ở ui/now/phone_now.rs (`take_audio_req`). Khung website tự đóng: platform/webfetch.rs (`CHK`, `closed_gen`). Ẩn cmd PC: main.rs.

- (v1.3.0) Xác thực Hi-Res: thuật toán src/audio/hires.rs (`inspect_file`, chép Mornye) + src/audio/hires/; thẻ giao diện src/ui/now/hires_view.rs (`show`, gọi trong now_page.rs tab 2 trước spec_view); cache src/library/hirescache.rs (`get`, `put`, data/hirescache.json).

## Đính chính v1.3.1
Tab Xem phổ cũ (analyze.rs, spec_view.rs, speccache.rs, techcache.rs, techscan.rs, nút / tooltip của phổ, ô Cutoff / DR / RG, tiến độ Quét thông số) ĐÃ GỠ; các mục mô tả chúng ở trên không còn hiệu lực. Tab Thông tin chỉ còn thẻ Xác thực Hi-Res (ui/now/hires_view.rs + audio/hires).

- v1.3.2 (lượt 275): tab Thông tin tự kiểm tra Hi-Res, thẻ Tệp nguồn, phổ trung bình, soi nền cả thư viện (ui/now/hires_view.rs, library/hirescache.rs v2); điện thoại có nút Thông tin (ui/now/phone_now.rs).

- v1.3.3 (lượt 276): thêm phổ đồ màu, LUFS, đỉnh, RMS, dải động, vỡ tiếng từng kênh (audio/loud.rs, ui/now/loud_view.rs; hirescache v3, phổ đồ ở thư mục gram/).

- v1.3.4 (lượt 277): LUFS + đỉnh thực bằng ebur128; dải động / chạm đỉnh theo công thức Mornye; nút Sao chép báo cáo; hirescache v4.

- v1.3.5 (lượt 278): dựng lại tab Thông tin theo mẫu Mornye (ui/now/loud_view.rs: nhóm thẻ, phổ đồ có trục và thang màu, phổ trung bình tô màu, MD5; hirescache v5).

- v1.3.6 (lượt 279): tab Thông tin thêm Độ lớn (tag ReplayGain), Đang xử lý và đầu ra, So sánh hai file (PC; audio/nulltest.rs, platform/filedlg.rs pick_audio).

- v1.3.7 (lượt 280): tab Thông tin: Xác thực Hi-Res lên đầu; ô cỡ chữ + độ đậm riêng (Tùy chỉnh giao diện > Đang phát > Tab Thông tin, mã f.fsninfo); tự phân tích sẵn bài đang phát (hires_view::prefetch) để mở tab là có kết quả.
- v1.3.8 (lượt 281): tab Thông tin: file m4a (ALAC) và mọi file không phải FLAC / WAV nay hiện đủ thông tin (codec, bit, tần số, cutoff ước tính, thẻ Hi-Res dạng thông số); thêm khung xác nhận Hi-Res cạnh chữ "Thông tin âm thanh"; phổ đồ làm lại theo app cũ (ui/now/loud_view.rs `badge`, `basic_card`, `gram`; ui/now/hires_view.rs `basic`, `est_cut`; library/hirescache.rs v6).
- v1.3.9 (lượt 282): tab Thông tin có ba tab con Phổ đồ / Đường cong phổ / Phân bổ bit (bấm mới hiện) + Phóng to, Phân tích lại: ui/now/loud_tabs.rs (`show`), đo ở audio/specx.rs (`measure`).
- v1.3.10 (lượt 283): bỏ soi nền Hi-Res cả thư viện (app.rs, hires_view.rs); khung Hi-Res thu gọn (loud_view.rs).
- v1.3.11 (lượt 284): quét chất lượng một lần (hires_view::background), nút + trạng thái ở Cài đặt > Thư viện nhạc, gửi kết quả sang điện thoại (musiccat::quality / slim).
- v1.3.12 (lượt 285): Kho tiện ích: Cài đặt > TIỆN ÍCH > Kho tiện ích (ui/settings/ext_view.rs `show`, `release`); bộ máy src/extensions/: model.rs (`parse_registry`), net.rs (`check_url`, `fetch_bytes`, `download_file`, `hash_file`), store.rs (`save_state`, `load_state`, cache registry / biểu tượng), hub.rs (`add_repo`, `refresh_all`, `install`, `uninstall`, `verify`, `latest`), ver.rs (`cmp`, `newer`). Dữ liệu ở <data>/extensions/.
