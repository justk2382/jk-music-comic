# TIẾN ĐỘ (JUST.K RS) - nhật ký lịch sử; chỉ NỐI THÊM mục mới ở cuối (A6.1)

## 2026-12-05 - Mốc khởi tạo
- Việc: người dùng quyết định dựng lại JUST.K từ đầu bằng Rust native (công nghệ của MotlySCL: egui + OpenGL), giữ giao diện app hiện tại, bỏ tải nhạc, hiệu ứng chớp tắt, 3D, Fluid, Mica. Đây là mốc khởi tạo: chưa có mã Rust, không có lịch sử trước đó của dự án này (lịch sử bản web nằm ở TIEN_DO_FIX.md của app cũ).
- Đã làm: khảo sát app cũ (bản web 3.3.11) và MotlySCL 1.7.1 (Cargo.toml: egui 0.33, glow, glutin, winit, rodio, cpal, tokio, reqwest, tray-icon, souvlaki; GPL-3.0; không có WebView); tạo bộ tài liệu QUY_TAC, DAC_TA_TINH_NANG, DAC_TA_TOOLTIP_ICON, KE_HOACH_BUILD, CAU_TRUC_HE_THONG, BAN_DO_APP, HANDOFF.
- Số liệu nền (ảnh người dùng gửi, bản web 3.3.11): WebView2 575-725 MB RAM, cuộn Khám phá WebView2 Manager 42,5% / tổng CPU 83%, cuộn Thư viện 16%, Trang chủ 11%.
- Kiểm thử: không có (chỉ tài liệu). Chưa xác minh: môi trường `cargo` của Claude, giấy phép / tính năng từng thư viện, định dạng `data/*.json` thật, khả năng đăng nhập comic từ client native.
- Việc tiếp: người dùng trả lời mục 6 của KE_HOACH_BUILD.md; sau đó Đợt 0.

## 2026-12-05 - Chốt phạm vi (cập nhật tài liệu, chưa có mã)
- Việc: người dùng trả lời 11 câu: Giữ Sửa tag, Soi phổ, Cắt, Ghép, Sắp xếp, Thể loại, Lời / Karaoke, Trung tâm âm thanh; BỎ phổ tần trực tiếp, trang Lịch sử, Worker / điện thoại; hoãn đăng nhập COMIC; phím số 1-6 theo chấm, 7 Công cụ; app riêng, dữ liệu riêng, app cũ giữ nguyên.
- File sửa: QUY_TAC (B6, B7), DAC_TA_TINH_NANG, DAC_TA_TOOLTIP_ICON (trạng thái từng tooltip), KE_HOACH_BUILD (mục 3, 5, 6), CAU_TRUC_HE_THONG (mục 1, 3), BAN_DO_APP, HANDOFF.
- Kiểm thử: không có (chỉ tài liệu). Việc tiếp: Đợt 0.

## 2026-12-05 - Thêm quy tắc xem ảnh giao diện cũ
- Việc: người dùng yêu cầu thêm quy tắc: không biết giao diện thì xem thư mục `hinh-anh-app-cu/`, không có thì hỏi lại người dùng.
- File sửa: QUY_TAC.md (B4, thêm 1 dòng), HANDOFF.md.
- Kiểm thử: không có (chỉ tài liệu). Ảnh hưởng CPU / RAM: không. Việc tiếp: Đợt 0.

## 2026-12-05 - Đợt 0 (khung dự án) v0.0.1
- Việc: tạo khung Rust: Cargo.toml, build.yml (Windows), cửa sổ không viền, 3 theme (Xám trong mặc định / Tối / Sáng), thanh tab (logo + phiên bản, 6 chấm, Cài đặt, thu nhỏ/phóng to/đóng, kéo cửa sổ), tooltip, icon vẽ bằng nét, cấu hình JSON riêng, phím 1-6 và ` (keymap.rs), cửa sổ Cài đặt tối thiểu (theme, cỡ giao diện).
- File: Cargo.toml, .github/workflows/build.yml, THIRD_PARTY_NOTICES.md, src/{main,app}.rs, src/core/*, src/input/keymap.rs, src/ui/common/{theme,icon,tabbar,tooltip}.rs.
- Kiểm thử: `cargo` có (1.97) nhưng KHÔNG có mạng để tải thư viện => CHƯA biên dịch, CHƯA chạy. Chỉ kiểm cú pháp bằng rustfmt (đạt). Có 2 bài test đơn vị (config, keymap) chưa chạy. Tên API egui/eframe 0.33 viết theo trí nhớ: Cần kiểm tra khi build, có thể phải sửa vài dòng.
- Quyết định cần duyệt: dùng `eframe` (vỏ chính thức egui + glow + winit + glutin) vì viết tay glutin/winit không biên dịch thử là rủi ro lớn; chưa có trong danh sách B2.
- Chưa làm so với kế hoạch Đợt 0: ô Tìm nhanh, nút Tải lại, Công cụ, Mini-Player (không có chức năng thật ở Đợt 0, tránh nút giả theo A5); icon SVG gốc (icon Cài đặt tạm là 3 thanh trượt); font nhúng.
- Ảnh hưởng CPU / RAM: egui vẽ theo yêu cầu, không vòng lặp liên tục; chưa đo. Việc tiếp: người dùng build + đo Task Manager (đứng yên), báo lỗi biên dịch nếu có; rồi Đợt 1.

## 2026-12-05 - Đổi cách giao file
- Việc: người dùng yêu cầu từ nay chỉ giao MỘT file `update.py` (bỏ vào thư mục dự án, bấm đúp -> ghi đè file thay đổi + tạo zip mã nguồn vào D:\Tools\Script).
- File sửa: QUY_TAC.md (B6), HANDOFF.md. Mã không đổi (vẫn v0.0.1, chưa biên dịch).
- Kiểm thử: chạy thử update.py trên bản sao (đạt). Ảnh hưởng CPU / RAM: không.

