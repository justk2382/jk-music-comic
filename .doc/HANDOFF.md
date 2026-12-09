# HANDOFF - JUST.K RS (ghi đè cuối mỗi lượt; đọc file này TRƯỚC, rồi QUY_TAC.md phần A và B)

## 1. Phiên bản và lượt vừa giao
- v1.1.2 (lượt 233; lượt kế: 1.1.3). Lượt này CHỈ đính chính phiên bản, không đổi mã Rust.
- Các bản ghi 0.7.21 và 0.8.21-0.8.63 là SAI; 0.8.63 thực ra = 1.1.1. Công thức đếm ở QUY_TAC B6 (đính chính lần 2). Tính lại trước khi giao.

## 2. Việc còn lại (ưu tiên)
0. Người dùng: dựng APK mới, mở Thư viện nhạc, gửi ảnh câu báo (nếu có). Nguyên văn trước đó: "hiện tại ko thấy nhạc trong app, theo dõi của truyện ko thấy báo là ch đồng bộ".
1. Nếu báo thiếu khóa: GitHub Secret DRIVE_KEY + Variable DRIVE_FOLDER. Nếu 403 / 404: thư mục chia sẻ "Bất kỳ ai có liên kết", khóa bật Drive API.
2. Người dùng hỏi: "trên pc tôi có sửa tag k biết app android nhận đc k nữa?" -> đã trả lời (TIEN_DO_FIX 1.1.2); cần người dùng thử: sửa tag, đợi Drive đồng bộ, quét lại Thư viện.
3. Thời lượng MP3 thiếu (không Xing): Chưa xác minh. HentaiVN Worker; A2 màn dọc; Android đăng nhập Theo dõi, A4 âm thanh nền. PC: chip cảm xúc chưa tự tăng; "Áp dụng lời này" chưa kiểm tra.

## 3. Lỗi / nghi vấn đang mở
- Chưa biên dịch v0.8.27-1.1.1 (trừ APK 0.8.43 / 0.8.50). Nghi API: reqwest `query` / `without_url`, `Decoder::new(BufReader<Box<dyn MediaSource>>)`, lofty 0.22, windows 0.54.
- Ảnh người dùng: phát .flac từ Drive lỗi "Drive: error sending request" (nghi mạng / giới hạn Drive; Chưa xác minh); bài Drive hiện "Không rõ nghệ sĩ", 0:00.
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
