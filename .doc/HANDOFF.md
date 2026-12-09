# HANDOFF - JUST.K RS (ghi đè cuối mỗi lượt; đọc file này TRƯỚC, rồi QUY_TAC.md phần A và B)

## 1. Phiên bản và lượt vừa giao
- v1.1.7 (lượt 238; lượt kế: 1.1.8). Lượt này: chương 3 cột (màn hẹp); đăng nhập website trên điện thoại bằng mã 8 số tạo từ PC (Worker /api/link, link.rs, phone_login.rs, QUY_TAC B26). Nhạc Drive để sau.
- v1.1.6 (lượt 237): cửa sổ truyện màn hẹp thiết kế lại (bìa + tên, giới thiệu ngang, hàng nút, lượt xem chỉ số).
- v1.1.5 (lượt 236): cửa sổ truyện hết tràn ngang trên điện thoại.
- v1.1.4 (lượt 235): gdrive.rs hiện lý do 403 thật (reason) + thử lại khi quá nhanh.
- v1.1.3 (lượt 234): gdrive.rs kiểm đầu file nhạc + hiện lý do lỗi thật (chẩn đoán nhạc Drive không tag / không phát).
- v1.1.2 (lượt 233): đính chính phiên bản. Bản ghi 0.7.21 và 0.8.21-0.8.63 là SAI (0.8.63 = 1.1.1); công thức đếm ở QUY_TAC B6. Tính lại trước khi giao.

## 2. Việc còn lại (ưu tiên)
0a. Người dùng: (1) đẩy GitHub (Worker tự cập nhật) hoặc dán tools/mobile_worker/worker.js lên Cloudflare; (2) PC: Khám phá > Kết nối website > nhập địa chỉ Worker > Tạo mã điện thoại; (3) dựng APK 1.1.7, trang Theo dõi nhập 8 số; kiểm bố cục chương 3 cột. Gửi ảnh / lỗi nếu có.
0. Nhạc Drive (làm sau): dựng APK 1.1.5, bấm một bài Drive, gửi câu lỗi (có chữ reason: downloadQuotaExceeded / cannotDownloadFile / rateLimitExceeded...). Trước đó: Nguyên văn: "vẫn bị như cụ bãn ơi , ảnh bìa , tag tên tên bài - nghệ sĩ k có + bấm vào k có phát". Lỗi cũ: "unsupported feature: core (probe): no suitable format reader found" (giờ biết là 403 khi tải nội dung). Lỗi mới sẽ nói rõ reason.
1. Nếu báo thiếu khóa: GitHub Secret DRIVE_KEY + Variable DRIVE_FOLDER. Nếu 403 / 404: thư mục chia sẻ "Bất kỳ ai có liên kết", khóa bật Drive API.
2. Người dùng hỏi: "trên pc tôi có sửa tag k biết app android nhận đc k nữa?" -> đã trả lời (TIEN_DO_FIX 1.1.2); cần người dùng thử: sửa tag, đợi Drive đồng bộ, quét lại Thư viện.
3. Thời lượng MP3 thiếu (không Xing): Chưa xác minh. HentaiVN Worker; A2 màn dọc; Android đăng nhập Theo dõi, A4 âm thanh nền. PC: chip cảm xúc chưa tự tăng; "Áp dụng lời này" chưa kiểm tra.

## 3. Lỗi / nghi vấn đang mở
- Chưa biên dịch v0.8.27-1.1.7 (trừ APK 0.8.43 / 0.8.50). Nghi API: reqwest `query` / `without_url`, `Decoder::new(BufReader<Box<dyn MediaSource>>)`, lofty 0.22, windows 0.54.
- Bài Drive: hiện tên file, "Không rõ nghệ sĩ", 0:00, không bìa, không phát (lỗi probe, xem 2.0). Nguyên nhân: Chưa xác minh.
- Tag Drive chỉ đọc 256 KB đầu file; tag nằm cuối file (hiếm) sẽ không thấy: Chưa xác minh.

## 4. Quyết định gần đây
- B25: nghe Drive trực tuyến, khóa không ghi vào mã. Khóa từng lộ trong chat: nên tạo khóa mới giới hạn Drive API.
- Người dùng yêu cầu sửa lại số phiên bản đúng luật B6 (lượt này).

## 5. Kiểm thử
- Rust chưa biên dịch (không có cargo trong phiên). Đã kiểm update.py giải ra đúng file (xem báo cáo).

## 6. Người dùng cần làm
- Chép update.py vào justk-rs, bấm đúp; push GitHub; kiểm Secret / Variable Drive; dựng APK mới.

## 7. Phiên mới nên đọc
- HANDOFF -> QUY_TAC (B2, B6, B22-B25) -> src/library/gdrive.rs, scan.rs, src/comic/sync.rs.
