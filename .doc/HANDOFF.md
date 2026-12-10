# HANDOFF - JUST.K RS (ghi đè cuối mỗi lượt; đọc file này TRƯỚC, rồi QUY_TAC.md phần A và B)

## 1. Phiên bản và lượt vừa giao
- v1.2.1 (lượt 253; lượt kế: 1.2.2): NHẠC VỀ MÁY (src/library/offline.rs, B40) + lưới Nghệ sĩ 3 cột trên điện thoại (artists_grid.rs).
- v1.2.0 (lượt 252): Bluetooth canh luồng âm thanh, số liệu Drive trên danh sách Bài hát, danh sách hai dòng (B39).
- v1.1.20 (251): tải trước song song + tải sẵn bài kế (B38). v1.1.19 (250): Android tự build khi commit tên uN (B37).

## 2. Việc còn lại (ưu tiên)
1. Người dùng dựng APK 1.2.1 (GitHub Desktop, commit `u44`-kiểu rồi Push) và thử: (a) đầu danh sách Bài hát có dòng "Đang lưu nhạc về máy: x/y bài", chạy dần tới "Đã lưu đủ N bài"; (b) bài đã lưu mở / tua tức thì, tắt mạng vẫn nghe; (c) xóa bài trên Drive -> mở app lại thì bài biến mất khỏi máy; (d) lưới Nghệ sĩ 3 cột không lệch, ô tìm + sắp xếp vừa màn hình.
2. Nếu mạng Drive vẫn chậm lúc nghe bài chưa lưu: đối chiếu dòng số liệu `gdrive::stats()` (danh sách Bài hát), không đoán.
3. Tùy chọn "chỉ tải khi có Wi-Fi": chưa làm (cần JNI đọc loại mạng). Người dùng chưa yêu cầu lại.
4. Cũ, chưa xác minh: Bluetooth (v1.2.0), thanh tua MP3 Drive, bìa Drive, HentaiVN Worker, Android đăng nhập Theo dõi (xem TIEN_DO_FIX).

## 3. Lỗi / nghi vấn đang mở
- Android có thể dừng luồng tải khi app ở nền / bị kill: Chưa xác minh (nếu có, cần dịch vụ nền). Tải tiếp được vì file `.part` giữ lại.
- Bộ nhớ đầy: dừng lưu và hiện "Bộ nhớ điện thoại đầy" ở dòng trạng thái.
- Điện thoại KHÔNG có trang Cài đặt: mọi hướng dẫn thao tác trên điện thoại phải đối chiếu code giao diện trước (B39).

## 4. Quyết định gần đây
- B40: người dùng chọn lưu thoải mái dung lượng; lưới Nghệ sĩ hẹp = đúng 3 cột; PC giữ nguyên.
- B25: khóa Drive không ghi vào mã (GitHub Secret DRIVE_KEY + Variable DRIVE_FOLDER).

## 5. Kiểm thử
- Lượt 253: `cargo check` trên Linux (xem TIEN_DO_FIX mục v1.2.1); chưa chạy trên điện thoại.

## 6. Người dùng cần làm
- Chép update.py vào thư mục justk-rs, bấm đúp; push GitHub (commit tên `uN`); mở app Android bấm cập nhật; gửi ảnh danh sách Bài hát + lưới Nghệ sĩ.

## 7. Phiên mới nên đọc
- HANDOFF -> QUY_TAC (B3, B6, B39, B40) -> src/library/offline.rs, gdrive.rs, src/ui/artist/artists_grid.rs.
