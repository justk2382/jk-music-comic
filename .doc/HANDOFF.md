# HANDOFF - JUST.K RS (ghi đè cuối mỗi lượt; đọc file này TRƯỚC, rồi QUY_TAC.md phần A và B)

## 1. Phiên bản và lượt vừa giao
- v1.2.11 (lượt 263; lượt kế: 1.2.12): Android: Đang phát bỏ 3 nút + gạch ngăn; khung trang không đè thanh phát; Nghệ sĩ bỏ sắp xếp / tìm / số đếm. Mọi yêu cầu giao diện = Android (B41).
- v1.2.10 (lượt 262; lượt kế: 1.2.11): nút Trước / Phát-Dừng / Kế + tua trên màn hình khóa (lớp Java MediaCb gắn vào APK ở android.yml); mở app quét lại Drive (bài xóa trên Drive biến mất); lưu về máy 6 luồng.
- v1.2.9 (261): bìa trên màn hình khóa, bảng lưu nhạc % / GB. v1.2.8 (260): bảng màn hình khóa đầu tiên, thư viện điện thoại gọn.

## 2. Việc còn lại (ưu tiên)
1. Người dùng dựng APK 1.2.10 (commit u50). Nếu Actions lỗi ở bước "Gan lop Java MediaCb": gửi log; nghi vấn: tên alias khóa, has_code có được cargo-apk nhận không (Chưa xác minh).
2. Thử: nút trên màn hình khóa bấm được; tắt màn hình hết bài có tự sang bài kế; danh sách bài sau khi xóa trên Drive.
3. Dòng Lưu về máy còn báo error sending request không (đã giảm 6 luồng + thử lại).
4. Cũ: soi lại bài vừa lưu; tùy chọn chỉ tải khi Wi-Fi; Bluetooth.

## 3. Lỗi / nghi vấn đang mở
- notify.rs gọi requestPermissions từ luồng nền: Chưa xác minh có hiện hộp hỏi. Nếu không, vào Cài đặt điện thoại > Ứng dụng > just.k > Thông báo bật tay.
- Rust CHƯA biên dịch lượt này: JNI dễ lỗi chữ ký, người dùng gửi lỗi build nếu có.

## 4. Quyết định gần đây
- Điện thoại: Thư viện chỉ còn nút Năm trên bìa; không nút Thư mục (dùng Drive). PC giữ nguyên.

## 5. Kiểm thử
- Chưa biên dịch, chưa thử máy.

## 6. Người dùng cần làm
- Chép update.py vào justk-rs, bấm đúp; GitHub Desktop commit `u51` rồi Push; mở app Android bấm cập nhật; gửi ảnh màn hình khóa.

## 7. Phiên mới nên đọc
- HANDOFF -> QUY_TAC (B3, B6, B40) -> src/platform/notify.rs, wake.rs, ui/common/playbar.rs (compact).
