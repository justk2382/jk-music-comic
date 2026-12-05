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
    core/        config.rs defaults.rs paths.rs events.rs i18n_vi.rs
    ui/common/   theme.rs tooltip.rs icon.rs tabbar.rs dialog.rs widgets.rs
    ui/home/     hero.rs rows.rs sidebar.rs
    ui/now/      now_page.rs lyrics.rs
    ui/library/  lib_page.rs lib_list.rs lib_tree.rs albums.rs artist.rs playlist.rs
    ui/comic/    explore.rs follow.rs detail.rs reader.rs comments.rs mini.rs
    ui/settings/ settings_page.rs pages_*.rs
    audio/       engine.rs decode.rs output.rs eq.rs replaygain.rs crossfade.rs devices.rs
    library/     scan.rs tags.rs index.rs thumbs.rs
    comic/       api.rs cache.rs follow.rs   (auth.rs, sync.rs: đợt 4b, hoãn)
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

