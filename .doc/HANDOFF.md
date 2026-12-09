# HANDOFF - JUST.K RS (ghi đè cuối mỗi lượt; đọc file này TRƯỚC, rồi QUY_TAC.md phần A và B)

## 1. Phiên bản và lượt vừa giao
- v0.8.60 (lượt kế: 0.8.61): sửa lỗi E0599 (reqwest json) của 0.8.59. v0.8.59: A5 nhạc Google Drive trực tuyến (src/library/gdrive.rs, scan.rs `spawn_drive`, QUY_TAC B25); chưa biên dịch.
- v0.8.58: deploy_worker tự lấy tên Worker từ WORKER_URL; Thư viện Android có thư mục nhạc mặc định.

## 2. Việc còn lại (ưu tiên)
0. Người dùng: GitHub > Settings > Secrets: thêm DRIVE_KEY (khóa Drive API); Variables: thêm DRIVE_FOLDER (liên kết thư mục Drive); dựng APK 0.8.60; mở Thư viện nhạc, đợi quét, bấm phát; gửi ảnh nếu lỗi (PC: Cài đặt > Thư viện nhạc có dòng báo lỗi Drive).
1. Nếu Drive báo 403 / 404: thư mục phải chia sẻ "Bất kỳ ai có liên kết"; khóa phải bật Google Drive API.
2. Thời lượng MP3 thiếu (thanh tua) nếu file không có Xing: Chưa xác minh; xử lý sau khi người dùng thử.
3. HentaiVN Worker (xem TIEN_DO_FIX 0.8.57-0.8.58); A2 chỉnh trang màn dọc; Android đăng nhập Theo dõi, A4 âm thanh nền.
4. PC: chip cảm xúc chưa tự tăng; "Áp dụng lời này" chưa kiểm tra.

## 3. Lỗi / nghi vấn đang mở
- Chưa biên dịch v0.8.27-0.8.60 (trừ APK 0.8.43 / 0.8.50). Nghi API mới: reqwest `query` / `without_url`, `Decoder::new(BufReader<Box<dyn MediaSource>>)`, lofty 0.22, windows 0.54.
- Phát Drive có thể ngắt tiếng khi mạng yếu (đọc đoạn 1 MB trong luồng âm thanh): Chưa xác minh.

## 4. Quyết định gần đây
- B25: nghe Drive trực tuyến, không lưu nhạc về máy; khóa Drive không ghi vào mã. Người dùng đã đưa khóa trong chat (nên tạo khóa mới + giới hạn chỉ Drive API).

## 5. Kiểm thử
- YAML android.yml qua PyYAML OK; Rust chưa biên dịch (không có cargo).

## 6. Người dùng cần làm
- Chép update.py vào justk-rs, bấm đúp; push GitHub; thêm Secret DRIVE_KEY + Variable DRIVE_FOLDER; dựng APK mới.

## 7. Phiên mới nên đọc
- HANDOFF -> QUY_TAC (B2, B22-B25) -> src/library/gdrive.rs, src/library/scan.rs (spawn_drive).
