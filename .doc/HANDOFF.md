# HANDOFF - JUST.K RS (ghi đè cuối mỗi lượt; đọc file này TRƯỚC, rồi QUY_TAC.md phần A và B)

## 1. Phiên bản và lượt vừa giao
- v1.2.7 (lượt 259; lượt kế: 1.2.8): thanh phát điện thoại gọn 2 hàng (bìa + 7 nút + thanh tua, bỏ tên bài), cao 84.
- v1.2.6 (lượt 258; lượt kế: 1.2.7): thanh phát điện thoại có Ngẫu nhiên / Lặp lại / + (thêm vào danh sách) / chọn danh sách phát; hết tràn bìa cuối danh sách. Tốc độ thật đo được 1.17 MB/giây.
- v1.2.5 (lượt 257; lượt kế: 1.2.6): sửa tab Thông tin (bài Drive không còn báo "No such file"), tab Tiếp theo cuộn được trong khung, tải nhạc về máy 10 luồng + hiện "tốc độ thật".
- v1.2.4 (256): tải 6 đoạn song song + bố cục trang Đang phát điện thoại. v1.2.3 (255): ảnh nghệ sĩ PC gửi sang điện thoại. v1.2.2 (254): sửa nhạc về máy / nghệ sĩ không hình / wake lock. v1.2.1 (253): NHẠC VỀ MÁY (offline.rs, B40) + lưới Nghệ sĩ 3 cột.

## 2. Việc còn lại (ưu tiên)
1. Người dùng dựng APK 1.2.7 (GitHub Desktop, commit `u47`-kiểu rồi Push) và thử: (a) tab Thông tin: bài đã lưu về máy hiện phân tích bình thường, bài chưa lưu hiện "Chưa lưu về máy" (không còn chữ tiếng Anh); (b) tab Tiếp theo cuộn được, không chui dưới thanh phát; (c) đầu danh sách Bài hát hiện "tốc độ thật x MB/giây"; (d) thanh phát 3 hàng: nút +, thư mục (chọn danh sách phát), Ngẫu nhiên, Lặp lại hoạt động; Back chưa đóng menu nổi (chỉ Esc / bấm lại nút).
2. Nếu "tốc độ thật" vẫn thấp (< 1 MB/giây): nguyên nhân nằm ở mạng / Drive giới hạn, KHÔNG đoán thêm; cân nhắc cách khác (PC gửi nhạc qua mạng LAN, hoặc chép nhạc bằng cáp). Số "MB/giây mỗi luồng" ở dòng Drive là tốc độ MỖI lượt, không phải tổng.
3. Soi bài vừa lưu xong: tab Thông tin đang giữ kết quả "Chưa lưu về máy" cho tới khi bấm Phân tích lại (chưa tự soi lại; làm nếu người dùng muốn).
4. Tùy chọn "chỉ tải khi có Wi-Fi": chưa làm. Cũ, chưa xác minh: Bluetooth (v1.2.0), tắt màn hình nhạc dừng (wake lock), thanh tua MP3 Drive, bìa Drive.

## 3. Lỗi / nghi vấn đang mở
- Android có thể dừng luồng tải khi app ở nền / bị kill: Chưa xác minh (nếu có, cần dịch vụ nền). Tải tiếp được vì file `.part` giữ lại.
- Đang nghe nhạc trực tuyến thì việc lưu về máy tạm nghỉ (offline.rs `idle_secs() < 8`): đây là thiết kế, không phải lỗi.
- Điện thoại KHÔNG có trang Cài đặt: mọi hướng dẫn thao tác trên điện thoại phải đối chiếu code giao diện trước (B39).

## 4. Quyết định gần đây
- B40: lưu nhạc thoải mái dung lượng; lưới Nghệ sĩ hẹp = đúng 3 cột; PC giữ nguyên. B25: khóa Drive không ghi vào mã (Secret DRIVE_KEY + Variable DRIVE_FOLDER).

## 5. Kiểm thử
- Rust CHƯA biên dịch (lượt 253-257); chưa chạy thử trên điện thoại. Số đo Drive người dùng gửi (ảnh): 29 lượt, 25.6 MB, 8.2 giây/lượt, 0.11 MB/giây mỗi luồng; lưu về máy 2/314 bài.

## 6. Người dùng cần làm
- Chép update.py vào thư mục justk-rs, bấm đúp; push GitHub (commit tên `uN`); mở app Android bấm cập nhật; gửi ảnh tab Thông tin, Tiếp theo và dòng tốc độ.

## 7. Phiên mới nên đọc
- HANDOFF -> QUY_TAC (B3, B6, B39, B40) -> src/ui/now/now_page.rs (luồng soi, tab Tiếp theo), src/library/offline.rs, gdrive.rs.
