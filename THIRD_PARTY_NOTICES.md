# Thư viện bên thứ ba (ghi giấy phép - QUY_TAC B2)

- ebur128 0.1 (MIT): đo LUFS / đỉnh thực, src/audio/loud.rs.
| Thư viện | Dùng cho | Giấy phép | Trạng thái |
|---|---|---|---|
| egui, egui_glow, glow, glutin, glutin-winit, winit | Cửa sổ + giao diện (OpenGL), khung chạy tự viết | MIT hoặc Apache-2.0 (glutin: Apache-2.0; winit: Apache-2.0) | Theo B2 (đã bỏ eframe) |
| serde, serde_json | Cấu hình | MIT hoặc Apache-2.0 | Theo B2 |
| directories | Thư mục dữ liệu riêng | MIT hoặc Apache-2.0 | Theo B2 |
Font: dùng Segoe UI của Windows nếu có (nạp lúc chạy, không nhúng); nếu không có dùng font mặc định egui (Cần kiểm tra đủ dấu tiếng Việt).
| rodio 0.20 | Phát âm thanh | MIT hoặc Apache-2.0 | Theo B2 |
| symphonia 0.5 | Giải mã + đọc tag | MPL-2.0 | Theo B2; Cần kiểm tra điều kiện MPL khi phát hành |
| crossbeam-channel | Kênh giữa các luồng | MIT hoặc Apache-2.0 | Theo B3 |

## Mã tham khảo / chép từ MotlySCL (GPL-3.0, https://github.com/motly-suana/MotlySCL, v1.7.1)
Chưa chép file nào (v0.0.7); đã tra player_bar.rs và artwork/mod.rs (v0.0.6, v0.0.7) để học cách làm. Cách làm khung chạy (không Poll, Wait / WaitUntil) học từ MotlySCL; runner.rs viết theo ví dụ pure_glow của egui. Khi chép mã: ghi file nguồn + file đích ở đây.

| image 0.25 (chỉ jpeg, png) | Giải mã + thu nhỏ ảnh bìa | MIT hoặc Apache-2.0 | Theo B2 (thư viện MotlySCL đang dùng, coi là đã duyệt) |
| lru 0.16 | Cache LRU bìa nhỏ | MIT | Theo B2 (thư viện MotlySCL đang dùng, coi là đã duyệt) |
| souvlaki 0.8 | Phím media / ô điều khiển media Windows (chỉ Windows) | MIT hoặc Apache-2.0 | Theo B2 (thư viện MotlySCL đang dùng, coi là đã duyệt) |
| windows-sys 0.59 | Khởi tạo COM cho luồng media (chỉ Windows) | MIT hoặc Apache-2.0 | Theo B2 (đã duyệt) |

Đã chép / chỉnh từ MotlySCL (v0.0.25): `desktop/src/audio/media_keys.rs` -> `src/platform/media.rs` (rút gọn, bỏ phần chạy nền không cửa sổ, đổi tên). GPL-3.0: nếu phát hành app cho người khác phải mở mã nguồn.
| tray-icon 0.21 | Biểu tượng khay hệ thống + menu (chỉ Windows) | MIT hoặc Apache-2.0 | Theo B2 (thư viện MotlySCL đang dùng, coi là đã duyệt) |
Đã chép / chỉnh thêm (v0.0.26): `desktop/src/platform/tray.rs` -> `src/platform/tray.rs` (rút gọn, biểu tượng vẽ bằng mã).
| reqwest 0.12 (blocking, rustls-tls) | Tìm lời LRCLIB (chỉ GET, luồng nền) | MIT hoặc Apache-2.0 | Theo B2 (đã duyệt) |
| image 0.25 (thêm tính năng webp -> image-webp) | Đọc bìa truyện COMIC dạng WebP | MIT hoặc Apache-2.0 | Theo B2 (cùng thư viện image đã duyệt, chỉ bật thêm tính năng; v0.5.2) |
- wry 0.52 (MIT / Apache-2.0): trình duyệt nhúng WebView2, dùng trong platform/webfetch.rs.

- windows 0.54 (Microsoft, MIT OR Apache-2.0): WASAPI Exclusive, src/audio/wasapi_x.rs.

- lofty 0.22 (MIT OR Apache-2.0): ghi tag (thể loại, tên bài, bìa) cho Công cụ hàng loạt, src/library/tagwrite.rs. Chưa được người dùng duyệt rõ (QUY_TAC B8, v0.8.16).

- android-activity 0.6 (MIT/Apache-2.0): chỉ bản Android (v0.8.37).

## Mornye 5.5.1 (GPL-3.0; phần rust_backend ghi LGPL-3.0-only)
- Chép mã xác thực Hi-Res: rust_backend/crates/core/src/media/hires.rs và hires/{evidence,fft,inspect,replacement}.rs, evidence/streaming.rs, inspect/{grid,layer3}.rs -> src/audio/hires.rs, src/audio/hires/ (v1.3.0). Bản quyền thuộc các tác giả Mornye (https://github.com/mornyeapp/Mornye). Chỉ đổi đường dẫn module và cú pháp edition 2021.
- Thư viện kèm theo: claxon 0.4.3 (Apache-2.0), md-5 0.11 (MIT/Apache-2.0).
