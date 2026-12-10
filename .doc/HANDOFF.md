# HANDOFF - JUST.K RS (ghi đè cuối mỗi lượt; đọc file này TRƯỚC, rồi QUY_TAC.md phần A và B)

## 1. Phiên bản và lượt vừa giao
- v1.2.0 (lượt 252; lượt kế: 1.2.1): Bluetooth canh luồng âm thanh, số liệu Drive trên danh sách Bài hát (điện thoại không có Cài đặt!), danh sách hai dòng (B39). Cần người dùng: nối Bluetooth có phát lại được không (sau tối đa ~4 giây), dòng số liệu Drive, bố cục mới.
- v1.1.20 (lượt 251; lượt kế: 1.1.21): tải trước song song + tải sẵn bài kế (B38). Cần người dùng: thời gian mở bài / có còn khựng không / dòng số liệu "Drive: ... MB/giây" ở Cài đặt. Nếu MB/giây < bitrate file: làm bộ nhớ tạm đĩa hoặc đề xuất chép nhạc về máy.
- v1.1.19 (lượt 250; lượt kế: 1.1.20): Android tự build khi push commit tên uN (B37). Người dùng dùng GitHub Desktop (repo jk-music-comic). Chờ người dùng xác nhận build tự chạy + các lỗi m4a / tua (xem v1.1.18).
- v1.1.18 (lượt 249; lượt kế: 1.1.19): bộ đệm đoạn + tải song song cuối M4A + dòng số liệu tải Drive (B36). Cần người dùng gửi: dòng số liệu ở Cài đặt > Thư viện nhạc sau khi mở 1 bài, thời gian chờ, nguyên văn lỗi m4a. Nghi: file Apple Music ALAC nặng, mạng Drive chậm.
- v1.1.17 (lượt 248; lượt kế: 1.1.18): bìa Drive không ghi nhầm "không có", MP3 Drive bỏ ID3 + tua từ giữa (B35). Người dùng thử: tốc độ vào bài, thanh tua, bìa còn thiếu; nếu vẫn chậm hỏi định dạng file (MP3 / FLAC / M4A) và đo thời gian chờ.
- v1.1.16 (lượt 247; lượt kế: 1.1.17): thêm dòng trạng thái + nút "Gửi danh mục ngay" (Cài đặt > Thư viện nhạc) vì người dùng không thấy musiccat_sig.txt. Người dùng đọc dòng trạng thái gửi lại; nếu "Đã gửi N bài" thì thử điện thoại.
- v1.1.15 (lượt 246; lượt kế: 1.1.16): danh mục nhạc PC -> Worker -> điện thoại (B34): tag, bìa, thời lượng không dò Drive nữa. Thử: dán worker.js lên Cloudflare; PC mở app 1.1.15 (đã liên kết), đợi vài phút; điện thoại dựng APK 1.1.15, quét lại Thư viện, gửi ảnh. Rust CHƯA biên dịch. Phát nhạc vẫn qua Drive: còn lỗi 403 thì làm tiếp đăng nhập Google.
- v1.1.14 (lượt 245; lượt kế: 1.1.15): nhạc Drive 3 đường tải + quét lại bài lỗi + ước tính thời lượng MP3 + thanh tua không kẹt 100% (B33).
- v1.1.13 (lượt 244): hủy "bấm Theo dõi = đọc tiếp"; khung đăng nhập; đè giữ (B32).

## 2. Việc còn lại (ưu tiên)
00. Người dùng thử v1.1.14: build, xóa / quét lại Thư viện nhạc Drive, gửi ảnh: bài phát được chưa, tag, bìa, thanh tua. Nguyên văn: "tag tên bài và nghệ sĩ ch hiển thị đúng; ảnh bìa bài ch có; thanh tua k hoạt động, đứng ở 100%, 2 số đầu đuôi là 00". Nếu lỗi đỏ vẫn 403: lỗi nằm ở quyền chia sẻ file / hạn mức Drive (kiểm khóa API, chia sẻ "Bất kỳ ai có liên kết").
0. (cũ) Người dùng thử v1.1.12: biên dịch (Rust CHƯA biên dịch; nghi API `egui::Frame::popup`, `ScrollAreaOutput.state.offset`); thử PC (thanh tab, icon Mini ở Thanh phát, Cài đặt > Cấu hình, Đọc từ đầu, Đã đọc 2 cách) và Android (đè giữ 1,5 giây ở Khám phá / Theo dõi / Trình đọc / Thư viện; bấm truyện Theo dõi). Hỏi lại nếu "chương hiện tại" của nút Đã đọc phải hiểu khác (đang hiểu = chương mới nhất).
0d. Cập nhật Worker (worker.js mới), PC mở app 1.1.11, điện thoại APK 1.1.11: đọc một chương ở PC, mở Theo dõi trên điện thoại xem chấm đỏ -> xám; bật / tắt Theo dõi hai chiều. Chưa đồng bộ vị trí đọc dở trong chương.
0c. Dựng APK 1.1.10: thử nút Back (chương -> truyện -> trang trước) và đè giữ 3 giây.
0b. Người dùng báo Worker 404 mã 1042 trên điện thoại: kiểm biến WORKER_URL = https://justk-rs.ktdester238.workers.dev (Chưa xác minh). Dựng APK 1.1.9, kiểm 3 điểm B28.
0a. Người dùng: (1) đẩy GitHub (Worker tự cập nhật) hoặc dán worker.js lên Cloudflare; (2) PC mở app 1.1.8, đã đăng nhập website: Khám phá > Kết nối website > Tạo mã điện thoại; (3) dựng APK 1.1.8, trang Theo dõi nhập 8 số MỘT lần; sau đó đóng mở app, thử PC tắt xem điện thoại còn đăng nhập. Hỏi người dùng: mã đăng nhập sống bao lâu ("còn X giờ")? Gửi ảnh / lỗi nếu có.
0. Nhạc Drive (làm sau): dựng APK 1.1.5, bấm một bài Drive, gửi câu lỗi (có chữ reason: downloadQuotaExceeded / cannotDownloadFile / rateLimitExceeded...). Trước đó: Nguyên văn: "vẫn bị như cụ bãn ơi , ảnh bìa , tag tên tên bài - nghệ sĩ k có + bấm vào k có phát". Lỗi cũ: "unsupported feature: core (probe): no suitable format reader found" (giờ biết là 403 khi tải nội dung). Lỗi mới sẽ nói rõ reason.
1. Nếu báo thiếu khóa: GitHub Secret DRIVE_KEY + Variable DRIVE_FOLDER. Nếu 403 / 404: thư mục chia sẻ "Bất kỳ ai có liên kết", khóa bật Drive API.
2. Người dùng hỏi: "trên pc tôi có sửa tag k biết app android nhận đc k nữa?" -> đã trả lời (TIEN_DO_FIX 1.1.2); cần người dùng thử: sửa tag, đợi Drive đồng bộ, quét lại Thư viện.
3. Thời lượng MP3 thiếu (không Xing): Chưa xác minh. HentaiVN Worker; A2 màn dọc; Android đăng nhập Theo dõi, A4 âm thanh nền. PC: chip cảm xúc chưa tự tăng; "Áp dụng lời này" chưa kiểm tra.

## 3. Lỗi / nghi vấn đang mở
- Chưa biên dịch v0.8.27-1.1.12 (trừ APK 0.8.43 / 0.8.50). Nghi API: reqwest `query` / `without_url`, `Decoder::new(BufReader<Box<dyn MediaSource>>)`, lofty 0.22, windows 0.54.
- Bài Drive: hiện tên file, "Không rõ nghệ sĩ", 0:00, không bìa, không phát (lỗi probe, xem 2.0). Nguyên nhân: Chưa xác minh.
- Tag Drive chỉ đọc 256 KB đầu file; tag nằm cuối file (hiếm) sẽ không thấy: Chưa xác minh.

## 4. Quyết định gần đây
- B25: nghe Drive trực tuyến, khóa không ghi vào mã. Khóa từng lộ trong chat: nên tạo khóa mới giới hạn Drive API.
- B27: người dùng chọn liên kết một lần (hướng A); đăng nhập Google ngay trên điện thoại chưa làm (Google chặn cửa sổ nhúng).

## 5. Kiểm thử
- Rust chưa biên dịch (không có cargo trong phiên). Đã kiểm update.py giải ra đúng file (xem báo cáo).

## 6. Người dùng cần làm
- Chép update.py vào justk-rs, bấm đúp; push GitHub; kiểm Secret / Variable Drive; dựng APK mới.

## 7. Phiên mới nên đọc
- HANDOFF -> QUY_TAC (B2, B6, B22-B25) -> src/library/gdrive.rs, scan.rs, src/comic/sync.rs.
