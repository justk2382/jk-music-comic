# HANDOFF - JUST.K RS (ghi đè cuối mỗi lượt; đọc file này TRƯỚC, rồi QUY_TAC.md phần A và B)

## 1. Phiên bản và lượt vừa giao
- v0.8.54 (lượt kế: 0.8.55): giao lại để không trùng số 0.8.53 đã cài. v0.8.53: SỬA vuốt ngang (người dùng xác nhận OK) + THÊM lại 4 chấm trang bên trái ô Tìm nhanh (tabbar.rs show_and); chưa biên dịch.
- v0.8.52: trang Thư viện Android ẩn cột Thư mục + nút "Thư mục" (lib_page.rs); chưa biên dịch.
- v0.8.51: sửa bước đăng Releases; dựng APK v0.8.50 THÀNH CÔNG. v0.8.50: tự cập nhật (platform/update.rs, debug.keystore cố định).
- v0.8.49: sửa đen màn hình sau tắt / mở máy. v0.8.48: Android bỏ thanh tab (B23).

## 2. Việc còn lại (ưu tiên)
1. Người dùng cài APK 0.8.54 (app đang 0.8.53 phải thấy thanh "Có bản mới"), gửi ảnh Thư viện, Khám phá, Theo dõi, Đang phát (kiểm tra ô tìm còn đủ chỗ cho logo nguồn).
2. A2: chỉnh từng trang màn dọc: Thư viện (kiểm tra danh sách bài), Khám phá (lưới 2-3 cột), Theo dõi (lưới 2 cột), Đang phát.
3. Tự cập nhật: kiểm thử khi có APK Releases đầu tiên.
4. A3 COMIC + đăng nhập, A4 âm thanh nền, A5 Drive (chờ khóa API).
5. PC: chip cảm xúc chưa tự tăng; chưa kiểm tra "Áp dụng lời này"; HOÃN theo B20.

## 3. Lỗi / nghi vấn đang mở
- Vuốt đổi trang: ĐÃ ổn (người dùng xác nhận). Lần sau PHẢI tăng số khi giao lại (B6). 4 chấm trang: Chưa xác minh trên máy.
- Đen màn hình sau tắt / mở: sửa v0.8.49 Chưa xác minh.
- Chưa biên dịch v0.8.27-0.8.53 (trừ APK 0.8.43 / 0.8.50 đã dựng). Nghi API: lofty 0.22, windows-sys 0.59, image 0.25, egui 0.33, windows 0.54, rodio 0.20.
- Dải trên Android cap 40 pt (v0.8.47) Chưa xác minh. Android: cpal/oboe, directories còn nghi.

## 4. Quyết định gần đây
- B19-B23 (B23 đính chính 0.8.53: có 4 chấm). Tự cập nhật cách 2. Cách đếm phiên bản B6 Cần người dùng xác nhận.

## 5. Kiểm thử
- v0.8.11 chạy được (PC). Android v0.8.43 mở được (ảnh); v0.8.50 dựng xong. Ảnh gần nhất: trang Đang phát trống, chưa sang được Thư viện.

## 6. Người dùng cần làm
- Chép update.py vào justk-rs, bấm đúp; push GitHub chạy android.yml; cài APK; vuốt trái, chụp ảnh các trang.

## 7. Phiên mới nên đọc
- HANDOFF -> QUY_TAC (B2, B3, B6, B10, B23) -> src/app.rs (khối vuốt Android), src/ui/library/lib_page.rs.
