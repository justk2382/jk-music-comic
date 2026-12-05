# KẾ HOẠCH DỰNG LẠI JUST.K BẰNG RUST (JUST.K RS)

## 1. Vì sao và mục tiêu
- Bản web chạy trong WebView2; Task Manager (người dùng gửi 2026-12-05) cho thấy WebView2 ~575-725 MB RAM, cuộn Khám phá làm CPU tổng lên 83% (Renderer / GPU). Sửa vặt không đưa được về mức app mẫu MotlySCL (vài chục MB). Người dùng quyết định dựng lại từ đầu bằng công nghệ native của MotlySCL, giữ giao diện JUST.K.
- Mục tiêu tài nguyên: xem QUY_TAC.md B1 (đều là MỤC TIÊU, phải đo).
- Phạm vi: DAC_TA_TINH_NANG.md. Bỏ: tải nhạc, hiệu ứng chớp tắt, 3D, Fluid, Mica / blur.

## 2. Công nghệ (QUY_TAC.md B2)
Rust, egui 0.33 + egui_glow + winit + glutin (OpenGL), rodio / symphonia + cpal, tokio + reqwest (rustls), image + lru, serde_json, directories, souvlaki, tray-icon. Không WebView. Không chép mã MotlySCL (GPL-3.0).

## 3. Các đợt (mỗi đợt chạy được, có số đo; chạy song song app cũ, không đụng data)
| Đợt | Nội dung | Xong khi |
|---|---|---|
| 0 | Khung dự án: Cargo, cửa sổ egui, theme xám trong / Tối / Sáng, thanh tab + 6 chấm + nút cửa sổ, hệ icon SVG, hệ tooltip, đọc / ghi cấu hình, workflow GitHub Actions build Windows | Mở được cửa sổ rỗng đúng giao diện; RAM, CPU đứng yên đã đo |
| 1 | Phát nhạc cơ bản (MP3, FLAC, M4A, WAV...), thanh phát, **Thư viện nhạc** (đọc `justk_music.json`, quét thư mục luồng nền, tag, cây thư mục, danh sách ảo hóa, thumbnail LRU), **Đang phát** | Phát được thư viện thật của người dùng; cuộn 300+ bài CPU < 8%; đo RAM |
| 2 | Trung tâm âm thanh (thiết bị, Equalizer, ReplayGain, Crossfade, Gapless), Mini-Player, khay, phím media, Danh sách phát, Đã thích, Nghệ sĩ, Album, Tìm nhanh (Ctrl+K) | Nghe liên tục không vỡ tiếng, đổi thiết bị được |
| 3 | **Trang chủ** (hero, hai hàng bìa, cột bên) | Vừa một trang, không chớp, CPU đứng yên ~0% |
| 4 | **COMIC** (chưa đăng nhập): Khám phá, Theo dõi cục bộ, cửa sổ truyện, Trình đọc, cache bìa; đăng nhập / bình luận / đồng bộ website làm sau (4b, khi bản PC ổn định) | Lưới Khám phá cuộn mượt CPU < 8%, RAM trong trần đặt ra |
| 5 | Công cụ (Sửa tag, Soi phổ, Cắt, Ghép, Sắp xếp, Thể loại), Lời / Karaoke, Cài đặt đầy đủ, sao lưu cài đặt | Người dùng xác nhận đủ tính năng cần dùng |

Thứ tự theo giá trị: nhạc trước (đơn giản, nhẹ nhất), COMIC sau (nặng nhất, phụ thuộc đăng nhập).

## 4. Kiến trúc tóm tắt
Luồng giao diện (egui) chỉ vẽ và nhận sự kiện; luồng nền (tokio + thread) làm quét, tag, giải mã ảnh, mạng, phát nhạc; trao đổi bằng kênh. Chi tiết cây thư mục: CAU_TRUC_HE_THONG.md; bản đồ cũ -> mới: BAN_DO_APP.md.

## 5. Rủi ro
1. **Đăng nhập COMIC**: bản cũ dùng WebView. Native cần dán mã / token; chưa xác minh website goctruyentranh có chặn client ngoài hoặc cần Cloudflare / cookie (Cần kiểm tra bằng thử thật).
2. **Ảnh bìa Khám phá**: nếu không ảo hóa + LRU + thu nhỏ thì native cũng ăn RAM; đã đưa vào QUY_TAC B3.
3. **EQ / DSP / crossfade / gapless** phải tự viết nguồn âm; cần thử nghe thật trên Windows.
4. **Kiểm thử**: Claude không chạy được giao diện Windows trong chat; chỉ kiểm thử logic (đơn vị) và `cargo check` nếu môi trường có. Người dùng thử tay từng đợt và báo số Task Manager.
5. **Dữ liệu**: app riêng, không dùng `data/` cũ. Thư viện nhạc được quét lại từ thư mục nhạc người dùng chọn; danh sách phát / Đã thích tạo mới (công cụ nhập từ app cũ làm sau nếu cần).
6. **Font tiếng Việt**: egui cần font có đủ dấu; cần chọn font nhúng (giấy phép) cho Đợt 0.
7. **Mất tính năng ngầm**: app cũ có nhiều chi tiết nhỏ (tooltip, phím, trạng thái nhớ). Dùng DAC_TA_* làm danh sách kiểm; không bỏ gì không có trong mục BỎ.

## 6. Đã chốt (người dùng trả lời 2026-12-05)
1. Sửa tag + Soi phổ lossless: **Giữ**. 2. Cắt / Ghép nhạc: **Giữ**. 3. Sắp xếp thư viện + Thể loại: **Giữ**. 4. Lời bài hát (karaoke, sửa lời): **Giữ**. 5. Trung tâm âm thanh (EQ, ReplayGain, Crossfade, Gapless, đổi thiết bị): **Giữ**. 6. Phổ tần trực tiếp: **BỎ**.
7. Đồng bộ Worker / điện thoại / Android: **BỎ**, tạm chỉ làm bản PC. 8. Trang Lịch sử: **BỎ**. 9. Đăng nhập COMIC: **HOÃN** đến khi bản PC ổn định. 10. Phím số: **1-6 theo 6 chấm, 7 Công cụ**. 11. App mới là **app riêng**, dữ liệu riêng, không dùng chung `data/` với app cũ (app cũ giữ nguyên, không xóa).

## 7. Tiêu chí hoàn tất toàn dự án
Đủ tính năng ở DAC_TA_TINH_NANG.md (trừ mục BỎ), đủ icon / tooltip ở DAC_TA_TOOLTIP_ICON.md, đo Task Manager đạt mục tiêu QUY_TAC B1 ở 4 tình huống (đứng yên, phát, cuộn Thư viện, cuộn Khám phá), người dùng xác nhận trên Windows.
