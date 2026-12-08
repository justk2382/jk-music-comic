# HANDOFF - JUST.K RS (ghi đè cuối mỗi lượt; đọc file này TRƯỚC, rồi QUY_TAC.md phần A và B)

## 1. Phiên bản và lượt vừa giao
- v0.8.37 (lượt kế: 0.8.38): ANDROID A1 - khung chạy Android + workflow GitHub `android.yml` (src/lib.rs mới, runner.rs `run_android`, Cargo.toml). Chưa biên dịch. v0.8.36: chỉ tài liệu kế hoạch Android. v0.8.35: logo 2 nguồn truyện ảnh thật.

## 2. Việc còn lại
Yêu cầu gốc: dựng lại code app cũ sang Rust, nhẹ như MotlySCL; chat cực ngắn, dễ hiểu.
0. ANDROID (B21, KE_HOACH_BUILD): A1 đã viết, chờ build thử trên GitHub Actions (người dùng gửi lỗi). Kế: A2 bố cục chạm / điện thoại; A3 COMIC + đăng nhập; A4 âm thanh nền; A5 Google Drive CHỜ khóa API.
1. Chờ người dùng build PC + thử (ảnh chụp), sửa tiếp. Lỗi biên dịch thì sửa trước.
2. Chip đếm cảm xúc chưa tự tăng sau khi thả (TIEN_DO v0.8.30).
3. Chưa có số track trong dữ liệu bài (scan.rs); chưa kiểm tra "Áp dụng lời này" lưu .lrc.
4. HOÃN (B20): Cắt, Ghép, Sắp xếp, Soi phổ riêng; đồng bộ chương đã đọc hai chiều.

## 3. Lỗi / nghi vấn đang mở
- Chưa biên dịch v0.8.27-0.8.37. Nghi API: lofty 0.22, windows-sys 0.59, image 0.25, egui 0.33, `windows` 0.54, rodio 0.20.
- Android: nghi lỗi biên dịch (cpal/oboe, `directories`, mã Windows còn sót); cargo-apk release + khóa debug Chưa xác minh.
- Ghi tag / bìa vào bài đang phát bị Windows khóa => báo lỗi.
- Cách đếm phiên bản (B6 Z tối đa 20) Cần người dùng xác nhận.

## 4. Quyết định gần đây
- B19-B21. Thanh tab: [chấm Mini, chấm Cấu hình] [4 chấm trang] [phiên bản].

## 5. Kiểm thử
- v0.8.11 build chạy được (người dùng xác nhận). v0.8.37 chưa biên dịch.

## 6. Người dùng cần làm
- Chép update.py vào justk-rs, bấm đúp; chạy build.bat (PC) - gửi lỗi nếu có.
- Android: đưa mã lên GitHub, tab Actions > "android" > Run workflow; gửi lỗi (hoặc tải file .apk ở Artifacts).

## 7. Phiên mới nên đọc
- HANDOFF -> QUY_TAC (B2, B3, B6, B21) -> KE_HOACH_BUILD mục Android -> src/lib.rs, platform/runner.rs. Hoàn tác: zip V0_8_36.
