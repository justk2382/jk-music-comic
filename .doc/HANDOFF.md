# HANDOFF - JUST.K RS (ghi đè cuối mỗi lượt; đọc file này TRƯỚC, rồi QUY_TAC.md phần A và B)

## 1. Phiên bản và lượt vừa giao
- v0.8.47 (lượt kế: 0.8.48): Android A2: giảm dải trống thừa phía trên (app.rs, cap 40 pt); chưa biên dịch; ảnh v0.8.46: thanh tab + thanh phát đã đúng. Trước đó v0.8.46: người dùng QUAY LẠI RUST ANDROID; A2 phần 2 (thanh tab + thanh phát gọn); chưa biên dịch. Trước đó v0.8.45: thêm deploy_worker.yml (tự đưa Worker lên Cloudflare); chờ người dùng khai báo Secrets / Variables ở repo mới và thử. Trước đó v0.8.44: ĐỔI HƯỚNG ANDROID (QUY_TAC B22): dùng bản điện thoại web của app cũ + Capacitor (workflow mobile.yml, cần biến WORKER_URL). Chưa chạy thử. Rust Android (A1-A2) ngừng.
- v0.8.43 (lượt kế: 0.8.44): Android A2 phần 1 (font có dấu, chừa thanh hệ thống, bỏ chữ phím tắt); chưa biên dịch; còn bố cục thanh phát / thanh tab cho màn dọc. Trước đó v0.8.42: sửa Android tắt ngay (thiếu libc++ cho oboe; build.rs mới). Chờ chạy lại android-test. Trước đó v0.8.41: Android mở lên tắt liền (chưa rõ nguyên nhân); thêm workflow android-test (máy ảo + logcat) và sửa data_dir Android. Chờ log. Trước đó v0.8.40: Android: v0.8.39 biên dịch được (Actions #4), v0.8.40 sửa ký APK (keystore trong thư mục dự án). Chờ chạy lại android; chưa thử cài lên điện thoại.
- v0.8.38 (lượt kế: 0.8.39): PC - lượt xem còn khi cuộn Khám phá (bổ sung `vw`, tải lại nếu cache lẫn), khung Lượt xem dưới bìa trong cửa sổ truyện, logo nguồn truyện PNG trong suốt (bỏ ô nền trắng). Chưa biên dịch. v0.8.37: Android A1.

## 2. Việc còn lại
Yêu cầu gốc: dựng lại code app cũ sang Rust, nhẹ như MotlySCL; chat cực ngắn, dễ hiểu.
0. Người dùng thử v0.8.38: cuộn Khám phá có lượt xem ở mọi hàng; cửa sổ truyện có khung Lượt xem; logo đẹp trên thanh tab.
1. ANDROID (B21, KE_HOACH_BUILD): A1 chờ build thử GitHub Actions. Kế: A2 bố cục chạm; A3 COMIC + đăng nhập; A4 âm thanh nền; A5 Google Drive CHỜ khóa API.
2. Chip đếm cảm xúc chưa tự tăng sau khi thả (TIEN_DO v0.8.30).
3. Chưa có số track trong dữ liệu bài (scan.rs); chưa kiểm tra "Áp dụng lời này" lưu .lrc.
4. HOÃN (B20): Cắt, Ghép, Sắp xếp, Soi phổ riêng; đồng bộ chương đã đọc hai chiều.

## 3. Lỗi / nghi vấn đang mở
- Chưa biên dịch v0.8.27-0.8.38. Nghi API: lofty 0.22, windows-sys 0.59, image 0.25, egui 0.33, `windows` 0.54, rodio 0.20.
- Nghi: truyện thật sự không có lượt xem (website không trả) sẽ không hiện số; HentaiVN không có lượt xem. Danh sách nhớ lẫn có thể gây tải lại mỗi lần nếu đuôi danh sách luôn rỗng (Chưa xác minh).
- Android: Mã Android biên dịch được; lỗi ký APK đã sửa v0.8.40 (chưa xác minh). Nghi còn: cpal/oboe, `directories`, mã Windows khác; cần log Actions mới.
- Ghi tag / bìa vào bài đang phát bị Windows khóa => báo lỗi.
- Cách đếm phiên bản (B6 Z tối đa 20) Cần người dùng xác nhận.

## 4. Quyết định gần đây
- B19-B21. Logo nguồn truyện: ảnh PNG trong suốt viền trắng, không ô nền.

## 5. Kiểm thử
- v0.8.11 build chạy được (người dùng xác nhận). v0.8.38 chưa biên dịch.

## 6. Người dùng cần làm
- Chép update.py vào justk-rs, bấm đúp; chạy build.bat (PC) - gửi lỗi / ảnh chụp nếu có.

## 7. Phiên mới nên đọc
- HANDOFF -> QUY_TAC (B2, B3, B6, B10) -> src/ui/comic/explore.rs, detail.rs. Hoàn tác: zip V0_8_37.
