# CẤU TRÚC HỆ THỐNG JUST.K RS (kế hoạch; chưa có mã, mọi mục là THIẾT KẾ DỰ KIẾN)

## 1. Cây thư mục dự kiến
```
justk-rs/
  Cargo.toml  Cargo.lock  build.rs        (phiên bản, icon .exe)
  .github/workflows/build.yml             (cargo build --release trên Windows)
  assets/icons/*.svg  assets/fonts/        (bộ 56 icon, font tiếng Việt: giấy phép phải ghi)
  THIRD_PARTY_NOTICES.md
  src/
    main.rs                               (khởi động cửa sổ, vòng lặp, kênh luồng nền)
    app.rs                                (trạng thái chung, điều hướng trang, phím tắt)
    core/        config.rs defaults.rs paths.rs slots.rs events.rs i18n_vi.rs
    ui/common/   theme.rs tooltip.rs icon.rs tabbar.rs src_logo.rs (+ logos/*.png) top_menus.rs dialog.rs widgets.rs
    ui/home/     hero.rs rows.rs sidebar.rs
    ui/now/      now_page.rs lyric_view.rs free_layout.rs lyrics.rs
    - `src/ui/now/phone_now.rs` (v1.2.12, chỉ Android): trang Đang phát điện thoại theo ảnh mẫu: tiêu đề, bìa giữa (hé bìa trước / kế, chạm để chuyển), tên bài, thanh tua, 5 nút, nút Lời bài hát (lời thay chỗ bìa).
    ui/audio/    audio_center.rs quick_menu.rs actions.rs
    ui/library/  lib_page.rs lib_list.rs lib_tree.rs albums.rs artist.rs playlist.rs
    ui/comic/    explore.rs follow.rs detail.rs reader.rs comments.rs mini.rs
    ui/settings/ settings_page.rs pages_*.rs
    audio/       engine.rs decode.rs output.rs eq.rs replaygain.rs crossfade.rs devices.rs
    library/     scan.rs tags.rs index.rs thumbs.rs
    comic/       api.rs cache.rs covers.rs sync.rs   (v0.6.18 có sync.rs: đồng bộ Theo dõi; auth.rs: đợt 4b, hoãn)
    platform/    tray.rs media_keys.rs window.rs
    tools/       (đợt 5) tag_edit.rs spectrum.rs cut_merge.rs organizer.rs
  tests/         (kiểm thử logic: quét, tag, cache LRU, đọc dữ liệu cũ, API comic bằng dữ liệu mẫu)
  .doc/          QUY_TAC.md CAU_TRUC_HE_THONG.md BAN_DO_APP.md TIEN_DO_FIX.md HANDOFF.md DAC_TA_*.md KE_HOACH_BUILD.md
```
Quy ước (QUY_TAC B5): mỗi file một chức năng, header "Thuộc / Làm / Không làm", ~400-500 dòng. `core/` và `ui/common/` chỉ chứa thứ dùng chung từ hai chức năng.

## 2. Luồng và kênh
- Luồng giao diện (egui): vẽ, nhận chuột / phím, đọc trạng thái. Không I/O, không giải mã ảnh.
- Luồng âm thanh: giải mã + xuất qua `cpal`; gửi vị trí / trạng thái về giao diện bằng kênh (cập nhật thưa).
- Luồng nền (tokio + thread pool): quét thư viện, đọc tag, giải mã / thu nhỏ ảnh, mạng comic, cache đĩa.
- Giao tiếp bằng `crossbeam-channel`; mỗi tin nhắn yêu cầu `ctx.request_repaint()` đúng một lần.

## 3. Dữ liệu
- App RIÊNG, dữ liệu riêng trong thư mục của `directories` (cấu hình `justk_rs.json`, thư viện, danh sách phát, theo dõi, cache). KHÔNG đọc / ghi `data/` của app JUST.K cũ (đã chốt 2026-12-05).
- Cache ảnh: đĩa (bìa đã thu nhỏ; COMIC trần 2 GB) + RAM LRU có trần dung lượng.

## 4. Nguyên tắc nối trang
Điều hướng là một `enum Page`; mỗi trang một module với hàm `ui(&mut self, ctx, ui)`; trang không hiện thì không vẽ, không giữ texture lớn.

## Đính chính 2026-12-05 (Đợt 0)
- Dùng `eframe` (glow) làm vỏ cửa sổ thay vì ghép tay egui_glow + winit + glutin (chờ người dùng duyệt). Cây thư mục thực tế Đợt 0: src/{main,app}.rs, core/, input/keymap.rs, ui/common/{theme,icon,tabbar,tooltip}.rs; phần còn lại vẫn là kế hoạch.

## Đính chính v0.0.2
- Thêm thực tế: src/audio/engine.rs (luồng âm thanh, kênh crossbeam), src/library/scan.rs (quét nền), src/player.rs (trạng thái phát), ui/common/playbar.rs, ui/library/lib_page.rs. Thư viện thêm: rodio 0.20 (symphonia-all), symphonia 0.5, crossbeam-channel 0.5. Chưa có `lru`, `image` (khi làm bìa).

## Đính chính v0.0.4
- Bỏ eframe; thêm src/platform/runner.rs (khung chạy tự viết: Wait / WaitUntil, vẽ theo giờ hẹn egui). src/main.rs chỉ gọi platform::runner::run(). Nút Đóng đặt cờ App.quit, runner thoát.


## Đính chính v0.0.6
- Thêm: src/library/cache.rs (lưu / nạp danh sách quét), src/library/cover.rs (luồng nền đọc + thu nhỏ bìa nhúng), src/ui/now/now_page.rs (trang Đang phát), src/platform/shell.rs (mở File Explorer). Player có Trộn / Lặp + lịch sử. Thư viện thêm: image 0.25 (jpeg, png). Cấu hình thêm `shuffle`, `repeat`. Dữ liệu thêm: `library_cache.json` cạnh `justk_rs.json` trong thư mục dữ liệu riêng.

## Đính chính v0.0.7
- Thêm src/library/thumbs.rs (bìa nhỏ: luồng nền + LRU). App giữ `Thumbs` dùng chung cho Thư viện và thanh phát. Thư viện thêm: lru 0.16. Cấu hình thêm `thumb_cap`.

## Đính chính v0.0.8
- ui/library/lib_page.rs gồm: cây thư mục, lưới Album, trang một album, danh sách bài (một file ~200 dòng; tách khi vượt ~400 dòng, B5).

## Đính chính v0.0.10
- player.rs thêm hàng đợi: `queue` (chỉ số bài của danh sách đang phát, rỗng = cả thư viện) + `qpos`. Trang Thư viện gửi danh sách đang lọc qua `Player::play_in` / `play_list`; Player là nơi duy nhất giữ hàng đợi. Cấu hình không đổi (hàng đợi chưa lưu giữa các lần mở app).

## Đính chính v0.0.12
- player.rs thêm `pending` (bài sắp phát khi Trộn, chọn trước để hiển thị); trang Đang phát nhận `&mut Player` + `&mut Thumbs` (bìa nhỏ dùng chung với Thư viện).

## Đính chính v0.0.14
- Thêm src/library/favs.rs (Thích, favorites.json trong thư mục dữ liệu riêng); Player giữ `favs` để mọi trang dùng chung. Cỡ cửa sổ mặc định ở core/defaults.rs (WIN_W, WIN_H).

## Đính chính v0.0.15
- `Track` (library/scan.rs) thêm `year`, `lossless`; cache danh sách đổi phiên bản 2 (cache cũ bị bỏ, quét lại tự động).

## Đính chính v0.0.16
- Thêm src/library/lyrics.rs (đọc .lrc). NowPage giữ `lyr` (lời bài đang phát), `tab`, `last_line`; không thêm cấu hình mới.

## Đính chính v0.0.17
- Thêm src/audio/symsrc.rs (nguồn âm symphonia). Engine: rodio Decoder trước, symsrc khi lỗi. NowPage thêm kênh `ltx/lrx` nạp lời ở luồng nền. Trần cache bìa nhỏ tối thiểu 160.

## Đính chính v0.0.18
- ui/library: lib_page.rs (trạng thái, lọc, sắp xếp, nút phát) + lib_views.rs (vẽ; module con qua `#[path]`). library/playlists.rs mới; Player giữ `lists`. Thư mục dữ liệu thêm `playlists.json`.

## Bổ sung v0.0.21
- Thêm src/ui/common/quick.rs (Tìm nhanh). Engine thêm lệnh `Cmd::Device` và dùng `rodio::cpal` (đã đi kèm rodio, không thêm thư viện mới).

## Bổ sung v0.0.22
- Thêm src/audio/dsp.rs. Chuỗi âm: Decoder (rodio) hoặc SymSource -> EqSource -> Sink. Cài đặt EQ chia sẻ qua `Arc<EqShared>` (nguyên tử), engine nhận Cmd::Eq. Không thêm thư viện.

## Bổ sung v0.0.23
- Thêm src/ui/settings/{mod,settings_win}.rs (Cài đặt, trước nằm trong app.rs). Engine: `append_src` dùng chung cho Play và Preload; Gapless = nối thêm nguồn thứ hai vào cùng Sink, engine báo `Evt::Advanced` khi nguồn đầu hết.

## Bổ sung v0.0.24
- Không thêm file / thư viện. Crossfade = engine mở Sink thứ hai trên cùng luồng ra, chỉnh âm lượng hai Sink theo thời gian chạy (chỉ tính khi đang phát), hết thì bỏ Sink cũ và báo `Evt::Advanced`. Tua / Phát / Dừng hủy chồng bài.

## Bổ sung v0.0.25
- Thêm src/platform/media.rs. Thư viện mới (chỉ Windows): souvlaki, windows-sys. Phím bấm -> luồng media -> kênh -> `UserEvent::Media` đánh thức vòng lặp -> `App::background()`. Khi thu nhỏ, runner không vẽ nhưng vẫn gọi `background()` (nhờ vậy phím media và chuyển bài tự động vẫn chạy).

## Bổ sung v0.0.26
- Thêm src/platform/tray.rs, src/ui/mini/{mod,mini_page}.rs. Thư viện mới (chỉ Windows): tray-icon. Menu khay dùng chung kênh `MediaAction` với phím media (thêm Show / ToggleWindow / Quit); App đặt `win_req`, runner thực hiện (ẩn cửa sổ = `set_visible(false)`, vòng lặp vẫn chạy `background()` không vẽ). Mini-Player = cùng cửa sổ, đổi cỡ bằng `ViewportCommand`.

## Bổ sung v0.0.27
- Không thêm file / thư viện. Engine giữ thêm trạng thái `cur_path`, `next_path`, `base` để tua dự phòng; cấu hình thêm `last_pos`.

## Bổ sung v0.0.29
- Thêm src/ui/common/svg.rs (không thêm thư viện). `tabbar::show` trả `Acts` {settings, quick, reload}; `playbar::show` thêm tham số `settings`.
- v0.0.30: thêm src/ui/audio/{mod,audio_center,quick_menu,actions}.rs (Trung tâm âm thanh + menu chuột phải; việc đổi cài đặt âm thanh gom ở actions.rs) và src/ui/now/lyric_view.rs (khung vẽ lời). `playbar::show` đổi tham số: `center: &mut bool`, `mixer: &mut Option<Response>`; `NowPage::ui` trả `Option<(u8, String)>` (ca sĩ / album / năm vừa bấm); `settings_win::show` bỏ tham số `player`, `devs`. Config thêm `cf_len`.
- v0.0.33: thêm src/audio/analyze.rs (soi phổ ở luồng nền, FFT tự viết, không thêm thư viện), src/library/artists.rs (tách nhiều ca sĩ, dùng chung thanh phát + trang Đang phát), src/ui/now/spec_view.rs (vẽ tab Xem phổ). `playbar::show` thêm tham số `seek_color`, `meta`; `Thumbs` thêm `accent()`; `NowPage` giữ luồng soi phổ + LRU 4 báo cáo; app.rs: thanh phát cao 91 có lề.

- v0.0.35: thêm src/ui/now/free_layout.rs (chế độ Tùy chỉnh giao diện trang Đang phát). `NowPage::ui` nhận thêm `&mut NowUi` (core/config.rs: bố cục, vạch căn chỉnh, lưới); `App.now.fr` giữ trạng thái chỉnh. Màu nền theo bìa: `theme::tinted` gọi ở app.rs.

- v0.0.36: thêm src/ui/common/text.rs (cắt chữ bằng "…"). dsp.rs thêm Crossfeed (EqShared có cờ `cf`; engine nhận `Cmd::Feed`). platform/shell.rs thêm `round_corners` (windows-sys thêm feature Win32_Graphics_Dwm, Win32_Graphics_Gdi).

- v0.0.37: không đổi cấu trúc file (chỉ sửa src/ui/now/now_page.rs).

- v0.0.38: Track (library/scan.rs) thêm trường `genre`; không đổi cấu trúc file.

## Cập nhật v0.0.42
- Thêm src/ui/now/lyric_edit.rs: cửa sổ Sửa lời + logic chuẩn hóa lời thuần (không đụng file; ghi .lrc vẫn ở library/lyrics.rs).

## Cập nhật v0.0.43
- Thêm src/library/lrclib.rs (mạng LRCLIB, luồng nền, kết quả qua crossbeam-channel) và src/ui/now/lyric_find.rs (bảng Tìm lời). Thêm thư viện reqwest 0.12 (blocking, rustls-tls). lyric_edit.rs giữ thêm trạng thái chế độ Timestamp / Chạy thử.

- v0.0.45: `Quick::show(ctx, pal, player, thumbs)` có thêm tham số `thumbs` (bìa trong kết quả Tìm nhanh). Không thêm file / thư viện.

- v0.0.52: thêm src/library/techcache.rs (nhớ Cutoff / DR / RG theo đường dẫn + cỡ + ngày sửa file; techcache.json trong thư mục dữ liệu riêng, ghi nền khi rảnh). Free (ui/now/free_layout.rs) thêm `bar`, `page`, `xf_w`, `run`: lớp Tùy chỉnh chạy trong một Area phủ cửa sổ, gọi từ app.rs sau khi vẽ trang và Thanh phát. playbar::show nhận thêm `fr`, `nu` (cfg.now_ui). Không thêm thư viện.

- v0.0.53: luồng soi phổ (now_page.rs) chạy mức nền Windows (platform/shell.rs `low_priority`); `analyze(path, img, bg)` nghỉ giữa gói khi `bg`; free_layout.rs có nhóm khối b.* / t.* / còn lại (`grp`) và `xf_wh`; thanh tab (tabbar.rs) nhận `Free` + `NowUi`.
- v0.0.54: thêm src/library/techscan.rs (quét thông số cả thư viện một lần, luồng nền mức thấp); bỏ soi bài đang phát / bài kế trong now_page.rs.
- v0.0.57: platform/shell.rs thêm `mica_supported` / `enable_mica` (DWM, Windows 11 build >= 22621); runner.rs mở cửa sổ trong suốt khi Mica bật (lỗi thì mở lại không Mica); theme.rs thêm `bg_fill` / `set_mica`, Palette có `mica`; core/config.rs + defaults.rs thêm `mica`.
- (v0.0.62) src/core/fold.rs: chuẩn hóa chữ không dấu cho tìm kiếm (dùng ở library/scan.rs, library/cache.rs, ui/library/lib_page.rs, ui/common/quick.rs).

- (v0.0.66) Thêm src/core/slots.rs (3 ô cấu hình), src/ui/common/top_menus.rs (menu thả xuống Công cụ / Cấu hình ở thanh tab). Xóa src/ui/common/cover_bg.rs (bỏ ảnh bìa làm nền). `Acts` của tabbar.rs: `quick`, `tools`, `slots` (bỏ `settings`, `reload`).

- v0.0.76: thêm src/ui/artist/artist_crop.rs (hộp Cắt ảnh / Xem cách hiển thị của trang Nghệ sĩ); artist_store.rs thêm `crop_photo`, `photo_dim`. Không thêm thư viện.

- v0.0.77: thêm src/ui/artist/artists_grid.rs; quick.rs dùng Photos của ui/artist; artist_photo.rs thêm `with_cap`. Không thêm thư viện.

- v0.0.86: thêm src/ui/common/edge_nav.rs (mũi tên chuyển trang ở hai mép cửa sổ). Config: `cover_sz` -> `cover_px`. Không thêm thư viện.
- (v0.4.15) Luồng quét thư viện: lần đầu gửi `Batch` + `Done`; các lần sau gửi `Full(tracks, changed)` một lần (so ngày sửa + dung lượng, không đọc lại tag file chưa đổi).

- (v0.5.2) COMIC bước 1: `src/comic/api.rs` (mạng, luồng nền), `comic/cache.rs` (data/comic_cache/: recent.json, host.txt, covers/*.jpg), `comic/covers.rs` (4 luồng nền tải + thu nhỏ bìa, LRU texture, nạp tối đa 6 ảnh / khung), `ui/comic/explore.rs` (lưới ảo hóa). Trang 3 trong `cfg.page` (nhãn "Khám phá") vẽ bằng `ExplorePage::ui`. Luồng: giao diện -> `request()` tạo luồng gọi `api::recent` -> kênh crossbeam -> `poll()`.
- (v0.5.3) COMIC bước 2: `ui/comic/detail.rs` (cửa sổ truyện, vẽ đè trang Khám phá, dùng chung `Covers` của explore.rs), `comic/api.rs` thêm `Access` / `parse_curl` (Cookie + UA dán từ trình duyệt, lưu `data/comic_cache/access.json`) và `detail()`; `comic/cache.rs` thêm `detail/<mã>.json`, `follows.json`; `platform/shell.rs` thêm `open_url`.
- (v0.5.9) `core/nfc.rs`: ghép dấu Việt rời thành chữ dựng sẵn (dùng cho chữ lấy từ website COMIC).
- (v0.5.16) `src/platform/webfetch.rs`: cầu nối trình duyệt nhúng WebView2 (wry) mở khi website chặn, đóng sau 30 giây rảnh; gọi từ `comic/api.rs` (get1), đánh thức qua `UserEvent::Web` trong `platform/runner.rs`.

- (v0.6.1) COMIC Khám phá: `comic/cache.rs` lưu tới 240 truyện đầu + số trang (recent.json); `comic/api.rs::recent_multi` tải 3 trang cùng lúc; `comic/covers.rs` có hàng chờ phụ `warm` (nạp sẵn bìa phía dưới, chỉ lưu đĩa).

- (v0.6.3) COMIC bình luận: `comic/cmt.rs` (GET bình luận + làm sạch), `ui/comic/comments.rs` (khung bên phải cửa sổ truyện, do `detail.rs` gọi).
- (v0.6.15) `ui/comic/tune.rs`: bảng Tùy chỉnh giao diện COMIC, do `app.rs` gọi khi `cfg.page >= 3` và chế độ Tùy chỉnh bật; ghi vào `cfg.cm_ui`, `explore.rs` / `detail.rs` chỉ đọc.
- (v0.6.16) `ui/comic/follow.rs`: trang Theo dõi (do `app.rs` gọi khi `cfg.page == 4`), dùng `explore::card` và `Covers` của Khám phá; cấu hình `cfg.cm_fl`. Mọi văn bản vào app từ file / mạng phải qua `core::nfc::nfc_vi` ở đầu vào.

- (v0.6.17) src/input/esc.rs: thứ tự các bảng đang mở, Esc đóng bảng mở sau cùng (QUY_TAC B12).
- (v0.6.18) src/comic/sync.rs: đồng bộ Theo dõi với website (kéo về `pull`, đẩy lên `on_toggle`); do ui/comic/follow.rs (nút + tự chạy một lần) và ui/comic/detail.rs (`toggle_fav`) gọi; dữ liệu follow_meta.json, sync_debug.json trong data/comic_cache/.
- (v0.7.2) src/ui/comic/reader.rs: Trình đọc COMIC (Area phủ kín cửa sổ, Order::Foreground; Esc xếp Ov::Reader trên Ov::Detail). App giữ `reader`, lấy yêu cầu đọc từ explore / follow (`take_read`) và yêu cầu toàn màn hình (`fs_req` -> WinReq::Fullscreen).


- (v0.8.1) src/comic/brread.rs: chỉ đọc dữ liệu trình duyệt trên máy (Chrome/Edge/Brave/Cốc Cốc); không ghi, không thư viện mới.

- (v0.8.3) src/comic/: thêm src.rs (nguồn đang dùng, lưu source.txt) và hvn.rs (nguồn HentaiVnx, mã truyện "hv:<slug>"); cache theo nguồn: recent.json / recent_hv.json, follows.json / follows_hv.json.
- (v0.8.5) src/comic/: thêm pf.rs (cache RAM trang truyện, tải chung, tải sẵn ảnh đầu chương) và prog.rs (đếm bước để hiện %). Luồng mở truyện: DetailWin.open -> cache::detail_load (RAM rồi đĩa) -> pf::detail_get (chung với tải sẵn khi rê chuột) -> phần đầu gửi về trước, chương sau -> sau 0,24 s pf::chapter_prefetch -> Trình đọc lấy từ RAM qua api::pages / page_bytes.
- (v0.8.15) `audio/wasapi_x.rs`: đầu ra WASAPI Exclusive (thư viện windows 0.54); `engine.rs` chọn Shared (rodio / cpal) hoặc Exclusive theo `Cmd::Mode`.
- (v0.8.16) `library/bulk.rs` (tìm bìa iTunes / Deezer, tra thể loại, tính xóa cụm chữ, việc nền quét + áp dụng), `library/tagwrite.rs` (ghi tag bằng lofty), `ui/library/lib_bulk.rs` (cửa sổ Công cụ hàng loạt; Esc qua `Ov::Bulk`). Luồng: lib_page nút Hàng loạt -> `Bulk::open_with` (chụp bài đang xem) -> `bulk::scan` (luồng nền, chưa ghi) -> người dùng tick -> `bulk::apply` (ghi) -> `rescan` thư viện.
- (v0.8.17) `ui/library/lib_info.rs` (panel thông tin bài, module con của lib_page): `InfoPanel` giữ bài chọn + ô sửa; đọc tag / ghi tag qua luồng nền + `crossbeam-channel` -> `library/tagwrite.rs` (`read_info`, `write_fields`); xóa bài -> `platform/shell.rs::recycle`; xong thì `take_rescan()` -> lib_page báo app quét lại tăng dần.

- (v0.8.20) `library/covsearch.rs` (mạng: Apple Music + Deezer song song, lọc rác theo từ khóa, ảnh nhỏ 6 luồng, ghi bìa) + `ui/library/lib_cover.rs` (bảng, Esc qua `Ov::Cover`). `InfoPanel` giữ `cov`; `lib_page` gọi `info.cover_ui` mỗi khung; ghi xong thì `rescan`. `bulk.rs` mở `pub(crate)` các hàm mạng / chữ để dùng chung.

- (v0.8.21) `LibPage.multi` / `anchor` (chọn nhiều, lib_views.rs `song_list`), `multi_panel` + `open_bulk` (lib_page.rs). `Bulk` (lib_bulk.rs) có `cov: CoverSearch` ở chế độ chọn (`open_pick` / `take_picked`), `prop` (texture cột Đề xuất) nạp qua `covsearch::load_thumbs` + `thumb_of`; `Row.before` = cỡ bìa trước. `Bulk::ui` nhận `Thumbs` để vẽ cột Hiện tại. `LibPage::cover_open` gồm cả `Bulk::cov_open` (Esc).

- (v0.8.22) lib_bulk.rs: `Grp` + `build_groups` / `group_count` / `genre_rows` (bảng thể loại 2 phần); `start_apply` thêm các dòng của nhóm đã tick + có thể loại.

- (v0.8.23) lib_bulk.rs: Xóa cụm chữ tính lại `bulk::cut_rows` mỗi khi ô gõ đổi (`cut_changed`), bảng riêng 2 cột cũ → mới.
- (v0.8.24) lrclib.rs: `relevant` lọc kết quả sau khi gộp nguồn; `Res.hidden` = số bài bị ẩn; bulk.rs `artists` mở pub(crate).
- (v0.8.26) lib_info.rs dùng lại `ui/now/lyric_find.rs` (bảng Tìm lyric, Ov::Lyric trong input/esc.rs + app.rs); tagwrite.rs thêm `Tech` (thông số kỹ thuật chỉ đọc).
- (v0.8.27) Khối Tùy chỉnh mới `n.libdiv2` / `f.libdiv2` (gạch dọc giữa danh sách bài và panel thông tin) đăng ký trong ui/now/free_layout.rs; `Tech` bỏ BPM.
- (v0.8.29) lib_info.rs: bố cục panel = vùng cuộn (bìa, chip, nút 2x2, ô tag) + thanh đáy cố định (Lưu tag / Xóa bài); `centered` căn giữa khối rộng tối đa 250.
- (v0.8.30) `Acts` của tabbar.rs còn `quick`, `slots` (bỏ `tools`); top_menus.rs chỉ còn menu Cấu hình. ComicUi thêm `rfs` (cỡ chữ bình luận Trình đọc).

- (v0.8.37) Thêm src/lib.rs (khai báo module, `android_main`); src/main.rs chỉ gọi `justk_rs::platform::runner::run()`. Cargo có [lib] cdylib+rlib. Thêm .github/workflows/android.yml.
- (v0.8.39) audio/wasapi_x_stub.rs: thay wasapi_x.rs trên hệ không phải Windows (Android).
- (v0.8.42) build.rs (gốc dự án): chỉ Android, nối libc++ tĩnh cho oboe.
- (v0.8.44) web/mobile (PWA điện thoại, từ app cũ), tools/mobile_app (Capacitor, MainActivity.java), tools/mobile_worker (worker_core.js + worker.js sinh tự động), tools/build_mobile_worker.py, .github/workflows/mobile.yml.
- (v0.8.55) `src/platform/proxy.rs` (chỉ không-Windows): thay trình duyệt nhúng trên Android bằng Cloudflare Worker (/api/p Góc Truyện, /api/h HentaiVN); `webfetch.rs` bản không-Windows gọi vào đây.

- (v0.8.59) `src/library/gdrive.rs`: Thuộc Thư viện nhạc. Liệt kê thư mục Drive (Drive API v3), mở bài nhạc như nguồn đọc-tua được qua HTTP Range (`open_media`). scan.rs / audio/engine.rs / symsrc.rs / cover.rs / lyrics.rs mở file qua `open_media`, nên file máy và bài `gd://` dùng chung đường giải mã.

- (v1.1.12) `Acts` của tabbar.rs còn `toggle_max`, `quick` (bỏ `slots`); `tabbar::show` bỏ tham số `mini`; `playbar::show` thêm tham số `mini: &mut bool`. top_menus.rs (menu Cấu hình) giờ mở từ Cài đặt thay vì thanh tab.

- (v1.2.1) `src/library/offline.rs`: Thuộc Thư viện nhạc Drive (Android). Chép nhạc Drive về `<data>/offline/` chạy nền, đồng bộ sau mỗi lần quét (`scan.rs spawn_drive` -> `offline::sync`), `local(id)` cho `gdrive::open_media` phát từ máy, `status()` hiện ở danh sách Bài hát. Tải đoạn dùng `gdrive::fetch_range`.
- (v1.2.2) `src/platform/wake.rs` (Android): giữ CPU thức qua JNI khi phát / đang lưu nhạc.

- (v1.2.8) `src/platform/notify.rs` (Android): thông báo màn hình khóa qua JNI (MediaSession + Notification), luồng nền riêng 2 giây/lần.
- (v1.2.10) Thư mục `java/` (Android): lớp Java nhỏ, dịch và gắn vào APK ở android.yml (cargo-apk không dịch Java). Ngoại lệ có duyệt cho nút màn hình khóa.

- `src/audio/android_out.rs` (v1.2.17): chỉ Android, luồng ra cpal riêng cho `audio/engine.rs` (bộ đệm nhỏ, dừng / chạy cả luồng).

- (v1.2.20) Thêm src/library/loiviet.rs (nguồn lời Lời Việt, luồng nền cùng lrclib.rs). main.rs: `windows_subsystem = "windows"` (PC không còn cửa sổ cmd) + bộ lọc panic rodio.

- (v1.3.0) Thêm src/audio/hires.rs + thư mục src/audio/hires/ (evidence, fft, inspect, replacement, evidence/streaming, inspect/grid, inspect/layer3; chép Mornye), src/ui/now/hires_view.rs, src/library/hirescache.rs; core/paths.rs `hirescache_file`. Thư viện claxon + md-5.

## Đính chính v1.3.1
Tab Xem phổ cũ (analyze.rs, spec_view.rs, speccache.rs, techcache.rs, techscan.rs, nút / tooltip của phổ, ô Cutoff / DR / RG, tiến độ Quét thông số) ĐÃ GỠ; các mục mô tả chúng ở trên không còn hiệu lực. Tab Thông tin chỉ còn thẻ Xác thực Hi-Res (ui/now/hires_view.rs + audio/hires).

- v1.3.2 (lượt 275): tab Thông tin tự kiểm tra Hi-Res, thẻ Tệp nguồn, phổ trung bình, soi nền cả thư viện (ui/now/hires_view.rs, library/hirescache.rs v2); điện thoại có nút Thông tin (ui/now/phone_now.rs).

- v1.3.3 (lượt 276): thêm phổ đồ màu, LUFS, đỉnh, RMS, dải động, vỡ tiếng từng kênh (audio/loud.rs, ui/now/loud_view.rs; hirescache v3, phổ đồ ở thư mục gram/).

- v1.3.4 (lượt 277): LUFS + đỉnh thực bằng ebur128; dải động / chạm đỉnh theo công thức Mornye; nút Sao chép báo cáo; hirescache v4.

- v1.3.5 (lượt 278): dựng lại tab Thông tin theo mẫu Mornye (ui/now/loud_view.rs: nhóm thẻ, phổ đồ có trục và thang màu, phổ trung bình tô màu, MD5; hirescache v5).

- v1.3.6 (lượt 279): tab Thông tin thêm Độ lớn (tag ReplayGain), Đang xử lý và đầu ra, So sánh hai file (PC; audio/nulltest.rs, platform/filedlg.rs pick_audio).

- v1.3.7 (lượt 280): tab Thông tin: Xác thực Hi-Res lên đầu; ô cỡ chữ + độ đậm riêng (Tùy chỉnh giao diện > Đang phát > Tab Thông tin, mã f.fsninfo); tự phân tích sẵn bài đang phát (hires_view::prefetch) để mở tab là có kết quả.
- v1.3.9: thêm src/audio/specx.rs (đường cong phổ FFT 8192 + tỉ lệ bit, chỉ giữ RAM cho bài đang xem) và src/ui/now/loud_tabs.rs; loud_view.rs gọi loud_tabs::show thay cho vẽ phổ đồ trực tiếp.
- v1.3.10: app.rs không còn gọi hires_view::background (đã xóa).
- v1.3.11: danh mục B34 thêm trường q (kết quả Hi-Res); điện thoại nạp vào hirescache. Phổ đồ không gửi.
- v1.3.12: thêm src/extensions/ (độc lập, không phụ thuộc loại tiện ích): mod.rs, ver.rs (so phiên bản), model.rs (đọc registry JSON, bỏ qua mục lỗi), net.rs (https, tải có trần, SHA256), store.rs (state.json ghi nguyên tử + .prev, cache registry / biểu tượng, đường dẫn gói an toàn), hub.rs (trạng thái chung + thao tác luồng nền). Giao diện: src/ui/settings/ext_view.rs. Thư mục dữ liệu: <data>/extensions/{state.json, registry/, icons/, installed/<id>/<phiên bản>/, tmp/}. Định dạng kho: xem đầu model.rs.
