# HANDOFF - JUST.K RS (ghi đè cuối mỗi lượt; đọc file này TRƯỚC, rồi QUY_TAC.md phần A và B)

## 1. Phiên bản và lượt vừa giao
- v1.3.0 (lượt 273; lượt kế: 1.3.1): Xác thực Hi-Res (chép Mornye) ở tab Thông tin trang Đang phát; thêm thư viện claxon, md-5 (QUY_TAC B45).

## 2. Việc còn lại (ưu tiên)
1. Người dùng build thử 1.3.0, gửi lỗi biên dịch nếu có.
2. B45 bước 1b: nút kiểm Hi-Res hàng loạt trong Thư viện (dùng hirescache).
3. B45 bước 2: quét ReplayGain EBU R128. Bước 3: Android AAudio Exclusive.
4. Tải nhạc kiểu Mornye: người dùng "tính sau".
5. Cũ: thử 6 việc của 1.2.20; tải sẵn bài kế (chờ chữ "làm").

## 3. Lỗi / nghi vấn đang mở
- Mã Mornye viết cho edition 2024 / Rust mới: có thể còn lỗi biên dịch (is_multiple_of cần Rust >= 1.87).
- loiviet.rs, Crossfade Android, màn trắng Android: Chưa xác minh (xem TIEN_DO 1.2.19-1.2.20).

## 4. Quyết định gần đây
- Dùng mã Mornye (GPL-3.0), ghi nguồn THIRD_PARTY_NOTICES. Báo cáo cực ngắn.

## 5. Kiểm thử
- Chưa biên dịch. Thử: phát bài FLAC 24-bit -> trang Đang phát -> tab Thông tin -> Kiểm tra.

## 6. Người dùng cần làm
- Chạy update.py; build.bat; Android commit `u57`, Push.

## 7. Phiên mới nên đọc
- HANDOFF -> QUY_TAC (B6, B45) -> src/ui/now/hires_view.rs.
