# KẾ HOẠCH DỰNG LẠI JUST.K BẰNG RUST (JUST.K RS)

## 1. Vì sao và mục tiêu
- Bản web chạy trong WebView2; Task Manager (người dùng gửi 2026-12-05) cho thấy WebView2 ~575-725 MB RAM, cuộn Khám phá làm CPU tổng lên 83% (Renderer / GPU). Sửa vặt không đưa được về mức app mẫu MotlySCL (vài chục MB). Người dùng quyết định dựng lại từ đầu bằng công nghệ native của MotlySCL, giữ giao diện JUST.K.
- Mục tiêu tài nguyên: xem QUY_TAC.md B1 (đều là MỤC TIÊU, phải đo).
- Phạm vi: DAC_TA_TINH_NANG.md. Bỏ: tải nhạc, hiệu ứng chớp tắt, 3D, Fluid, Mica / blur.

## 2. Công nghệ (QUY_TAC.md B2)
Rust, egui 0.33 + egui_glow + winit + glutin (OpenGL), rodio / symphonia + cpal, tokio + reqwest (rustls), image + lru, serde_json, directories, souvlaki, tray-icon. Không WebView. ĐƯỢC chép / chỉnh mã MotlySCL (GPL-3.0; điều kiện ở QUY_TAC B2: ghi nguồn, giữ bản quyền, mở mã nếu phát hành).

## 3. Các đợt (mỗi đợt chạy được, có số đo; chạy song song app cũ, không đụng data)
| Đợt | Nội dung | Xong khi |
|---|---|---|
| 0 | Khung dự án: Cargo, cửa sổ egui, theme xám trong / Tối / Sáng, thanh tab + 6 chấm + nút cửa sổ, hệ icon SVG, hệ tooltip, đọc / ghi cấu hình, workflow GitHub Actions build Windows | Mở được cửa sổ rỗng đúng giao diện; RAM, CPU đứng yên đã đo |
| 0.5 | **Khung chạy mới** thay `eframe` (QUY_TAC B8): `winit` + `glutin` + `egui-winit` + `egui_glow`, chỉ `Wait` / `WaitUntil`, vẽ lại theo giờ hẹn, ngừng vẽ khi thu nhỏ / ẩn, GL không depth / stencil | CPU rê chuột và đứng yên hạ rõ so với v0.0.3; đo Task Manager |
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

## 8. Bổ sung 2026-12-05: học từ MotlySCL
Xem QUY_TAC B8. Điểm then chốt: tự viết khung chạy thay `eframe` (Đợt 0.5) vì `eframe` dùng `Poll` khi có yêu cầu vẽ lại. Rủi ro: viết khung chạy khó, phải sửa vài vòng lỗi build; phương án lùi: giữ `eframe` và giảm số lần vẽ lại. Đo nguyên nhân bằng dòng chẩn đoán v0.0.3 (khung/giây, ms/khung) để xác nhận trước khi viết.

## 9. Bổ sung 2026-12-06 (v0.0.57)
Mica xám trong suốt nhẹ được làm lại theo yêu cầu người dùng (đổi mục "Bỏ Mica" ở trên, chi tiết QUY_TAC B7). Việc kế tiếp: menu chuột phải ảnh bìa nhỏ ở Thanh phát (xem TIEN_DO_FIX "Thêm việc vào kế hoạch").

## 10. Bổ sung 2026-12-06 (v0.5.2): chia Đợt 4 (COMIC) thành bước nhỏ
4.1 lưới Khám phá (đã làm v0.5.2, chưa biên dịch) · 4.2 cửa sổ truyện · 4.3 bình luận (xem; gửi cần đăng nhập, hoãn) · 4.4 tìm truyện + Theo dõi cục bộ + Tùy chỉnh giao diện COMIC · 4.5 Trình đọc. Mỗi bước giao riêng một update.py. Rủi ro mới: website có thể chặn client ngoài (403), cần thử trên máy người dùng ở 4.1.


## Kế hoạch Tùy chỉnh giao diện theo trang (2026-12-07, theo QUY_TAC B10)
- T1 Độ đậm chữ riêng từng khối + tùy chọn cả trang (Đang phát, Thanh phát, Thanh tab, Thư viện, Nghệ sĩ) trong Tùy chỉnh (free_layout.rs).
- T2 Chuyển thiết lập giao diện từ Cài đặt sang Tùy chỉnh: nhóm Đang phát, Thư viện, Nghệ sĩ, Thanh phát (cỡ chữ, màu theo bìa, hiện số thời gian...); nhóm CHUNG (kính, độ phủ tối, cỡ giao diện) vào mục chung của menu Tùy chỉnh.
- T3 Menu Tùy chỉnh lọc theo trang đang mở (trang + chung).
- T4 Bảng Tùy chỉnh COMIC: Trang chủ (độ rộng bìa, chiều cao bìa, khoảng cách thẻ, hiệu ứng rê chuột, cỡ chữ), Theo dõi, Trang truyện (theo cm_tune.js app cũ); Trình đọc khi có Trình đọc.
- T5 Dọn trang Cài đặt: chỉ còn thiết lập hành vi / hệ thống.

- (v0.6.13) T1 đã làm (chưa biên dịch / chưa người dùng xác nhận).

- (v0.6.14) T2 đã làm (chưa biên dịch); T3 làm một phần (trang nhạc); T5 làm phần Cài đặt nhạc. Còn T4 COMIC.

- (v0.6.15) T4 đã làm cho Khám phá + cửa sổ truyện (chưa biên dịch). Theo dõi / Lịch sử / Trình đọc: làm bảng Tùy chỉnh cùng lúc dựng trang (B10.1).

- (v0.6.16) Theo dõi bản cục bộ đã dựng (chưa biên dịch). Còn: chấm Mới, đồng bộ từ website, Lịch sử, Trình đọc.
- (v0.6.17) BỎ Trang chủ và trang Lịch sử đọc khỏi kế hoạch (QUY_TAC B12). Việc COMIC còn: đồng bộ Theo dõi + tiến độ đọc với website theo logic app cũ (cm_fav_sync / cm_web_sync / cm_push_web), chấm Mới, Trình đọc (kèm bảng Tùy chỉnh), T5 dọn Cài đặt, T1 cho COMIC. Đã làm: Esc theo thứ tự bảng, Backspace quay lại trang đã xem.
- (v0.6.18) Đã làm bước 1 đồng bộ Theo dõi (kéo + đẩy, comic/sync.rs; chưa biên dịch). Kế tiếp: bước 2 = cm_web_sync (chương đã đọc, chấm Mới), bước 3 = đẩy chương đã đọc khi có Trình đọc; rồi Trình đọc, T5, T1.
- (v0.6.19) Đổi cách làm mới COMIC thành "vào trang + F5" (B13), bỏ nút Đồng bộ. Kế tiếp vẫn: bước 2 cm_web_sync (chương đã đọc, chấm Mới).
- (v0.6.20) Đăng nhập qua khung website nhúng (không dán Cookie). Kế tiếp: bước 2 cm_web_sync (chương đã đọc, chấm Mới; localStorage đọc được qua cùng khung nhúng).
- (v0.7.0) T4 Theo dõi: thẻ + bảng Tùy chỉnh đã dựng lại giống app cũ (chưa biên dịch). Còn: chấm đã đọc (bước 2), chấm Mới, Trình đọc.
- (v0.7.1) Đồng bộ bước 2 một phần: chương đã đọc (read_chapter) đã làm (chưa biên dịch). Còn: history_info, chấm Mới, bước 3 (cần Trình đọc).
- (v0.7.2) Trình đọc bước 1 đã làm (chưa biên dịch) + toàn màn hình chỉ bằng phím F (QUY_TAC B14). Còn: chấm Mới + history_info, đọc chương liên tục, nhớ vị trí cuộn.


- (v0.8.16) Đợt 5 (Công cụ): làm xong phần Công cụ hàng loạt trong Thư viện (Tải bìa, Điền thể loại, Xóa cụm chữ). Còn lại của Đợt 5: trang Sửa tag riêng (chọn nhiều bài, sửa từng tag, bìa), Soi phổ, Cắt, Ghép, Sắp xếp.

## Kế hoạch chia nhỏ Đợt 5 > Công cụ hàng loạt (2026-12-08, người dùng yêu cầu: mỗi lượt một bước để không hết token)
- B1 (v0.8.20, đã làm, chưa biên dịch): bảng Tìm ảnh bìa Online cho MỘT bài, lọc rác, nhiều ảnh, Apple Music + Deezer.
- B2: chọn NHIỀU bài trong danh sách (tick / Shift) + Tìm ảnh bìa cho nhiều bài (bảng "Tải bìa hàng loạt" có cột Hiện tại / Đề xuất / Trước / Sau / Kết quả; bấm một bài mở lưới chọn ảnh khác, có "Quay lại bảng").
- B3: bảng Điền thể loại thiết kế lại gọn (thể loại tìm thấy: tick + Áp dụng; bài không tìm thấy: gán tay theo nhóm nghệ sĩ).
- B4: bảng Xóa cụm chữ khỏi tên bài (hiện khi tick 1 hoặc nhiều bài).
- B5: tìm lại logic Tìm lời cho đúng bài (Apple Music / Tidal / Qobuz); Tidal / Qobuz cần khóa API: hỏi người dùng khi tới bước này.

- (v0.8.21) B2 đã làm (chưa biên dịch): chọn nhiều bài + panel nhiều bài (đã gồm nút Điền thể loại và Xóa cụm chữ chạy trên bài đã chọn) + bảng Tải bìa có ảnh Hiện tại / Đề xuất + chọn ảnh khác. Còn: B3 thiết kế lại bảng Điền thể loại (gán tay nhóm nghệ sĩ), B4 chỉnh bảng Xóa cụm chữ cho hợp (hiện chỉ dùng lại bảng cũ), B5 Tìm lời.

- (v0.8.22) B3 đã làm (chưa biên dịch): bảng Điền thể loại 2 phần. Người dùng: duyệt lofty; không có Tidal / Qobuz => chỉ Apple Music + Deezer. Còn: B4 chỉnh bảng Xóa cụm chữ, B5 Tìm lời (Apple Music + Deezer, lọc rác).

- (v0.8.23) B4 đã làm (chưa biên dịch): bảng Xóa cụm chữ xem trước tức thì. Còn B5: Tìm lời (Apple Music + Deezer, lọc rác).

- (v0.8.24) B5 đã làm (chưa biên dịch): Tìm lời lọc đúng tên + nghệ sĩ (`relevant`). Xong 5 bước chia nhỏ Đợt 5 > Công cụ hàng loạt; còn trang Sửa tag, Soi phổ, Cắt, Ghép, Sắp xếp.

- (v0.8.25) QUY_TAC B20: Đợt 5 coi như XONG phần công cụ trong Thư viện. Bỏ khỏi kế hoạch: trang Sửa tag riêng, Soi phổ riêng. Hoãn: Cắt, Ghép, Sắp xếp.

## Kế hoạch Android (2026-12-08, người dùng chọn: đưa CHÍNH app Rust lên Android)
Tiêu chí người dùng: đồng bộ nhạc Google Drive + lịch sử đọc / Theo dõi truyện. Làm theo bước nhỏ, mỗi lượt một bước.
- A1. Khung chạy Android: `android-activity` + `winit` (Android) + `glutin` GLES, cùng mã giao diện egui; build APK bằng GitHub Actions (cargo-ndk), app PC giữ nguyên.
- A2. Bố cục điện thoại / máy tính bảng: chạm, cuộn bằng tay, cỡ chữ lớn, không thanh tab Windows (không thu nhỏ / phóng to / Mica / khay).
- A3. COMIC: Khám phá, Theo dõi, Trình đọc; đăng nhập website trong khung nhúng Android => Theo dõi + lịch sử đọc đồng bộ qua tài khoản goctruyentranhvui41 (B16-B17), PC và điện thoại khớp nhau.
- A4. Âm thanh Android: phát nền (dịch vụ chạy nền + thông báo phát nhạc), dùng lại bộ giải mã symphonia.
- A5. Nhạc Google Drive: thư mục chia sẻ công khai + khóa Drive API. CHỜ người dùng có khóa (đang làm lại SIM). Không làm trước khi có khóa.
- Bỏ trên Android: Sửa tag, Cắt / Ghép, WASAPI Exclusive, tải nhạc.

- (v0.8.37) A1 đã viết (chưa biên dịch): src/lib.rs + `run_android` + .github/workflows/android.yml. Kế tiếp: A2 (sau khi người dùng gửi kết quả build Actions).

- (v0.8.59) A5 đã viết (chưa biên dịch): nhạc Google Drive trực tuyến (src/library/gdrive.rs). Cần Secret DRIVE_KEY + Variable DRIVE_FOLDER trên GitHub để APK có Drive.
