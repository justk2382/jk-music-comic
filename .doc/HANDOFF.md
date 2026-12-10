# HANDOFF - JUST.K RS (ghi đè cuối mỗi lượt; đọc file này TRƯỚC, rồi QUY_TAC.md phần A và B)

## 1. Phiên bản và lượt vừa giao
- v1.2.9 (lượt 261; lượt kế: 1.2.10): bìa bài trên màn hình khóa, bảng lưu nhạc có % và GB; tải Drive thử lại nhiều lần hơn.
- v1.2.8 (lượt 260; lượt kế: 1.2.9): bảng nhạc + tiến độ lưu nhạc trên màn hình khóa (platform/notify.rs), giữ Wi-Fi thức; Thư viện điện thoại chỉ còn Năm trên bìa, bỏ nút Thư mục, khe với thanh phát; bìa nét (400 px, bìa gốc khi đã lưu); thanh phát 3 nhóm có gạch ngăn; Tiếp theo gọn.
- v1.2.7 (259): thanh phát điện thoại 2 hàng. Trước đó: xem TIEN_DO_FIX.

## 2. Việc còn lại (ưu tiên)
1. Người dùng thử APK 1.2.9 (commit u49): bìa hiện trên màn hình khóa chưa; dòng Lưu về máy còn báo lỗi không.
1b. Người dùng thử APK 1.2.8: cho phép thông báo khi app hỏi; khóa màn hình xem bảng nhạc + tiến độ lưu; tắt màn hình xem nhạc / lưu còn chạy không.
2. Nút điều khiển trên màn hình khóa + dịch vụ nền: cần thêm phần Java (lớp Service, BroadcastReceiver) vào APK - cargo-apk không hỗ trợ; phải đổi cách dựng (javac + d8 + sửa manifest trong android.yml). Hỏi người dùng có muốn làm không.
3. Bảng khóa chỉ cập nhật bài mới khi giao diện chạy (tên bài lấy từ app.rs update); khi tắt màn hình đổi bài có thể chưa đổi tên (Chưa xác minh).
4. Cũ: soi lại bài vừa lưu; tùy chọn chỉ tải khi Wi-Fi; Bluetooth.

## 3. Lỗi / nghi vấn đang mở
- notify.rs gọi requestPermissions từ luồng nền: Chưa xác minh có hiện hộp hỏi. Nếu không, vào Cài đặt điện thoại > Ứng dụng > just.k > Thông báo bật tay.
- Rust CHƯA biên dịch lượt này: JNI dễ lỗi chữ ký, người dùng gửi lỗi build nếu có.

## 4. Quyết định gần đây
- Điện thoại: Thư viện chỉ còn nút Năm trên bìa; không nút Thư mục (dùng Drive). PC giữ nguyên.

## 5. Kiểm thử
- Chưa biên dịch, chưa thử máy.

## 6. Người dùng cần làm
- Chép update.py vào justk-rs, bấm đúp; GitHub Desktop commit `u49` rồi Push; mở app Android bấm cập nhật; gửi ảnh màn hình khóa.

## 7. Phiên mới nên đọc
- HANDOFF -> QUY_TAC (B3, B6, B40) -> src/platform/notify.rs, wake.rs, ui/common/playbar.rs (compact).
