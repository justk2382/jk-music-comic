# HANDOFF - JUST.K RS (ghi đè cuối mỗi lượt giao; đọc file này TRƯỚC, rồi QUY_TAC.md)

## 1. Phiên bản và lượt vừa giao
- 0.0.1: Đợt 0 đã VIẾT mã (chưa biên dịch, chưa chạy). Môi trường Claude có cargo 1.97 nhưng không có mạng nên không tải được thư viện.
- Đã giao: khung Rust (cửa sổ không viền, 3 theme, thanh tab + 6 chấm, tooltip, cấu hình, phím 1-6 và `), build.yml. Chi tiết: TIEN_DO_FIX mục cuối.

## 2. Việc còn lại (ưu tiên)
1. Người dùng build Đợt 0 (GitHub Actions) và báo lỗi biên dịch; sửa API egui/eframe 0.33 nếu sai.
2. Đợt 0 còn thiếu: icon SVG gốc, ô Tìm nhanh (Đợt 2), Tải lại / Công cụ / Mini-Player (khi có chức năng).
3. Đợt 1: phát nhạc + Thư viện nhạc + Đang phát (KE_HOACH_BUILD mục 3). Chỉ bản PC.

## 3. Lỗi / nghi vấn đang mở
- Biên dịch: Chưa xác minh (API egui 0.33 viết theo trí nhớ).
- Font tiếng Việt: nạp Segoe UI Windows nếu có; font mặc định egui đủ dấu hay không: Cần kiểm tra.
- Đăng nhập COMIC: HOÃN (đợt 4b). Giấy phép / tính năng thư viện (FLAC, AAC): Cần kiểm tra khi thêm.

## 4. Quyết định gần đây
- Giao file: CHỈ `update.py` (bỏ vào thư mục gốc dự án, bấm đúp -> ghi đè + zip vào D:\Tools\Script). Người dùng dùng GitHub Desktop, chưa biết đẩy mã: hướng dẫn từng bước.
- Rust native (egui), không dùng mã MotlySCL; bỏ tải nhạc, chớp tắt, 3D, Fluid, Mica; GIỮ Sửa tag, Soi phổ, Cắt, Ghép, Sắp xếp, Thể loại, Lời, Trung tâm âm thanh; BỎ phổ tần trực tiếp, Lịch sử, Worker. Phím 1-6 theo chấm, 7 Công cụ. App riêng, dữ liệu riêng.
- Quy tắc B4: không biết giao diện thì xem `.doc/hinh-anh-app-cu/`, không có thì hỏi người dùng.
- CẦN DUYỆT: dùng `eframe` (ngoài danh sách B2), xem THIRD_PARTY_NOTICES.md.

## 5. Kiểm thử
- Chưa chạy gì. Sau khi build: mở app, thử 3 theme, bấm 6 chấm / phím 1-6, kéo cửa sổ, nút thu nhỏ/phóng to/đóng, đo Task Manager đứng yên (CPU ~0%).

## 6. Việc cần người dùng làm
- Duyệt `eframe`; đẩy mã lên GitHub chạy build; báo lỗi / số Task Manager.

## 7. Phiên mới nên đọc
- HANDOFF -> QUY_TAC (A và B) -> KE_HOACH_BUILD -> phần liên quan của DAC_TA_* / BAN_DO / CAU_TRUC. Ảnh giao diện cũ: `.doc/hinh-anh-app-cu/`.
