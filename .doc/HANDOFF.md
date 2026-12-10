# HANDOFF - JUST.K RS (ghi đè cuối mỗi lượt; đọc file này TRƯỚC, rồi QUY_TAC.md phần A và B)

## 1. Phiên bản và lượt vừa giao
- v1.2.18 (lượt 270; lượt kế: 1.2.19): sửa màn trắng khi mở lại app (runner.rs, chưa xác minh).
- v1.2.17 (lượt 269): sửa Android Dừng còn phát tiếp / tua trễ (audio/android_out.rs mới, engine.rs).

## 2. Việc còn lại (ưu tiên)
1. Người dùng thử trên máy: Dừng, tua (bài đã lưu máy), màn hình khóa, tai nghe Bluetooth.
2. Nếu còn trễ: xét nạp sẵn bài kế ở luồng riêng (đang chạy trong luồng âm thanh, có thể chặn lệnh), đo bộ đệm thật.
3. Cũ: ảnh Đang phát / Album / khung xám; dòng Lưu về máy; tùy chọn chỉ tải khi Wi-Fi.

## 3. Lỗi / nghi vấn đang mở
- Cài lại app mất liên kết PC nên quét Drive rất chậm, màn trống: cần nhắc liên kết ngay ở Thư viện (chưa làm).
- Nguyên nhân trễ: nghi bộ đệm luồng ra, Chưa xác minh.
- Vá manifest (android.yml, B44) chưa xác nhận chạy.

## 4. Quyết định gần đây
- Báo cáo cực ngắn, dễ hiểu cho người không biết code.

## 5. Kiểm thử
- Chưa biên dịch, chưa thử máy.

## 6. Người dùng cần làm
- Bỏ update.py vào justk-rs, bấm đúp; GitHub Desktop commit `u54` rồi Push; mở app Android bấm cập nhật.

## 7. Phiên mới nên đọc
- HANDOFF -> QUY_TAC (B6, B41) -> src/audio/engine.rs, android_out.rs.
