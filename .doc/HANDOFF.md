# HANDOFF - JUST.K RS (ghi đè cuối mỗi lượt; đọc file này TRƯỚC, rồi QUY_TAC.md phần A và B)

## 1. Phiên bản và lượt vừa giao
- v0.8.52 (lượt kế: 0.8.53): Android trang Thư viện: ẩn cột Thư mục mặc định + nút "Thư mục" (lib_page.rs); chưa biên dịch.
- v0.8.51: sửa bước đăng Releases (cp lỗi do nhiều file APK); dựng APK v0.8.50 đã THÀNH CÔNG.
- v0.8.50: Android TỰ CẬP NHẬT (platform/update.rs + Releases + khóa ký cố định debug.keystore + quyền INTERNET); chưa biên dịch. Lần đầu người dùng phải GỠ app cũ rồi cài lại (khóa ký đổi).
- v0.8.49: sửa lỗi đen màn hình sau tắt / mở máy (runner.rs suspended / resumed tạo lại bề mặt); thanh tìm liền khối với thanh trạng thái (app.rs and_t); chưa biên dịch.
- v0.8.48: Android bỏ thanh tab, chỉ còn ô tìm + logo nguồn (B23); vuốt ngang đổi trang; chưa biên dịch.
- v0.8.47: giảm dải trống thừa phía trên (app.rs). v0.8.46: thanh tab / thanh phát gọn (ảnh: đúng).

## 2. Việc còn lại (ưu tiên)
1. Người dùng cài APK mới, gửi ảnh 4 trang Android.
2. A2: chỉnh trong từng trang cho màn dọc, theo ảnh PC mẫu: Thư viện (bỏ cột Thư mục / dùng danh sách dọc), Khám phá (lưới 2-3 cột), Theo dõi (lưới 2 cột), Đang phát.
3. Tự cập nhật: ĐÃ LÀM v0.8.50 (cần kho công khai); kiểm thử sau khi có APK Releases đầu tiên.
4. A3 COMIC + đăng nhập, A4 âm thanh nền, A5 Drive (chờ khóa API).
5. PC: chip cảm xúc chưa tự tăng; chưa kiểm tra "Áp dụng lời này"; HOÃN theo B20.

## 3. Lỗi / nghi vấn đang mở
- Đen màn hình sau tắt / mở: đã sửa v0.8.49 Chưa xác minh; nếu còn, cần logcat hoặc tạo lại cả cửa sổ.
- Chưa biên dịch v0.8.27-0.8.48. Nghi API: lofty 0.22, windows-sys 0.59, image 0.25, egui 0.33, windows 0.54, rodio 0.20.
- Dải trên Android: cap 40 pt (v0.8.47) Chưa xác minh trên máy. Vuốt ngang có thể trùng cuộn ngang (Chưa xác minh).
- Android: cpal/oboe, directories còn nghi.

## 4. Quyết định gần đây
- B19-B23. Tự cập nhật cách 2. Cách đếm phiên bản B6 Cần người dùng xác nhận.

## 5. Kiểm thử
- v0.8.11 chạy được (PC). Android v0.8.43 mở được (ảnh). Từ v0.8.44 chưa biên dịch.

## 6. Người dùng cần làm
- Chép update.py vào justk-rs, bấm đúp; push GitHub chạy android.yml; cài APK, chụp 4 trang.

## 7. Phiên mới nên đọc
- HANDOFF -> QUY_TAC (B2, B3, B6, B10, B23) -> src/ui/common/tabbar.rs (show_and), src/app.rs.
