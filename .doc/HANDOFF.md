# HANDOFF - JUST.K RS (ghi đè cuối mỗi lượt; đọc file này TRƯỚC, rồi QUY_TAC.md phần A và B)

## 1. Phiên bản và lượt vừa giao
- v1.2.19 (lượt 271; lượt kế: 1.2.20): Android đóng app thì tắt hẳn tiến trình, chữa màn trắng khi mở lại.

## 2. Việc còn lại (ưu tiên)
1. Người dùng thử mở lại app sau khi đóng.
2. Người dùng muốn nghe mượt: tải sẵn bài kế, tự lưu bài hay nghe (đã đề xuất, chờ chữ "làm").
3. Thử Dừng / tua / màn hình khóa / tai nghe (từ 1.2.17).
4. Cũ: ảnh Đang phát / Album / khung xám; dòng Lưu về máy; chỉ tải khi Wi-Fi.

## 3. Lỗi / nghi vấn đang mở
- Màn trắng: đã sửa theo mã winit, chưa xác minh trên máy. Android 9 trở xuống không áp dụng.
- Cài lại app mất liên kết PC nên quét Drive chậm.
- Vá manifest (android.yml, B44) chưa xác nhận chạy.

## 4. Quyết định gần đây
- Báo cáo cực ngắn. Giữ Google Drive (không dùng R2 vì không có thẻ).

## 5. Kiểm thử
- Chưa biên dịch, chưa thử máy.

## 6. Người dùng cần làm
- Chạy update.py, commit `u55`, Push; trên điện thoại Buộc dừng app, mở lại, bấm cập nhật.

## 7. Phiên mới nên đọc
- HANDOFF -> QUY_TAC (B6, B41) -> platform/runner.rs, java/com/justk/rs/KeepAlive.java.
