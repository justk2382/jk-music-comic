# HANDOFF - JUST.K RS (ghi đè cuối mỗi lượt; đọc file này TRƯỚC, rồi QUY_TAC.md phần A và B)

## 1. Phiên bản và lượt vừa giao
- v0.8.57 (lượt kế: 0.8.58): HentaiVN Android: Worker thử 2 tên miền + header Chrome, ảnh bìa / trang lùi qua Worker; chưa biên dịch.
- v0.8.56: sửa lỗi YAML android.yml dòng 17.
- v0.8.55: Android lấy truyện qua Worker (Khám phá / Theo dõi); chưa biên dịch.
- v0.8.54: 4 chấm trang bên trái ô Tìm nhanh (Android). v0.8.50: tự cập nhật (platform/update.rs, debug.keystore cố định).

## 2. Việc còn lại (ưu tiên)
0. Người dùng: deploy Worker mới, dựng APK 0.8.57, mở HentaiVN (Khám phá / Theo dõi); nếu trống gửi ảnh dòng lỗi.
1. Người dùng: đảm bảo biến GitHub WORKER_URL đã có; deploy Worker mới (deploy_worker.yml tự chạy khi push, hoặc dán tools/mobile_worker/worker.js lên Cloudflare); dựng APK 0.8.55; mở Khám phá / Theo dõi, gửi ảnh.
2. HentaiVN vẫn trống: xin ảnh dòng lỗi ("HentaiVN chặn Worker: ..."); nếu Cloudflare chặn hẳn thì cần hướng khác (Chưa xác minh). Góc Truyện đã hiện OK (người dùng xác nhận).
3. A2: chỉnh từng trang màn dọc (Thư viện, Khám phá lưới 2-3 cột, Theo dõi lưới 2 cột, Đang phát).
4. Android: đăng nhập / Theo dõi qua tài khoản (cần cách thay trình duyệt nhúng), A4 âm thanh nền, A5 Drive (chờ khóa API).
5. PC: chip cảm xúc chưa tự tăng; "Áp dụng lời này" chưa kiểm tra.

## 3. Lỗi / nghi vấn đang mở
- Android 2 trang truyện báo 403 / "trình duyệt nhúng chỉ có trên Windows": sửa v0.8.55 (Chưa xác minh trên máy).
- Chưa biên dịch v0.8.27-0.8.55 (trừ APK 0.8.43 / 0.8.50). Nghi API: lofty 0.22, windows-sys 0.59, image 0.25, egui 0.33, windows 0.54, rodio 0.20.

## 4. Quyết định gần đây
- B19-B24 (B24: Android lấy truyện qua Worker). Mỗi lần giao update.py phải tăng số (B6).

## 5. Kiểm thử
- android.yml qua PyYAML OK (v0.8.56). worker.js `node --check` OK. Rust chưa biên dịch.

## 6. Người dùng cần làm
- Chép update.py vào justk-rs, bấm đúp; push GitHub; kiểm tra biến WORKER_URL; cài APK mới.

## 7. Phiên mới nên đọc
- HANDOFF -> QUY_TAC (B2, B22, B24) -> src/platform/proxy.rs, src/comic/api.rs (get1), src/comic/hvn.rs (get).
