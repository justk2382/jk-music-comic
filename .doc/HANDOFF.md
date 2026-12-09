# HANDOFF - JUST.K RS (ghi đè cuối mỗi lượt; đọc file này TRƯỚC, rồi QUY_TAC.md phần A và B)

## 1. Phiên bản và lượt vừa giao
- v0.8.63 (lượt kế: 0.8.64): Thư viện báo "đang quét", gói Drive 5 bài. v0.8.62 (trước): android.yml nhận khóa Drive từ Secrets hoặc Variables (người dùng để ở Variables nên APK thiếu khóa). v0.8.61 (trước): Thư viện trống giờ hiện lý do (lỗi Drive / APK thiếu khóa); cache rỗng thì quét lại; Theo dõi trên Android báo "chưa đồng bộ" (sync.rs `pull_all`).
- v0.8.60: sửa E0599 reqwest json. v0.8.59: A5 nhạc Google Drive (QUY_TAC B25).

## 2. Việc còn lại (ưu tiên)
0. Người dùng: dựng APK 0.8.61, mở Thư viện nhạc, gửi ảnh câu báo (nếu có). Nguyên văn yêu cầu: "hiện tại ko thấy nhạc trong app, theo dõi của truyện ko thấy báo là ch đồng bộ".
1. Nếu báo thiếu khóa: GitHub Secret DRIVE_KEY + Variable DRIVE_FOLDER. Nếu 403 / 404: thư mục chia sẻ "Bất kỳ ai có liên kết", khóa bật Drive API.
2. Thời lượng MP3 thiếu (không Xing): Chưa xác minh. HentaiVN Worker (TIEN_DO_FIX 0.8.57-58); A2 màn dọc; Android đăng nhập Theo dõi, A4 âm thanh nền.
3. PC: chip cảm xúc chưa tự tăng; "Áp dụng lời này" chưa kiểm tra.

## 3. Lỗi / nghi vấn đang mở
- Chưa biên dịch v0.8.27-0.8.61 (trừ APK 0.8.43 / 0.8.50). Nghi API: reqwest `query` / `without_url`, `Decoder::new(BufReader<Box<dyn MediaSource>>)`, lofty 0.22, windows 0.54.
- Nguyên nhân nhạc không hiện CHƯA xác minh (nghi thiếu khóa Drive trong APK hoặc lỗi Drive bị giấu). Phát Drive có thể ngắt khi mạng yếu: Chưa xác minh.

## 4. Quyết định gần đây
- B25: nghe Drive trực tuyến, khóa không ghi vào mã. Khóa từng lộ trong chat: nên tạo khóa mới giới hạn Drive API.

## 5. Kiểm thử
- Rust chưa biên dịch (không có cargo trong phiên).

## 6. Người dùng cần làm
- Chép update.py vào justk-rs, bấm đúp; push GitHub; kiểm Secret / Variable Drive; dựng APK mới.

## 7. Phiên mới nên đọc
- HANDOFF -> QUY_TAC (B2, B22-B25) -> src/library/gdrive.rs, scan.rs, src/comic/sync.rs.
