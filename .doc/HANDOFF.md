# HANDOFF - JUST.K RS (ghi đè cuối mỗi lượt; đọc file này TRƯỚC, rồi QUY_TAC.md phần A và B)

## 1. Phiên bản và lượt vừa giao
- v1.2.16 (lượt 268; lượt kế: 1.2.17): gộp 1.2.12-1.2.15 (chưa cài) + dịch vụ nền Android (B44).
- v1.2.15 (lượt 267; lượt kế: 1.2.16): gộp 1.2.12-1.2.14 (chưa cài) + B43 (vòng xoay bìa, bìa nét, lời trên nền, thông tin + bố cục Nghệ sĩ điện thoại, bìa nhỏ làm lại khi sửa tag).
- v1.2.14 (lượt 266; lượt kế: 1.2.15): gộp 1.2.12 + 1.2.13 (chưa cài) + lưu nhạc tải liền mạch, ưu tiên bài đang nghe (B42) + vuốt bìa đổi bài.
- v1.2.13 (lượt 265; lượt kế: 1.2.14): gộp 1.2.12 (người dùng chưa cài) + khe trang / thanh phát Android còn ~6 px (app.rs `bm`, lề trên thanh phát).
- v1.2.12 (lượt 264; lượt kế: 1.2.13): Android: Đang phát theo ảnh mẫu (phone_now.rs, ẩn thanh phát ở trang này, nút Lời thay bìa bằng lời); bỏ khung xám bo góc các trang; thanh phát cách nội dung 8 px.
- v1.2.11 (263): Đang phát bỏ 3 nút; khung trang không đè thanh phát; Nghệ sĩ gọn. v1.2.10 (262): nút màn hình khóa, quét lại Drive.

## 2. Việc còn lại (ưu tiên)
1. Người dùng dựng APK 1.2.16 và gửi ảnh: Đang phát, trang Album (còn dính thanh phát không), các trang không còn khung xám.
2. Cũ: thử nút màn hình khóa (1.2.10), dòng Lưu về máy, tùy chọn chỉ tải khi Wi-Fi, Bluetooth.

## 3. Lỗi / nghi vấn đang mở
- Bước vá manifest trong android.yml chưa chạy thử (đường dẫn AndroidManifest.xml của cargo-apk, aapt). Lỗi thì xem log bước "Gan lop Java".
- Bài chưa lưu: đang nghe dở mà bài vừa lưu xong thì vẫn phát trực tuyến tới hết bài (lần mở sau mới phát từ máy). Tốc độ tải mới chưa đo.
- Rust CHƯA biên dịch lượt này (phone_now.rs mới). Người dùng gửi lỗi build nếu có.
- notify.rs xin quyền từ luồng nền: Chưa xác minh.

## 4. Quyết định gần đây
- Điện thoại: trang không có khung nền xám; Đang phát không có thanh phát (B41: chỉ Android).

## 5. Kiểm thử
- Chưa biên dịch, chưa thử máy.

## 6. Người dùng cần làm
- Sau khi cài: mở app PC một lần để PC gửi lại danh mục có thông tin nghệ sĩ.
- Chép update.py vào justk-rs, bấm đúp; GitHub Desktop commit `u52` rồi Push; mở app Android bấm cập nhật.

## 7. Phiên mới nên đọc
- HANDOFF -> QUY_TAC (B6, B41) -> src/ui/now/phone_now.rs, src/app.rs (CentralPanel / bottom panel).
