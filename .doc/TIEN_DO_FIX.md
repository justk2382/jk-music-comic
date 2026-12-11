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

## 2026-12-05 - Build trên máy người dùng
- Việc: người dùng chọn cài Rust trên máy thay vì build qua GitHub. Thêm chay.bat (cargo run) và build.bat (cargo build --release) ở thư mục gốc; update.py ghi cả hai.
- File: chay.bat, build.bat, QUY_TAC.md (B6), HANDOFF.md. Mã Rust không đổi (v0.0.1, chưa biên dịch).
- Kiểm thử: không chạy được .bat trong môi trường Claude (không phải Windows); nội dung đã đọc lại bằng mắt. Ảnh hưởng CPU / RAM: không.

## 2026-12-05 - Sửa lỗi biên dịch lần 1 (v0.0.1)
- Việc: người dùng build lần đầu trên máy (cargo run): 285 gói tải + biên dịch OK, còn 1 lỗi E0308 ở src/ui/common/icon.rs (các nhánh match khác kiểu) và 2 cảnh báo f32 ở theme.rs.
- Đã sửa: icon.rs (nhánh Icon::Min thêm khối + dấu chấm phẩy); theme.rs (1.0_f32).
- Kiểm thử: chưa biên dịch lại (cargo trong môi trường Claude không có mạng); chỉ kiểm cú pháp. Có thể còn lỗi ở các file chưa tới lượt biên dịch (app.rs, tabbar.rs) -> người dùng chạy chay.bat và gửi lỗi tiếp.
- Ảnh hưởng CPU / RAM: không.

## 2026-12-05 - Đợt 1.1 (v0.0.2): phát nhạc + Thư viện nhạc cơ bản
- Việc: Đợt 0 đã chạy được trên máy người dùng (xác nhận "đã lên giao diện"). Thêm: luồng âm thanh (rodio 0.20), quét thư mục nhạc nền + đọc tag/thời lượng (symphonia 0.5), thanh phát (Bài trước / Phát-Tạm dừng / Bài kế, tua, âm lượng, Space), trang Thư viện nhạc (danh sách ảo hóa, ô tìm, Quét lại), ô Thư mục nhạc trong Cài đặt.
- File mới: src/audio/engine.rs, src/library/scan.rs, src/player.rs, src/ui/common/playbar.rs, src/ui/library/lib_page.rs. Sửa: Cargo.toml (+crossbeam-channel, rodio, symphonia; v0.0.2), app.rs, main.rs, core/{config,defaults}.rs, input/keymap.rs, ui/common/icon.rs.
- Kiểm thử: chưa biên dịch (cargo của Claude không có mạng); chỉ kiểm cú pháp (đạt). API rodio 0.20 / symphonia 0.5 viết theo trí nhớ: Cần kiểm tra khi build.
- Chưa làm (Đợt 1 còn lại): cây thư mục / album / bìa (thumbnail LRU), Đang phát (lời, bài tiếp theo), ngẫu nhiên / lặp, nhớ danh sách quét (hiện quét lại mỗi lần mở app), thư viện đọc `justk_music.json`.
- Ảnh hưởng CPU / RAM: vẽ theo yêu cầu; khi phát chỉ ~4 lần/giây (báo vị trí); danh sách ảo hóa; chưa có ảnh. Cần đo: đứng yên, phát, cuộn Thư viện (300+ bài).

## 2026-12-05 - v0.0.3: chẩn đoán CPU khi rê chuột
- Việc: người dùng đo bản release (justk-rs.exe): rê chuột (cả đứng yên lẫn đang phát) CPU lên ~20-23% (Task Manager, tổng CPU), không rê thì thấp. Chưa rõ nguyên nhân (số khung hình hay chi phí mỗi khung hay driver OpenGL).
- Đã làm: thêm dòng chẩn đoán TẠM giữa thanh trên cùng (khung/giây, ms/khung của update). File: src/app.rs, Cargo.toml (0.0.3). Dòng này sẽ XÓA sau khi tìm ra nguyên nhân.
- Kiểm thử: chưa biên dịch; kiểm cú pháp. Việc tiếp: người dùng rê chuột và báo 2 số hiện trên dòng chẩn đoán; từ đó chọn cách sửa.
- Ảnh hưởng CPU / RAM: đang điều tra (xem trên).

## 2026-12-05 - Học từ MotlySCL 1.7.1 (chỉ tài liệu)
- Việc: người dùng đưa mã MotlySCL của bạn để học hỏi công nghệ. Đã đọc Cargo.toml và platform/runner.rs (chỉ đọc để hiểu ý tưởng, không chép mã; GPL-3.0). Phát hiện chính: họ tự viết khung chạy thay `eframe` vì `eframe` 0.33 ép `ControlFlow::Poll` khi có yêu cầu vẽ lại (đốt CPU); họ chỉ dùng Wait / WaitUntil, ngừng vẽ khi ẩn, xả GPU khi ẩn xuống khay.
- File sửa: QUY_TAC.md (thêm B8), KE_HOACH_BUILD.md (thêm Đợt 0.5 + mục 8), HANDOFF.md. Mã không đổi (v0.0.3).
- Kiểm thử: không có (chỉ tài liệu). Chưa xác minh: nguyên nhân CPU 20% của app này có đúng là `Poll` hay không (chờ số từ dòng chẩn đoán).
- Việc tiếp: Đợt 0.5 (khung chạy mới). Ảnh hưởng CPU / RAM: không.

## 2026-12-05 - Đợt 0.5 (v0.0.4): khung chạy mới thay eframe
- Số đo v0.0.3 (người dùng gửi, bản release, rê chuột): 55 khung/giây, 0.05 ms/khung (mã của ta chỉ tốn 0,05 ms mỗi khung) nhưng CPU 28,7% => lỗi nằm ở khung chạy, không phải mã giao diện. Khớp với giải thích của MotlySCL về `eframe` + `ControlFlow::Poll`.
- Việc: bỏ `eframe`; viết `src/platform/runner.rs` (winit + glutin + egui_glow; chỉ Wait / WaitUntil; vẽ theo giờ hẹn của egui; không vẽ khi thu nhỏ; GL không depth / stencil / trong suốt; đồng bộ dọc). app.rs: `App::new(&Context)` + `App::update(&Context)` + cờ `quit` (nút Đóng chỉ đặt cờ, runner thoát). tabbar.rs thêm tham số `quit`. Mọi `eframe::egui` đổi thành `egui`. Cargo.toml: bỏ eframe, thêm egui, egui_glow, glow, glutin, glutin-winit, winit.
- Kiểm thử: chưa biên dịch (cargo của Claude không có mạng); chỉ kiểm cú pháp (đạt). Có thể lỗi API ở runner.rs (egui_glow::EguiGlow, glutin_winit). Dòng chẩn đoán tạm giữ lại để so sánh.
- Việc tiếp: người dùng build, đo lại CPU rê chuột (mục tiêu: thấp hơn rõ so với 28,7%) rồi xóa dòng chẩn đoán; sau đó Đợt 1 còn lại. Ảnh hưởng CPU / RAM: kỳ vọng giảm mạnh, CHƯA đo.

## 2026-12-05 - v0.0.5: kết quả đo khung chạy mới, gỡ dòng chẩn đoán, đổi quy tắc chép mã
- Số đo v0.0.4 (người dùng gửi, bản release): đứng yên ~0%; rê chuột 3,2% (trang Chủ, 61 khung/giây, 0.12 ms/khung); đang phát + rê chuột 2,7% (34,7 MB RAM, 60 khung/giây, 0.25 ms/khung). Trước đó (eframe) rê chuột 20-29%. => Đạt mục tiêu B1 (phát < 2% khi không rê chuột: chưa đo riêng, gần 0%); khung chạy mới thành công.
- Quyết định của người dùng: ĐƯỢC chép / tận dụng tối đa mã MotlySCL (bạn của người dùng chia sẻ để giúp làm app ít tốn tài nguyên). Đã sửa QUY_TAC B2 và B8 (nêu điều kiện GPL-3.0). update.py từ nay xóa mã cũ trong `src/` không còn trong bản mới.
- Việc: gỡ dòng chẩn đoán tạm khỏi app.rs (v0.0.5). File: src/app.rs, Cargo.toml, QUY_TAC.md, HANDOFF.md, update.py (cơ chế xóa mã cũ).
- Kiểm thử: chưa biên dịch bản gỡ chẩn đoán (chỉ kiểm cú pháp); update.py đã chạy thử trên bản sao (xóa được file thừa). Ảnh hưởng CPU / RAM: không tăng.
- Việc tiếp: Đợt 1 còn lại (bìa / thumbnail LRU, album / nghệ sĩ, Đang phát, ngẫu nhiên / lặp, lưu danh sách quét) - tra MotlySCL trước khi viết.


## 2026-12-05 - v0.0.6: Đợt 1 còn lại (lưu danh sách quét, Trộn / Lặp, trang Đang phát + ảnh bìa)
- Việc 1, lưu danh sách quét: quét xong ghi `library_cache.json` (luồng nền, ghi file tạm rồi đổi tên); mở app nạp lại ngay nếu đúng thư mục nhạc (khác thư mục / hỏng / khác phiên bản thì quét lại). Nút Quét lại / Quét vẫn cập nhật cache. Chưa có theo dõi thay đổi thư mục: file thêm / xóa bên ngoài chỉ thấy sau khi Quét lại. File: src/library/cache.rs (mới), scan.rs (Track thêm `fmt`, `info`, serde), app.rs, core/paths.rs.
- Việc 2, Trộn / Lặp: nút Trộn và Lặp (tắt / cả danh sách / một bài) ở thanh phát, lưu trong cấu hình (`shuffle`, `repeat`). Bài kế ngẫu nhiên không trùng bài đang phát; "Bài trước" quay lại bài đã nghe (lịch sử tối đa 200, xóa khi quét lại). Không dùng thư viện `rand` (bộ số ngẫu nhiên xorshift tự viết). File: src/player.rs, ui/common/{icon,playbar}.rs, core/{config,defaults}.rs.
- Việc 3, trang Đang phát (phím 2): ảnh bìa lớn lấy từ ảnh nhúng trong file (đọc + giải mã + thu nhỏ 512 px ở luồng nền, chỉ giữ 1 texture, rời trang là trả), tên bài, nghệ sĩ, album, nhãn định dạng + bit / kHz / kbps, nút Hiện trong thư mục. Chưa làm ở trang này: lời bài hát, Tiếp theo, Xem phổ, Thích, Thêm danh sách phát. File: src/library/cover.rs (mới), ui/now/now_page.rs (mới), platform/shell.rs (mới), app.rs. Thêm thư viện `image` 0.25 (chỉ jpeg + png) và đổi `panic = "unwind"` (QUY_TAC B8.5) để `catch_unwind` quanh đọc bìa.
- Tra MotlySCL (B8.8): player_bar.rs (Trộn / Lặp, vẽ icon lucide), artwork/mod.rs (cache bìa LRU, tải qua mạng). Không chép mã: Motly lấy bìa từ URL còn app này lấy bìa nhúng trong file; icon vẫn vẽ nét theo DAC_TA_TOOLTIP_ICON. Ý tưởng học từ Motly: bìa lớn chỉ giữ 1 texture, thumbnail có trần LRU (sẽ dùng cho Thư viện ở bước sau, thư viện `lru` đã được duyệt).
- Kiểm thử: CHƯA biên dịch (môi trường của Claude không có cargo, không có mạng); chưa kiểm cú pháp bằng trình biên dịch, chỉ đọc lại mã. Chưa xác minh: API symphonia `visuals()`, `image` 0.25, egui 0.33 `Image::corner_radius` / `SizedTexture`. Nếu lỗi biên dịch, người dùng chép lỗi gửi lại.
- Ảnh hưởng CPU / RAM: bìa chỉ nạp khi vào trang Đang phát (1 texture tối đa 512x512, ~1 MB RAM) và được trả khi rời trang; không thêm vòng vẽ liên tục; cache danh sách đọc 1 lần lúc mở app. Cần đo: RAM khi ở trang Đang phát; thời gian mở app có cache (thư viện lớn).
- Việc tiếp: Đợt 1 còn lại: cây thư mục / album trong Thư viện, thumbnail 56 px (LRU), bìa nhỏ ở thanh phát.

## 2026-12-05 - v0.0.7: rà soát quy tắc chép mã MotlySCL, update.py xóa zip cũ, bìa nhỏ (thumbnail LRU)
- Đính chính lịch sử (A6.1.4): các mục cũ ghi "không chép mã MotlySCL" (mục khởi tạo, mục "Học từ MotlySCL 1.7.1", mục v0.0.6 ý "Không chép mã") chỉ đúng tại thời điểm đó. Quy định HIỆN HÀNH (người dùng xác nhận lại 2026-12-05): ĐƯỢC chép / chỉnh mã MotlySCL (file, hàm), ghi nguồn ở THIRD_PARTY_NOTICES.md + header file. Đã sửa các câu còn mâu thuẫn ở QUY_TAC (B2 tiêu đề, B7), KE_HOACH_BUILD (mục 2 công nghệ); HANDOFF đã đúng.
- update.py: lỗi cũ là chạy xong vẫn còn các `ma_nguon_justk_rs_V*.zip` của bản trước (ở thư mục xuất và thư mục dự án). Sửa: update.py xóa các zip phiên bản cũ ở cả hai nơi, chỉ giữ zip mới tạo (trước khi nén, để zip mới không chứa zip cũ). Quy tắc ghi ở QUY_TAC B6. Xóa mã cũ trong `src/` vẫn giữ như cũ.
- Bìa nhỏ: danh sách Thư viện có ô bìa 44 px mỗi hàng (hàng 56 px), thanh phát có bìa nhỏ bài đang phát. File: src/library/thumbs.rs (mới: 2 luồng nền, LRU, tối đa 6 yêu cầu chờ, nhớ file không có bìa), cover.rs (load theo cỡ), ui/library/lib_page.rs, ui/common/playbar.rs, app.rs, core/{config,defaults}.rs (`thumb_cap` = 64, trần số bìa trong RAM, B3.3). Thêm thư viện `lru` 0.16 (đã duyệt, MotlySCL dùng).
- Tra MotlySCL (B8.8): artwork/mod.rs (LRU 28 bìa, inflight, failed). Học cách làm, mã viết lại (nguồn bìa khác); chưa chép dòng nào.
- Kiểm thử: CHƯA biên dịch (không có cargo); đọc lại mã, kiểm cân bằng ngoặc, chạy thử update.py trên bản sao (có cả zip cũ giả: bị xóa đúng). v0.0.6 người dùng chưa báo kết quả biên dịch.
- Ảnh hưởng CPU / RAM: bìa nhỏ ~112x112 RGBA ≈ 50 KB mỗi cái, trần 64 cái ≈ 3 MB; giải mã ở 2 luồng nền; chỉ nạp hàng đang nhìn thấy. Cần đo: cuộn Thư viện 300+ bài (mục tiêu CPU < 8%), RAM sau khi cuộn hết thư viện.
- Việc tiếp: cây thư mục + album trong Thư viện, hàng đợi, Đang phát (lời, Tiếp theo).

## 2026-12-05 - v0.0.8: Thư viện nhạc có cây thư mục + lưới Album
- Việc: trang Thư viện (phím 3) dựng theo ảnh `trangthuviennhac (1).png`: nút chuyển Album | Bài hát (mặc định Album), đếm "N album · M bài", cây Thư mục bên trái ("Tất cả thư mục" + từng thư mục con cấp 1 dưới thư mục nhạc, kèm số bài, bấm để lọc), lưới Album ảo hóa (bìa nhỏ từ thumbs.rs, tên album, "Nghệ sĩ · N bài"), bấm album = xem các bài của album (nút "‹ Album" quay lại), ô tìm lọc cả lưới lẫn danh sách. File: src/ui/library/lib_page.rs (viết lại), app.rs (truyền thư mục nhạc), Cargo.toml (0.0.8).
- Quy ước: album gom theo (nghệ sĩ, album) vì danh sách đã sắp theo nghệ sĩ / album / tên; bài không có tag album vào "Không có album". Thư mục: chỉ cấp 1 (chưa lồng nhiều cấp, chưa thu gọn / mở); file nằm thẳng trong thư mục nhạc hiện là "(thư mục gốc)".
- Cố ý CHƯA làm: nút Phát / Trộn theo danh sách đang xem (Player hiện chỉ có một danh sách toàn bộ; làm đúng cần hàng đợi riêng, tránh nút làm sai), lọc "Theo nghệ sĩ / Mọi thập niên / Mọi chất lượng / Năm trên bìa / Cỡ bìa", cột chữ cái A-Z, Bài trùng, Làm mới, tim Thích, chuột phải, chọn nhiều.
- Tra MotlySCL (B8.8): chưa thấy lưới album tương đương dùng được (giao diện Motly khác); mã viết mới theo egui. Chưa chép dòng nào.
- Kiểm thử: CHƯA biên dịch (không có cargo); đã đọc lại mã, kiểm cân bằng ngoặc, rà mượn / trả biến (borrow) bằng mắt. Rủi ro lỗi biên dịch: `ScrollArea::id_salt`, `Ui::interact`, mượn `self` trong closure lồng nhau.
- Ảnh hưởng CPU / RAM: lưới và danh sách ảo hóa (chỉ dựng hàng nhìn thấy), bìa qua LRU 64 ảnh; lọc / gom album chạy lại khi đổi thư mục / tìm / số bài đổi (không mỗi khung). Cần đo: cuộn lưới Album 100+ album và danh sách 300+ bài (mục tiêu CPU < 8%), RAM.
- Việc tiếp: hàng đợi (Phát / Trộn theo danh sách), lọc / sắp xếp, chuột phải; hoặc Đang phát: lời, Tiếp theo.

## 2026-12-05 - v0.0.9: sửa lỗi bố cục Thư viện v0.0.8 (từ ảnh chụp của người dùng)
- Kết quả người dùng báo: v0.0.6, v0.0.7, v0.0.8 BIÊN DỊCH ĐƯỢC (người dùng build bằng `build.bat`, không dùng `chay.bat`), app chạy, hiện 164 album / 298 bài, bìa hiện đúng. Đính chính: các mục "chưa biên dịch" của v0.0.6-v0.0.8 nay đã biên dịch được (chưa kiểm hành vi từng nút).
- Lỗi 1: cây thư mục chỉ thấy dòng "Tất cả thư mục", các số đếm chồng ngang một hàng; lưới Album chỉ hiện đúng 1 hàng. Nguyên nhân: `allocate_ui` thừa hưởng bố cục NGANG của `horizontal_top` nên các hàng xếp sang phải. Sửa: dùng `allocate_ui_with_layout(..., Layout::top_down(Align::Min), ...)` cho cả cột cây và cột nội dung. Bài học: trong `horizontal*`, vùng con xếp dọc phải đặt bố cục top_down rõ ràng.
- Lỗi 2: cùng một album (vd "Nội Dung Nhạy Cảm") bị tách thành nhiều ô vì gom theo (nghệ sĩ, album) mà mỗi bài có nghệ sĩ khác nhau. Sửa: gom theo TÊN album; nghệ sĩ hiển thị = nghệ sĩ chính (đoạn đầu trước dấu phẩy) xuất hiện nhiều nhất; sắp lưới theo nghệ sĩ rồi tên album. Hệ quả: hai album khác nghệ sĩ trùng tên chung chung (vd "Single") sẽ gộp; nếu gặp nhiều sẽ đổi khóa gom. File: src/ui/library/lib_page.rs, Cargo.toml (0.0.9).
- Nhận xét từ ảnh, CHƯA sửa (chờ người dùng quyết): thanh trượt dùng tay nắm vuông của egui mặc định, khác bản cũ (thanh mảnh); nút Trộn hiện giống dấu X khi tắt; chưa có Phát / Trộn. 
- Kiểm thử: người dùng sẽ build và xem lại; mình chưa biên dịch bản này (không có cargo). Ảnh hưởng CPU / RAM: không đổi so với v0.0.8.

## 2026-12-05 - v0.0.10: hàng đợi (Player phát theo danh sách đang xem) + nút Phát / Trộn ở Thư viện
- Việc: làm bước kế tiếp trong HANDOFF mục 2.2. Trước đây Player chỉ có MỘT danh sách (toàn bộ thư viện) nên bấm bài trong album / thư mục / kết quả tìm vẫn phát tiếp theo cả thư viện. Nay Player có hàng đợi (`queue` = chỉ số bài của danh sách đang xem, rỗng = cả thư viện; `qpos` = vị trí bài hiện tại). Bài kế / Bài trước / hết bài tự chuyển / Trộn / Lặp tất cả đều chạy trong hàng đợi. Bấm một bài = lấy danh sách đang lọc làm hàng đợi rồi phát bài đó.
- Nút Phát (phát danh sách đang xem từ đầu) và Trộn (bật Trộn rồi bắt đầu từ bài ngẫu nhiên) ở hàng đầu trang Thư viện, theo danh sách đang xem (lưới Album = mọi bài đang lọc; trang một album = bài của album). Nút mờ khi danh sách trống.
- File: src/player.rs (queue, qpos, qn/qat, play_in, play_list, sửa next_index / prev / toggle / play_raw; xóa hàng đợi khi clear_tracks / finish_scan / set_tracks vì chỉ số đổi), src/ui/library/lib_page.rs (2 nút, gọi play_in / play_list), Cargo.toml (0.0.10), DAC_TA_TOOLTIP_ICON.md (tooltip 2 nút mới).
- Quy ước: nếu bài đang phát nằm ngoài hàng đợi (vd. quét lại) thì hàng đợi về rỗng = phát cả thư viện. Quét xong (finish_scan) xóa hàng đợi vì sắp xếp lại làm chỉ số cũ sai. Hàng đợi chưa hiển thị cho người dùng (chưa có danh sách "Tiếp theo", chưa có "thêm vào hàng chờ" ở chuột phải).
- Kiểm thử: CHƯA biên dịch (không có cargo trong môi trường của Claude); đã đọc lại mã, kiểm cân bằng ngoặc, rà mượn / trả biến bằng mắt. Rủi ro lỗi biên dịch thấp: mượn rời `self.filtered` / `self.query` trong closure `horizontal`, `play_list` gọi `self.rand()` rồi `self.queue[k]`. Người dùng build và thử tay (xem HANDOFF).
- Ảnh hưởng CPU / RAM: không đổi hiệu năng vẽ. Mỗi lần bấm bài / Phát / Trộn sao chép một `Vec<usize>` (300 bài ≈ 2,4 KB), chỉ khi bấm. Hàng đợi giữ một Vec chỉ số (không giữ bài). Không cần đo thêm ngoài mục đã ghi ở các bản trước.
- Việc tiếp: lọc / sắp xếp, chuột phải (thêm vào hàng chờ), Đang phát: Tiếp theo (3 bài), lời; các chỗ HANDOFF mục 3.

## 2026-12-05 - v0.0.11: sửa panic khi phát một số file nhạc
- Lỗi người dùng báo: `rodio-0.20.1 decoder/symphonia.rs:45: internal error: entered unreachable code: Seek errors should not occur during initialization` khi phát nhạc; luồng âm thanh chết nên không phát được nữa.
- Nguyên nhân: rodio 0.20 `Decoder::new` panic với một số file (lỗi tua lúc khởi tạo). Nguyên nhân sâu theo từng file: Chưa xác minh (chưa biết file nào). QUY_TAC B8.5 đã yêu cầu `catch_unwind` nhưng engine.rs trước đó chưa có.
- Sửa: src/audio/engine.rs bọc `Decoder::new` bằng `catch_unwind`; nếu panic thì thử lại một lần bằng cách đọc cả file vào RAM (`Cursor`, tối đa 300 MB); vẫn lỗi thì báo "File nhạc này làm bộ giải mã bị lỗi, đã bỏ qua" ở thanh lỗi, luồng âm thanh vẫn sống. Hàm phụ `start()` tạo Sink. Cargo.toml (0.0.11).
- Kiểm thử: CHƯA biên dịch (không có cargo); kiểm cân bằng ngoặc, đọc lại mã. Chưa biết bản thử lại bằng RAM có cứu được file lỗi của người dùng không.
- Ảnh hưởng CPU / RAM: bình thường không đổi; chỉ khi file gây panic mới đọc cả file vào RAM (giải phóng khi hết bài).
- Việc tiếp: nếu còn báo lỗi, cần tên / định dạng file gây lỗi (nhãn FLAC / MP3 / M4A trong Thư viện) để xử lý riêng (vd. dùng symphonia trực tiếp).

## 2026-12-05 - v0.0.12: "Tiếp theo" ở trang Đang phát + chuột phải ở Thư viện (thêm vào hàng chờ)
- Việc: bước kế tiếp trong HANDOFF (2.2, 2.3). Dựng theo ảnh `trangphat (4).png`: danh sách "SẮP PHÁT · NGẪU NHIÊN" (hoặc "SẮP PHÁT" khi tắt Trộn), mỗi hàng bìa nhỏ + tên + nghệ sĩ + thời lượng, bấm = phát ngay bài đó.
- Đính chính (A6.1.4): HANDOFF cũ ghi "Tiếp theo (3 bài)"; ảnh app cũ và DAC_TA_TOOLTIP_ICON đều là 5 bài, làm 5 bài.
- Player (src/player.rs): thêm `pending` (các bài sắp phát chọn trước khi Trộn bật) để danh sách "Tiếp theo" và nút Bài kế luôn khớp (trước đó Trộn bốc ngẫu nhiên lúc bấm nên không hiện trước được). Hàm mới: `upcoming(n)`, `fill_pending`, `materialize`, `queue_next(i)` (phát ngay sau bài đang phát), `queue_add(i)` (thêm cuối). Khi Trộn bật, "phát tiếp theo" đưa bài lên đầu `pending`, "thêm vào hàng chờ" nối vào cuối `pending`. `pending` bị xóa khi đổi danh sách / quét / nạp lại.
- Trang Đang phát (src/ui/now/now_page.rs): thêm danh sách Tiếp theo dưới cột thông tin (tối đa 5 bài, bìa nhỏ dùng chung `Thumbs`); `ui()` nay nhận `&mut Player` và `&mut Thumbs`; app.rs đổi lời gọi.
- Thư viện (src/ui/library/lib_page.rs): chuột phải một bài trong danh sách có menu "Phát tiếp theo", "Thêm vào hàng chờ", "Hiện trong thư mục" (đều có tooltip). Chuột phải ở lưới Album chưa làm.
- Cố ý CHƯA làm: các tab Lời bài hát / Xem phổ / Sửa lời (ảnh cũ có hàng tab; tạm chỉ có khối Tiếp theo, không dựng tab trống), tim Thích, nút + (danh sách phát), chuột phải xóa file, chọn nhiều.
- Kiểm thử: CHƯA biên dịch (không có cargo); kiểm cân bằng ngoặc, đọc lại mượn / trả biến. Rủi ro biên dịch: `Response::context_menu` + `ui.close()` (egui 0.33), `p.upcoming()` cần `&mut Player` trước khi mượn `cur_track()`.
- Ảnh hưởng CPU / RAM: thêm tối đa 5 hàng vẽ và 5 bìa nhỏ qua LRU (thuộc trần 64 cái); `fill_pending` chỉ chạy khi `pending` thiếu bài. Chưa đo.
- Việc tiếp: lọc / sắp xếp ở Thư viện, lời bài hát (và hàng tab), tim Thích, Thêm danh sách phát.

## 2026-12-05 - v0.0.13: Thư viện: ô sắp xếp, cột chữ cái A-Z, chuột phải album
- Việc: bước kế tiếp trong HANDOFF (2.2), dựng theo ảnh `trangthuviennhac (1).png` (hàng lọc + cột A-Z bên phải lưới Album).
- Ô sắp xếp (hộp chọn) đầu cột nội dung: lưới Album = "Theo nghệ sĩ" (mặc định) / "Theo tên album"; danh sách bài và trang một album = "Mặc định (nghệ sĩ)" / "Theo tên bài" / "Theo thời lượng". Thứ tự này cũng là thứ tự của nút Phát / Trộn / hàng đợi (vì phát theo danh sách đang xem).
- Cột A-Z bên phải lưới Album: chữ nào không có mục thì mờ; bấm chữ = cuộn tới album đầu tiên của chữ đó (chữ tính theo khóa đang sắp: nghệ sĩ hoặc tên album, bỏ dấu tiếng Việt, Đ = D, còn lại vào '#'). Tooltip dựng sẵn một lần (B3.4).
- Chuột phải ô album: "Phát album", "Trộn album" (có tooltip).
- File: src/ui/library/lib_page.rs (~330 dòng, dưới ngưỡng B5), Cargo.toml (0.0.13), DAC_TA_TOOLTIP_ICON.md.
- Cố ý CHƯA làm (ảnh cũ có): "Mọi thập niên" (cần đọc tag năm trong scan.rs + đổi cache), "Mọi chất lượng" (cần phân biệt lossless; đuôi .m4a có thể là ALAC hoặc AAC, Chưa xác minh cách nhận), nút "Năm trên bìa", "Cỡ bìa" (bìa nhỏ chỉ ~112 px, phóng to sẽ mờ), "Bài trùng", sắp xếp bằng nhấn tiêu đề cột.
- Kiểm thử: CHƯA biên dịch (không có cargo); kiểm cân bằng ngoặc, rà mượn / trả biến. Rủi ro biên dịch: `ScrollArea::vertical_scroll_offset`, `ComboBox::show_ui`, `Response::context_menu` (egui 0.33).
- Ảnh hưởng CPU / RAM: cột A-Z vẽ 27 ô nhỏ mỗi khung khi ở lưới Album (không cấp phát chuỗi); sắp xếp chạy lại chỉ khi đổi lựa chọn / bộ lọc, không mỗi khung. Chưa đo.
- Việc tiếp: thập niên / chất lượng (cần dữ liệu tag), tim Thích, lời bài hát (+ hàng tab trang Đang phát).

## 2026-12-05 - v0.0.14: cỡ cửa sổ 1866x983, nút Thích (tim), bộ lọc "Đã thích"
- Việc 1: người dùng báo cửa sổ app cũ là 1866x983. Đặt cỡ mặc định `WIN_W` / `WIN_H` ở core/defaults.rs, runner.rs dùng `PhysicalSize` (hiểu là pixel; nếu máy dùng thang tỉ lệ Windows >100% và cửa sổ ra quá to / nhỏ thì đổi sang `LogicalSize`, Chưa xác minh). Cỡ tối thiểu giữ 900x560. Chưa nhớ cỡ / vị trí cửa sổ giữa các lần mở.
- Việc 2: Thích. File mới src/library/favs.rs (tập đường dẫn bài đã Thích, `favorites.json` cạnh cấu hình, ghi luồng nền, nạp lúc mở app); paths.rs thêm `favorites_file`; Player giữ `favs`. Tim vẽ bằng nét (icon.rs: `draw_heart`, `heart_button`, màu `LIKE`): tô hồng khi đã Thích, chỉ viền khi chưa. Có ở thanh phát (cạnh âm lượng), trang Đang phát (cạnh Hiện trong thư mục) và từng hàng danh sách bài ở Thư viện (tim bấm được, bấm không làm phát bài).
- Việc 3: Thư viện có nút "Đã thích" cạnh ô sắp xếp (lọc chỉ bài đã Thích, áp cho cả lưới Album lẫn danh sách; cập nhật ngay khi bỏ / thêm Thích). Phát / Trộn theo danh sách đã lọc.
- Sửa kèm: ô sắp xếp + Đã thích đặt trong một hàng ngang.
- File: src/core/{defaults,paths}.rs, src/platform/runner.rs, src/library/{favs,mod}.rs, src/player.rs, src/ui/common/{icon,playbar}.rs, src/ui/now/now_page.rs, src/ui/library/lib_page.rs (~345 dòng, gần ngưỡng tách B5), Cargo.toml (0.0.14).
- Cố ý CHƯA làm: trang riêng "Đã thích" (bản cũ có; hiện dùng bộ lọc trong Thư viện), Thêm vào danh sách phát (nút +), đồng bộ Thích khi đổi tên / di chuyển file (khóa là đường dẫn).
- Kiểm thử: CHƯA biên dịch (không có cargo); kiểm cân bằng ngoặc, rà mượn / trả biến. Rủi ro: `ui.interact` chồng lên hàng bấm được (tim phải nhận click trước hàng), `PhysicalSize` trong `with_inner_size`.
- Ảnh hưởng CPU / RAM: mỗi hàng nhìn thấy thêm 1 tra cứu HashSet + vẽ tim (outline tạo Vec 28 điểm; tối đa ~15 hàng / khung); ghi file Thích chỉ khi bấm, ở luồng nền. Cần đo cuộn Thư viện 300+ bài sau thay đổi này (mục tiêu CPU < 8%).
- Việc tiếp: lọc thập niên / chất lượng, lời bài hát, danh sách phát (nút +, trang), Đợt 2.

## 2026-12-05 - v0.0.15: Thư viện: lọc Thập niên và Chất lượng
- Việc: bước 2 trong HANDOFF (Đợt 1 còn lại). Ảnh cũ `trangthuviennhac (1).png` có hai ô lọc "Mọi thập niên", "Mọi chất lượng".
- scan.rs: `Track` thêm `year` (đọc tag Date / ReleaseDate / OriginalDate, lấy 4 số đầu, hợp lệ 1900-2100, 0 = không rõ) và `lossless` (nhận theo codec FLAC / ALAC của symphonia, nên .m4a ALAC nhận đúng, .m4a AAC là lossy; WAV / FLAC dự phòng theo đuôi). cache.rs: `CACHE_VER` 1 -> 2 => lần mở đầu sau khi cập nhật sẽ tự quét lại một lần.
- lib_page.rs (~367 dòng): hai hộp chọn cạnh ô sắp xếp. Thập niên dựng từ năm có trong thư viện (mới -> cũ, nhãn "2020s"); bài không có tag năm bị ẩn khi chọn một thập niên. Chất lượng: Mọi / Lossless / Lossy. Áp cho cả lưới Album, danh sách, Phát / Trộn. Thập niên đang chọn không còn sau khi quét lại thì tự về "Mọi thập niên".
- File: src/library/{scan,cache}.rs, src/ui/library/lib_page.rs, Cargo.toml (0.0.15), DAC_TA_TOOLTIP_ICON.md, BAN_DO_APP.md.
- Cố ý CHƯA làm: Năm trên bìa, Cỡ bìa, Bài trùng, trang Đã thích riêng, lời bài hát, Thêm vào danh sách phát.
- Kiểm thử: CHƯA biên dịch (không có cargo); kiểm cân bằng ngoặc, rà mượn / trả biến. Rủi ro biên dịch: `CODEC_TYPE_ALAC` / `CODEC_TYPE_FLAC` (symphonia 0.5.5, `codecs::`), `StandardTagKey::OriginalDate`, `selected_text(&str)` mượn `self.decades`. Cần kiểm: file không có tag năm, .m4a ALAC có hiện Lossless.
- Ảnh hưởng CPU / RAM: thêm 8 byte / bài trong RAM và cache; lọc chỉ chạy khi đổi lựa chọn (không mỗi khung); danh sách thập niên dựng một lần khi đổi dữ liệu. Chưa đo.
- Việc tiếp: lời bài hát (+ hàng tab trang Đang phát), Thêm danh sách phát, Đợt 2.

## 2026-12-05 - v0.0.16: Thư viện: Bài trùng, Năm trên bìa, Cỡ bìa; Đang phát: tab Lời bài hát (.lrc)
- Việc: gom thêm việc theo yêu cầu người dùng ("gom thêm việc"); là các mục 2 và 3 của HANDOFF.
- Bài trùng (lib_page.rs): nút lọc bài cùng tên bài + cùng nghệ sĩ (không phân biệt hoa thường); bảng đánh dấu tính một lần khi đổi dữ liệu (`rebuild_folders`); khi bật và đang sắp "Mặc định" thì xếp theo tên để bài trùng nằm cạnh nhau.
- Năm trên bìa: nút bật / tắt, vẽ viên năm (năm nhỏ nhất có tag trong album) ở góc bìa; chuỗi năm dựng sẵn khi lọc (B3.4). Chỉ ở lưới Album.
- Cỡ bìa: hộp Bìa nhỏ / vừa / lớn (112 / 144 / 184 px). Bìa nhỏ chỉ lưu ~112 px nên "lớn" hơi mờ (đã ghi trong tooltip). Chưa lưu giữa các lần mở app (chỉ trong phiên).
- Hàng lọc đổi sang `horizontal_wrapped` vì đã nhiều nút.
- Lời bài hát: file mới src/library/lyrics.rs (đọc `<tên bài>.lrc` cùng thư mục; hỗ trợ nhiều mốc một dòng, bỏ thẻ [ti:..], BOM, lời thường không mốc; có test đơn vị). now_page.rs thêm hàng tab "Lời bài hát | Tiếp theo": dòng hiện tại to + màu nhấn, tự cuộn giữa khi đổi dòng (chỉ khi đổi dòng), bấm dòng để tua (`Player::seek`); không có .lrc thì hiện hướng dẫn. Đổi bài: có lời thì mở tab Lời, không có thì tab Tiếp theo. Rời trang thì bỏ lời khỏi RAM.
- File: src/library/{lyrics,mod}.rs, src/ui/now/now_page.rs (139 dòng), src/ui/library/lib_page.rs (392 dòng, gần ngưỡng tách B5), Cargo.toml (0.0.16), DAC_TA_TOOLTIP_ICON.md, BAN_DO_APP.md, CAU_TRUC_HE_THONG.md.
- Cố ý CHƯA làm: lời nhúng trong tag, Karaoke toàn màn hình, Sửa lời, Xem phổ, Thêm danh sách phát, trang Đã thích riêng.
- Kiểm thử: CHƯA biên dịch (không có cargo); kiểm cân bằng ngoặc, rà mượn / trả biến (lib_page `rebuild_folders` dùng HashMap khóa `&(String,String)`; now_page đọc `p.pos` khi đang mượn `cur_track`, tua gom vào `seek_to` rồi gọi sau). Test `lyrics::tests::parse_lrc` chưa chạy.
- Ảnh hưởng CPU / RAM: lời nạp một lần mỗi bài (file nhỏ, đọc đồng bộ ở luồng giao diện), không vẽ liên tục thêm; `partition_point` mỗi khung khi mở tab Lời (O(log n)); danh sách lời không ảo hóa (vài chục dòng). Bảng trùng 1 byte / bài. Chưa đo; cần đo Đang phát tab Lời khi phát nhạc (mục tiêu < 2%).
- Việc tiếp: Thêm danh sách phát (+ trang), trang Đã thích, Xem phổ / Sửa lời, Đợt 2.

## 2026-12-05 - v0.0.17: sửa bìa mờ / chớp, lỗi giải mã, lời nhúng trong tag (người dùng báo sau khi thử v0.0.16, kèm 2 ảnh)
- Bìa lớn nhòe: nguyên nhân là bìa nhỏ chỉ lưu 112 px. Đổi `THUMB_PX` 112 -> 200 (thumbs.rs). Tooltip Cỡ bìa bỏ câu "hơi mờ".
- Bìa nhỏ chớp: nguyên nhân (suy luận từ mã, Chưa xác minh trên máy): Bìa nhỏ hiện ~66 ô cùng lúc > trần LRU 64 => LRU xóa ảnh đang hiện, nạp lại liên tục => chớp; thêm `MAX_INFLIGHT` 6 làm ảnh hiện trễ từng đợt. Sửa: trần tối thiểu `MIN_CAP` 160 trong `Thumbs::new` (áp cả khi file cấu hình cũ đã lưu thumb_cap 64), `defaults::THUMB_CAP` 160, `MAX_INFLIGHT` 16, `WORKERS` 3; ô chưa có bìa chỉ tô nền phẳng (bỏ dấu "?").
- Lỗi "làm bộ giải mã bị lỗi": đây là panic của bộ giải mã rodio (đã gặp ở v0.0.10). Bản v0.0.11 chỉ thử lại bằng RAM nên vẫn panic. Sửa: file mới src/audio/symsrc.rs, nguồn âm tự viết dùng symphonia trực tiếp (giải mã gói, tua bằng `FormatReader::seek`); engine.rs thử rodio trước, nếu lỗi / panic thì chuyển sang symsrc; thông báo lỗi nay ghi đuôi file (.mp3...). Bỏ nhánh đọc cả file vào RAM.
- Lời nhúng trong tag: lyrics.rs đọc tag Lyrics (ID3 USLT, Vorbis LYRICS, MP4 ©lyr; thêm nhận khóa chứa "lyric") trước, rồi mới .lrc cùng tên; now_page.rs nạp lời ở luồng nền (tag có thể kèm bìa lớn), kết quả về qua kênh. Lời nhúng dạng SYLT (ID3 có mốc riêng) symphonia không đọc: Chưa xác minh app cũ lưu dạng nào.
- File: src/audio/{engine,symsrc,mod}.rs, src/library/{thumbs,lyrics}.rs, src/core/defaults.rs, src/ui/library/lib_page.rs, src/ui/now/now_page.rs, Cargo.toml (0.0.17), DAC_TA_TOOLTIP_ICON.md, BAN_DO_APP.md, CAU_TRUC_HE_THONG.md.
- Kiểm thử: CHƯA biên dịch (không có cargo); kiểm cân bằng ngoặc. Rủi ro biên dịch: `rodio::source::SeekError::NotSupported { underlying_source }`, `Source::try_seek` (rodio 0.20), `SampleBuffer::capacity`, `AudioBufferRef::capacity`, `Time::from(f64)`.
- Ảnh hưởng CPU / RAM: RAM bìa nhỏ tối đa 160 x 160 KB ~ 26 MB (trước 64 x 50 KB ~ 3 MB); đổi lại hết nhòe / chớp. symsrc chỉ chạy khi rodio lỗi (đã cấp phát lại bộ đệm mẫu theo gói). Cần đo: RAM sau khi cuộn hết Thư viện, CPU cuộn lưới với Bìa nhỏ.
- Việc tiếp: nếu còn file báo lỗi, người dùng gửi đuôi file + dòng lỗi mới; Thêm danh sách phát, trang Đã thích, tách lib_page.rs.

## 2026-12-05 - v0.0.18: Danh sách phát; tách lib_page.rs (người dùng xác nhận v0.0.17 ok)
- Tách file (B5): lib_page.rs 392 -> 317 dòng; phần vẽ (cột A-Z, cây thư mục, lưới Album, danh sách bài) chuyển sang src/ui/library/lib_views.rs, khai báo `#[path = "lib_views.rs"] mod views;` trong lib_page.rs để là module con (đọc được trường riêng). Hành vi cũ giữ nguyên.
- Danh sách phát: file mới src/library/playlists.rs (tên + đường dẫn bài, `playlists.json` cạnh cấu hình, ghi luồng nền); `Player.lists`, `Player::list_indices(k)` (đổi đường dẫn -> chỉ số, bỏ bài không còn trong thư viện). Khóa là đường dẫn (đổi tên / di chuyển file thì mất khỏi danh sách, giống Thích).
- Thư viện: thêm tab thứ ba "Danh sách phát" (ẩn cây thư mục và hàng lọc ở tab này vì không áp dụng). Trang các danh sách: "+ Danh sách mới" (tên "Danh sách N", vào chế độ đổi tên ngay), mỗi hàng Phát / Trộn / Đổi tên (TextEdit tại chỗ, Enter hoặc Lưu) / Xóa (bấm hai lần: "Xóa thật"; không xóa file nhạc); bấm hàng để mở danh sách = danh sách bài dùng lại bộ vẽ danh sách bài (tim, tiếp theo, ô tìm, Phát / Trộn). Chuột phải bài (mọi tab): "Thêm vào danh sách phát" (menu con liệt kê + "Danh sách mới"); trong một danh sách có thêm "Bỏ khỏi danh sách phát".
- Đang phát: nút "+ Danh sách phát" cạnh tim (thêm bài đang phát). Chưa có nút ở thanh phát (đặc tả có; dành chỗ sau).
- File: src/library/{playlists,mod}.rs, src/core/paths.rs, src/player.rs, src/ui/library/{lib_page,lib_views}.rs, src/ui/now/now_page.rs, Cargo.toml (0.0.18), DAC_TA_TOOLTIP_ICON.md, BAN_DO_APP.md, CAU_TRUC_HE_THONG.md.
- Cố ý CHƯA làm: sắp xếp lại thứ tự bài trong danh sách (kéo thả), đổi bìa danh sách, trang Đã thích riêng, nút + ở thanh phát, chọn nhiều bài, Esc để hủy đổi tên (có nút Hủy).
- Kiểm thử: CHƯA biên dịch (không có cargo); kiểm cân bằng ngoặc, rà mượn / trả biến. Rủi ro biên dịch: closure `btn` mượn `x` trong `lists_view`; `ui.menu_button` + `ui.close()` trong menu chuột phải (egui 0.33); `use super::*` trong module con lib_views; `RowActs` / `PlAct` riêng tư dùng ở module con.
- Ảnh hưởng CPU / RAM: `list_indices` dựng HashMap đường dẫn O(số bài) chỉ khi đổi danh sách / lọc lại (không mỗi khung); chữ "N bài" dựng sẵn khi danh sách đổi (B3.4); trang danh sách ảo hóa theo hàng. Chưa đo.
- Việc tiếp: trang Đã thích riêng, nút + ở thanh phát, Đợt 2 (Trung tâm âm thanh: thiết bị, EQ, ReplayGain, Crossfade, Gapless; Mini-Player, khay, phím media, Tìm nhanh Ctrl+K).

## 2026-12-05 - v0.0.19: nút + Danh sách phát ở thanh phát
- Việc: làm mục "nút + ở thanh phát" trong HANDOFF (phiên mới, người dùng chưa gửi kết quả build v0.0.18 nên chỉ làm một việc nhỏ để không chồng thêm rủi ro biên dịch).
- src/ui/common/playbar.rs: thêm `ui.menu_button("+")` cạnh tim (liệt kê danh sách + "+ Danh sách mới"), cùng cách làm với now_page.rs; thêm xử lý sau vòng vẽ (`pl_add`) gọi `Player.lists.new_list/add`. Cargo.toml 0.0.19. Tooltip: thêm dòng vào DAC_TA_TOOLTIP_ICON.md; sửa dòng tương ứng trong BAN_DO_APP.md.
- Cố ý CHƯA làm: trang Đã thích riêng, kéo thả thứ tự, lưu Cỡ bìa, Đợt 2.
- Kiểm thử: CHƯA biên dịch (không có cargo); kiểm cân bằng ngoặc. Rủi ro biên dịch: mượn `p.lists.items` trong closure menu khi `p` đang mượn `&mut` ở khối cha (đã gom kết quả vào `pl_add`, áp dụng sau); các rủi ro v0.0.18 còn nguyên.
- Ảnh hưởng CPU / RAM: không đáng kể (menu chỉ vẽ khi mở). Chưa đo.

## 2026-12-05 - v0.0.20: tab Đã thích, lưu Cỡ bìa / Năm trên bìa, Esc hủy đổi tên
- Việc: gom 3 việc theo yêu cầu người dùng ("gom việc lại làm"), lấy từ mục 2 của HANDOFF.
- Tab "Đã thích" (Mode::Liked) cạnh Danh sách phát: như tab Bài hát nhưng luôn lọc bài đã Thích; tái dùng bộ vẽ danh sách, ô tìm, sắp xếp, Phát / Trộn. Nút lọc "Đã thích" trong hàng lọc vẫn còn (thừa ở tab này, vô hại).
- Cỡ bìa và Năm trên bìa lưu vào justk_rs.json (`cover_sz`, `show_year`; mặc định ở defaults.rs); app nạp khi mở và đồng bộ mỗi khung (ghi file chỉ khi giá trị đổi).
- Esc khi đang đổi tên danh sách phát = Hủy (lib_views.rs).
- File: src/ui/library/{lib_page,lib_views}.rs, src/core/{config,defaults}.rs, src/app.rs, Cargo.toml (0.0.20), DAC_TA_TOOLTIP_ICON.md, BAN_DO_APP.md.
- Kiểm thử: CHƯA biên dịch (không có cargo); kiểm cân bằng ngoặc. Rủi ro: `Mode` thêm biến thể (các `match` đầy đủ nếu có), trường `pub` trong struct riêng.
- Ảnh hưởng CPU / RAM: không đáng kể (so sánh cấu hình mỗi khung, vài byte). Chưa đo.
- Việc tiếp: Đợt 2 (Trung tâm âm thanh, Mini-Player, khay, phím media, Ctrl+K), kéo thả thứ tự danh sách.

## 2026-12-05 - v0.0.21: Tìm nhanh Ctrl+K, chọn thiết bị âm thanh (mở đầu Đợt 2)
- Việc: gom 2 việc Đợt 2 (người dùng yêu cầu "tiếp tục"; chưa có kết quả build v0.0.18-0.0.20).
- Tìm nhanh (quick.rs): Ctrl+K bật / tắt (bắt cả khi đang gõ chữ), lọc theo `Track.search`, tối đa 12, dựng lại chỉ khi chữ hoặc thư viện đổi (B3.4); bấm hoặc Enter phát và dùng kết quả làm hàng đợi; Esc đóng.
- Thiết bị âm thanh: engine.rs thêm `output_devices()` (cpal qua rodio), `open_stream(tên)` (không thấy thì dùng mặc định), `Cmd::Device`; thiết bị mới áp dụng từ bài phát kế tiếp (đóng luồng cũ ở lần Play sau, không cắt bài đang nghe). Cài đặt có ô chọn thiết bị, danh sách nạp khi mở Cài đặt, lưu `device` trong cấu hình, gửi cho engine lúc khởi động.
- File: src/ui/common/{quick,mod}.rs, src/input/keymap.rs, src/audio/engine.rs, src/player.rs, src/core/{config,defaults}.rs, src/app.rs, Cargo.toml (0.0.21), 3 file MD (tooltip, BAN_DO, CAU_TRUC).
- Cố ý CHƯA làm: EQ, ReplayGain, Crossfade, Gapless, Mini-Player, khay, phím media (cần thư viện / sửa nguồn âm), Ctrl + cuộn đổi thiết bị, Cài đặt > Phím tắt.
- Kiểm thử: CHƯA biên dịch (không có cargo); kiểm cân bằng ngoặc. Rủi ro biên dịch: `rodio::cpal` (re-export trong rodio 0.20), `OutputStream::try_from_device`, `DeviceTrait::name` (cpal 0.15), mượn `self.q` / `self.hits` trong closure Window, `Window::open(&mut keep)` biến không dùng (cảnh báo).
- Ảnh hưởng CPU / RAM: Tìm nhanh chỉ chạy khi mở; danh sách thiết bị chỉ nạp khi mở Cài đặt, xóa khi đóng. Chưa đo.
- Việc tiếp: Mini-Player, khay, phím media (souvlaki, tray-icon), EQ / ReplayGain / Crossfade / Gapless.

## 2026-12-05 - v0.0.22: Equalizer, ReplayGain, Phím tắt trong Cài đặt (Đợt 2, gom theo yêu cầu "gom thêm việc")
- Equalizer (dsp.rs): 10 băng 31 Hz - 16 kHz, biquad dạng peaking (RBJ, Q 1.2), +-12 dB, tiền khuếch đại +-12 dB; bọc ngoài cả nguồn rodio lẫn SymSource; bỏ qua băng 0 dB; chỉ kiểm tra thay đổi mỗi 2048 mẫu; khi tắt hoặc phẳng thì chạy thẳng không tính (CPU ~0). Áp dụng ngay khi kéo. Có 5 mẫu (Phẳng, Bass, Treble, Giọng hát, Rock; giá trị do Claude chọn, cần nghe thử).
- ReplayGain: đọc tag track gain khi bắt đầu bài (engine), hệ số = 10^(dB/20) giới hạn trong [-20, 0] dB (chỉ giảm, tránh méo); không có tag thì giữ nguyên. Áp dụng từ bài kế tiếp. Chưa hỗ trợ album gain, R128.
- Cài đặt: ô ReplayGain, mục Equalizer (thu gọn mặc định), mục Phím tắt (chỉ xem, khớp keymap.rs). Cấu hình lưu `eq_on`, `eq_gains`, `eq_pre`, `replaygain`; nạp gửi engine khi mở app.
- File: src/audio/{dsp,mod,engine}.rs, src/player.rs, src/core/{config,defaults}.rs, src/app.rs (~300 dòng thực, nhiều dòng dài; cân nhắc tách Cài đặt ra file riêng ở lượt sau theo B5), Cargo.toml (0.0.22), 4 file MD.
- Kiểm thử: CHƯA biên dịch (không có cargo); kiểm cân bằng ngoặc. Có 2 test đơn vị trong dsp.rs (EQ phẳng giữ nguyên mẫu, đọc dB) chưa chạy. Rủi ro biên dịch: `Source::try_seek` / `SeekError` (rodio 0.20), `StandardTagKey::ReplayGainTrackGain` (symphonia 0.5), `Slider::vertical` với i32, mảng `[i32; 10]` trong serde / Config. Cần nghe thử: EQ có rè / tiếng lách tách khi kéo, tua bài khi EQ bật.
- Ảnh hưởng CPU / RAM: EQ bật tốn ~10 phép nhân-cộng mỗi mẫu mỗi băng đang khác 0 (ước vài % CPU một lõi khi bật nhiều băng, Chưa đo); tắt = ~0. RAM thêm vài KB. Cần đo CPU khi phát với EQ bật.
- Việc tiếp: Crossfade, Gapless, Mini-Player, khay, phím media; tách Cài đặt khỏi app.rs.

## 2026-12-05 - v0.0.23: Gapless; tách Cài đặt khỏi app.rs (B5)
- Tách: toàn bộ cửa sổ Cài đặt chuyển nguyên văn sang src/ui/settings/settings_win.rs (`show(ctx, cfg, player, devs, open) -> scan_now`), thay `self.cfg` -> `cfg`...; app.rs còn ~127 dòng. Hành vi giữ nguyên.
- Gapless (mặc định TẮT, bật trong Cài đặt): khi bài còn <= 10 giây, Player gửi `Cmd::Preload(bài kế)`; engine nối nguồn đó vào cùng Sink (liền mạch, không dựng thiết bị lại); khi Sink còn 1 nguồn (bài đầu hết) engine gửi `Evt::Advanced`, Player cập nhật bài hiện tại (lịch sử, vị trí hàng đợi) mà không gửi lệnh phát. Engine refactor: `append_src` (rodio rồi symsrc dự phòng) dùng chung cho Play và Preload; bỏ hàm `start`.
- Giới hạn đã biết: ReplayGain dùng hệ số của bài đầu cho bài nối sẵn; đổi hàng chờ (Phát tiếp theo / Thêm vào hàng chờ) SAU lúc nối sẵn không áp dụng cho bài kế; Bài kế / chọn bài khác thì Play mới, hủy nối sẵn; Gapless chưa kèm Crossfade. Bài kế do Trộn lấy từ `pending` nên giữ đúng.
- File: src/audio/engine.rs, src/player.rs, src/core/{config,defaults}.rs, src/ui/settings/{mod,settings_win}.rs, src/ui/mod.rs, src/app.rs, Cargo.toml (0.0.23), 4 file MD.
- Kiểm thử: CHƯA biên dịch (không có cargo); kiểm cân bằng ngoặc. Rủi ro biên dịch: `Sink::len()`, `Sink::try_seek` với hai nguồn, `symsrc::open(path: &Path)` (trước gọi bằng &PathBuf), mượn `devs` / `cfg` trong closure Cài đặt sau khi tách, import không dùng (cảnh báo). Cần nghe thử: có còn khoảng lặng giữa hai bài, `Evt::Pos` sau Advanced có về 0, tua trong lúc đã nối sẵn.
- Ảnh hưởng CPU / RAM: nối sẵn giữ thêm một bộ giải mã + bộ đệm (vài MB) trong ~10 giây cuối mỗi bài; không thêm vòng lặp. Chưa đo.
- Việc tiếp: Crossfade, Mini-Player, khay, phím media.

## 2026-12-05 - v0.0.24: Crossfade; chuyển lên / xuống trong danh sách phát
- Crossfade (Cài đặt, thanh trượt 0-12 giây, mặc định 0 = tắt): khi bài còn <= số giây đã chọn, Player gửi `Cmd::Cross(bài kế, giây còn lại)`; engine mở Sink thứ hai (âm lượng 0), cập nhật âm lượng hai Sink mỗi ~40 ms (bài cũ giảm, bài mới tăng, tính cả hệ số ReplayGain), xong thì bỏ Sink cũ và gửi `Evt::Advanced` (Player cập nhật bài hiện tại như Gapless). Tạm dừng thì đồng hồ chồng bài dừng, tạm dừng / tiếp tục áp dụng cho cả hai Sink. Tua / chọn bài khác / Dừng hủy chồng bài. Bài ngắn hơn 2 lần số giây chồng thì không chồng. Bật Crossfade thì không dùng nối sẵn Gapless. Báo vị trí 4 lần / giây kể cả khi đang chồng (vòng lặp engine chạy 25 lần / giây chỉ trong lúc chồng).
- Danh sách phát: chuột phải bài trong danh sách đang xem > Chuyển lên / Chuyển xuống (hoán đổi với bài kề trong danh sách, lưu ngay). Chưa làm kéo thả; thứ tự chỉ nhìn đúng khi sắp xếp "Mặc định". Nếu bài kề trong danh sách là bài không còn trong thư viện thì có thể phải bấm hai lần.
- File: src/audio/engine.rs, src/player.rs, src/library/playlists.rs, src/ui/library/{lib_views,lib_page}.rs, src/ui/settings/settings_win.rs, src/core/{config,defaults}.rs, src/app.rs, Cargo.toml + Cargo.lock (0.0.24), 5 file MD.
- Kiểm thử: CHƯA biên dịch (không có cargo); đã kiểm cân bằng ngoặc. Rủi ro biên dịch: mượn `stream` trong nhánh `Cmd::Cross`, `fade.as_mut()` cùng lúc dùng `sink`, `Sink::set_volume` trên Sink thứ hai, `PlAct::Move` trong `match` (đã thêm đủ nhánh). Cần nghe thử: có tiếng lách tách lúc đầu / cuối chồng không, bài kế vào đúng lúc, Tạm dừng giữa lúc chồng, tua gần cuối bài, Trộn / Lặp một bài với Crossfade.
- Ảnh hưởng CPU / RAM: thêm một bộ giải mã + Sink trong lúc chồng (vài giây mỗi bài); không chồng thì không đổi. Chưa đo (cần đo CPU khi phát và đúng lúc chồng).
- Việc tiếp: kéo thả thứ tự danh sách, Mini-Player, khay, phím media, Xem phổ, Sửa lời, Karaoke.

## 2026-12-05 - v0.0.24 (đính chính): zip mã nguồn quá nặng (~30 MB)
- Nguyên nhân: update.py nén cả `rustup-init.exe` (~12,5 MB, file cài Rust nằm trong thư mục dự án) và thư mục ảnh app cũ `.doc/hinh-anh-app-cu/` (~23 MB PNG). Mã nguồn thật (src/) chỉ ~0,3 MB.
- Sửa: update.py không đưa file `.exe` vào zip. Ảnh app cũ VẪN giữ trong zip vì phiên sau cần xem (QUY_TAC B4). Zip dự kiến còn ~20 MB; muốn nhẹ hơn nữa phải quyết định bỏ / nén ảnh (chờ người dùng).

## 2026-12-05 - v0.0.25: phím media (đợt 2)
- Làm: phím Phát / Tạm dừng, Bài kế, Bài trước và ô media Windows (souvlaki) điều khiển app; hiện tên bài + thời lượng ở ô media. Chép / chỉnh từ MotlySCL media_keys.rs (ghi ở THIRD_PARTY_NOTICES).
- Sửa kèm: khi cửa sổ thu nhỏ, trước đây không ai nhận sự kiện phát nhạc nên hết bài sẽ KHÔNG tự chuyển bài kế (Chưa xác minh trên máy, suy từ mã). Nay runner gọi `App::background()` (không vẽ) khi thu nhỏ.
- File: src/platform/{media,mod,runner}.rs, src/app.rs, src/ui/settings/settings_win.rs (dòng Phím tắt), Cargo.toml (0.0.25, souvlaki + windows-sys chỉ Windows), THIRD_PARTY_NOTICES.md, 5 file MD. Cố ý CHƯA làm: khay hệ thống (tray-icon), Mini-Player.
- Kiểm thử: CHƯA biên dịch (không có cargo); cân bằng ngoặc. Rủi ro: API souvlaki 0.8 (`PlatformConfig`, `attach`), `windows_sys::...::CoInitializeEx` (đối số), lấy `hwnd` từ `RawWindowHandle::Win32`, tải thư viện mới cần mạng khi build. Cần thử: bấm phím media khi mở / thu nhỏ; bài hết khi thu nhỏ có chuyển bài; ô media (Win+nút âm lượng) hiện đúng tên bài.
- Ảnh hưởng CPU / RAM: thêm 1 luồng ngủ chờ; thu nhỏ vẫn nhận sự kiện 4 lần / giây khi đang phát (không vẽ). Chưa đo (đo CPU khi thu nhỏ đang phát).
- Việc tiếp: khay hệ thống, Mini-Player, kéo thả danh sách, Xem phổ, Sửa lời, Karaoke.

## 2026-12-05 - v0.0.26: Mini-Player, khay hệ thống, Sửa lời, Karaoke, nhớ bài cuối (5 việc, theo yêu cầu "làm 4-5 việc một lúc")
- Mini-Player: nút (icon) ở thanh tab hoặc phím M; cửa sổ thu thành ~440x112, luôn trên cùng, kéo nền để di chuyển; ra thì trả lại cỡ cũ. Cỡ tính theo điểm egui nên nếu Cỡ giao diện khác 1,0 thì cỡ thật có thể lệch (Chưa xác minh).
- Khay hệ thống (tray-icon, chỉ Windows): menu Mở / Phát-Tạm dừng / Bài kế / Bài trước / Thoát; bấm trái ẩn / hiện. Cài đặt có "Đóng cửa sổ thì thu xuống khay" (mặc định tắt). Chép / chỉnh từ MotlySCL tray.rs.
- Sửa lời: nút ở tab Lời bài hát, cửa sổ sửa chữ, lưu `<tên bài>.lrc` cạnh file nhạc (không đụng file nhạc). ĐỔI thứ tự đọc lời: .lrc trước, lời nhúng trong tag sau (để bản người dùng sửa luôn thắng). Chữ rỗng + Lưu = xóa .lrc.
- Karaoke: chữ lớn toàn trang, dòng đang hát sáng, hai dòng trước / sau; chỉ khi lời có mốc thời gian; Esc thoát. Mức từng dòng; sáng từng chữ cần lời dạng LRC nâng cao (Chưa làm).
- Nhớ bài cuối: lưu đường dẫn bài gần nhất vào cấu hình; mở app chọn sẵn bài đó (chưa phát). Chưa nhớ vị trí giây.
- File: src/platform/{tray,media,mod,runner}.rs, src/app.rs, src/ui/mini/*, src/ui/now/now_page.rs, src/ui/common/{icon,tabbar}.rs, src/ui/settings/settings_win.rs, src/library/lyrics.rs, src/player.rs, src/input/keymap.rs, src/core/{config,defaults}.rs, Cargo.toml (0.0.26, tray-icon), THIRD_PARTY_NOTICES.md, 5 file MD.
- Kiểm thử: CHƯA biên dịch (không có cargo); cân bằng ngoặc; thêm assert cho to_text / parse trong test lyrics (chưa chạy). Rủi ro biên dịch: API tray-icon 0.21 (`MenuItem::new`, `MenuId ==`, `set_event_handler`), `egui::WindowLevel`, `ViewportCommand::InnerSize / MinInnerSize`, mượn trong cửa sổ Sửa lời, `winit Window::set_visible / focus_window`. Cần thử: bật Mini rồi Mở rộng (cỡ cũ có về đúng không), ẩn xuống khay rồi mở lại, hết bài khi ẩn có chuyển bài, Sửa lời rồi Lưu (có file .lrc), Karaoke.
- Ảnh hưởng CPU / RAM: ẩn khay / thu nhỏ không vẽ; chỉ xử lý sự kiện phát ~4 lần / giây. Mini-Player vẽ khi có sự kiện (thanh tua ~4 lần / giây). Chưa đo (đo CPU: Mini đang phát, ẩn khay đang phát).
- Việc tiếp: kéo thả danh sách, Xem phổ, Trang chủ, rồi chỉnh giao diện theo ảnh app cũ.

## 2026-12-05 - v0.0.27: sửa lỗi không tua được một số bài; phím ← →; nhớ vị trí giây
- Lỗi: một số bài (hay gặp MP3 không có bảng tua) bấm tua không nhảy. Nguyên nhân (suy từ mã, Chưa xác minh trên máy): engine gọi `Sink::try_seek` rồi BỎ QUA kết quả lỗi, thanh tua vẫn nhảy nhưng âm thanh không đổi.
- Sửa: `Cmd::Seek` kiểm kết quả; nếu tua trực tiếp lỗi thì mở lại bài ở Sink mới và bỏ qua `t` giây đầu (`append_from` + `skip_duration`), giữ âm lượng / tạm dừng, vị trí báo = `base` + `get_pos`. Tua dự phòng chậm hơn với bài dài (phải giải mã lướt qua đoạn đầu). Gapless đã nối sẵn bị bỏ khi phải tua dự phòng (bài kế vẫn phát bình thường qua Ended). Engine nay nhớ đường dẫn bài đang phát (`cur_path`, cập nhật khi Gapless / Crossfade chuyển bài).
- Thêm: `Player::seek` giới hạn trong bài (không tua quá cuối); tua khi bài đang "chọn sẵn" (chưa phát) chỉ nhớ vị trí rồi bấm Phát nghe từ đó.
- Thêm: phím ← / → lùi / tới 5 giây (`input/keymap.rs`, `App::update`; ghi trong Cài đặt > Phím tắt).
- Thêm: nhớ vị trí giây bài cuối (`Config.last_pos`; đang phát lưu tròn 10 giây, tạm dừng lưu đúng giây); mở app chọn sẵn bài + vị trí, bấm Phát nghe tiếp (bỏ qua nếu còn dưới 3 giây hết bài hoặc dưới 1 giây).
- File: src/audio/engine.rs, src/player.rs, src/app.rs, src/input/keymap.rs, src/core/config.rs, src/ui/settings/settings_win.rs, Cargo.toml (0.0.27), Cargo.lock, 5 file MD.
- Kiểm thử: CHƯA biên dịch (không có cargo); cân bằng ngoặc. Rủi ro biên dịch: `Source::skip_duration` trên `Decoder` rodio 0.20 và `SymSource`, `Duration::is_zero`, mượn `sink` / `stream` / `cur_path` trong nhánh `Cmd::Seek`.
- Ảnh hưởng CPU / RAM: không đổi khi phát bình thường; tua dự phòng giải mã lướt đoạn đầu (vài trăm ms tới vài giây, một lần mỗi lần tua lỗi). Ghi cấu hình thêm 1 lần / 10 giây khi phát. Chưa đo.
- Việc tiếp: thử tua; kéo thả danh sách, Xem phổ, Trang chủ; chỉnh giao diện theo ảnh app cũ (cần người dùng gửi ảnh).

## 2026-12-05 - v0.0.28: trang Đang phát dựng lại theo app cũ 3.3.12 (ảnh người dùng gửi)
- Làm: bố cục chia đôi. Trái: bìa bo góc có bóng, đường kẻ, nhãn kỹ thuật dạng viên (định dạng nền nhạt, "16 bit · 44.1 kHz", kbps, năm), 3 nút icon (Thích, Thêm danh sách phát, Hiện trong thư mục). Phải: tên bài cỡ lớn, nghệ sĩ, "album · năm", hàng tab có gạch chân (Lời bài hát, Tiếp theo, Sửa lời), lời chữ lớn, danh sách Tiếp theo có bìa lớn. Công cụ lời (tab Lời bài hát): − / + độ trễ 0,1 giây (Shift 0,5), Reset, Karaoke toàn màn hình; độ trễ riêng từng bài nhưng CHƯA lưu giữa các lần mở.
- Cố ý CHƯA làm (ảnh có, chờ lượt sau): tab Xem phổ (báo cáo Lossless, Cutoff, DR, Clipping, Entropy, Nền nhiễu...; cần phân tích âm thanh, mã cũ ở modules/lossless/lc_*.py và modules/music/spec_*.py), hộp Sửa lời đầy đủ (Tìm LRCLIB, Chuẩn hóa lời, Quy tắc, Xóa timestamp, Chế độ Timestamp, Chạy thử; hiện vẫn là hộp sửa chữ đơn giản), dòng RG, nhãn Cutoff / DR4 / thể loại, thanh trên cùng (ô Tìm nhanh giữa, đúng ảnh), nút ‹ › hai bên trang.
- File: src/ui/now/now_page.rs (viết lại), Cargo.toml (0.0.28), Cargo.lock, 5 file MD.
- Kiểm thử: CHƯA biên dịch; cân bằng ngoặc. Rủi ro biên dịch: `ui.scope_builder`, `Ui::interact`, `Area` / `Frame::popup`, `Label::truncate`, `layout_no_wrap` + `galley`, `Shape::line`. Cần xem: cỡ chữ / khoảng cách so với ảnh app cũ ở màn hình người dùng, chữ không bị cắt, bảng + chọn danh sách phát, nút Reset / Karaoke.
- Ảnh hưởng CPU / RAM: không thêm vòng lặp; vẽ theo yêu cầu như cũ. Chưa đo.
- Việc tiếp: chỉnh nếu lệch ảnh; Xem phổ; hộp Sửa lời; rồi trang Thư viện (cần ảnh).

## 2026-12-05 - v0.0.29: icon SVG giống app cũ, thanh trên cùng, thanh phát, font đậm
- Người dùng gửi ảnh v0.0.28 (build chạy được; trước đó chưa biên dịch) và chỉ ra khác app cũ: chữ không đậm, nhãn không tím nhạt, thiếu ô Tìm nhanh, thanh phát khác, icon khác.
- Làm: (1) `ui/common/svg.rs` đọc đường nét SVG (M L H V C S Q A Z, cả dạng tương đối) và vẽ bằng egui; icon dùng ĐÚNG đường nét của app cũ (web/index.html: prev, next, play, pause, shuffle, repeat, repeat1, vol, reload, search, plus, org, heart, mixer, reset, fullscreen), nét 1,7/24. (2) Font Segoe UI Đậm / Bán đậm (`theme::bold`, `theme::semi`; egui không tự làm đậm; thiếu file font thì dùng font thường). (3) Thanh trên cùng: logo + phiên bản, 6 chấm trong viên thuốc, ô Tìm nhanh giữa (bấm = Ctrl+K), Tải lại (quét lại thư mục nhạc), Cài đặt (icon mixer), Mini, thu nhỏ / phóng to / đóng. (4) Thanh phát: bìa 52 px + tên bài + nghệ sĩ - album (trái); Trộn / Trước / Phát / Kế / Lặp trên, thanh tua mảnh + thời gian hai đầu dưới (giữa); Thích, mixer (mở Cài đặt), âm lượng + thanh (phải); thanh trượt tự vẽ (nền xám, phần chạy đậm, chấm khi rê chuột) thay Slider của egui; tua gửi khi nhả chuột. Bỏ nút "+" khỏi thanh phát (có ở trang Đang phát, như app cũ). (5) Trang Đang phát: nhãn tím nhạt (nhãn đầu), chữ lời / tên bài đậm, icon SVG.
- File: src/ui/common/{svg,icon,theme,tabbar,playbar}.rs (svg.rs mới), src/ui/now/now_page.rs, src/app.rs (thanh trên 46 px, thanh dưới 74 px, Tải lại), Cargo.toml (0.0.29), Cargo.lock, 5 file MD.
- Còn khác app cũ (đã biết): nền kính mờ (đã chốt bỏ), font app cũ là Inter / Segoe UI Variable (dùng Segoe UI), dòng RG / Cutoff / DR / thể loại, tab Xem phổ, hộp Sửa lời đầy đủ, nút ‹ › hai bên trang, icon Mini / cửa sổ vẽ tay (chưa lấy SVG).
- Kiểm thử: CHƯA biên dịch; cân bằng ngoặc. Rủi ro biên dịch: `Painter::rect` 5 đối số, `Mesh` / `Shape::mesh`, `FontFamily::Name`, `Image` bo góc trong `ui.put`. Rủi ro hiển thị: bộ đọc SVG (cung tròn, cờ cung "018"), icon có đúng hình / cỡ không.
- Ảnh hưởng CPU / RAM: không thêm vòng lặp; chuyển SVG ra đa giác mỗi khung (vài chục điểm / icon, ~30 icon). Chưa đo (nếu CPU đứng yên > 0% thì cache hình dạng icon).
- Việc tiếp: người dùng so ảnh; Xem phổ; hộp Sửa lời; trang Thư viện (cần ảnh).

## 2026-12-05 - v0.0.30: lời mờ dần + cuộn mượt, bấm ca sĩ / album / năm, Trung tâm âm thanh, menu chuột phải mixer
- Người dùng yêu cầu (trang Đang phát phải giống app cũ): (1) độ mờ dòng lời theo khoảng cách + chuyển dòng mượt; (2) bấm ca sĩ, album; (3) popup chuột phải icon Trung tâm âm thanh; (4) bảng Trung tâm âm thanh khi bấm icon.
- Đã đọc mã app cũ: web/css/core/app.css (`.ll` opacity .15 / n2 .2 / n1 .32 / a 1, transition .5s; `#lyr-track` transform .65s; mask mép trên 8%), web/js/lyrics/lyr_panel.js (neo 11,5% -> 38% sau 3 dòng, khóa cuối bài ở 92%), web/js/library/lib_panel.js (`.meta-link` ca sĩ / album / năm), web/js/music/audio_quick.js (menu chuột phải), web/js/music/audio_center.js + ảnh người dùng gửi.
- Làm: (1) `ui/now/lyric_view.rs` vẽ lời tự bố cục: neo, mờ theo khoảng cách (animate 0,5 giây), cuộn ease-out 0,65 giây, mặt nạ mờ mép; dòng đầu bài chưa tới giờ hát nằm ở 11,5% như cũ. (2) Ca sĩ (tách nhiều ca sĩ như app cũ), album, năm là chữ bấm được (gạch chân khi rê); nhãn năm bên bìa cũng bấm được; Thư viện nhận `open_meta` (album -> trang album; ca sĩ / năm -> Bài hát có chip lọc + nút ‹ Bài hát). (3) Chuột phải nút mixer thanh phát: menu Thiết bị phát / Chế độ đầu ra / Hiệu ứng / ReplayGain, chọn xong đóng. (4) Bấm trái nút mixer: bảng Trung tâm âm thanh 4 thẻ như ảnh app cũ; thiết bị, EQ 10 băng + preset + Flat, Crossfade bật / tắt + thời lượng, Gapless, ReplayGain chuyển từ Cài đặt sang đây (Cài đặt chỉ còn giao diện, thư mục nhạc, khay, phím tắt).
- Cố ý khác app cũ (thiếu phần lõi, không tạo công tắc giả theo A5): chế độ đầu ra Exclusive / Bit-Perfect (hiện mờ, ghi "chưa hỗ trợ"), Crossfeed, ReplayGain Album / Auto / mức mục tiêu / pre-amp / chống vỡ tiếng, hồ sơ riêng từng thiết bị, Ctrl + cuộn đổi thiết bị, thể loại bấm được, Xem phổ, hộp Sửa lời đầy đủ, nút ‹ ›.
- File: src/ui/now/{lyric_view,now_page,mod}.rs, src/ui/audio/* (mới), src/ui/library/lib_page.rs, src/ui/common/playbar.rs, src/ui/settings/settings_win.rs, src/ui/mod.rs, src/app.rs, src/core/{config,defaults}.rs, Cargo.toml + Cargo.lock (0.0.30), 5 file MD.
- Kiểm thử: CHƯA biên dịch (Claude không có cargo / rustc, không tải được Rust); đã kiểm cân bằng ngoặc 9 file. Rủi ro biên dịch: `Painter::layout` + `Color32::PLACEHOLDER`, `Mesh` / `Shape::mesh`, `Response::context_menu` gọi sau khi vẽ thanh phát, `ui.close()`, `ctx.screen_rect()` (có thể báo deprecated), `Galley::text()`, mượn rời `self.lv` / `self.lyr` trong closure. Rủi ro hiển thị: cỡ chữ lời (32 px tối đa, dòng cao 2,2 lần cỡ chữ, ước từ ảnh), màu mặt nạ mờ dùng màu nền panel.
- Ảnh hưởng CPU / RAM: lời gọi vẽ lại liên tục chỉ trong 0,65 giây mỗi lần đổi dòng (khi đứng yên 0); galley lời dựng một lần mỗi bài / đổi cỡ (cache), vẽ chỉ dòng nhìn thấy. Menu chuột phải quét thiết bị một lần mỗi lần mở. Chưa đo (đo CPU: phát bài có lời, đứng yên ở trang Đang phát).
- Việc tiếp: người dùng build + so ảnh; Xem phổ; hộp Sửa lời đầy đủ; trang Thư viện.

## 2026-12-05 - v0.0.31: sửa bảng Trung tâm âm thanh bị tối
- Người dùng gửi ảnh v0.0.30 (build chạy được): bảng bị phủ lớp tối lên trên. Nguyên nhân (suy từ ảnh, Chưa xác minh): lớp nền tối và bảng cùng tầng Foreground, lớp nền (bấm được) nhảy lên trên bảng. Sửa: lớp nền tối xuống tầng Middle, bảng giữ Foreground. Thanh EQ không còn bị khóa khi tắt Equalizer (như app cũ).
- Log panic rodio `symphonia.rs:45 Seek errors should not occur` : do `Decoder::new` đã bọc `catch_unwind` (engine.rs `append_from`) nên bài vẫn phát bằng giải mã dự phòng; chỉ là dòng thông báo ở cửa sổ lệnh. Chưa ẩn thông báo.
- File: src/ui/audio/audio_center.rs, Cargo.toml / Cargo.lock (0.0.31), HANDOFF.md, TIEN_DO_FIX.md. Chưa biên dịch. Ảnh hưởng CPU / RAM: không đổi.


## 2026-12-05 - v0.0.32: thanh EQ dễ thấy, bỏ đường kẻ, vị trí cửa sổ, khung thanh phát, so tỉ lệ UI
- Người dùng gửi ảnh app cũ 3.3.12 và app Rust 0.0.31 (cùng cửa sổ 1866×983). Yêu cầu: (1) thanh EQ khó thấy; (2) bỏ đường kẻ dưới thanh tab và trên thanh phát; (3) vị trí cửa sổ lúc mở giống app cũ (app cũ có nút "Lưu kích thước & vị trí cửa sổ", đã lưu 1866×983 tại (33, 20)); (4) khung thanh phát chưa giống app cũ; (5) so tỉ lệ UI cũ / mới.
- Làm: (1) `eq_slider` tự vẽ trong audio_center.rs: rãnh dày 6 px, vạch +12 / 0 / -12, phần đã chỉnh tô đậm từ mức 0, núm tròn bán kính 9 có viền, cao 150 px, bấm đúp về 0. (2) `show_separator_line(false)` cho thanh trên và thanh dưới (app.rs); đường kẻ dưới hàng tab lời bài hát giữ nguyên (app cũ cũng có). (3) Mặc định mở ở (33, 20) cỡ 1866×983 (defaults.rs WIN_X / WIN_Y); thêm mục "Cửa sổ" trong Cài đặt: Lưu kích thước & vị trí cửa sổ / Bỏ lưu / dòng "Đã lưu: W×H tại (x, y)"; Config thêm win_saved, win_x, win_y, win_w, win_h; runner.rs đọc khi tạo cửa sổ, `WinReq::SaveGeom / ClearGeom` ghi vị trí (không lưu khi đang phóng to / thu nhỏ). (4) Khung theo số đo ảnh app cũ (ở cỡ giao diện 1.0): thanh trên 47 px, lề trái / phải trang 7 px, trang sát thanh trên, thanh phát cao 84 px; trong thanh phát: bìa cách mép cửa sổ 38 px, tên bài cách bìa 18 px, 5 nút cách nhau ~74 px, thanh tua dưới nút 25 px, nhóm Thích / mixer / âm lượng cách nhau 52 px, mép phải 22 px. (5) Tiêu đề bài ở trang Đang phát tăng 52 -> 60 (chữ hoa cao 42 px như app cũ).
- Số đo tỉ lệ (từ ảnh, pixel): app cũ: thanh trên 47, lề 7 / 8, thanh phát 84, bìa 404, chữ hoa tiêu đề 42, ca sĩ 18, tab 13, lời 21, thanh âm lượng 143, thanh tua 394, bìa nhỏ ở thanh phát 52. Ảnh app Rust 0.0.31: thanh trên 50, lề 13, thanh phát 80, bìa 396, tiêu đề 37, ca sĩ 19, tab 14, lời 24, thanh âm lượng 157, bìa nhỏ 58 - mọi số chênh khoảng 1,08-1,1 lần so với giá trị trong mã (46 / 12 / 74 / 144 / 52) => Cỡ giao diện trong máy người dùng gần chắc đang là 1.1 (Chưa xác minh, cần người dùng nhìn Cài đặt). Ở 1.0 các số khớp app cũ (bìa 404, ca sĩ 18, tab 13, lời 21, thanh âm lượng 144, bìa nhỏ 52), trừ tiêu đề (đã sửa) và các số chrome (đã sửa).
- Cố ý khác app cũ: cửa sổ vuông góc (không bo góc, vì không dùng cửa sổ trong suốt, B4); màu nền trang xám sáng hơn nền cửa sổ (app cũ trang tối hơn nền, do Mica) - chưa đổi, chờ người dùng quyết định.
- File: src/core/{defaults,config}.rs, src/app.rs, src/platform/runner.rs, src/ui/settings/settings_win.rs, src/ui/audio/audio_center.rs, src/ui/common/playbar.rs, src/ui/now/now_page.rs, Cargo.toml + Cargo.lock (0.0.32), 5 file MD. Chưa biên dịch (Claude không có cargo); đã kiểm cân bằng ngoặc. Rủi ro biên dịch: `TopBottomPanel::show_separator_line` (egui 0.33), `Margin { left, right, top, bottom }` kiểu i8, `Response::mark_changed`, `Window::outer_position` / `is_maximized`.
- Ảnh hưởng CPU / RAM: không đổi (không thêm vòng vẽ; thanh EQ chỉ vẽ khi bảng Trung tâm âm thanh mở). Chưa đo.
- Việc tiếp: người dùng build và gửi ảnh so lại; Xem phổ; hộp Sửa lời đầy đủ; trang Thư viện.

## 2026-12-05 - v0.0.33: thanh phát (khung bo góc, bấm ca sĩ / album, thanh tua có màu) + tab Xem phổ + khung thông số
- Yêu cầu người dùng (kèm 6 ảnh Xem phổ / Phổ đồ / Phân bổ bit / Đường cong phổ / chip RG): làm trang phát giống app cũ: (1) thanh phát có khung ngoài bo góc; (2) bấm được album, từng ca sĩ; (3) thanh tua có màu + hiệu ứng đổi màu phần đã nghe; (4) tab Xem phổ gồm Phổ đồ, Đường cong phổ, Phân bổ bit; (5) đủ khung thông số như app cũ; (6) chế độ tùy chỉnh giao diện (chỉ trang Đang phát) - CHƯA làm lượt này (xem HANDOFF).
- Làm: (1) app.rs: thanh phát cao 91 = 84 + lề dưới 7, lề trái / phải 7; playbar.rs vẽ khung bo góc 14 px (nền = màu trang, pha 12% màu bìa khi bật màu thanh tua); vị trí trong thanh phát trừ 7 px lề. (2) playbar.rs: dòng ca sĩ / album / năm tách từng đoạn bấm được (rê chuột: sáng + gạch chân + trỏ tay + tooltip), bấm = mở Thư viện đã lọc (cùng đường `meta_go` với trang Đang phát); `split_artists` chuyển sang library/artists.rs dùng chung. (3) thumbs.rs tính màu chủ đạo của bìa 1 lần khi bìa về (lấy mẫu thưa, pha trắng 45%); playbar.rs tô phần đã nghe bằng màu đó (chuyển sắc đậm dần về cuối thanh) và đổi màu mượt 0,6 giây khi sang bài khác (`animate_value_with_time`, chỉ vẽ lại trong lúc đổi màu); Cài đặt có ô "Thanh tua theo màu bìa bài hát" (cfg.seek_color, mặc định bật, defaults::SEEK_COLOR). (4) audio/analyze.rs MỚI: giải mã cả bài bằng symphonia ở luồng nền, FFT tự viết, tính Phổ đồ (FFT 2048), Đường cong phổ (FFT 8192, trung bình công suất, cổng -66 dB), Cutoff, Suy hao HF, Entropy phổ, Nền nhiễu, DR (khối 3 giây), Clipping, Phân bổ bit, Bit thật, giả stereo, kết luận Lossless / Nghi vấn / Giả / Lossy: PORT RÚT GỌN từ modules/lossless/lc_core.py + lc_spec.py (công thức giữ nguyên). ui/now/spec_view.rs MỚI: banner kết luận, 10 ô thông số (Định dạng, Dung lượng, Thời lượng, Cutoff, Suy hao HF, Entropy phổ, Dải động DR, Clipping, Nền nhiễu, Nguồn dữ liệu), 3 dòng chi tiết, 3 biểu đồ + nút Phân tích lại; now_page.rs: thêm tab Xem phổ (giữa Tiếp theo và Sửa lời), tự soi bài đang phát khi đang ở trang (mỗi lúc một bài), giữ 4 kết quả gần nhất. (5) chip trang Đang phát thêm "Cutoff x kHz" và "DRn" (sau khi soi xong) + dòng "RG: -8.90 dB | Peak: 1.000000" đọc từ tag.
- File: src/audio/{analyze(MỚI),mod}.rs, src/library/{artists(MỚI),mod,thumbs}.rs, src/ui/now/{spec_view(MỚI),mod,now_page}.rs, src/ui/common/playbar.rs, src/ui/settings/settings_win.rs, src/core/{defaults,config}.rs, src/app.rs, Cargo.toml + Cargo.lock (0.0.33), 6 file MD.
- Khác app cũ (cố ý / chưa làm): nguồn dữ liệu ghi "Symphonia" (app cũ ghi FFmpeg); CHƯA port nhận diện upsample thô và "không nhất quán giữa các đoạn"; bài dài quá ngân sách (480 s × 48 kHz) chỉ phân tích phần đầu (app cũ lấy 8 đoạn rải đều); bảng màu phổ đồ chỉnh theo ảnh người dùng gửi (xanh), không phải bảng cam-đỏ của app cũ; chưa có nút lưu ảnh biểu đồ; "Suy hao HF" / "Cutoff" dùng đúng công thức lc_core nhưng chưa so số với app cũ trên cùng file (Chưa xác minh).
- Ảnh hưởng CPU / RAM: soi phổ chạy 1 luồng nền, mỗi bài một lần (vài giây CPU 1 nhân khi mới sang bài ở trang Đang phát; RAM tạm = số mẫu mono 4 byte × độ dài, ví dụ bài 4 phút 44.1 kHz ≈ 42 MB, trả lại sau khi xong); giữ thêm 4 báo cáo (~3 MB phổ đồ mỗi bài) và 1 texture phổ đồ khi ở trang. Thanh tua đổi màu chỉ vẽ lại 0,6 giây khi sang bài. Chưa đo bằng Task Manager.
- Chưa biên dịch (Claude không có cargo); đã kiểm cân bằng ngoặc. Rủi ro biên dịch: `Shape::dashed_line`, `Painter::rect_stroke` (4 tham số, `StrokeKind`), `Button::corner_radius`, `Mesh::colored_vertex`, `Shape::mesh`, `Frame` `Margin` i8, `symphonia` `SampleBuffer<f32>`, `ProbeResult.metadata` move một phần.
- Việc tiếp: người dùng build và gửi lỗi / ảnh so; chế độ Tùy chỉnh giao diện trang Đang phát; hộp Sửa lời đầy đủ; nút ‹ › hai bên; dòng RG / Cutoff / DR / thể loại bấm được.

## 2026-12-05 - v0.0.34: viền kéo giãn cửa sổ
- Người dùng báo: rê vào mép cửa sổ không có nút kéo giãn (cửa sổ không khung `with_decorations(false)` nên không có viền hệ thống).
- Làm: src/platform/runner.rs: theo dõi vị trí chuột; rê vào mép 6 px (4 cạnh + 4 góc) đổi con trỏ kéo giãn, bấm trái gọi `drag_resize_window`; không áp dụng khi đang phóng to. Cỡ tối thiểu vẫn 900×560.
- Chưa biên dịch; rủi ro: `Window::drag_resize_window`, `ResizeDirection`, `CursorIcon::NwResize...` (winit 0.30). Ảnh hưởng CPU / RAM: không đổi (chỉ xử lý sự kiện chuột).
- Việc tiếp: như HANDOFF (Tùy chỉnh giao diện trang Đang phát...).


## 2026-12-05 - v0.0.35: khe thanh phát, bỏ vệt bóng bìa, Tùy chỉnh giao diện trang Đang phát, bảng màu app cũ
- Yêu cầu người dùng (kèm 4 ảnh so app cũ 3.3.12 và Rust 0.0.33): (1) app cũ có khe giữa thanh phát và khung trang phía trên; (2) bỏ các vệt quanh ảnh bìa; (3) chưa có chế độ tinh chỉnh giao diện như app cũ (chỉ cần trang phát); (4) phối màu app cũ đẹp hơn.
- Làm: (1) app.rs: lề dưới khung trang 0 -> 8 px khi có thanh phát (app cũ `--gap` 8). (2) now_page.rs: xóa 4 lớp bóng quanh bìa. (3) MỚI src/ui/now/free_layout.rs port ui_free.js: kéo thả, đổi cỡ (chấm góc / lăn chuột / + -), Ctrl + bấm chọn nhiều, vạch căn chỉnh hút 6 px, lưới 8 / 16, hoàn tác / làm lại (50 bước), đặt lại khối / tất cả, kéo đổi rộng-cao khung lời; Shift + ` bật / tắt; lưu trong cfg.now_ui (core/config.rs `NowUi`). Khối: bìa, vạch ngăn, cụm thông số + RG, 3 nút, 4 tab, 4 nút lời, khung lời. now_page.rs đổi vị trí tính bằng `xf` / `xf_frame` (vị trí tự nhiên vẫn tính nối tiếp như cũ, chỉ cộng dời + cỡ khi vẽ). app.rs: phím mũi tên tua nhạc tạm tắt khi đang chỉnh; ` một mình = Cài đặt, Shift + ` = chỉnh. Cài đặt có mục "Trang Đang phát" (Tùy chỉnh giao diện, Đặt lại bố cục). (4) theme.rs: Xám trong theo số đo ảnh app cũ (nền cửa sổ 212,214,219; khung trang 197,198,204 tối hơn nền; chữ 19,22,29); chip định dạng lossless (FLAC...) xanh bạc hà 167,243,208 như app cũ; nền + khung trang ngả theo màu bìa bài đang phát, đổi mượt 0,7 giây (Cài đặt: "Nền ngả theo màu bìa bài hát", cfg.cover_tint, mặc định bật).
- File: src/ui/now/{free_layout(MỚI),mod,now_page}.rs, src/core/{config,defaults}.rs, src/app.rs, src/input/keymap.rs, src/ui/common/theme.rs, src/ui/settings/settings_win.rs, Cargo.toml + Cargo.lock (0.0.35), 6 file MD.
- Kiểm thử: Chưa biên dịch (Claude không có cargo / mạng); `rustfmt --check` qua cú pháp 7 file đã sửa; rà tay kiểu dữ liệu và mượn biến. Rủi ro biên dịch: `InputState::smooth_scroll_delta`, `Key::Plus / Equals`, `CursorIcon::ResizeNwSe`, `Sense::drag()`, mượn đồng thời field trong `Free::overlay`.
- Khác app cũ / chưa làm: chỉ trang Đang phát (thanh phát và trang khác chưa có chỉnh); chưa có nút ‹ › hai bên; bố cục chung một bộ (app cũ có 2 bộ: khung hẹp / phóng to); màu số đo là từ ảnh người dùng gửi (nền tối / bìa màu chưa đối chiếu).
- Ảnh hưởng CPU / RAM: chế độ chỉnh chỉ vẽ khi bật (không có vòng vẽ liên tục); nền theo bìa dùng `animate_value_with_time` nên chỉ vẽ thêm ~0,7 giây khi đổi bài. Chưa đo.
- Việc tiếp: người dùng build, gửi lỗi / ảnh so; hộp Sửa lời đầy đủ; nút ‹ › hai bên; trang Thư viện.


## 2026-12-05 - v0.0.36: Crossfeed, ẩn biểu đồ phổ, tooltip + dấu "…" cho ô thông số, bo góc cửa sổ
- Yêu cầu người dùng (9 ý, chia nhiều lượt): (1) Trung tâm âm thanh thiếu Crossfeed; (2) nút Phổ đồ / Đường cong phổ / Phân bổ bit mặc định ẩn, bấm mới hiện; (3) thiếu hover / tooltip ở các thông số; (4) cạnh cửa sổ app cũ bo góc; (5) chỉ cần một bộ bố cục (không làm hai bộ); (6) khung không đủ chỗ thì hiện "..." thay vì cắt ngang; (7) khung thông số bị chìm với nền; (8) rà font / màu từ tên bài tới lời so app cũ; (9) chế độ Tùy chỉnh còn thiếu nhiều. Lượt này làm 1, 2, 3, 4, 6, 7 (một phần). Chưa làm: 8, 9 (xem HANDOFF). Ý 5: chốt một bộ bố cục, không cần làm bộ thứ hai.
- Làm: (1) src/audio/dsp.rs: Crossfeed trong EqSource (nhạc stereo, trộn 12% kênh bên kia qua lọc thông thấp 700 Hz, chừa 1,5 dB headroom - đúng công thức app cũ sp_dsp.py); engine.rs lệnh `Cmd::Feed`; player.rs `set_crossfeed`; core/config.rs trường `crossfeed`; app.rs áp khi mở app; ui/audio/{actions,audio_center}.rs ô "Bật Crossfeed" + ghi chú ở ô Xử lý của Đường tín hiệu. EQ tắt thì preamp và các băng cũng không tác dụng (sửa nhỏ để Crossfeed chạy riêng). (2) spec_view.rs + now_page.rs: biến `chart` có giá trị 3 = ẩn (mặc định); bấm nút để hiện, bấm lại để ẩn; phổ đồ chỉ nạp texture khi đang xem. (3) spec_view.rs: tooltip cho 10 ô thông số và 3 dòng chi tiết (chữ lấy từ app cũ lc.js); now_page.rs: tooltip cho mọi ô dưới bìa (định dạng, bit / kHz, kbps, Cutoff, DR, thể loại, RG). (4) platform/shell.rs `round_corners` (DWM, Windows 11), gọi ở runner.rs; Cargo.toml thêm feature windows-sys `Win32_Graphics_Dwm`, `Win32_Graphics_Gdi`. (6) MỚI ui/common/text.rs `ellipsize`: chữ dài cắt bằng "…" và tooltip hiện đủ chữ (ô thông số, 3 dòng chi tiết, ô dưới bìa). (7) nền ô thông số dưới bìa đậm hơn (trắng 80/255 ở nền sáng, 30/255 ở nền tối).
- File: src/audio/{dsp,engine}.rs, src/player.rs, src/core/config.rs, src/app.rs, src/ui/audio/{actions,audio_center}.rs, src/ui/now/{spec_view,now_page}.rs, src/ui/common/{text(MỚI),mod}.rs, src/platform/{shell,runner}.rs, Cargo.toml (0.0.36), 6 file MD.
- Kiểm thử: Chưa biên dịch (Claude không có cargo / mạng); đã đếm cân ngoặc 6 file; thêm test `crossfeed_keeps_length` (chạy bằng cargo test trên máy người dùng, chưa chạy). Rủi ro biên dịch: `DwmSetWindowAttribute` (kiểu HWND của windows-sys 0.59, dùng `hwnd as _`), `Painter::text` trả Rect, `Sense::hover` trong `ui.interact`.
- Chưa xác minh: DWM bo góc chỉ có tác dụng trên Windows 11; Windows 10 vẫn vuông. Crossfeed chưa nghe thử bằng tai.
- Ảnh hưởng CPU / RAM: Crossfeed chỉ chạy khi bật (thêm vài phép nhân mỗi mẫu); phổ đồ không nạp texture khi biểu đồ ẩn nên bớt RAM. Chưa đo.
- Việc tiếp: ý 8 (so font, màu từng vùng với app cũ) và ý 9 (Tùy chỉnh còn thiếu: thanh phát, các vùng khác, cỡ chữ vùng như ảnh 3).

## 2026-12-06 - v0.0.37: sửa ô thông số bị cắt "M...", màu tên bài
- Việc: (1) Ô thông số dưới bìa (M4A, 20xx...) bị cắt thành "M...", "20..." dù còn chỗ: do bề ngang chữ ở cỡ thu phóng `gs` không tỉ lệ đúng với bề ngang đo ở cỡ gốc, nên `ellipsize` cắt oan. Nay chỉ cắt khi chữ thật sự dài hơn ô (có dung sai 4 px). (2) Tên bài đang vẽ xám (79,79,79) thay vì màu chữ chính (19,22,29): đặt rõ `.color(pal.text)`. (3) So font / màu với app cũ (justkapp 3.3.12): tên bài, nghệ sĩ, album, lời đã khớp cỡ / độ mờ (lời xa mờ 0,32 / 0,2 / 0,15 như app cũ); chỉ riêng tên bài lệch màu, đã sửa.
- File: src/ui/now/now_page.rs, Cargo.toml + Cargo.lock (0.0.37), 3 file MD.
- Kiểm thử: Chưa biên dịch (Claude không có cargo); chỉ sửa 2 dòng, dùng API đã có trong file. Cần người dùng chạy chay.bat.
- Chưa làm: Tùy chỉnh còn thiếu (Chỉnh khung, Chỉnh độ rộng cột, thanh phát, Cỡ chữ vùng) - đụng cấu hình toàn app, cần biên dịch được mới làm an toàn; làm lượt sau theo lệnh người dùng.
- Ảnh hưởng CPU / RAM: không đổi (đo thêm 1 lần bề ngang chữ mỗi ô khi vẽ lại).

## 2026-12-06 - v0.0.38: trang Đang phát gần giống app cũ hơn (số đo từ 2 ảnh chụp)
- Việc (so ảnh app cũ 3.3.12 với app Rust): (1) thêm chip Thể loại (Pop...) sau năm: Track thêm `genre` đọc từ tag, tooltip "Thể loại nhạc"; bài đã quét trước 0.0.38 cần quét lại thư viện mới có thể loại. (2) Chip nền nhạt hơn như app cũ (trắng 40/255). (3) Dòng RG: nhãn "RG:" đậm, giá trị nhạt (168,172,180). (4) Nghệ sĩ màu chữ x 0,86 (app cũ rgba(18,21,28,.86)). (5) Màu chữ phụ (album, tab chưa chọn) = (85,94,111) như app cũ. (6) Ô Tìm nhanh nền trắng (242,243,246) như app cũ, trước đó xám. (7) Cửa sổ Sửa lời: thêm nút X, phím Esc, bấm lại tab Sửa lời để tắt (trước không tắt được).
- File: src/ui/now/now_page.rs, src/ui/common/{theme,tabbar}.rs, src/library/scan.rs, Cargo.toml + Cargo.lock (0.0.38), 4 file MD.
- Kiểm thử: Chưa biên dịch (không có cargo). Rủi ro: `Window::open(&mut bool)` cùng mượn `self.edit`; `Genre` trong StandardTagKey của symphonia.
- Chưa làm / khác app cũ: (a) font: app cũ dùng Segoe UI Variable, egui không đổi độ đậm của font biến thiên nên vẫn dùng Segoe UI tĩnh (đậm thường dày hơn chút). (b) "24 bit" của file ALAC: symphonia không trả bit; app cũ dùng công cụ khác. Bitrate cũng tính khác (2304 so với 1767). (c) Icon thanh phát: đường vẽ giống hệt app cũ, cỡ lệch vài px (shuffle / repeat to hơn ~4 px), chưa chỉnh vì cần thử bằng mắt. (d) Nền khung trang pha màu bìa nhẹ hơn / thanh phát sáng hơn ở app cũ. (e) Tùy chỉnh còn thiếu (Chỉnh khung, Cỡ chữ vùng, thanh phát) như mục v0.0.37.
- Ảnh hưởng CPU / RAM: không đổi.

## 2026-12-06 - v0.0.39: Chặng 1 "Tùy chỉnh" - Chỉnh khung (ảnh bìa, cụm thông số)
- Việc: người dùng giao "đem code cũ sang Rust, giống 100% trang Đang phát", chia nhiều chặng vì lượt trước hết token. Kế hoạch chặng ghi ở HANDOFF mục 2. Chặng 1 (4 việc): (1) khung ảnh bìa lớn đổi được độ rộng (mã f.art, bìa vuông nên cao theo; mọi khối bên dưới dời theo như cột flex của app cũ, port từ FR của ui_free.js); (2) cụm thông số dưới bìa đổi được độ rộng (f.spec, chip tự xuống hàng theo độ rộng mới); (3) nút "Chỉnh khung: Bật / Tắt" trên thanh Tùy chỉnh, tay kéo ngang ở mép phải, bấm đúp về mặc định; (4) "Đặt lại khối này" / Delete / "Đặt lại tất cả" cũng xóa f.art, f.spec.
- File: src/ui/now/free_layout.rs (`frames`, `frame_of`, bước 1b), src/ui/now/now_page.rs (`side`, `row_w`), Cargo.toml + Cargo.lock (0.0.39), 5 file MD.
- Kiểm thử: Chưa biên dịch (Claude không có cargo); đã đếm cân ngoặc, đối chiếu với bản 0.0.38. Rủi ro biên dịch: `Rect::shrink2`, `CursorIcon::ResizeHorizontal`, `tip(resp.clone(), &String)` (cùng kiểu đã dùng ở bước 4).
- Chưa làm: khung Thanh phát (f.bar), Chỉnh độ rộng cột, Cỡ chữ vùng, đối chiếu pixel (xem HANDOFF).
- Ảnh hưởng CPU / RAM: không đổi (tay kéo chỉ vẽ trong chế độ Tùy chỉnh).

## 2026-12-06 - v0.0.40: Chặng 2 "Tùy chỉnh" - độ rộng cột và độ cao Thanh phát
- Việc: (1) ranh giới hai cột trang Đang phát đổi được (mã f.col, mặc định cột trái = 50% bề ngang; cột phải theo sau); (2) khung Thanh phát đổi độ cao (f.bar, 70-180 px, mặc định 91; app.rs đọc cấu hình); (3) hai tay kéo mới nằm trong chế độ "Chỉnh khung" (ranh giới cột: giữa trang; Thanh phát: mép dưới trang, ngay trên thanh); bấm đúp về mặc định; (4) tooltip nút Chỉnh khung cập nhật.
- File: src/ui/now/free_layout.rs (`split_x`, bước 1c), src/ui/now/now_page.rs (`left_w`, `rx0`), src/app.rs (`exact_height`), Cargo.toml + Cargo.lock (0.0.40), 5 file MD.
- Kiểm thử: Chưa biên dịch (không có cargo); cân ngoặc đã kiểm. Rủi ro: `CursorIcon::ResizeVertical`.
- Chưa làm (dời sang chặng sau): kéo dời / đổi cỡ từng nút Thanh phát (b.*) - Thanh phát nằm ngoài trang Đang phát nên cần khung chỉnh riêng; kéo mép khung lời hai bên (lyr_resize).
- Ảnh hưởng CPU / RAM: không đổi.

## 2026-12-06 - v0.0.41: Chặng 3 "Tùy chỉnh" - Cỡ chữ vùng (Thanh phát, Đang phát)
- Việc: (1) hệ số cỡ chữ vùng dùng chung ở ui/common/theme.rs (`set_fs`, `fz`, `plain`; `bold` / `semi` nhân theo); app.rs đặt hệ số trước khi vẽ Thanh phát và trang Đang phát rồi trả về 100% nên vùng khác không đổi; (2) mọi `FontId::proportional` của now_page.rs, spec_view.rs, playbar.rs đổi sang `plain` (cùng nhãn "SẮP PHÁT"); (3) cấu hình mới `fs_bar`, `fs_now` (70-150 %, mặc định 100, khai báo ở defaults.rs `FS_ZONE`); (4) Cài đặt > hai thanh trượt "Thanh phát" / "Đang phát" + nút Mặc định, có tooltip. Lời bài hát giữ cỡ riêng (như app cũ).
- File: src/ui/common/{theme,playbar}.rs, src/ui/now/{now_page,spec_view}.rs, src/core/{config,defaults}.rs, src/app.rs, src/ui/settings/settings_win.rs, Cargo.toml + Cargo.lock (0.0.41), 5 file MD.
- Kiểm thử: Chưa biên dịch (không có cargo). Rủi ro: `Slider` với kiểu u16 + `step_by`.
- Chưa làm: vùng Thư viện / Nghệ sĩ (lib_views.rs, lib_page.rs còn cỡ chữ cố định), thanh trượt đặt trong thanh Tùy chỉnh như app cũ (hiện nằm ở Cài đặt).
- Ảnh hưởng CPU / RAM: không đổi.

## 2026-12-06 - v0.0.42: Chặng 4a - cửa sổ Sửa lời giống app cũ (từ 10 ảnh chụp app cũ 3.3.12)
- Việc: người dùng gửi 10 ảnh app cũ (Lời, Tiếp theo, Xem phổ 3 biểu đồ, Sửa lời, tìm LRCLIB, Quy tắc & Từ thay đổi, Chế độ Timestamp). So với app Rust: các trang Lời / Tiếp theo / Xem phổ đã có; khác nhiều nhất là cửa sổ Sửa lời (trước chỉ là ô chữ + Lưu / Hủy). Làm (4 việc): (1) cửa sổ mới `Lời bài hát (.lrc) — <tên bài>` có Chuẩn hóa lời, Quy tắc & Từ thay đổi, Xóa timestamp; (2) dải phát thử Lùi 5s / Phát-Tạm dừng / Tiến 5s / Chạy thử (phát từ mốc của dòng con trỏ) + giờ `mm:ss.xx / tổng` + thanh tua; (3) logic Chuẩn hóa lời chép từ app cũ (modules/lyrics/lyrics_core.py: apply_rules, fix_body, fix_lyrics, ly_fix an toàn); (4) bảng Quy tắc & Từ thay đổi hai cột (thay từ / dòng xóa), nút Mặc định, Lưu quy tắc, lưu ở cfg.now_ui (ly_rules, ly_del; mặc định lấy từ lyrics_core.py, khai báo defaults.rs). Nút Lưu lời, X, Esc như cũ.
- File: src/ui/now/lyric_edit.rs (MỚI), src/ui/now/{now_page,mod}.rs, src/core/{config,defaults}.rs, Cargo.toml + Cargo.lock (0.0.42), 5 file MD.
- Kiểm thử: Chưa biên dịch (không có cargo); thêm 4 test (`strip_keeps_text`, `rules_whole_word_case`, `fix_adds_notes_and_cleans`, `first_ts`), tự dò tay từng test theo mã, chưa chạy. Rủi ro biên dịch: `TextEditOutput::cursor_range` / `CCursor::index` (egui 0.33), `Slider::show_value`. Chưa xác minh: app cũ có chuẩn hóa NFC Unicode (bản Rust bỏ bước này); tab trong lời đổi thành dấu cách.
- Chưa làm (chặng 4b): Tìm lời LRCLIB (danh sách kết quả + xem trước + Áp dụng lời này, cần mạng reqwest), Chế độ Timestamp (Space phát / dừng, Enter đóng dấu + xuống dòng, mũi tên chuyển dòng, Esc thoát), mẹo phím ở đáy cửa sổ, đối chiếu pixel các trang khác.
- Ảnh hưởng CPU / RAM: không đổi (cửa sổ chỉ vẽ khi mở).

## 2026-12-06 - v0.0.43: Chặng 4b - Tìm lời LRCLIB + Chế độ Timestamp + mẹo phím (đem mã app cũ web/js/lyrics/lyric_editor.js sang Rust)
- Việc (4 việc): (1) nút "Tìm lời LRCLIB": bảng 3 ô Tên bài / Nghệ sĩ / Album + Tìm + Ẩn, danh sách kết quả (tên · nghệ sĩ, nguồn · Có mốc / Txt), khung xem trước, "Áp dụng lời này"; lần mở đầu tự tìm; kết quả gồm lời trong tag ("Metadata tags") + LRCLIB (2 truy vấn song song, sắp xếp trùng tên + có mốc lên trước) - chép logic từ modules/lyrics/lyrics_core.py (lrclib_search) + ly_web.py (ly_search); (2) "Chế độ Timestamp": danh sách từng dòng, dòng đang chọn tô đậm; Enter = đóng dấu [mm:ss.xx] (giờ hiện tại trừ độ trễ lời) rồi xuống dòng có chữ kế tiếp, ↑/↓ đổi dòng, Esc thoát chế độ, hết dòng thì tự thoát + báo "Đã gắn tới dòng cuối! Nhớ Lưu lời." (Space = Phát/Dừng đã là phím chung của app, không bắt lại để khỏi bấm đôi); (3) "Chạy thử" giống app cũ: phát từ mốc gần nhất phía trên dòng con trỏ, dòng đang hát sáng theo bài, bấm dòng = tua tới mốc, bấm lại = quay về soạn thảo; (4) mẹo phím ở đáy cửa sổ (đổi theo chế độ) + thông báo ngắn 4 giây (Đã chuẩn hóa lời / Đã xóa timestamp / Đã chèn lời - nhớ Lưu lời).
- File: src/library/lrclib.rs (MỚI), src/ui/now/lyric_find.rs (MỚI), src/ui/now/lyric_edit.rs (viết lại phần cửa sổ), src/library/{mod,lyrics}.rs (thêm `embedded_text`), src/ui/now/{mod,now_page}.rs, Cargo.toml (0.0.43; thêm reqwest 0.12 blocking + rustls-tls, thuộc danh sách B2), THIRD_PARTY_NOTICES.md, 5 file MD.
- Kiểm thử: Chưa biên dịch (không có cargo). Rủi ro biên dịch: `reqwest` lần đầu build phải tải thêm (Cargo.lock tự cập nhật, không dùng --locked), `Button::fill`, `TextEdit::id`, `Memory::surrender_focus`, `ScrollArea::auto_shrink`, `Response::scroll_to_me`; `TextEditOutput::cursor_range` (còn từ 0.0.42).
- Khác app cũ (ghi rõ): bỏ chuẩn hóa NFKC tên bài khi truy vấn (không có thư viện unicode-normalization); icon đồng hồ ở cột kết quả thay bằng chữ "Có mốc" (chưa có icon Clock); Esc ở Chạy thử vẫn đóng cả cửa sổ như app cũ.
- Chưa làm: chặng 4c (đối chiếu pixel từ mã app cũ now.html / CSS: font, icon, màu Thanh phát + trang Đang phát), chặng 5.
- Ảnh hưởng CPU / RAM: không đổi khi đứng yên. Tìm lời chạy 2-3 luồng nền ngắn (tối đa 12 giây) chỉ khi bấm Tìm; chế độ Chạy thử vẽ lại theo nhịp phát bình thường.

## Quy tắc mới của người dùng (2026-12-06, ghi vào QUY_TAC B7)
- "Làm giống y trang layout UI UX 100% trang phát cũ bằng cách đem code app cũ -> Rust; sau này các trang khác cũng đem toàn bộ code app cũ -> Rust."

## 2026-12-06 - v0.0.44: Chặng 4c (phần làm được từ mã) - đối chiếu cỡ chữ trang Đang phát với mã app cũ
- Việc: tra web/css/core/app.css (.np-head h1 clamp(24px,3.1vw,44px) đậm 750; .np-artist clamp(15px,1.5vw,20px) đậm 600; .np-album màu mờ; .b-title 14.5px; bìa Thanh phát clamp(40px,6.6vh,50px)). Đổi nghệ sĩ 25 -> 26 và album 17 -> 18 cho khớp số đo từ ảnh (HANDOFF cũ: nghệ sĩ ~26, album ~18). Tiêu đề 60 giữ nguyên.
- File: src/ui/now/now_page.rs, Cargo.toml (0.0.44), 3 file MD.
- Chưa xác minh: mã CSS dùng vw / vh và hệ số --fs nên không suy ra được pixel thật; cỡ chữ + bìa Thanh phát (hiện 15 / 13 / bìa 52) cần ảnh chụp app cũ cùng cỡ cửa sổ để đối chiếu. Chưa làm: vùng Thư viện / Nghệ sĩ (plain + fs_lib), kéo mép khung lời, dời từng nút Thanh phát.
- Ảnh hưởng CPU / RAM: không đổi. Chưa biên dịch.

## 2026-12-06 - v0.0.45: Tìm nhanh giống app cũ (trang Đang phát)
- Việc: người dùng gửi ảnh so sánh: app cũ gõ ngay trong ô tìm trên thanh tab, kết quả bung dưới ô có bìa 56, tên đậm, nghệ sĩ · album, chip (năm / FLAC / bit / kbps), nhãn LOSSLESS xanh, thời lượng; bản Rust chỉ có hộp trắng liệt kê chữ. Đem logic từ web/js/music/p5.js (qRow, doQuickSearch, đóng khi bấm ngoài) và web/css/music/p5.css (.p5-quick-res rộng min(560, 80%), cao min(560, 76%); .p5-q-item, .p5-q-cov 56, .p5-q-chip) sang Rust.
- File: src/ui/common/quick.rs (viết lại), src/app.rs (truyền `thumbs`), Cargo.toml (0.0.45), DAC_TA_TOOLTIP_ICON.md, BAN_DO_APP.md, CAU_TRUC_HE_THONG.md, HANDOFF.md.
- Kiểm thử: Chưa biên dịch (không có cargo). Rủi ro biên dịch: `egui::epaint::Shadow` (kiểu số), `TextEdit::margin(Margin::ZERO)`, `vertical_align`, `Image::paint_at`, `Context::screen_rect`.
- Khác app cũ: chip bit / kbps tách từ chuỗi `info`; nhãn LOSSLESS lấy từ cờ `lossless` (app cũ có thêm mức "lv" chưa có ở Rust); chưa có điều khiển ↑↓ (app cũ cũng không có).
- Chưa làm: đối chiếu Thanh phát (font, bìa, nút) và lời ~30 đậm - chờ ảnh app Rust 0.0.45 cùng cỡ cửa sổ với ảnh app cũ; chữ vùng Thư viện / Nghệ sĩ; chặng 5.
- Ảnh hưởng CPU / RAM: không đổi khi đứng yên; khi mở Tìm nhanh tối đa 12 bìa nhỏ được nạp (qua cache LRU có trần).

## 2026-12-06 - v0.0.46: sửa lỗi người dùng báo sau ảnh 0.0.45
- Lỗi 1: lời tiếng Hàn hiện ô vuông -> src/ui/common/theme.rs `load_fonts` nạp thêm font dự phòng Windows (malgun.ttf Hàn, YuGothR.ttc Nhật, msyh.ttc Hoa, seguisym.ttf) trước khi dựng họ đậm / bán đậm.
- Lỗi 2: Tìm nhanh chỉ hiện 1 bài dù khớp 3 (khung bị đo chiều cao trễ một khung hình do app chỉ vẽ khi có sự kiện) -> src/ui/common/quick.rs đặt chiều cao khung cố định = số hàng x 76 (tối đa min(560, 76% cửa sổ)).
- Lỗi 3: M4A (ALAC) thiếu bit và kbps khác app cũ (992 so với 1411) -> src/library/scan.rs: bit đọc từ magic cookie ALAC (byte 5), kbps ALAC = tần số x bit x kênh (danh nghĩa như mutagen / app cũ); thời lượng làm tròn (3:04 -> 3:05) như lc.js fmtT.
- Chưa xác minh: cookie ALAC của mọi file có đúng 24 byte và byte 5 là bit; kbps FLAC vẫn tính theo cỡ file (Money Bag 1495 so với 1490 của app cũ vì app cũ trừ phần tag / ảnh bìa); Cutoff 22.0 so với 22.1 (chặng 5). Chip thể loại (Hip-Hop) chỉ hiện sau khi bấm Tải lại (quét lại) vì bài quét trước 0.0.38 chưa có thể loại.
- Nét chữ "cứng" hơn app cũ: chưa xử lý (cần thử đổi cách vẽ chữ egui 0.33; chưa xác minh API).
- File: theme.rs, quick.rs, scan.rs, Cargo.toml (0.0.46), HANDOFF.md. Chưa biên dịch. Ảnh hưởng CPU / RAM: nạp thêm 3-4 font hệ thống lúc mở app (+ vài chục MB RAM, Chưa đo).

## 2026-12-06 - v0.0.46 (đính chính)
- Bản v0.0.46 giao lần đầu lỗi biên dịch: dòng `Track { ... }` cuối `read_track` (src/library/scan.rs) bị chú thích `//` nuốt phần còn lại. Đã bỏ chú thích; cùng phiên bản 0.0.46. Chưa biên dịch lại (không có cargo).

## 2026-12-06 - v0.0.47: so ảnh app cũ 3.3.12 với Rust 0.0.46 (cùng cỡ cửa sổ), sửa chữ / màu / vị trí
- Nguyên nhân gốc chữ "cứng, đậm": tên file font bán đậm sai (segoeuisb.ttf) nên mọi chữ `semi` rơi về font đậm. Đổi thành seguisb.ttf (Segoe UI Semibold). Thêm Malgun Gothic Bold (malgunbd.ttf) cho chữ Hàn đậm trong lời.
- Chữ: chip thông số, tab (chỉ tab đang chọn bán đậm), tên bài Thanh phát (semi 14.5), logo 14.5, số phiên bản dùng font thường; cỡ "0.0 giây" 17, dòng RG 15.5, giờ Thanh phát 15, dòng nghệ sĩ Thanh phát 12.5.
- Màu: pha màu bìa nhẹ hơn (nền 0.07, khung trang 0.05, Thanh phát 5%) vì Rust ngả hồng hơn app cũ (so bằng mắt, Chưa đo bằng số).
- Vị trí (đo từ ảnh, sai số +-3 px): thanh tab 47 -> 50; ô tìm cao 26; viên thuốc 6 chấm (khoảng 17,5, chấm nhỏ hơn); bìa nhỏ lại 414 -> ~404, dời trái 22 và lên 14; vạch kẻ, chip (cao 30, cách hàng 37), RG, 3 nút theo khoảng cách app cũ; tên bài lên 8 và thêm 5 px dưới tên; hàng tab + gạch chân tab (cách đường kẻ ngang ~13 px); dòng lời cách nhau 67 (hệ số 2,1); Thanh phát: nút / thanh tua lên 3 px, thanh tua 394, giờ cách thanh 20, thanh dày 5.
- File: theme.rs, tabbar.rs, quick.rs, playbar.rs, app.rs, now_page.rs, lyric_view.rs, Cargo.toml (0.0.47).
- Chưa làm / Chưa xác minh: độ dày nét icon Thanh phát (có vẻ dày hơn app cũ); lệch dọc bìa-vạch kẻ có 12 px chưa giải thích được nên đã chỉnh theo ảnh; mọi số đo cần người dùng chụp lại để so. Chưa biên dịch. Ảnh hưởng CPU / RAM: không đổi.


## 2026-12-06 - v0.0.48 (dựng lại từ code app cũ 3.3.12, không thiết kế lại)
- Việc: (1) Pha màu bìa chỉ nằm trong khung trang Đang phát, 2 vệt tỏa từ (88%, 8%) và (6%, 100%) như `p5.css` radial-gradient; nền cửa sổ, thanh tab, Thanh phát giữ màu trung tính. Màu nhấn (gạch chân tab, vài nút) lấy từ bìa, tối đi một nửa (bìa cam -> nâu ~116,46,7). (2) Logo just.k cỡ 13.5 đậm, số phiên bản xám sát logo. (3) Viên thuốc 6 chấm: cao 26, rộng 121, chấm 7 px (đang chọn 11 px), khe 10; chấm đang chọn màu chữ. (4) Thanh tab cao 42 (trước 50), khung trang cách thanh 5 px; ô tìm cao 30; nút phải cách 33 / 35 / 33 / 37 / 30, icon xám. (5) Tab Lời bài hát / Tiếp theo / Xem phổ / Sửa lời: gạch chân 2 px sát đường kẻ (cách mép 6 px, màu nhấn); rê chuột có nền nhạt và chữ bán đậm. Cụm giảm độ trễ -> Karaoke: icon 15 px, nút 28 px, cách 34, chữ xám. (6) Tùy chỉnh giao diện: thanh công cụ đặt ngay trên đầu khung trang với dòng hướng dẫn và nút dạng viên thuốc (Vạch căn chỉnh, Chỉnh khung, Chỉnh độ rộng cột, Hoàn tác, Làm lại, Lưới, Đặt lại nút này, Đặt lại bộ này, Xong); Chỉnh khung vẽ khung nét đứt kèm nhãn (Khung ảnh bìa lớn, Khung cụm thông số, Khung lời bài hát); MỚI chế độ Chỉnh độ rộng cột: thanh sáng dọc ở ranh giới hai cột (kéo ngang, bấm đúp = mặc định) + bảng Đặt lại bộ này / Xong.
- File: theme.rs (tinted, cover_wash, glow), app.rs, tabbar.rs, now_page.rs, free_layout.rs, Cargo.toml (0.0.48).
- Kiểm thử: cú pháp 5 file qua rustfmt (đạt); KHÔNG biên dịch được (máy Claude không có thư viện, không có mạng). Rủi ro biên dịch: Shape::dashed_line, Button::corner_radius, epaint::Mesh / WHITE_UV, Painter::extend.
- Chưa làm: nút "Cỡ chữ vùng" trong thanh Tùy chỉnh (cần nối cfg.fs_now / fs_bar vào Free); kéo thả từng nút Thanh phát (b.*) và khung riêng Thanh phát; kéo khoảng cách icon thanh tab ở chế độ cột; số đo logo / phiên bản lấy từ ảnh nên cần người dùng chụp lại để so.
- Ảnh hưởng CPU / RAM: pha màu vẽ 2 lưới tam giác ~40 mảnh mỗi khung hình khi trang Đang phát vẽ lại; không vòng lặp mới. Cần đo Task Manager (phát nhạc ở trang Đang phát).


## 2026-12-06 - v0.0.49 (sửa 2 lỗi người dùng báo sau 0.0.48)
- Lỗi 1: pha màu bìa đậm hơn app cũ (so ảnh 0.0.48 và 3.3.12). Sửa: độ đậm đỉnh vệt 0.30 -> 0.11 (nền sáng), 0.34 -> 0.16 (nền tối), vệt dưới-trái 0.6 lần vệt trên-phải. File: theme.rs (cover_wash). Chưa xác minh bằng số đo màu; cần ảnh so lại. Phạm vi / vị trí vệt giữ nguyên (chỉ trong khung trang Đang phát).
- Lỗi 2: nét icon Thanh phát đậm hơn app cũ. Sửa: độ dày nét SVG đặt qua `svg::set_sw` (mặc định 1.7; Thanh phát 1.25, trả về 1.7 sau khi vẽ). File: svg.rs, app.rs, Cargo.toml (0.0.49).
- Kiểm thử: rustfmt cú pháp đạt; chưa biên dịch. Ảnh hưởng CPU / RAM: không đổi.


## 2026-12-06 - v0.0.50 (5 việc người dùng báo)
- (1) Ô Tìm nhanh (Ctrl+K) bị tụt khung: quick.rs còn đặt ô ở y 25 / cao 26 theo thanh tab cũ 50; đổi y 21 / cao 30 khớp thanh tab 42 / ô tìm 30.
- (2) Hover chip thông số dưới bìa (now_page.rs): phủ lớp sẫm nhẹ (9%) khi rê chuột, như app cũ.
- (3) Khung kết luận Lossless trong Xem phổ (spec_view.rs): nền sáng thì chữ / viền xanh đậm lại 0.62, nền khung 34, nền nhãn 60, viền đặc 1.2 px (trước chìm); nền tối giữ nguyên.
- (4) Chuyển lời mượt hơn (lyric_view.rs): thời gian cuộn 0.65 -> 0.5 s, đường cong ease-out bậc 4, bỏ làm tròn vị trí mỗi khung (hết nhảy từng px), đổi độ mờ 0.5 -> 0.35 s. Chưa đo trên máy; nếu còn khựng cần ảnh / quay màn hình và chỉ số CPU.
- (5) 3 dòng đầu cột phải tách thành 3 khối riêng dời / đổi cỡ được trong Tùy chỉnh giao diện: n.title "Tên bài hát", n.artist "Tên nghệ sĩ", n.album "Album và năm" (now_page.rs). Mặc định đặt như cũ (tên bài, +8 px nghệ sĩ, +3 px album).
- File: quick.rs, now_page.rs, spec_view.rs, lyric_view.rs, Cargo.toml (0.0.50). Kiểm thử: rustfmt cú pháp đạt; chưa biên dịch. Ảnh hưởng CPU / RAM: không đổi đáng kể.


## 2026-12-06 - v0.0.51 (chuyển bài mượt, chấm trắng, hiệu ứng quanh bìa, màu thanh tua)
- Tra app cũ (css/music/p2.css, p5.css, vfx.css, vfx.js, color_fit.js; cài đặt mẫu justk_cai_dat_20261203.json): (a) quanh bìa lớn mặc định chỉ có bóng đổ `0 24px 60px -18px rgba(0,0,0,.65), 0 2px 10px rgba(0,0,0,.35)` và bo góc; ảnh hiện dần opacity .8s (+ scale 1.035 -> 1 trong 1.1s) khi đổi bài. Các hiệu ứng còn lại (viền sáng np_glow, nghiêng np_tilt, lật np_flip, khối 3D np_slab, nhún theo trầm np_k_bass) là công tắc riêng; khối 3D đã BỎ theo B1, các công tắc còn lại Chưa làm (chưa được yêu cầu). (b) thanh tua (seek_color = theme trong cài đặt mẫu): phần đã nghe là màu nhấn theme ĐẶC (không chuyển sắc), núm có quầng sáng seek_glow (vòng 3 px 55% + mờ 12 px 70%, nhân k 150%); màu theo bìa còn được JKX_fit chỉnh độ sáng (nền sáng: tối đa 28%) nên ra nâu đậm.
- Sửa: bóng đổ bìa lớn (now_page.rs); đổi bìa hòa dần 0,8 s, giữ bìa cũ tới khi bìa mới nạp xong (hết chớp ô trống); không còn nhảy sang tab Tiếp theo rồi quay lại khi đổi bài (giữ tab hiện tại), không còn chớp chữ "chưa có lời" khi đang nạp; ô giữ chỗ "Cutoff …" / "DR …" để cụm thông số không nhảy chỗ khi soi xong; soi phổ sẵn bài kế khi rảnh (trần LRU 4 -> 8 bài); chấm thanh tab màu trắng (đang chọn trắng đặc, còn lại trắng mờ); thanh tua dùng màu nhấn đặc + quầng núm (playbar.rs).
- File: now_page.rs, tabbar.rs, playbar.rs, Cargo.toml (0.0.51). Kiểm thử: rustfmt cú pháp đạt; chưa biên dịch (rủi ro: epaint::Shadow::as_shape, Image::tint). Ảnh hưởng CPU / RAM: soi phổ bài kế chạy nền thêm 1 bài; LRU báo cáo tăng 4 -> 8; bóng đổ vẽ lại mỗi khung hình trang Đang phát (rẻ).
- Chưa làm: thành phần "thời gian soi phổ" vẫn vài giây ở bài chưa soi sẵn (lần đầu / nhảy bài xa); hiệu ứng scale 1.035 -> 1 của ảnh; hiệu ứng tùy chọn np_glow / np_tilt.

## 2026-12-06 - v0.0.52 (5 việc người dùng báo sau 0.0.51)
- (1) Bóng bìa lớn dưới bìa to thô: thay 2 lớp bóng (60 px / 165 và 10 px / 90) bằng 2 lớp nhẹ (12 px thu vào, lệch 14, mờ 30, đậm 48; và 2 px, mờ 8, đậm 34). File: now_page.rs. Chưa xác minh bằng ảnh (egui không có blur Gauss nên chỉ xấp xỉ); cần ảnh so lại với app cũ.
- (2) Tùy chỉnh giao diện cho Thanh phát: 14 khối b.* (bìa nhỏ, tên bài + ca sĩ, Ngẫu nhiên, Trước, Phát, Kế, Lặp, thanh tua, số thời gian đầu / cuối, thanh âm lượng, biểu tượng âm lượng, Trung tâm âm thanh, Thích) dời / đổi cỡ được; thanh tua và thanh âm lượng đổi dài ngắn bằng chấm góc (mã f.seek, f.vol); khung Thanh phát có nét đứt + nhãn, đổi cao (f.bar, đã có) và thu hẹp bề ngang (f.barw, mới). Danh sách khối lấy từ REG của app cũ (js/settings/ui_free.js: b.shuf, b.prev, b.play, b.next, b.meta, b.rep, b.fav, b.cover, b.audio, b.vol, b.seek, b.tcur, b.tdur, b.volbar); b.add chưa có vì Thanh phát bản Rust chưa có nút +. Sửa kiến trúc nhỏ: lớp chỉnh chạy trong Area phủ cửa sổ (app.rs gọi `fr.begin()` trước Thanh phát và `fr.run()` sau khung trang) vì trước đó overlay nằm trong khung trang nên không bấm tới Thanh phát. Khối b.* kẹp trong khung Thanh phát, khối trang kẹp trong khung trang. File: free_layout.rs, playbar.rs, now_page.rs, app.rs.
- (3) Thanh tua / âm lượng hover như app cũ (app.css `.slider`): ô bấm 18 px; rãnh 4 px, rê / kéo 6 px (chuyển 0,15 s); nền rãnh trắng 16% (tối) / đen 18% (sáng); núm trắng 12 px có bóng, hiện dần khi rê; vòng + quầng màu bìa khi bật "Thanh tua theo màu bìa"; bong bóng thời gian (nền đen 87%, chữ trắng 11,5, bo 7) trên thanh tua khi rê / kéo. File: playbar.rs (`slider`).
- (4) Cutoff / DR có ngay: bỏ chữ giữ chỗ "Cutoff …" / "DR …". Thông số nhớ trên đĩa (library/techcache.rs, techcache.json, khóa đường dẫn + cỡ + ngày sửa) và soi sẵn 5 bài sắp phát khi rảnh (không vẽ phổ đồ, nhẹ RAM; trần LRU báo cáo 8 -> 6). Bài chưa soi bao giờ và không nằm trong 5 bài sắp phát vẫn phải chờ vài giây ở lần đầu, sau đó nhớ vĩnh viễn. Mở tab Xem phổ ở bài đã soi không phổ đồ thì soi lại một lần kèm phổ đồ. File: techcache.rs (mới), now_page.rs, paths.rs, library/mod.rs.
- (5) Đối chiếu hiệu năng với MotlySCL (đọc Cargo.toml, platform/runner.rs, tray.rs của MotlySCL-1.7.1 và mã RS): ĐÚNG quy tắc: khung chạy tự viết ControlFlow::Wait / WaitUntil (không Poll), không eframe; thu nhỏ / ẩn khay thì không vẽ; danh sách và lưới ảo hóa (show_rows); thumbnail LRU có trần; panic = "unwind" + catch_unwind quanh soi phổ; việc nặng ở luồng nền qua crossbeam. CHƯA làm so với B8.3 / B8.5: (a) ẩn khay / thu nhỏ chưa xả texture GPU và chưa thu gọn working set một lần (MotlySCL có, dùng K32EmptyWorkingSet, không dùng SetProcessWorkingSetSize(-1,-1)); (b) opt-level = 3 (MotlySCL "s"); (c) rodio + symphonia bật "all" (MotlySCL chỉ bật mp3 / mp4 / vorbis / ogg; RS cần thêm FLAC, ALAC, WAV nên không giảm hết được); (d) đo thật: ảnh Task Manager người dùng gửi (v0.0.51, trang Đang phát, đang phát) cho justk-rs.exe 190,5 MB RAM, 0,5% CPU, so mục tiêu B1 (vài chục MB; có lưới <= 150 MB) là CAO: nghi ngờ bìa lớn + phổ đồ trong LRU 8 báo cáo (đã giảm ở v0.0.52 bằng bài soi trước không giữ phổ đồ) và tính năng font; Chưa xác minh nguyên nhân. Chưa sửa (a)(b)(c) vì chưa được yêu cầu (A4: không tự đổi ngoài phạm vi).
- Kiểm thử: chỉ kiểm cân ngoặc bằng script (đạt); KHÔNG biên dịch được (máy Claude không có cargo, không có mạng; không có rustfmt). Rủi ro biên dịch: `Context::layer_painter`, `animate_bool_with_time`, `LruCache::peek`, Area phủ cửa sổ trong `Free::run`, `Margin` i8 trong app.rs.
- Ảnh hưởng CPU / RAM: thanh tua / âm lượng chỉ vẽ lại 0,15 s khi rê (animate_bool); soi nền thêm tối đa 5 bài sắp phát (một bài một lúc, không phổ đồ) và ghi techcache.json một lần khi rảnh; khối Thanh phát thêm 14 phép tính xf mỗi khung (nhẹ). Cần đo Task Manager: đứng yên, phát nhạc ở trang Đang phát, và trong lúc soi 5 bài đầu.
- Chưa làm: nút "Cỡ chữ vùng"; kéo khoảng cách icon thanh tab; b.add; xả texture + thu gọn RAM khi ẩn; Chặng 4c còn lại; Crossfeed, hàng đợi, lời SYLT.

## 2026-12-06 - v0.0.53 (4 việc người dùng báo sau 0.0.52)
- Yêu cầu: (1) hai số thời gian đầu / đuôi thanh tua bị kéo theo khi dời thanh tua -> tách riêng; (2) CPU cao khi chuyển bài -> sửa mạnh, nếu do soi phổ thì soi một lần rồi nhớ; (3) thêm gạch mờ dọc giữa ảnh bìa và khung phải, dời / to nhỏ / dài ngắn / rộng hẹp được; (4) thanh tìm kiếm dời / to nhỏ / dài ngắn / rộng hẹp được.
- (1) src/ui/common/playbar.rs: b.tcur / b.tdur bám vào vị trí TỰ NHIÊN của thanh tua (`nat_sr`), không bám thanh tua đã dời / đổi dài; vẫn dời được riêng bằng chính khối của chúng.
- (2) Nguyên nhân đọc từ code: now_page.rs soi lại cả bài kèm vẽ phổ đồ cho bài đang phát MỖI LẦN đổi bài dù thông số đã nhớ trên đĩa (techcache.json), rồi soi thêm 5 bài sắp phát; luồng soi chạy mức ưu tiên thường, không nghỉ. Sửa: bài đã có thông số nhớ thì KHÔNG soi lại; chưa có thì soi nền sau khi nghe >= 3 giây; soi sẵn chỉ khi đã nghe >= 8 giây và tối đa 3 bài kế; phổ đồ chỉ vẽ khi đang mở tab Xem phổ + biểu đồ Phổ đồ; luồng soi hạ xuống mức nền Windows (`platform/shell.rs::low_priority`, THREAD_MODE_BACKGROUND_BEGIN); soi nền nghỉ 2 ms giữa các gói giải mã (`analyze(path, img, bg)`). Kết quả lưu techcache.json nên mỗi bài chỉ soi MỘT lần.
- (3) src/ui/now/now_page.rs + free_layout.rs: khối n.vdiv (mã khung f.vdiv), `Free::xf_wh`; mặc định nằm ở ranh giới hai cột, dài ~70% trang, nét 1 px, màu chữ mờ 10%. Chấm góc: kéo ngang = rộng (nét dày hơn), kéo dọc = dài ngắn; lăn chuột / phím + - = to nhỏ.
- (4) src/ui/common/tabbar.rs + free_layout.rs + app.rs: khối t.search (mã f.srch) dùng `xf_wh`; `Free.top` = khung thanh tab để kẹp / hút vạch; `fr.begin()` đưa lên TRƯỚC thanh tab. Chỉ chỉnh được khi bật Tùy chỉnh (Shift + `) ở trang Đang phát; vị trí / cỡ áp dụng mọi trang. Hộp Tìm nhanh (Ctrl + K) vẫn mở ở giữa như cũ.
- Cargo.toml: thêm tính năng windows-sys "Win32_System_Threading"; version 0.0.53.
- Kiểm thử: CHƯA biên dịch (Claude không có cargo / mạng); chỉ kiểm cân ngoặc. Rủi ro biên dịch: `SetThreadPriority` / `GetCurrentThread` (windows-sys 0.59), mượn `&mut self.now.fr` + `&self.cfg.now_ui` trong closure thanh tab.
- Ảnh hưởng CPU / RAM: giảm mạnh việc nền khi đổi bài (hết soi lại + hết vẽ phổ đồ mặc định, soi chậm ở mức nền); thêm 2 phép `xf_wh` mỗi khung (nhỏ). Cần đo Task Manager: đổi bài liên tục 10 lần (bài đã nhớ / chưa nhớ), phát nhạc ở trang Đang phát, đứng yên.
- Chưa làm: xả texture + thu gọn RAM khi ẩn; "Cỡ chữ vùng"; kéo khoảng cách icon thanh tab; b.add; Chặng 4c còn lại; Crossfeed, hàng đợi, lời SYLT. Bài chưa nhớ vẫn phải chờ vài giây lần đầu (soi chậm nền).

## 2026-12-06 - v0.0.54 (CPU lần 2 + bỏ gạch dọc)
- Yêu cầu: CPU vẫn lên 7-1x%; chấp nhận quét + lưu cache MỘT lần khi thêm / quét nhạc, không quét lại khi đang nghe; bỏ gạch dọc.
- ĐÍNH CHÍNH v0.0.53: gạch dọc n.vdiv (f.vdiv) đã BỊ XÓA (now_page.rs, free_layout.rs); mục (3) của v0.0.53 không còn hiệu lực. Thanh tìm kiếm t.search giữ nguyên.
- Quét thư viện một lần: file mới src/library/techscan.rs. Sau mỗi lần quét xong / mở app có cache thư viện, luồng nền mức thấp nhất soi các bài CHƯA có Cutoff / DR / RG, nghỉ 300 ms giữa bài, ghi techcache.json mỗi 25 bài; bài đã nhớ (file không đổi) bị bỏ qua nên các lần sau không tốn CPU. app.rs: `start_tech`, `tech_rx`; now_page.rs: `reload_techs`.
- Khi đang nghe: now_page.rs BỎ hẳn soi bài đang phát và soi sẵn bài kế; chỉ soi khi người dùng mở tab Xem phổ. techcache.rs: `has`, `save_now` (gộp với dữ liệu đã có trên đĩa), `save_if_dirty` dùng lại.
- Kiểm thử: CHƯA biên dịch; chỉ rà code. Ảnh hưởng CPU / RAM: đang nghe không còn việc soi nền; việc soi chỉ chạy sau khi quét nhạc (thư viện lớn: vài phút đến vài chục phút, nhẹ). Phần CPU còn lại khi nghe là vẽ giao diện (lời chạy, thanh tua); cần đo lại Task Manager. Bài mới thêm chưa kịp soi thì chưa hiện Cutoff / DR cho tới khi luồng soi tới bài đó.

## 2026-12-06 - v0.0.55 (hiện tiến độ quét + quét nhẹ hơn)
- Yêu cầu: người dùng không biết quét xong chưa; ảnh Task Manager (v0.0.54, tạm dừng nhạc) cho thấy CPU 19,8%, ổ đĩa 2,3 MB/s = luồng quét đang chạy nhanh (khoảng 13 lần tốc độ nghe).
- src/ui/common/tabbar.rs: dòng chữ "Quét thông số x/y" ngay sau viên thuốc 6 chấm, tự ẩn khi xong (có tooltip). src/library/techscan.rs: `Progress` (đã soi / tổng / dừng / xong), luồng cũ tự dừng khi có lần quét mới. src/app.rs: `tech_pg`.
- Giảm CPU quét: src/audio/analyze.rs nghỉ theo thời gian đã làm (`rest`, hệ số `BG_FACTOR`): máy rảnh hệ số 4 (~20% một lõi), đang phát nhạc hệ số 20 (~5% một lõi); app đặt mỗi khung bằng `set_bg_factor`. Nghỉ giữa hai bài 100 ms.
- Kiểm thử: CHƯA biên dịch; chỉ rà code. Ảnh hưởng CPU / RAM: quét nền chậm hơn nhiều (thư viện lớn có thể mất vài chục phút khi máy rảnh, lâu hơn khi đang phát); không còn đợt CPU 20%. Cần đo lại Task Manager lúc quét (nhạc tạm dừng / đang phát).

## 2026-12-06 - v0.0.56 (5 việc người dùng báo sau 0.0.55)
- (1) Tua bài ra lỗi rồi chuyển bài: nguyên nhân từ ảnh: file M4A (ALAC) hiện "24 bit · 0.0 kHz · 0 kbps", thời lượng 225173:20 -> tua 25% = hàng triệu giây nên nhảy qua cuối bài. Do tần số lấy mẫu đọc sai (rất nhỏ) ở phần đầu file. src/library/scan.rs: lấy lại tần số từ magic cookie ALAC (byte 20-23), tính thời lượng chỉ khi tần số >= 8 kHz, thời lượng > 12 giờ coi như không rõ, tần số < 8 kHz không hiện. src/app.rs: cache thư viện có bài hỏng kiểu này bị bỏ -> tự quét lại thư mục khi mở app.
- (2) Ô gõ Tìm nhanh bị lệch: do thanh tìm kiếm trên thanh tab đã dời / đổi cỡ (v0.0.53) nhưng hộp Ctrl + K vẫn ở chỗ mặc định. src/ui/common/quick.rs nhận khung thật của ô trên thanh tab (`Free.search`, tabbar.rs đặt mỗi khung); chữ / icon co theo cỡ; khung kết quả bung dưới ô, kẹp trong cửa sổ.
- (3) Quét chậm: Windows làm tròn mỗi lần ngủ lên ~15 ms nên nghỉ theo từng gói giải mã làm chậm hơn dự tính nhiều. src/audio/analyze.rs: nghỉ GỘP (>= 25 ms một lần, `Pace`); hệ số rảnh 2 (~33% một lõi), đang phát 10 (~9% một lõi); nghỉ giữa bài 20 ms (techscan.rs).
- (4) Bấm biểu tượng loa = tắt / bật tiếng (nhớ mức cũ, không nhớ thì 50%; tắt thì vẽ gạch chéo + icon mờ; có tooltip): playbar.rs, player.rs `toggle_mute`.
- (5) Chuột phải Trung tâm âm thanh có mục "Crossfeed: Bật / Tắt": src/ui/audio/quick_menu.rs (dùng actions::set_crossfeed sẵn có).
- Kiểm thử: CHƯA biên dịch; chỉ rà code. Ảnh hưởng CPU / RAM: quét nền nhanh hơn (đổi lại CPU nền cao hơn v0.0.55: ~33% một lõi lúc rảnh, ~9% khi đang phát); các việc khác không đổi. Cần đo Task Manager lúc quét. Bài M4A hỏng cũ cần mở app lại để quét lại thư mục.

## 2026-12-06 - Thêm việc vào kế hoạch (chưa làm code)
- Yêu cầu mới của người dùng: chuột phải vào ảnh bìa nhỏ ở Thanh phát hiện bảng menu như ảnh người dùng gửi. Các mục thấy trong ảnh: Sửa tag & Soi phổ; Cắt nhạc; Xem & Sửa lời bài hát; Mở thư mục; Xóa nhạc (chữ đỏ); [vạch]; Bỏ yêu thích (đổi thành Thích nếu chưa thích); Bài tương tự (theo âm thanh); [vạch]; nhãn "THÊM VÀO DANH SÁCH PHÁT" + từng danh sách + "Danh sách mới..."; [vạch]; nhãn "PHÁT DANH SÁCH PHÁT" + từng danh sách.
- Điểm bắt đầu tra code app cũ (QUY_TAC B7): web/js/music/sim.js (có chữ "Bài tương tự" và "Phát danh sách phát"); tìm thêm nơi dựng menu ngữ cảnh ảnh bìa nhỏ ở web/js/music/. Đối chiếu số đo, màu, thứ tự mục với code, không đoán từ ảnh. Mục nào cần tính năng chưa có trong app Rust (Sửa tag, Cắt nhạc, Bài tương tự, Xóa nhạc) thì làm bước riêng, hỏi người dùng trước khi xóa file (A4: không xóa dữ liệu khi chưa có phương án khôi phục).
- Chưa sửa code; không đổi phiên bản.

## 2026-12-06 - v0.0.57 (Mica xám trong suốt nhẹ)
- Yêu cầu người dùng: làm Mica xám trong suốt nhẹ; hỏi trước và đã trả lời: Mica gần như không tốn CPU / RAM (Acrylic tốn GPU hơn, backdrop-filter nặng nhất, KHÔNG dùng). Đính chính: các mục lịch sử cũ ghi "BỎ Mica" nay đổi theo QUY_TAC B7 (2026-12-06, v0.0.57).
- Tra code app cũ (QUY_TAC B7): modules/window/win_backdrop.py (điều kiện Windows 11 build >= 22621; trình tự: DWMWA_USE_IMMERSIVE_DARK_MODE = 0, DWMWA_SYSTEMBACKDROP_TYPE = 2, DwmExtendFrameIntoClientArea -1; lỗi thì hoàn tác) và web/css/core/d3.css (#win nền rgba(205,208,216,.66)).
- Làm: shell.rs (`mica_supported`, `enable_mica`); runner.rs (`create_gl` thử Mica, lỗi thì mở lại nền đặc; cửa sổ + cấu hình OpenGL trong suốt chỉ khi Mica; xóa khung hình bằng trong suốt); theme.rs (`Palette.mica`, `bg_fill`, `set_mica`); app.rs (nền thanh tab, thanh phát, trang dùng `bg_fill`; khung trang bên trong giữ màu đặc); config.rs + defaults.rs (`mica`, mặc định bật); Cài đặt có công tắc + tooltip (áp dụng khi mở lại app). Cargo.toml 0.0.57.
- Kiểm thử: CHƯA biên dịch (Claude không có cargo); chỉ rà code, kiểm cân ngoặc. Rủi ro: `RtlGetVersion` khai báo tay (ntdll), con trỏ MARGINS ép kiểu, cấu hình OpenGL trong suốt trên WGL (nếu lỗi thì tự lùi nền đặc).
- Ảnh hưởng CPU / RAM: Mica do DWM vẽ, dự kiến gần 0 (CHƯA ĐO). Cần đo Task Manager: đứng yên, phát nhạc, cuộn Thư viện (bật và tắt Mica để so).
- Còn lại: menu chuột phải ảnh bìa nhỏ ở Thanh phát (mục "Thêm việc vào kế hoạch" ở trên); Chỉnh khung / Cỡ chữ vùng như HANDOFF.

## 2026-12-06 - v0.0.57 (sửa lỗi biên dịch)
- Lỗi người dùng gửi: `DwmExtendFrameIntoClientArea` không có trong windows-sys 0.59 (Win32::Graphics::Dwm). Sửa src/platform/shell.rs: khai báo tay hàm từ dwmapi (extern "system"), không thêm thư viện. Vẫn CHƯA biên dịch lại ở phía Claude; chờ người dùng build.

## 2026-12-06 - v0.0.58 (Mica trong giống app cũ: khung trang + thanh phát cũng trong suốt)
- Người dùng báo: nền v0.0.57 KHÔNG phải Mica trong như app cũ. Tra app cũ (web/css/core/d3.css, d2.css): ở Mica native, KHÔNG chỉ cửa sổ (rgba 205,208,216,.66) mà cả khung `.frame` (#main trang, #bar thanh phát) cũng trong suốt: rgba(232,234,238,.6) + lớp phủ rgba(60,64,78,.16) (gộp = rgba 190,193,199,.66); app cũ không blur khi native. Đính chính: mục v0.0.57 ghi "khung trang giữ đặc" là SAI so với app cũ.
- Làm: theme.rs thêm `frame_fill` (xám trong 66% khi Mica; Tối / Sáng dùng màu panel alpha 169); app.rs khung trang dùng `frame_fill`; playbar.rs khung thanh phát nhân alpha 0,66 khi Mica. Cargo.toml 0.0.58. Không đổi shell.rs / runner.rs.
- Kiểm thử: CHƯA biên dịch (không có cargo); chỉ rà code. Các nơi khác dùng `pal.panel` (popup, Âm thanh) giữ đặc như cũ.
- Ảnh hưởng CPU / RAM: không đổi vòng vẽ; chỉ thêm alpha, dự kiến ~0 (CHƯA ĐO).
- Còn lại: người dùng build và so với app cũ; có thể cần chỉnh độ đục / viền sáng trắng .6 và bóng của khung (chưa làm); menu chuột phải ảnh bìa nhỏ như HANDOFF.

## 2026-12-06 - v0.0.59 (nền thấy cửa sổ phía sau: Acrylic như Kính trong suốt của app cũ)
- Người dùng gửi ảnh v0.0.58: nền vẫn không thấy trang Facebook phía sau; "đáng lẽ phải có". Nguyên nhân: Mica thật (DWMSBT 2) chỉ lấy màu hình nền máy, KHÔNG bao giờ hiện cửa sổ khác. App cũ (win_backdrop.py, BACKDROP_BY_STYLE) dùng Acrylic DWMSBT_TRANSIENTWINDOW = 3 cho kiểu Kính trong suốt ("mờ hình nền desktop và cả cửa sổ phía sau"). Đính chính điểm "không Acrylic" ở v0.0.57 / QUY_TAC B7: người dùng muốn hiệu ứng này.
- Làm: shell.rs `enable_mica` thử kiểu 3 (Acrylic) trước, lỗi thì lùi kiểu 2 (Mica), lỗi nữa thì nền đặc. Cargo.toml 0.0.59. Khung trang / thanh phát giữ trong suốt ~66% (v0.0.58).
- Kiểm thử: CHƯA biên dịch. Ảnh hưởng CPU / RAM / GPU: Acrylic tốn GPU hơn Mica (CHƯA ĐO); cần đo Task Manager (đứng yên, phát nhạc).
- Còn lại: nếu quá tốn GPU hoặc quá mờ, chỉnh độ đục (Palette.mica, frame_fill); menu chuột phải ảnh bìa nhỏ như HANDOFF.

## 2026-12-06 - v0.0.60 (4 việc: Độ phủ tối của kính, ♪ dòng lời trống, nút chồng thanh tab, ẩn / hiện số thời gian thanh tua)
- Người dùng gửi 2 ảnh (ảnh 1: thanh tab v0.0.59 có nút thu nhỏ / phóng to / đóng bị chồng bóng; ảnh 2: cài đặt "Độ phủ tối của kính" 0-60% của app cũ) và 4 việc.
- (1) Cài đặt như app cũ: thêm thanh trượt "Độ phủ tối của kính" 0-60% (cfg.glass_veil, mặc định 0 = trong suốt tối đa; app cũ style_glass.css `--glass-veil`, lớp rgba(8,10,16,veil)) trong Cài đặt dưới ô Mica; áp lên nền cửa sổ / thanh tab (`bg_fill`), khung trang (`frame_fill`) và thanh phát. Chỉ làm đúng mục này theo ảnh; các mục Cài đặt khác của app cũ CHƯA làm (cần người dùng nêu mục nào).
- (2) lyric_view.rs: dòng lời trống hiện ♪ (như app cũ `s || '♪'`; font seguisym.ttf đã nạp).
- (3) Nút chồng: nghi do DWM vẽ nút hệ thống (WS_SYSMENU) đè khi khung Mica / Acrylic kéo ra toàn cửa sổ (bóng lệch ~10 px lên trên, có từ v0.0.57). shell.rs thêm `hide_sys_buttons` (gỡ WS_SYSMENU + SetWindowPos FRAMECHANGED), runner.rs gọi khi Mica / Acrylic bật. Windows-sys thêm feature Win32_UI_WindowsAndMessaging. CHƯA XÁC MINH nguyên nhân và cách sửa trên máy người dùng; nếu còn bóng, gửi ảnh phóng to.
- (4) cfg.show_times + ô "Hiện số thời gian hai đầu thanh tua" (mặc định bật); playbar.rs bỏ vẽ hai số khi tắt. theme.rs thêm `set_veil` / `set_times` (đặt mỗi khung hình từ app.rs). Cargo.toml 0.0.60.
- Kiểm thử: CHƯA biên dịch; chỉ kiểm cân ngoặc (config.rs lệch 1 `{` có sẵn do chuỗi, giống bản cũ). Ảnh hưởng CPU / RAM: ~0 (CHƯA ĐO).
- Còn lại: menu chuột phải ảnh bìa nhỏ ở Thanh phát (HANDOFF); các mục Cài đặt khác của app cũ.

## 2026-12-06 - v0.0.61 (Cài đặt chia mục, trong suốt hơn, sửa 2 vệt khung lời, icon ♫)
- Người dùng gửi ảnh Cài đặt app cũ (cột mục MUSIC / CHUNG) và ảnh khung lời có 2 vệt; yêu cầu: 1 trang Cài đặt chia theo chức năng và ghi rõ vào quy tắc; 0% vẫn còn đục; icon âm nhạc dùng 2 dấu.
- Làm: (1) settings_win.rs viết lại: cột mục trái + nội dung phải, mục NHẠC (Đang phát, Thư viện nhạc, Thanh phát) và CHUNG (Giao diện chung, Cửa sổ, Phím tắt); mọi cài đặt cũ giữ nguyên chức năng, chuyển đúng mục; quy tắc ở QUY_TAC B9. (2) theme.rs: alpha Mica 168 -> 36 (cửa sổ), 169 -> 56 (khung), playbar.rs 0,66 -> 0,22. (3) lyric_view.rs: 2 vệt là dải phủ màu đặc `pal.panel` ở mép trên / dưới đè lên khung trong suốt; khi Mica bỏ dải, thay bằng mờ dần chữ theo mép (khi không Mica giữ như cũ). (4) icon dòng lời trống ♪ -> ♫. Cargo.toml 0.0.61.
- Kiểm thử: CHƯA biên dịch; kiểm cân ngoặc. Rủi ro: `fixed_size`, kiểu hằng NAV (mảng lồng slice). Ảnh hưởng CPU / RAM: không đổi vòng vẽ (CHƯA ĐO).
- Còn lại: độ đục có thể cần chỉnh theo ảnh người dùng; nút chồng thanh tab (v0.0.60) chờ xác nhận; menu chuột phải ảnh bìa nhỏ.

## 2026-12-06 - v0.0.62 (RG dễ thấy, đậm nhạt + cỡ chữ các khung, tìm kiếm không dấu)
- Người dùng gửi ảnh dòng RG khó thấy (nền màu bìa) và 3 việc.
- (1) now_page.rs: giá trị RG đổi từ xám nhạt (168,172,180) sang (92,98,110) ở nền sáng, chữ x0,8 ở nền tối; nhãn "RG:" giữ nguyên.
- (2) Tùy chỉnh giao diện: thêm 2 hàng ở thanh công cụ (free_layout.rs): Độ đậm khung (%) cho Thanh tab / Trang / Thanh phát (0-200, 100 = mặc định; cfg.dens_tab / dens_page / dens_bar; chỉ có tác dụng khi bật nền kính, ngoài ra ô mờ đi) và Cỡ chữ khung (%) cho Trang (cfg.fs_now) / Thanh phát (cfg.fs_bar) (đã có sẵn trong Cài đặt, nay chỉnh được ngay trong chế độ này) + nút Mặc định khung. theme.rs: `set_dens`, `dens`, `tab_fill`, `frame_fill` nhân độ đậm; playbar.rs nhân độ đậm vào khung thanh phát. app.rs truyền mảng z vào `Free::run`. Thanh tab chỉ có độ đậm, chưa có cỡ chữ riêng.
- (3) Tìm kiếm không dấu: file mới src/core/fold.rs (`fold`: chữ thường, bỏ dấu tiếng Việt, đ -> d, bỏ dấu rời); scan.rs ghi `search` đã bỏ dấu; cache.rs chuẩn hóa lại bản lưu cũ khi nạp (không cần quét lại); lib_page.rs (ô tìm Thư viện) và quick.rs (Tìm nhanh Ctrl + K) dùng `fold` cho chữ gõ. Gõ "son tung" ra bài của "Sơn Tùng" và ngược lại.
- Kiểm thử: CHƯA biên dịch; kiểm cân ngoặc (free_layout.rs lệch ngoặc tròn có sẵn do chuỗi, giống bản cũ). Ảnh hưởng CPU / RAM: `fold` chạy 1 lần mỗi bài khi quét / nạp cache và mỗi lần gõ chữ tìm (không đáng kể, CHƯA ĐO).
- Còn lại: lời tìm trên màn hình khác (Khám phá...) chưa có; menu chuột phải ảnh bìa nhỏ; nút chồng thanh tab chờ xác nhận.

## 2026-12-06 - v0.0.63 (sửa lỗi biên dịch v0.0.62)
- Lỗi người dùng gửi (E0608, E0614; "unused variable z"): trong `Free::run` (free_layout.rs) tham số `z` bị biến `let (z, y)` ở dòng ~293 (phím Ctrl+Z) che mất nên `z[i]` / `*z` sai kiểu. Sửa: đổi tên tham số thành `zn`. Không đổi chức năng. Cargo.toml 0.0.63. Bài học: trước khi thêm tên biến ngắn vào hàm dài, tìm trùng tên trong hàm.
- Kiểm thử: CHƯA biên dịch lại; rà các chỗ dùng `z` còn lại (đều là biến khác trong khối riêng).

## 2026-12-06 - v0.0.64 (sửa lỗi biên dịch v0.0.63 + Ảnh bìa làm nền)
- Lỗi người dùng gửi (ảnh build.bat: 4 lỗi cùng mã E0425 "cannot find value", kèm cảnh báo `unused variable zn` ở free_layout.rs:98): v0.0.63 đổi tên tham số `z` -> `zn` ở `Free::run`, nhưng các dòng dùng `zn` (4 chỗ: 3 thanh trượt độ đậm, 2 thanh trượt cỡ chữ, nút "Mặc định khung") nằm trong `Free::overlay`, nơi không có biến `zn`. Sửa: thêm tham số `zn: &mut [i32; 5]` cho `overlay`, `run` truyền `zn` xuống. Không đổi chức năng.
- Thêm (người dùng yêu cầu, ảnh mẫu: ảnh bìa mờ phủ sau cửa sổ): Cài đặt > Giao diện: "Ảnh bìa bài hát làm nền cửa sổ" (bật / tắt, mặc định bật) + "Độ rõ ảnh nền" 10-100% (mặc định 60). Cách làm: `library/thumbs.rs` tạo thêm bản mờ 48x48 của bìa ở luồng nền (trung bình khối + mờ hộp 3x3); `ui/common/cover_bg.rs` (file mới) tạo texture nhỏ, kéo giãn kiểu cover phủ cửa sổ ở lớp nền, đổi mượt 0,7 giây khi sang bài, bài không bìa thì ảnh cũ mờ dần. `theme::glass()` = Mica HOẶC đang có ảnh nền: thanh tab, khung trang, thanh phát, lời bài hát dùng độ trong suốt khi true (không Mica thì tự lót màu nền bên dưới). Mini-Player không dùng. Cấu hình mới: `cover_bg`, `cover_bg_pct` (cũ không có thì lấy mặc định).
- File sửa: free_layout.rs, thumbs.rs, theme.rs, playbar.rs, lyric_view.rs, app.rs, settings_win.rs, config.rs, defaults.rs, ui/common/mod.rs, cover_bg.rs (mới), Cargo.toml / Cargo.lock 0.0.64.
- Ảnh hưởng CPU / RAM: bìa mờ chỉ tính 1 lần mỗi bìa (~40 nghìn điểm ảnh, ở luồng nền), texture nền 48x48 (9 KB); mỗi khung hình vẽ 1 ảnh phủ cửa sổ (GPU, không blur thật). Chỉ xin vẽ lại liên tục trong 0,7 giây lúc đổi bài. Chưa đo.
- Kiểm thử: CHƯA biên dịch (Claude không có cargo / mạng); đã rà kiểu và mượn biến bằng tay, chạy thử update.py trên bản sao ngoài thư mục app.
- Việc tiếp: người dùng build v0.0.64, bật / tắt ảnh nền, kéo "Độ rõ ảnh nền", so với ảnh mẫu; báo nếu muốn mờ hơn / rõ hơn, hoặc thêm thanh chỉnh độ mờ.


## 2026-12-06 - v0.0.65 (4 việc: đổi thiết bị ngay, bìa hiện liền, khóa cửa sổ, đổi bài kịp lúc)
- Người dùng yêu cầu (nguyên văn rút gọn): (1) trong lúc nghe bấm chuyển thiết bị không có tác dụng, phải tua qua bài mới được; (2) từ tab khác quay lại tab đang phát, hình bìa chớp dần mới hiện, muốn hiện liền; (3) thêm cài đặt khóa cửa sổ không thể thay đổi / di chuyển; (4) lúc chuyển bài âm thanh bài sau đã vào mà ảnh bìa chưa chuyển, phải chờ hết thanh tua (Crossfade / Crossfeed / Gapless).
- (1) engine.rs `Cmd::Device`: trước đây chỉ ghi nhớ `reopen`, áp dụng ở lần `Cmd::Play` kế tiếp. Nay đang có bài thì mở luồng ra thiết bị mới, dựng Sink mới (`append_from` bỏ qua đoạn đã nghe), giữ trạng thái tạm dừng, nối lại bài kế đã nối sẵn (Gapless), rồi dừng Sink cũ và thay luồng. Lỗi thì vẫn nghe thiết bị cũ, áp dụng từ bài sau. Có thể nghe hụt tiếng một nhịp ngắn khi chuyển (cần giải mã lại tới vị trí hiện tại) - CHƯA ĐO.
- (4) Nguyên nhân: Crossfade chỉ gửi `Evt::Advanced` khi hết đoạn chồng, nên tên bài / bìa đổi muộn trong khi tiếng bài mới đã to dần. Sửa engine.rs: `Fade` thêm `sw`; qua nửa chặng chồng (bài mới to hơn bài cũ) gửi `Evt::Advanced` ngay, vị trí báo lấy từ bài mới; hàm `settle_fade` xử lý tua / đổi thiết bị giữa chừng (đã qua nửa thì giữ bài mới làm bài chính, chưa qua thì hủy chồng). Gapless: engine kiểm tra mỗi 100 ms (trước 250 ms) khi đã nối sẵn bài kế. Bìa: `Player::preloaded_path()` + app.rs nạp sẵn ảnh bìa nhỏ của bài kế (thumbs) khi Gapless / Crossfade đã gửi bài kế; now_page.rs đổi bài thì hiện ngay bản nhỏ có sẵn rồi thay bản 512 px mà không hòa dần lại.
- (2) now_page.rs: nguyên nhân là `leave()` xả bìa, quay lại thì chờ giải mã nền (hiện chữ "Không có ảnh bìa" rồi hòa dần 0,8 giây). Nay lấy bản nhỏ của bài đang phát từ thumbs (luôn có vì ảnh nền / thanh phát đã nạp) hiện liền, không hòa dần; chữ "Không có ảnh bìa" chỉ hiện khi đã xác nhận bài không có bìa (trường `ph`, `none_ok`). Vẫn xả texture lớn khi rời trang (B3.3).
- (3) Cấu hình mới `win_lock` (mặc định tắt, core/{config,defaults}.rs). Cài đặt > Cửa sổ: ô "Khóa cửa sổ (không kéo, không đổi cỡ)" + tooltip. Khi khóa: tabbar.rs không kéo / không bấm đúp phóng to / nút Phóng to và Mini-Player không có tác dụng (tooltip nói đang khóa); runner.rs bỏ viền kéo đổi cỡ; app.rs chặn phím M. Vẫn thu nhỏ và đóng được. Không chặn được phím Windows (Win + mũi tên).
- File sửa: audio/engine.rs, player.rs, app.rs, ui/now/now_page.rs, ui/common/tabbar.rs, ui/settings/settings_win.rs, platform/runner.rs, core/config.rs, core/defaults.rs, Cargo.toml / Cargo.lock 0.0.65; tài liệu: BAN_DO_APP, DAC_TA_TOOLTIP_ICON, DAC_TA_TINH_NANG, TIEN_DO_FIX, HANDOFF. Không thêm file mã mới, không đổi CAU_TRUC_HE_THONG.
- Ảnh hưởng CPU / RAM: engine kiểm tra 10 lần / giây trong ~10 giây cuối bài khi Gapless (trước 4 lần); nạp sẵn 1 bìa nhỏ 200 px cho bài kế (đã trong trần LRU); không thêm texture lớn. CHƯA ĐO.
- Kiểm thử: CHƯA biên dịch (Claude không có cargo); đã rà kiểu, mượn biến, ngoặc bằng tay; chạy thử update.py trên bản sao ngoài thư mục app. Rủi ro biên dịch cần xem: engine.rs closure `built` (mượn `next_ok`, `ns.1`), `settle_fade` truyền `&mut` nhiều biến.
- Việc tiếp: người dùng build v0.0.65; thử đổi thiết bị lúc đang nghe (và lúc tạm dừng), Crossfade 4 giây xem tên bài / bìa đổi giữa chừng, Gapless, quay lại tab Đang phát, bật / tắt Khóa cửa sổ; báo lỗi biên dịch nếu có.

## 2026-12-06 - v0.0.66 (nút hệ thống chồng icon, 3 ô cấu hình, bỏ ảnh bìa nền + Tải lại, icon Công cụ)
- Người dùng gửi 2 ảnh (thanh tab khi phóng to: nút thu nhỏ / phóng to / đóng của Windows chồng lên nút app; ảnh app cũ: tooltip nút Công cụ) và yêu cầu: (1) phóng to ra góc vẫn bị chồng icon; (2) lưu 3 ô cấu hình (gồm tất cả cài đặt + giao diện tùy chỉnh), đổi trong app và áp dụng liền, icon đặt kế Mini-Player; (3) bỏ chế độ ảnh bìa làm nền, xóa icon Tải lại, icon kế Mini-Player không phải Trung tâm âm thanh mà là Công cụ (mở các trang công cụ, chưa làm các trang đó) -> đổi sang icon Công cụ.
- (1) Nguyên nhân (suy luận từ ảnh, CHƯA XÁC MINH): `hide_sys_buttons` chỉ gọi lúc tạo cửa sổ; khi phóng to Windows / winit đặt lại kiểu cửa sổ nên nút hệ thống (WS_SYSMENU) hiện lại. Sửa: platform/shell.rs `hide_sys_buttons` chỉ làm khi kiểu còn bit đó; runner.rs gọi lại ở mỗi `WindowEvent::Resized` khi Mica bật.
- (2) File mới core/slots.rs (justk_rs_slot1..3.json cạnh justk_rs.json; `save`, `load`, `apply`) và ui/common/top_menus.rs (menu thả xuống). Nút Cấu hình (icon lớp xếp) kế Mini-Player: mỗi ô có Dùng / Lưu; ô đã có dữ liệu thì Lưu phải bấm hai lần (ghi đè). Dùng = thay cài đặt rồi áp ngay (kiểu giao diện, cỡ giao diện, thiết bị, EQ, Crossfeed, ReplayGain, Gapless, Crossfade, Tùy chỉnh giao diện trang Đang phát, cỡ bìa Thư viện); giữ nguyên thư mục nhạc, bài / vị trí gần nhất, trang, âm lượng, trộn / lặp, vị trí cửa sổ đã lưu. Nền kính (Mica) chỉ áp dụng khi mở lại app; thumb_cap cũng khi mở lại. Menu có mục Mở Cài đặt (vì nút Cài đặt cũ đã bị thay).
- (3) Bỏ ảnh bìa làm nền: xóa ui/common/cover_bg.rs, bản mờ 48x48 + `bg_image` ở library/thumbs.rs, `set_cover_bg` ở theme.rs (`glass()` = Mica), cấu hình `cover_bg` / `cover_bg_pct`, hai điều khiển ở Cài đặt > Giao diện chung. Bỏ nút Tải lại (tabbar.rs, app.rs); quét lại vẫn có ở trang Thư viện nhạc và Cài đặt. Nút mixer (Cài đặt) thành nút Công cụ (icon hộp công cụ): menu Sửa tag & Soi phổ / Cắt & Ghép nhạc / Sắp xếp thư viện đều tắt với tooltip "chưa làm" (Tải nhạc đã bỏ từ B1). `Icon::Reload` giữ vì audio_center.rs còn dùng.
- File sửa: core/{config,defaults,mod,slots(mới)}.rs, ui/common/{icon,mod,tabbar,theme,top_menus(mới)}.rs, ui/settings/settings_win.rs, library/thumbs.rs, platform/{shell,runner}.rs, app.rs, Cargo.toml / Cargo.lock 0.0.66; xóa ui/common/cover_bg.rs; tài liệu: BAN_DO_APP, CAU_TRUC_HE_THONG, DAC_TA_TINH_NANG, DAC_TA_TOOLTIP_ICON, TIEN_DO_FIX, HANDOFF.
- Ảnh hưởng CPU / RAM: giảm (hết texture nền 48x48, hết vẽ ảnh phủ cửa sổ, hết 0,7 giây vẽ lại liên tục khi đổi bài, hết tính bản mờ ở luồng nền). Menu chỉ vẽ khi mở. CHƯA ĐO.
- Kiểm thử: CHƯA biên dịch (không có cargo); đã cân ngoặc và rà kiểu bằng tay. Rủi ro biên dịch cần xem: top_menus.rs (`Area`, `Frame::popup`, `clicked_elsewhere`, closure lồng nhau dùng `&mut self`), runner.rs gọi `hide_sys_buttons(g.hwnd)`.
- Việc tiếp: người dùng build v0.0.66; thử phóng to xem còn nút chồng không; lưu / dùng 3 ô; mở menu Công cụ; báo nếu Windows vẫn vẽ nút hệ thống (khi đó đổi hướng: vẽ nút app né vùng nút hệ thống).

## 2026-12-06 - v0.0.67 (hiệu năng: xả bộ nhớ khi ẩn lâu, bớt thức dậy lúc không phát)
- Người dùng: "tối đa hiệu năng mà không làm mất trải nghiệm". Làm đúng B8.3 (đã chờ người dùng đồng ý) theo hướng không đổi cảm nhận khi dùng.
- (1) Ẩn xuống khay / thu nhỏ quá 20 giây: `App::release_memory` xả cache ảnh bìa nhỏ (`thumbs.clear`) và dữ liệu trang Đang phát (`now.leave`), rồi `shell::trim_memory` (SetProcessWorkingSetSize -1, -1) trả RAM nhàn rỗi cho Windows; mở lại thì tự nạp lại (bìa hiện sau chừng chục mili giây). Chưa tới 20 giây thì giữ nguyên (không mất bìa khi chỉ ẩn thoáng qua). Làm ở runner.rs `about_to_wait` (hẹn WaitUntil đúng giờ, không Poll). Cargo.toml thêm feature windows-sys `Win32_System_Memory`.
- (2) engine.rs: luồng âm thanh khi không phát (tạm dừng / dừng) chờ lệnh tối đa 2 giây thay vì 250 ms (lệnh vẫn đánh thức ngay); đang phát 250 ms, nối sẵn 100 ms, chồng bài 40 ms như cũ.
- Không đổi: opt-level 3 (giữ tốc độ giải mã / EQ; opt-level "s" chỉ giảm cỡ file, chưa đáng đánh đổi), mọi hiệu ứng và bố cục.
- Ảnh hưởng CPU / RAM: giảm RAM khi ẩn lâu, giảm số lần thức dậy lúc nhàn rỗi. CHƯA ĐO: người dùng đo Task Manager: ẩn xuống khay > 20 giây (RAM), mở lại (bìa nạp lại), đứng yên tạm dừng (CPU ~0%).
- Kiểm thử: CHƯA biên dịch. Rủi ro: shell.rs `SetProcessWorkingSetSize` (đường dẫn windows-sys 0.59 Win32::System::Memory), runner.rs `about_to_wait` viết lại.

## 2026-12-06 - v0.0.68 (sửa lỗi biên dịch v0.0.67 + dọn cảnh báo)
- Lỗi người dùng gửi: E0432 `windows_sys::Win32::System::Memory::SetProcessWorkingSetSize` không tồn tại (đính chính v0.0.67: hàm này không nằm ở Memory trong windows-sys 0.59).
- Sửa: `shell::trim_memory` dùng `K32EmptyWorkingSet(GetCurrentProcess())` của `Win32::System::ProcessStatus` (đúng cách MotlySCL runner.rs, gọi MỘT lần sau khi ẩn). Cargo.toml: bỏ feature `Win32_System_Memory`, thêm `Win32_System_ProcessStatus`; version 0.0.68.
- Dọn cảnh báo: bỏ import thừa `tooltip::tip` (app.rs) và `Align` (now_page.rs); `el` -> `_el` (runner.rs); bỏ `mut` thừa (theme.rs, free_layout.rs); `screen_rect()` -> `content_rect()` (audio_center.rs, quick.rs). Chưa đụng cảnh báo `last_q` (svg.rs, vô hại).
- Rà hiệu năng so MotlySCL (đọc code, chưa đo): giống ở ControlFlow Wait/WaitUntil (không Poll), repaint theo giờ hẹn, GL không depth/stencil + vsync, ẩn khay xả texture + xả working set một lần, ảnh bìa LRU có trần + luồng nền, quét / soi phổ luồng nền mức thấp. Khác: opt-level 3 (MotlySCL dùng "s"), giữ 3 để không giảm tốc độ giải mã / EQ.
- Ảnh hưởng CPU / RAM: không đổi so v0.0.67 (chỉ sửa tên hàm). CHƯA ĐO.
- Kiểm thử: CHƯA biên dịch (Claude không có cargo). Việc còn lại: người dùng build lại, gửi lỗi nếu có.

## 2026-12-06 - v0.0.69 (lượt 1/2 của 6 yêu cầu: ô cấu hình lưu cỡ cửa sổ, xả RAM nhanh, bỏ chớp bìa khi mở từ khay)
- Yêu cầu người dùng: (1) ô cấu hình phải lưu cả kích thước cửa sổ; (2) ẩn xuống 20 giây mới tụt RAM là lâu; (3) mở từ khay không được chớp bìa (chỉ chớp khi đổi bài). Ba việc còn lại chuyển lượt 2 (xem HANDOFF).
- (1) app.rs: Lưu ô ghi thêm cỡ cửa sổ hiện tại (điểm giao diện, bỏ qua khi Mini-Player / phóng to); Dùng ô: nếu ô có cỡ thì thu phóng to rồi đặt InnerSize (tối thiểu 900x560). Vị trí cửa sổ vẫn không lưu / không đổi. Ô cũ không có cỡ: giữ nguyên cỡ hiện tại.
- (2) runner.rs: ngưỡng xả bộ nhớ 20 giây -> 5 giây.
- (3) thumbs.rs `clear_keep`; app.rs `release_memory`: xả bìa nhỏ trừ bìa bài đang phát và KHÔNG bỏ dữ liệu trang Đang phát nữa, nên mở lại bìa hiện ngay. Đổi lại RAM sau khi xả cao hơn v0.0.67 một chút (một bìa lớn).
- Ảnh hưởng CPU / RAM: RAM khi ẩn tụt sau 5 giây thay vì 20; cao hơn chút do giữ bìa đang phát. CHƯA ĐO. Kiểm thử: CHƯA biên dịch.

## 2026-12-06 - v0.0.70 (bỏ logo, ReplayGain đầy đủ, khóa EQ khi tắt)
- Người dùng: (1) xóa icon / chữ just.k, đem số phiên bản ra sau khung 6 chấm; (2) ReplayGain ở Cài đặt còn đơn giản so với app cũ; (3) EQ không bật thì khóa các tùy chỉnh EQ. Người dùng báo build v0.0.69 lỗi nhưng CHƯA dán nội dung lỗi (cần xin lại).
- (1) tabbar.rs: bỏ chữ logo; viên thuốc dời sát trái; phiên bản ngay sau viên thuốc; chữ "Quét thông số" dời theo.
- (2) Tra app cũ (modules/music/rg_core.py `effective`, js/music/audio_center.js): chế độ Track / Album / Auto, mục tiêu -23 / -18 / -16 / -14 LUFS, Pre-amp -6..+6 (bước 0,5), Chống vỡ tiếng. Công thức: dB = gain thẻ + pre-amp + (mục tiêu + 18); chống vỡ: dB <= -20*log10(peak); thiếu thẻ Album thì dùng Track; bài không có thẻ phát nguyên mức. dsp.rs đọc đủ 4 thẻ; gain giới hạn -24..+12 dB (bản cũ chỉ giảm, tối đa 0 dB). Auto: có Album thì Album, chưa phân biệt Trộn bài (app cũ: Trộn bài -> Track). Bỏ qua: nút "Quét ReplayGain cho bài này" (đo bằng ffmpeg, chưa làm). Config thêm rg_mode / rg_target / rg_pre / rg_clip (cấu hình cũ tự lấy mặc định).
- (3) audio_center.rs: Equalizer tắt thì Preset, Đặt lại, 10 băng và Tiền khuếch đại bị khóa (làm mờ); Crossfeed / Crossfade / Gapless không đổi.
- Ảnh hưởng CPU / RAM: đọc 4 thẻ thay vì 1 lúc bắt đầu bài (không đáng kể). CHƯA ĐO. Kiểm thử: CHƯA biên dịch.

## 2026-12-06 - v0.0.71 (sửa lỗi build "không xóa được justk-rs.exe")
- Lỗi người dùng: cargo không xóa / ghi đè được target\release\justk-rs.exe vì app đang chạy (thường đang nằm ở khay). Không phải lỗi code.
- Sửa: build.bat và chay.bat tự tắt justk-rs.exe đang chạy (taskkill) trước khi build; không có app chạy thì bỏ qua.
- Ảnh hưởng CPU / RAM: không. Kiểm thử: CHƯA chạy trên Windows. Còn lại: xem HANDOFF.

## 2026-12-06 - v0.0.72 (3 chấm màu, ♫ tự hiện ở đoạn nhạc, thêm nguồn tìm lời)
- Người dùng: gộp 3 icon Mini-Player / Cấu hình / Công cụ thành một thanh 3 chấm 3 màu; sau câu cuối còn đoạn nhạc thì lời tự chuyển sang icon ♫ (dòng trống); sửa "vẫn bị đè icon"; tìm lời thường không ra (ít nguồn).
- (1) tabbar.rs: viên thuốc 70 x 26 với 3 chấm (vàng = Mini-Player, xanh dương = Cấu hình, xanh lá = Công cụ), mỗi chấm có tooltip riêng; menu Cấu hình / Công cụ mở ngay dưới chấm bấm. Các icon Mini / Slots / Tool không còn dùng ở thanh tab.
- (2) lyric_view.rs: dòng ♫ ảo chèn sau câu có chữ khi dòng kế (hoặc hết bài, nếu biết độ dài) cách xa >= 4 giây sau thời gian hát ước tính (0,11 giây / ký tự + 2 giây, giới hạn 3-8 giây). Dòng ♫ thật sẵn có trong file lời thì dùng nó, không chèn thêm. Bấm dòng ♫ ảo không tua. Ước tính, không phải đo thật.
- (3) lrclib.rs: LRCLIB hỏi tối đa 5 cách song song (đủ tên; bỏ phần trong ngoặc / feat / đuôi " - ..."; chỉ nghệ sĩ đầu; chỉ tên bài); thêm nguồn NetEase Cloud Music (API công khai không chính thức, có mốc thời gian; CHƯA kiểm chứng, Claude không có mạng) tối đa 3 bài khớp tên; tối đa 40 kết quả; báo lỗi rõ khi không nguồn nào kết nối được. Tooltip nút Tìm cập nhật.
- (4) "Vẫn bị đè icon": CHƯA xử lý, cần xem ảnh mới sau khi chạy bản này (v0.0.66 đã gọi lại hide_sys_buttons khi Resized). Lượt sau: kiểm tra shell::hide_sys_buttons.
- Ảnh hưởng CPU / RAM: tìm lời thêm vài luồng ngắn khi bấm Tìm (không chạy ngầm); lời có mốc thêm vài dòng ảo (không đáng kể). CHƯA ĐO. Kiểm thử: CHƯA biên dịch.

## 2026-12-06 - v0.0.73 (sửa nạp ô cấu hình sai cỡ cửa sổ + phóng to không thu nhỏ lại được)
- Lỗi người dùng (kèm ảnh): (1) Dùng một ô cấu hình đã lưu thì cửa sổ to quá, tràn ra ngoài màn hình; (2) đang phóng to, bấm nút phóng to để khôi phục thì vẫn phóng to.
- (1) Nguyên nhân (suy ra, chưa xác minh): v0.0.69 lưu cỡ theo "điểm giao diện" nên lệch khi cỡ giao diện / tỉ lệ màn hình khác. Sửa: ô lưu điểm ảnh thật (= điểm giao diện x pixels_per_point); `WinReq::Size` ở runner đặt cỡ bằng PhysicalSize, thu phóng to trước, không vượt màn hình đang đứng, tối thiểu 900x560; bỏ qua khi khóa cửa sổ hoặc Mini-Player. Ô đã lưu bằng v0.0.69-0.0.72 lưu theo đơn vị cũ: người dùng LƯU LẠI ô một lần.
- (2) Nguyên nhân chưa rõ (lệnh Maximized(false) của egui không có tác dụng khi đang phóng to; nghi liên quan style cửa sổ do hide_sys_buttons / winit). Sửa: phóng to / khôi phục (nút và nhấp đúp thanh tab) đi qua `WinReq::ToggleMax`, runner gọi thẳng Windows `ShowWindow` (SW_RESTORE / SW_MAXIMIZE) bằng `shell::toggle_max`; hệ khác dùng winit. Acts có `toggle_max`.
- Chưa xử lý: nút hệ thống bị đè (ảnh mới cho thấy không còn nút lạ ở thanh tab bản 0.0.72; cần người dùng xác nhận lại khi phóng to).
- Ảnh hưởng CPU / RAM: không. Kiểm thử: CHƯA biên dịch / chạy.

## 2026-12-06 - v0.0.74 (sửa: nạp ô cấu hình 1 làm cửa sổ to hơn màn hình, kẹt ngoài mép)
- Lỗi người dùng (kèm 2 ảnh): nạp ô 1 thì cửa sổ tràn quá màn hình (không thấy nút phải / dưới); ô 2 bình thường.
- Nguyên nhân (suy ra từ ảnh + code, chưa chạy thử): v0.0.73 chỉ giới hạn cỡ <= màn hình nhưng KHÔNG dời vị trí; cửa sổ giữ góc trái trên cũ nên phần còn lại tràn ra ngoài. Ô 1 lưu cỡ gần bằng cả màn hình.
- Sửa (src/platform/runner.rs): `WinReq::Size` co cỡ vừa màn hình (chừa 24 px ngang, 96 px dọc cho khung + thanh tác vụ), đặt cỡ, rồi dời cửa sổ vào trong màn hình (`set_outer_position`). Lúc mở app, cỡ đã lưu cũng không vượt màn hình chính. Không đổi core/slots.rs, không đổi dữ liệu ô.
- Hoàn tác: chép lại hàm `Some(WinReq::Size ...)` bản v0.0.73 (trong .doc/TIEN_DO_FIX mục v0.0.73 có mô tả).
- Chưa làm: nút hệ thống bị đè khi phóng to (chờ ảnh mới); các trang Công cụ.
- Ảnh hưởng CPU / RAM: không. Kiểm thử: CHƯA biên dịch (Claude không có cargo); cú pháp đã đọc soát.

## 2026-12-06 - v0.0.75: trang Nghệ sĩ, phần 1 (CHƯA biên dịch)
- Làm: trang Nghệ sĩ dựng từ code cũ: ảnh, tên, thể loại, Phát / Trộn, Album, Nghệ sĩ liên quan, Giới thiệu / Thông tin cơ bản / Hành trình (mốc thời gian), Nổi bật, Danh sách bài (ảo hóa). Ctrl+V theo vị trí chuột: ảnh (clipboard / tệp / link) hoặc chữ 3 mục; chuột phải ảnh: Sao chép, Dán, Chọn ảnh từ máy, Xóa; chuột phải khung thông tin: Sao chép prompt tìm Google.
- File: library/artist_store.rs, platform/clip.rs, platform/filedlg.rs, ui/artist/*, app.rs, icon.rs (Back), Cargo.toml (image bmp; windows-sys DataExchange / Memory / KeyboardAndMouse / Controls_Dialogs).
- Bấm tên ca sĩ giờ mở trang Nghệ sĩ (trước: Thư viện lọc ca sĩ). Nhánh lọc ca sĩ (kind 0) ở lib_page.rs thành mã chết, chưa xóa.
- Ảnh hưởng CPU / RAM: ảnh nạp luồng nền, cache LRU 24; danh sách bài ảo hóa; không vẽ liên tục. Chưa đo.
- Còn lại: Cắt ảnh, Xem cách hiển thị (phần 2); tra internet tự động (chưa làm); Tìm nhanh chưa có kết quả nghệ sĩ; lưới Nghệ sĩ.


## 2026-12-06 - v0.0.76: trang Nghệ sĩ, phần 2: Cắt ảnh + Xem cách hiển thị (CHƯA biên dịch)
- Làm: hộp Cắt ảnh (5 tỉ lệ, kéo khung / 4 góc, giữ tỉ lệ neo góc đối diện, khung nhỏ nhất 5%, Hủy / Áp dụng) và hộp Xem cách hiển thị (ảnh đầy đủ + 3 cỡ, câu nhận xét vuông / không vuông), dịch từ tag_cover_crop.js; thêm 2 mục vào menu chuột phải ảnh; Esc chỉ đóng hộp.
- Sửa nhỏ: nút \"Phát\" ở trang Nghệ sĩ chữ bị tối trên nền tối (ảnh người dùng) -> chữ sáng khi nền chữ tối (artist_view.rs `pill`).
- File: ui/artist/artist_crop.rs (mới), artist_page.rs, artist_view.rs, mod.rs, library/artist_store.rs, app.rs (Esc), Cargo.toml (0.0.76).
- Ảnh hưởng CPU / RAM: hộp chỉ vẽ khi mở và khi kéo; dùng lại texture ảnh 512 px đã có; không chạy ngầm. Chưa đo.
- Kiểm thử: CHƯA biên dịch (Claude không có cargo); đã đọc soát cú pháp. Còn lại: tra internet tự động, Tìm nhanh có nghệ sĩ, lưới Nghệ sĩ, xóa nhánh lọc ca sĩ (mã chết).

## 2026-12-06 - v0.0.77: lưới Nghệ sĩ, Tìm nhanh có nghệ sĩ, nút prompt, dọn mã chết (CHƯA biên dịch)
- Người dùng: làm tiếp 1 2 3 5 + nút copy prompt; bỏ tra internet (tự nhập tay).
- (1) Ảnh tròn nghệ sĩ liên quan và bìa album ở trang Nghệ sĩ: code đã có từ v0.0.75 (thiếu ảnh chỉ vì chưa có dữ liệu ảnh); sau khi người dùng nhập dữ liệu cũ bằng chuyen_nghe_si.py thì hiện. Không sửa thêm.
- (2) Tìm nhanh: nghệ sĩ khớp tên hiện đầu kết quả (tối đa 4), bấm mở trang Nghệ sĩ. (3) Tab "Nghệ sĩ" trong Thư viện: lưới ảo hóa theo hàng, ô tìm, sắp xếp. (5) Xóa nhánh lọc ca sĩ (kind 0) ở lib_page.rs. (+) Nút "Sao chép prompt tìm Google" hiện sẵn ở trang Nghệ sĩ.
- File: ui/artist/artists_grid.rs (mới), artist_photo.rs, artist_view.rs, ui/library/lib_page.rs, ui/common/quick.rs, app.rs, Cargo.toml (0.0.77).
- Ảnh hưởng CPU / RAM: lưới chỉ dựng hàng đang thấy; ảnh 192 px, tối đa 64 texture (~9 MB), xả khi rời tab / ẩn cửa sổ; Tìm nhanh tối đa 8 ảnh 96 px. Chưa đo (cần Task Manager: cuộn lưới Nghệ sĩ).
- Kiểm thử: CHƯA biên dịch (không có cargo), đã đọc soát.

## 2026-12-06 - v0.0.78: ảnh nghệ sĩ Tìm nhanh to bằng bìa; bấm bìa nhỏ thanh phát mở Đang phát (CHƯA biên dịch)
- Người dùng (kèm ảnh): ảnh nghệ sĩ trong khung tìm nhỏ so với bìa; muốn bấm bìa nhỏ thanh phát để mở trang Đang phát.
- Sửa: quick.rs `art_row` cao ROW_H 76, ảnh tròn 56, nạp 128 px; playbar.rs vùng bấm trên bìa nhỏ (không bắt khi đang chỉnh bố cục) gửi meta kind 9; app.rs xử lý k == 9.
- File: ui/common/quick.rs, ui/common/playbar.rs, app.rs, Cargo.toml (0.0.78).
- Ảnh hưởng CPU / RAM: không đáng kể (ảnh 128 px, tối đa 8). Kiểm thử: CHƯA biên dịch, đã đọc soát.

## 2026-12-06 - v0.0.79: sửa nút Sao chép prompt, hover bìa nhỏ thanh phát, Tùy chỉnh giao diện cho mọi trang + trang Nghệ sĩ (CHƯA biên dịch)
- Người dùng: (1) rê vào bìa nhỏ ở trang khác cần hover + tooltip, ở trang Đang phát thì không tương tác; (2) bấm "Sao chép prompt" không được; (3) chưa có chế độ Tùy chỉnh giao diện và tùy chỉnh cho trang Nghệ sĩ.
- (2) Nguyên nhân: vùng chuột phải phủ cả khung thông tin được đăng ký SAU nút nên nuốt cú bấm (artist_view.rs `main_card`). Sửa: đăng ký vùng trước khung (dùng rect khung trước, `r_main`). Thêm `clip::write_text` (ghi Unicode vào clipboard Windows), dùng thay `ctx.copy_text` (còn lại là phương án dự phòng).
- (1) playbar.rs: tham số `open_ok`; khi ở trang khác: rê = viền sáng 2 px màu bìa + ảnh phóng 1,06 (hover.css app cũ), trỏ tay, tooltip "Mở trang Đang phát". Ở trang Đang phát và khi đang chỉnh bố cục: không tương tác.
- (3) Shift + ` bật Tùy chỉnh giao diện ở mọi trang có Thanh phát (trước: chỉ Đang phát); chế độ được giữ khi đổi trang (trừ Trang chủ); Esc khi đang chỉnh không đóng trang Nghệ sĩ. Trang Nghệ sĩ có 3 khối a.back / a.play / a.shuf dời + đổi cỡ (đúng danh sách ui_free.js app cũ). Ẩn mục chỉ dành cho Đang phát khi ở trang khác.
- File: platform/clip.rs, ui/artist/artist_page.rs, artist_view.rs, ui/common/playbar.rs, ui/now/free_layout.rs, app.rs, Cargo.toml (0.0.79); tài liệu: DAC_TA_TOOLTIP_ICON, BAN_DO_APP, TIEN_DO_FIX, HANDOFF.
- Ảnh hưởng CPU / RAM: hover bìa chỉ chạy hoạt ảnh 0,3 giây khi rê chuột; không vẽ liên tục. Chưa đo.
- Còn lại: khối riêng của Thư viện (n.libtree, l.mode, l.play, l.shuf, f.libtree) và các trang Công cụ chưa có trong Tùy chỉnh giao diện; layout lưu theo mã khối nên a.* nằm chung bộ với n.* / b.* (nút "Đặt lại bộ này" đặt lại tất cả).
- Kiểm thử: CHƯA biên dịch (Claude không có cargo); đã đọc soát cú pháp và luồng mượn (borrow).

## 2026-12-06 - v0.0.80: bảng Tùy chỉnh giao diện RIÊNG cho trang Nghệ sĩ (CHƯA biên dịch)
- Người dùng: bảng vẫn là mục của trang khác, chưa phải tùy chỉnh cho trang Nghệ sĩ.
- Tra app cũ: trang Nghệ sĩ có 3 khối (a.back, a.play, a.shuf), cỡ chữ vùng `artist` (ui_fs.js) và độ rộng hai cột `ly-art` (ui_layout_drag.js). Đã dựng lại: ở trang Nghệ sĩ bảng chỉ hiện Vạch căn chỉnh, Chỉnh độ rộng cột (thanh sáng giữa cột thông tin và cột Album), Hoàn tác / Làm lại, Lưới, Đặt lại, thanh Cỡ chữ trang Nghệ sĩ (70-150%); ẩn Chỉnh khung, Độ đậm khung, cỡ chữ Thanh phát / Trang.
- File: ui/now/free_layout.rs, ui/artist/artist_view.rs, app.rs, Cargo.toml (0.0.80). Lưu trong now_ui.layout (f.fsart, f.acol), không thêm trường cấu hình.
- Ảnh hưởng CPU / RAM: không. Kiểm thử: CHƯA biên dịch, đã đọc soát. Còn lại: Thư viện chưa có khối riêng. "Đặt lại bộ này" đặt lại cả cỡ chữ / cột Nghệ sĩ.

## 2026-12-06 - v0.0.81: Thư viện nhạc đợt 1 - thanh trên + hàng lọc dựng lại theo app cũ (CHƯA biên dịch)
- Người dùng (kèm 3 ảnh app cũ 3.3.12): dựng lại trang Thư viện từ code app cũ, mọi tương tác thư viện phải qua Rust; GIỮ việc mở trang Nghệ sĩ từ thư viện; chia nhỏ để không hết token.
- Kế hoạch các đợt (so lib.html + css app cũ với lib_page.rs): ĐỢT 1 (xong lượt này): thanh trên + hàng lọc. ĐỢT 2: sắp xếp đủ (Album 5 kiểu: nghệ sĩ / tên album / năm mới / năm cũ / mới thêm; Bài hát 7 kiểu), tiêu đề cột bấm để sắp xếp (TÊN BÀI, CA SĨ, ALBUM, ĐỊNH DẠNG, THỜI GIAN), chip định dạng (FLAC). ĐỢT 3: cây thư mục kiểu cũ (tiêu đề "Thư mục" thu gọn, đường nối, số bài, thư mục con, cây Danh sách phát, mũi tên thu gọn hai bên). ĐỢT 4: lưới Album (chữ đậm, ô "?" khi không album, cột A-Z, cỡ bìa liên tục) + trang một album (lib_albhero.css). ĐỢT 5: Chọn nhiều + thanh chọn, chuột phải, Tùy chỉnh giao diện riêng Thư viện (l.*, n.libtree, f.libtree).
- Đợt 1 làm: nhóm chuyển Album | Bài hát | Nghệ sĩ (viên thuốc viền mảnh cao 34, mục chọn nền nhấn, chữ đậm); Danh sách phát / Đã thích thành nút viên thuốc nhỏ; Phát / Trộn có icon, bên phải; ô tìm bo tròn có kính lúp; "Làm mới" (thay Quét lại); "Bài trùng" lên thanh trên; Bài hát: ô sắp xếp "Mặc định" ở thanh trên như ảnh 2; hàng lọc Album: sắp xếp, thập niên, chất lượng (ô bo tròn), Năm trên bìa, thanh Cỡ bìa (3 mức, chưa liên tục).
- File: ui/library/lib_widgets.rs (mới), lib_page.rs, mod.rs, Cargo.toml (0.0.81).
- Ảnh hưởng CPU / RAM: không đổi (không vẽ liên tục). Kiểm thử: CHƯA biên dịch (không có cargo), đã đọc soát. Rủi ro biên dịch: lib_widgets.rs (CornerRadius, scope_builder), lib_page.rs (mượn self trong closure lồng).

## 2026-12-06 - v0.0.82: Thư viện nhạc đợt 2 - sắp xếp đủ, tiêu đề cột bấm được, chip định dạng (CHƯA biên dịch)
- Làm theo yêu cầu "tiếp tục kế hoạch" (HANDOFF v0.0.81). Dựng TỪ CODE app cũ: lib.html (ô sắp xếp, .vl-head), lib_core.js rebuild() (7 kiểu bài), lib_albums.js sorted() (5 kiểu album), app.css + p6.css (.vl-head, .vr, lưới 48 | 2.2fr | 1.4fr | 1.4fr | 84 | 76 | 70, gap 12, lề 10, @container 900 / 620), modules/core/common.py TYPE_COL (màu chip).
- Album: 5 kiểu Theo nghệ sĩ / Theo tên album / Năm mới nhất / Năm cũ nhất / Mới thêm (năm 0 và album trống xuống cuối, hòa thì nghệ sĩ rồi tên album). Cột A-Z chỉ có khi xếp theo nghệ sĩ hoặc tên album.
- Bài hát: 7 kiểu Mặc định / Tên bài / Nghệ sĩ / Album / Định dạng / Thời lượng / Mới thêm; so tên không dấu qua core::fold. Tiêu đề cột TÊN BÀI, CA SĨ, ALBUM, ĐỊNH DẠNG, THỜI GIAN bấm: tăng dần, giảm dần, về Mặc định; cột đang xếp màu nhấn + mũi tên.
- Danh sách bài thành bảng 5 cột (bìa 42, tên, ca sĩ, album, chip định dạng, thời gian, tim); hẹp dưới 900 ẩn Album, dưới 620 ẩn Định dạng. Chip: nền theo TYPE_COL (FLAC mint, MP3 vàng...), chữ đen đậm 11.5.
- Track thêm trường `added` (ngày sửa file, serde default). Bài đã quét trước 0.0.82 có added = 0: bấm "Làm mới" để "Mới thêm" đúng.
- File: library/scan.rs, ui/library/lib_page.rs, lib_views.rs, lib_widgets.rs, Cargo.toml / Cargo.lock (0.0.82).
- Ảnh hưởng CPU / RAM: không đổi (vẽ theo yêu cầu, danh sách vẫn ảo hóa; sắp xếp chỉ chạy khi đổi bộ lọc). Kiểm thử: CHƯA biên dịch (môi trường không có cargo), đã đọc soát. Rủi ro biên dịch: lib_views.rs (SongCols, mượn self trong song_head), lib_page.rs (closure sắp xếp album / bài).
- Còn lại: đợt 3 (cây thư mục kiểu cũ), đợt 4 (lưới Album + trang một album), đợt 5 (chọn nhiều, chuột phải, Tùy chỉnh giao diện riêng Thư viện).

## 2026-12-06 - v0.0.83: sửa ô tìm đè "Làm mới" + Thư viện đợt 3 một phần (CHƯA biên dịch)
- Lỗi người dùng báo (ảnh v0.0.82): ô tìm kiếm đè lên nút "Làm mới" / "Bài trùng". Nguyên nhân (chưa xác minh trên máy): `lw::search` dùng `scope_builder` làm con trỏ hàng right_to_left lùi theo ô gõ (lệch ~36 px). Sửa: dùng `new_child` (lib_widgets.rs).
- Đợt 3 (cây thư mục, từ lib_tree.css): tiêu đề "Thư mục" cao 34 bấm thu gọn / mở (`tree_open`), mục lùi 17, đường nối chữ L bo 7, mục chọn chữ đậm, số bài mờ. CHƯA làm: thư mục con (cấp 2, ví dụ "Nội Dung..."), cây Danh sách phát, mũi tên thu gọn hai bên.
- File: ui/library/lib_widgets.rs, lib_views.rs, lib_page.rs, Cargo.toml (0.0.83). Ảnh hưởng CPU / RAM: không đổi. Kiểm thử: chưa biên dịch; rủi ro: QuadraticBezierShape::from_points_stroke (lib_views.rs).

## 2026-12-06 - v0.0.84: Thư viện đợt 3 - thư mục con cấp 2 trong cây (CHƯA biên dịch)
- Cây thư mục: thư mục con (thư mục ngay dưới thư mục cấp 1, ví dụ album dưới ca sĩ) hiện dưới thư mục đang chọn, lùi thêm 17, bấm để chỉ hiện bài của thư mục con (như ảnh app cũ: 24k.Right > Nội Dung...). Bấm "Tất cả thư mục" hoặc thư mục cha thì bỏ lọc con.
- File: ui/library/lib_page.rs (Folder.subs, tsub, sub, rebuild_folders, refilter), lib_views.rs (tree), Cargo.toml 0.0.84. CPU / RAM: không đổi. Chưa biên dịch; rủi ro: lib_page.rs rebuild_folders (mượn BTreeMap / HashMap theo &str).
- Còn lại đợt 3: cây Danh sách phát trong cột trái, mũi tên thu gọn hai bên. Sau đó đợt 4 (lưới Album + trang một album), đợt 5.

## 2026-12-06 - v0.0.85: Thư viện đợt 3 - cây Danh sách phát (CHƯA biên dịch)
- Cột trái có hai nhánh: "Thư mục" (60% chiều cao khi cả hai mở) và "Danh sách phát" (tiêu đề thu gọn, mục lùi 17, đường nối L, số bài). Bấm danh sách phát mở danh sách đó; cây giờ hiện cả khi đang ở chế độ Danh sách phát / Đã thích (bấm thư mục thì về xem Bài hát). Nút viên thuốc "Danh sách phát" ở thanh trên vẫn giữ.
- File: ui/library/lib_views.rs (tree_head, tree), lib_page.rs (pl_open, gọi tree), Cargo.toml 0.0.85. CPU / RAM: không đổi. Chưa biên dịch; rủi ro: lib_views.rs tree (mượn self + p trong ScrollArea).
- Còn lại đợt 3: mũi tên thu gọn hai bên (ẩn / hiện cả cột cây). Tiếp theo đợt 4.

## 2026-12-06 - v0.0.86: Thư viện đợt 3 (mũi tên hai bên) + đợt 4 (lưới Album, trang một album) (CHƯA biên dịch)
- Dựng từ code app cũ: css/home/home_dots.css + js/home/home_dots.js (`.tb-edge`), css/library/lib_albums.css + js/library/lib_albums.js, css/library/lib_albhero.css + js/library/lib_albhero.js, js/library/lib_core.js (chữ đếm bài).
- (1) Mũi tên hai mép: nút tròn 30 (trái 6, phải 12, giữa chiều cao) chuyển trang trước / kế tiếp xoay vòng 5 trang, tooltip "Trang trước: <tên>". File mới ui/common/edge_nav.rs; gọi trong app.rs.
- (2) Lưới Album: cột tự chia theo cỡ bìa (khoảng cách 14 x 18, thẻ đệm 8), tên đậm, ô "?" khi chưa có bìa, nhãn năm góc TRÊN trái, nút phát tròn góc dưới phải khi rê chuột, ghi " · N bài" chỉ khi > 1, cột A-Z căn giữa dọc. Cỡ bìa liên tục 110-260 (mặc định 150): cấu hình `cover_sz` (0-2) đổi thành `cover_px`; giá trị cũ bị bỏ qua, về mặc định 150.
- (3) Trang một album: đầu trang kiểu Tidal (nền bìa mờ dần, nút "Album", bìa 120-200, tên 22-34, nghệ sĩ bấm mở trang Nghệ sĩ, "N BÀI (m:ss)", năm + LOSSLESS / LOSSY, Phát / Trộn cao 40). Thông số tính sẵn trong `make_hero` (lib_page.rs) khi lọc; vẽ ở `album_hero` (lib_views.rs).
- (4) Giống app cũ: hàng lọc (sắp xếp, thập niên, chất lượng, Năm trên bìa, Cỡ bìa) CHỈ ở lưới Album; Thập niên / Chất lượng chỉ áp cho lưới Album; bỏ nút "Đã thích" ở hàng lọc (đã có nút Đã thích trên thanh trên) và trường `only_fav`; chữ đếm "x / tổng bài" khi đang lọc.
- (5) lib_widgets.rs: thêm `pill_pad` (đệm chỉnh được), `on_text` công khai.
- Ghi chú: bìa trong lưới / đầu trang vẫn vuông góc (bo góc ảnh chưa làm, tránh rủi ro biên dịch); nền bìa mờ là ảnh nhỏ phóng to nội suy, không blur thật (B3.5). Cargo.lock ghi 0.0.74 từ trước, nay đồng bộ 0.0.86.
- Ảnh hưởng CPU / RAM: không đổi (lưới vẫn ảo hóa; hero thêm một mesh 6 đỉnh khi đang xem album; mũi tên chỉ vẽ khi có sự kiện). Kiểm thử: CHƯA biên dịch (môi trường không có cargo), đã đọc soát và kiểm tra cân bằng ngoặc. Rủi ro biên dịch: lib_views.rs `album_hero` (egui::epaint::Mesh / Vertex, `ui.new_child`, `Shape::mesh`), edge_nav.rs (`Area`, `content_rect`).
- Còn lại: đợt 5 (chọn nhiều + thanh chọn, chuột phải đủ kiểu, Tùy chỉnh giao diện riêng Thư viện l.mode / l.play / l.shuf / n.libtree / f.libtree), bo góc bìa, ghi nhớ bố cục cây thu gọn.

## 2026-12-06 - v0.0.87: sửa lỗi biên dịch v0.0.86
- Người dùng build v0.0.86: chỉ 1 lỗi E0689 ở ui/common/edge_nav.rs (`a.max` kiểu số chưa rõ). Sửa: `let a: f32`. Các file khác (lib_views.rs, lib_page.rs) biên dịch qua bước kiểm tra kiểu của rustc đến lỗi này; CHƯA xác nhận build đầy đủ lần nữa. Cargo.lock được cargo tự cập nhật trên máy người dùng.
- Ảnh hưởng CPU / RAM: không đổi.

## 2026-12-06 - v0.0.88: sửa theo thử v0.0.87 (CHƯA biên dịch)
- Bìa không méo: `lw::cover_uv` cắt giữa hình vuông cho bìa lưới / đầu trang / danh sách bài; nền mờ đầu trang cắt giữa theo tỉ lệ (trước đây kéo giãn).
- Mũi tên hai mép chỉ hiện khi rê chuột vào 70 px sát mép bên đó (edge_nav.rs).
- Núm thanh Cỡ bìa: tròn nhỏ, thanh mảnh (lib_page.rs `sort_row`). Nhãn năm trên bìa dùng màu nền / chữ chung (pal.line / pal.text), không còn đen.
- Phân loại: 1 bài = Single, tên có chữ EP = EP, còn lại Album (`kind_of`): lưới ghi "Nghệ sĩ · Single", đầu trang ghi "SINGLE · 1 BÀI (m:ss)". EP chỉ nhận theo tên (Chưa xác minh quy tắc khác).
- Danh sách bài: bấm tên ca sĩ (nghệ sĩ đầu tiên) mở trang Nghệ sĩ; bấm tên album mở trang album (bỏ lọc thư mục / tìm kiếm); gạch chân khi rê chuột. Tooltip: "Mở trang nghệ sĩ <tên>", "Mở <album>".
- CPU / RAM: không đổi. Rủi ro biên dịch: lib_views.rs closure `link` trong `song_list`, lib_page.rs `ui.scope` quanh Slider.

## 2026-12-06 - v0.0.89: sửa theo thử v0.0.88 (CHƯA biên dịch)
- Người dùng (kèm 2 ảnh: Rust bị vỡ hạt, app cũ mịn): (1) nền đầu trang album bị bể vỡ; (2) nhãn năm trên bìa phải là NÚT bấm; (3) "91 album · 298 bài" sai vì bài lẻ tag album trùng tên bài; (4) nhiều nghệ sĩ bị gộp bấm chung; (5) cuộn chậm và nặng.
- (1) Nguyên nhân: nền lấy ảnh 200 px cắt một dải mỏng rồi phóng to ~7 lần. Sửa: `library/thumbs.rs` tính sẵn ảnh nền mờ 24x24 (trung bình vùng + làm mịn 3x3, ở luồng nền), `Thumbs::blur()`; `lib_views.rs album_hero` vẽ thẻ bo góc 22 phủ trọn ảnh mờ (như ảnh app cũ), lề nội dung 28.
- (2) Nhãn năm: bấm = chỉ hiện album năm đó (`year_f`, lib_page.rs), rê chuột đổi màu nhấn + tooltip; hàng lọc hiện chip "Năm 2024 ✕" bấm để bỏ lọc.
- (3) Chữ đếm: "N album · M single · K bài" (album 1 bài = Single, không tính vào số album).
- (4) `lw::artist_parts` tách theo , ; & / feat. ft. x vs; mỗi tên là chữ bấm riêng (gạch chân riêng, tooltip riêng), dấu nối không bấm.
- (5) Cuộn: lăn chuột x2,5 (app.rs, trừ khi giữ Ctrl/Shift/Alt); hàng chờ ảnh bìa LIFO tối đa 40 (ô đang nhìn thấy giải mã trước, ô đã cuộn qua bị bỏ).
- File: library/thumbs.rs, ui/library/lib_views.rs, lib_page.rs, lib_widgets.rs, app.rs, Cargo.toml / Cargo.lock (0.0.89).
- Ảnh hưởng CPU / RAM: +1 texture 24x24 (~2 KB) mỗi bìa trong cache (LRU 16); thêm 576 phép trung bình ở luồng nền / bìa; cuộn nhẹ hơn nhờ bỏ giải mã bìa thừa. Chưa đo (B3.7): cần đo cuộn Thư viện > Bài hát.
- Kiểm thử: CHƯA biên dịch (không có cargo), đã đọc soát, cân bằng ngoặc khớp bản gốc. Rủi ro: thumbs.rs (closure thread loop, MutexGuard), lib_views.rs (egui::Image::tint / corner_radius).
- Còn lại: bìa trùng bị giải mã nhiều lần (mỗi bài một lần, chưa gộp theo album); đợt 5 Thư viện.

## 2026-12-06 - v0.0.90: đính chính nút "Năm trên bìa" + cache ảnh bìa trên đĩa (CHƯA biên dịch)
- ĐÍNH CHÍNH v0.0.89 mục (2): người dùng KHÔNG muốn lọc theo năm và KHÔNG thích nút "Năm trên bìa" bật lên thành khung đen. Đã bỏ: lọc năm (`year_f`), chip "Năm 2024 ✕", nhãn năm bấm được. Nhãn năm trên bìa chỉ để xem.
- Nút "Năm trên bìa" nay là nút bật/tắt nhẹ `lw::soft_toggle` (lib_widgets.rs): tắt = nền mờ như ô bên cạnh; bật = nền sáng hơn + chữ đậm + chấm nhỏ, KHÔNG nền đen.
- Cuộn tốn CPU (~40%): nguyên nhân là mỗi lần cuộn lại phải giải mã ảnh bìa gốc to trong file nhạc. Sửa: `library/thumbs.rs load_cached` lưu bìa 200 px thành JPEG nhỏ (~10 KB) ở `data/thumbs/` (khóa = đường dẫn + dung lượng + ngày sửa file; bài không có bìa lưu dấu .none). Lần cuộn sau chỉ đọc JPEG nhỏ; lần đầu vẫn giải mã 1 lần.
- File: library/thumbs.rs, ui/library/lib_page.rs, lib_views.rs, lib_widgets.rs, DAC_TA_TOOLTIP_ICON.md, Cargo.toml / Cargo.lock (0.0.90).
- Ảnh hưởng CPU / RAM: lần cuộn đầu như cũ (giải mã + ghi đĩa), các lần sau giảm mạnh; đĩa tăng ~10 KB / bìa; RAM không đổi. Chưa đo (B3.7): đo cuộn Thư viện lần 1 và lần 2.
- Kiểm thử: CHƯA biên dịch (không có cargo). Rủi ro: thumbs.rs (`JpegEncoder::encode`, `ExtendedColorType`, `Hash` của SystemTime), lib_widgets.rs soft_toggle.
- Còn lại: nếu vẫn nặng, gộp giải mã theo album, giảm THUMB_PX; đợt 5 Thư viện.

## 2026-12-06 - v0.0.91: Tùy chỉnh giao diện cho Thư viện + cỡ chữ từng trang trong Cài đặt (CHƯA biên dịch)
- Theo app cũ (ui_free.js): trang Thư viện nhạc nay có chế độ Tùy chỉnh giao diện. Khối mới: `n.libtree` (cây thư mục: kéo dời, kéo chấm góc đổi dài / hẹp / rộng, mã lưu `f.libtree`; chỗ dành cho cột đổi theo độ rộng), trang album: `l.back` (nút Album), `l.cov` (bìa), `l.play`, `l.shuf` (dời / đổi cỡ).
- Cỡ chữ từng khu vực có ô trong Cài đặt đúng trang: Thư viện nhạc (`f.fslib`, mới), Nghệ sĩ (`f.fsart`, mục mới), Đang phát và Thanh phát (đã có). Bảng Tùy chỉnh ở Thư viện có thêm ô cỡ chữ Thư viện; hai nơi cùng ghi một khóa nên luôn khớp (`settings_win.rs fs_row`).
- Cài đặt > Thư viện nhạc có nút Tùy chỉnh giao diện / Đặt lại bố cục; app.rs mở chế độ chỉnh ở trang do Cài đặt đặt (cfg.page), không ép sang Đang phát.
- Trang Nghệ sĩ: đã có Chỉnh độ rộng cột (f.acol) từ trước; không đổi, cần người dùng thử lại.
- Chưa làm (không có trang): cỡ chữ Trang chủ, Lịch sử, Tag / Cắt / Tổ chức / Tải nhạc.
- File: ui/now/free_layout.rs, app.rs, ui/settings/settings_win.rs, ui/library/lib_page.rs, lib_views.rs, Cargo.toml / Cargo.lock (0.0.91), tài liệu.
- Ảnh hưởng CPU / RAM: không đổi (chỉ vẽ thêm khung khi đang ở chế độ chỉnh). Kiểm thử: CHƯA biên dịch (không có cargo); rủi ro: lib_page.rs (new_child cho cây), lib_views.rs album_hero (hpill, xf).

## 2026-12-06 - v0.0.92: sửa tên album bị cắt, nền ảnh mờ mất, 3 chế độ đầu ra (CHƯA biên dịch)
- Tên album (đầu trang album) mất chân chữ (g, y): khung cắt chữ cao 1.3 lần cỡ chữ => nâng 1.7 (`lib_views.rs album_hero`).
- Nền ảnh mờ mất: ảnh mờ 24x24 nằm trong LRU 16, cuộn lưới Album nạp nhiều bìa nên bị đẩy ra trong khi bìa còn trong cache => trang album không có nền. Sửa: `thumbs.rs blur()` xin nạp lại khi thiếu (từ cache đĩa, nhẹ).
- Kiểm tra mã DSP (đọc code, CHƯA nghe thử): Gapless (nối sẵn bài kế vào Sink, `Cmd::Preload`), Crossfade (Sink thứ hai + hệ số âm lượng, `Cmd::Cross`, ưu tiên hơn Gapless), ReplayGain (đọc tag Track / Album, nhân vào âm lượng bài kế, `dsp::replaygain_lin`), Crossfeed + EQ (`EqSource` bọc nguồn) đều NỐI THẬT vào đường phát. Chưa xác minh bằng tai / đo.
- 3 chế độ đầu ra theo app cũ (audio_center.js audioModes): `cfg.audio_mode` 0 Bit-Perfect / 1 Exclusive + DSP / 2 Shared (mặc định). Bit-Perfect (`Player.locked`) bỏ qua EQ, Crossfeed, ReplayGain, Crossfade, âm lượng phần mềm (=100%); cài đặt vẫn giữ. Bấm chọn ở Trung tâm âm thanh > 02. Exclusive THẬT chưa có: cpal không hỗ trợ, cần thư viện WASAPI mới (chờ người dùng duyệt); thiết bị vẫn phát Shared.
- File: ui/library/lib_views.rs, library/thumbs.rs, core/config.rs, player.rs, ui/audio/actions.rs, audio_center.rs, app.rs, Cargo.toml / Cargo.lock (0.0.92).
- Ảnh hưởng CPU / RAM: không đáng kể. Kiểm thử: CHƯA biên dịch; rủi ro: app.rs (`let mut app`?), audio_center.rs (ngoặc thẻ 02).

## 2026-12-06 - v0.4.9: nền album theo app cũ, nút mềm thư viện, bảng tùy chỉnh kéo được, ĐÍNH CHÍNH số phiên bản (CHƯA biên dịch)
- ĐÍNH CHÍNH phiên bản: các bản 0.0.21 - 0.0.92 vi phạm luật B6 (Z tối đa 20 rồi tăng Y, Z về 0). Đếm lại 92 lượt: 0.0.1-0.0.20 (20) + 0.1.x, 0.2.x, 0.3.x (21 mỗi Y) + 0.4.0-0.4.8 = lượt 92. Bản này = 0.4.9. Lịch sử cũ giữ nguyên; QUY_TAC B6 đã làm rõ.
- Nền đầu trang album: làm lại theo `.ah-bg` (css/library/lib_albhero.css): ảnh bìa mờ phủ thẻ nới 30 px, cắt giữa kiểu cover (trước kéo giãn méo nên ra sọc), tối 55% / độ đục 90% (giao diện sáng: 110% / 45%), mờ dần xuống đáy (mask 45% -> 0), bo góc 22 bằng lưới đỉnh (`lib_views.rs album_hero`). Chưa làm saturate 1.2 và blur 34 thật (dùng ảnh mờ 24x24 có sẵn).
- Nút Thư viện (Danh sách phát, Đã thích, Bài trùng, Làm mới, Phát, Trộn, nút trang album): bỏ viền nổi, dùng nền mềm cùng tông các ô lọc (`lw::soft_alpha`); đang bật = nền sáng hơn. Khung Album | Bài hát | Nghệ sĩ giữ nguyên.
- Bảng hướng dẫn của Tùy chỉnh giao diện: kéo dời được (Area movable, vị trí mặc định giữa-đáy trang, rộng tối đa 760) như app cũ.
- File: ui/library/lib_views.rs, lib_widgets.rs, ui/now/free_layout.rs, Cargo.toml / Cargo.lock (0.4.9), QUY_TAC.md, tài liệu.
- Ảnh hưởng CPU / RAM: không đáng kể (lưới ~20 đỉnh mỗi khung ở trang album). Kiểm thử: CHƯA biên dịch; rủi ro: lib_views.rs (egui::Mesh / epaint::Vertex).

## 2026-12-06 - v0.4.10: Thư viện đợt 2 (CHƯA biên dịch)
- Lượt này làm 5 việc; phần còn lại người dùng yêu cầu ghi ở HANDOFF mục 2.
- Nhóm Album | Bài hát | Nghệ sĩ: bỏ viền, mỗi mục là nút mềm (lw::seg, cùng `soft_alpha` với các nút khác).
- Vào Thư viện mặc định ở "Bài hát" (lib_page.rs, mode khởi tạo = Song).
- Tab Nghệ sĩ: ô tổng hiện số nghệ sĩ ("N nghệ sĩ" hoặc "x / N nghệ sĩ" khi đang lọc) thay vì tổng bài (ArtistsGrid::counts). Sửa logic sai.
- Ô tổng (album / bài / nghệ sĩ): thành viên thuốc nền mềm nhạt, chữ nhỏ mờ (`lw::chip`), cùng tông các nút.
- Gạch mỏng dọc giữa cột cây thư mục + danh sách phát và nội dung trang; Tùy chỉnh giao diện dời / đổi dài được (khối `n.libdiv`, mã `f.libdiv`); Đặt lại bố cục cũng xóa khối này.
- File: ui/library/lib_widgets.rs, lib_page.rs, ui/artist/artists_grid.rs, ui/now/free_layout.rs, ui/settings/settings_win.rs, Cargo.toml / Cargo.lock (0.4.10).
- Ảnh hưởng CPU / RAM: không đáng kể. Kiểm thử: CHƯA biên dịch; rủi ro: lib_page.rs (khối gạch ngăn trong horizontal_top).

## 2026-12-06 - v0.4.11: Thư viện đợt 3 - mọi nút hàng đầu + hàng lọc kéo dời / đổi cỡ được (CHƯA biên dịch)
- Làm việc 1 của HANDOFF (Tùy chỉnh giao diện Thư viện). Hàng đầu và hàng lọc đổi từ bố cục tự chảy sang xếp tay theo ô tự nhiên; mỗi nút gọi `Free::xf` / `xf_wh` (như `hpill` / album_hero) nên kéo dời, kéo chấm góc, lăn chuột đổi cỡ, phím mũi tên / + - đều dùng được; Đặt lại nút / bộ xóa cả mã f.* đi kèm.
- Khối mới, hàng đầu: `l.psl` Danh sách phát, `l.fav` Đã thích, `l.cnt` ô tổng, `l.shuf` Trộn, `l.play` Phát, `l.rf` Làm mới, `l.dup` Bài trùng (nút + chip: dời và đổi cỡ cả chữ); `l.sort` Sắp xếp bài (mã f.lsort), `l.q` ô Tìm (f.lq): dời + đổi dài / cỡ.
- Hàng lọc (lưới Album, tự xuống dòng khi hết chỗ): `l.asort` Sắp xếp album (f.lasort), `l.dec` Thập niên (f.ldec), `l.qual` Chất lượng (f.lqual), `l.year` Năm trên bìa, `l.csz` Cỡ bìa (f.lcsz): ô chọn / thanh trượt chỉ dời + đổi DÀI-NGẮN (chữ giữ cỡ, do ComboBox của egui không co chữ).
- Giữ nguyên: nhóm Album | Bài hát | Nghệ sĩ (không nằm trong danh sách yêu cầu), logic lọc / sắp xếp, tooltip từng nút (A5.1), tên khối hiện trong tooltip chế độ chỉnh.
- File: ui/library/lib_widgets.rs (pill_w / pill_at / chip_w / chip_at / toggle_w / toggle_at / search_at), lib_page.rs (hàng đầu, `sort_row`, `sort_combo(w)`, `combo_w`), ui/now/free_layout.rs (frame_of, no_wheel, wh_key), Cargo.toml / Cargo.lock (0.4.11).
- Ảnh hưởng CPU / RAM: không đáng kể (vài chục khối nhỏ, chỉ tính khi vẽ). Kiểm thử: CHƯA biên dịch (không có cargo trong môi trường Claude); đã kiểm cân ngoặc 3 file. Rủi ro biên dịch: lib_page.rs (closure `sub` / `at` trong `sort_row`, `ComboBox::width`), lib_widgets.rs (`search_at`).
- Còn lại: việc 2-6 của HANDOFF (cỡ chữ riêng từng khu, độ đậm chữ, WASAPI Exclusive, đo CPU, Thư viện đợt 5).

## 2026-12-06 - v0.4.12: cỡ chữ riêng từng khu - đợt 1 Thư viện (CHƯA biên dịch)
- Việc 1 mới của HANDOFF (người dùng nhấn mạnh: làm cho TỪNG KHU CỦA CẢ APP, không riêng Thư viện). Không tìm thấy `ly_fs` trong code app cũ (tra toàn bộ web/ + modules/); dùng cơ chế sẵn có `theme::set_fs` (cỡ chữ vùng) đặt trước khi vẽ từng khu.
- Đợt 1 = Thư viện chia 3 khu, nhân thêm lên cỡ cả trang (f.fslib): hàng nút `f.fslrow`, cây thư mục `f.fsltree`, danh sách / lưới / trang album `f.fslist`. Ô chỉnh nằm Cài đặt > Thư viện nhạc (`fs_row`, lưu cfg.now_ui.layout). Thêm `theme::fs_get()`; `lib_page.rs ui()` đặt cỡ từng khu rồi trả lại cỡ gốc (kể cả nhánh return sớm).
- Chưa làm (đợt sau): khu của trang Đang phát (tên bài, tab, thông số), Thanh phát (tên bài, thời gian), Nghệ sĩ (thông tin, danh sách bài), thanh tab (ghi chú: tabbar.rs dùng FontId thô, chưa theo `fz`, cần đổi trước), cửa sổ Cài đặt / menu.
- File: ui/common/theme.rs, ui/library/lib_page.rs, ui/settings/settings_win.rs, Cargo.toml / Cargo.lock (0.4.12). Ảnh hưởng CPU / RAM: không. Kiểm thử: CHƯA biên dịch.

## 2026-12-06 - v0.4.13: cỡ chữ riêng từng khu - đợt 2 Đang phát + Thanh phát (CHƯA biên dịch)
- Trang Đang phát thêm 3 khu (nhân thêm lên cỡ cả trang fs_now): cụm thông số dưới bìa `f.fsnspec`, tên bài / nghệ sĩ / album `f.fsntitle`, hàng tab `f.fsntab` (lời bài hát vẫn cỡ riêng). Thanh phát thêm 2 khu (nhân lên fs_bar): cụm tên bài + nghệ sĩ `f.fsbmeta`, số thời gian `f.fsbtime`.
- Cơ chế: `theme::set_zone(base, delta)` đặt cỡ khu rồi trả lại `base` cuối khu (now_page.rs, playbar.rs); ô chỉnh ở Cài đặt > Đang phát và > Thanh phát (`fs_row`).
- Còn lại: trang Nghệ sĩ, thanh tab (tabbar.rs dùng FontId thô), cửa sổ Cài đặt / menu.
- File: ui/common/theme.rs, playbar.rs, ui/now/now_page.rs, ui/settings/settings_win.rs, Cargo.toml / Cargo.lock (0.4.13). CPU / RAM: không. Kiểm thử: CHƯA biên dịch (rủi ro: now_page.rs, playbar.rs chèn set_zone giữa hàm dài).

## 2026-12-06 - v0.4.14: cỡ chữ riêng từng khu - đợt 3 Nghệ sĩ + thanh tab (CHƯA biên dịch)
- Nghệ sĩ: 3 khu nhân thêm lên f.fsart: đầu trang `f.fsahero`, cột thông tin `f.fsamain`, cột Album / bài `f.fsaside` (artist_view.rs `body`). Thanh tab: `f.fstab` (app.rs đặt quanh `tabbar::show`; tabbar.rs đổi 2 FontId thô sang `fz`; icon không đổi cỡ). Ô chỉnh: Cài đặt > Nghệ sĩ và > Giao diện chung.
- Còn lại: cửa sổ Cài đặt / menu / hộp thoại (chưa có yêu cầu riêng). Sau đó: độ đậm chữ từng khu.
- File: ui/artist/artist_view.rs, ui/common/tabbar.rs, app.rs, ui/settings/settings_win.rs, Cargo.toml / Cargo.lock (0.4.14). CPU / RAM: không. Kiểm thử: CHƯA biên dịch.

## 2026-12-06 - v0.4.15: Thư viện bớt ngốn CPU + gộp 3 nút vào một khung (CHƯA biên dịch)
- Nguyên nhân CPU (đọc code, CHƯA đo): (1) nút Làm mới xóa hết bài + xóa hết bìa rồi quét lại từ đầu, mỗi 50 bài lại dựng lại cây / album / nghệ sĩ; (2) lưới Nghệ sĩ xả hết ảnh mỗi lần vào tab nên giải mã lại hàng chục ảnh.
- Sửa: quét lại TĂNG DẦN (library/scan.rs `spawn(dir, ctx, known)`): chỉ liệt kê thư mục + so (ngày sửa, dung lượng) với danh sách đang có (`Track.size` mới); file chưa đổi dùng lại nguyên, chỉ đọc tag file mới / đổi; gửi MỘT lần `ScanMsg::Full(tracks, changed)`; không đổi gì thì app không làm gì (không dựng lại, không soi lại, không ghi cache). Có đổi thì `Player::replace_tracks` giữ nhạc đang phát. Quét lần đầu vẫn hiện dần nhưng lô 200 bài (trước 50). Luồng quét chạy mức nền. Không còn `thumbs.clear()` khi quét lại.
- Lưới Nghệ sĩ (ui/artist/artists_grid.rs): bỏ xả ảnh mỗi lần vào tab; chỉ nạp lại khi ảnh nghệ sĩ thật sự đổi (`artist_store::photo_ver()` tăng khi lưu / cắt / xóa ảnh); cache 64 -> 96 ảnh.
- Giao diện Thư viện: Album / Bài hát / Nghệ sĩ nằm trong MỘT khung chung kiểu mềm (lib_widgets.rs `seg`); BỎ nút Danh sách phát, nút Đã thích và ô tổng bài (xóa `chip`, `chip_w`, `chip_at`, khối kéo `l.psl` / `l.fav` / `l.cnt`). Chế độ Lists / Liked trong lib_page.rs còn trong mã nhưng chưa có đường vào (chờ người dùng quyết định bỏ hẳn hay đưa chỗ khác).
- File: library/scan.rs, player.rs, app.rs, library/artist_store.rs, ui/artist/artists_grid.rs, ui/library/lib_widgets.rs, ui/library/lib_page.rs, Cargo.toml / Cargo.lock (0.4.15).
- Ảnh hưởng CPU / RAM: kỳ vọng giảm mạnh khi bấm Làm mới và khi chuyển tab Nghệ sĩ; CHƯA đo. Cách đo: Task Manager lúc (a) bấm Làm mới khi không có file mới, (b) chuyển Album > Bài hát > Nghệ sĩ qua lại, (c) cuộn lưới Nghệ sĩ.
- Còn nghi vấn: chuyển Album <-> Bài hát vẫn lọc + sắp xếp lại danh sách (mỗi lần O(số bài)); nếu vẫn tốn CPU sau khi đo thì cache kết quả theo chế độ. Kiểm thử: CHƯA biên dịch.

## 2026-12-06 - v0.4.16: giảm CPU soi phổ khi xem + lưới Nghệ sĩ (CHƯA biên dịch)
- Người dùng đo v0.4.15 (Task Manager): cuộn lưới Nghệ sĩ ~10%, rê chuột trong danh sách ~10%, soi phổ bài WAV khi bấm xem ~16%, yên chuột thấp. Chưa xác minh nguyên nhân cuộn / rê chuột (không có công cụ đo); soi phổ là do chạy hết một lõi.
- Sửa: audio/analyze.rs `Pace::rest(bg)`: soi phổ do người dùng bấm xem cũng nghỉ hệ số 1 (~50% một lõi), áp cả vòng vẽ phổ đồ `spectrogram(x, bg)`; soi nền giữ BG_FACTOR. Đổi lại phổ ra chậm hơn khoảng 2 lần.
- ui/artist/artists_grid.rs: chỉ tạo chuỗi tooltip cho ô đang rê chuột (trước mọi ô mỗi khung hình).
- CPU / RAM: kỳ vọng soi phổ ~8%; cuộn / rê chuột chưa chắc giảm, cần đo lại. Nghi vấn còn mở: vẽ lại toàn cửa sổ mỗi khung khi cuộn (nền Mica trong suốt + SwapInterval::Wait) - thử tắt Mica trong Cài đặt rồi đo lại để biết có phải do Mica.
- File: audio/analyze.rs, ui/artist/artists_grid.rs, Cargo.toml / Cargo.lock (0.4.16).

## 2026-12-06 - v0.4.17: cache đĩa ảnh nghệ sĩ + nghỉ nhiều hơn khi soi phổ (CHƯA biên dịch)
- Người dùng đo v0.4.16 (đã TẮT Mica): cuộn + rê chuột danh sách bài hát đỉnh 15% (lần đầu), thường 2-12%; danh sách nghệ sĩ đỉnh 13% (lần đầu), thường 8-12%; soi phổ lúc chờ ~16%. Tắt Mica không hết => không phải do Mica. Chưa có profiler; giả thuyết: giải mã ảnh ở luồng nền (lần đầu cao, về sau thấp).
- Sửa: ui/artist/artist_photo.rs `load`: cache ĐĨA data/artthumbs/<khóa>_<px>.jpg cho ảnh <= 256 px (lưới Nghệ sĩ), làm lại khi ảnh gốc mới hơn; lưới giữ 160 ảnh (trước 96, cuộn hết 127 nghệ sĩ không bị đẩy ra). audio/analyze.rs: soi phổ khi xem nghỉ hệ số 2 (~33% một lõi) thay vì 1.
- CPU / RAM: kỳ vọng cuộn Nghệ sĩ lần 2 trở đi thấp rõ; lần đầu vẫn tốn (tạo cache). RAM lưới Nghệ sĩ tăng tối đa ~24 MB. CHƯA đo.
- Nghi vấn còn mở: cuộn danh sách bài hát vẫn 2-12% (giải mã bìa nền + vẽ lại cả trang). Bước kế: đo bằng bộ đếm thời gian khung hình trong app nếu vẫn cao. File: artist_photo.rs, artists_grid.rs, analyze.rs, Cargo.toml / Cargo.lock (0.4.17).

## 2026-12-06 - v0.4.18: NHỚ kết quả soi phổ từng bài ra đĩa (CHƯA biên dịch)
- Vấn đề (người dùng, 2026-12-06): mở bài chưa nằm trong 6 bài vừa xem thì giải mã + FFT lại, ~16% CPU; chỉ Cutoff / DR / RG được nhớ (techcache.json), phổ đồ / đường cong / bit không. Lỗi thiết kế của lượt trước: thiếu bộ nhớ đĩa cho Report.
- Sửa: library/speccache.rs (mới) `analyze_cached`: lưu data/specs/<mã>.json (Report, bỏ spg) + <mã>.png (phổ đồ), khóa = phiên bản + đường dẫn + dung lượng + ngày sửa file (đổi file thì tự soi lại); có rồi thì trả ngay. Dùng ở luồng soi phổ trang Đang phát (now_page.rs) và quét nền (techscan.rs; quét nền chỉ lưu phần không có phổ đồ, phổ đồ lưu lần đầu bấm tab Phổ đồ). Nút Soi lại xóa bản nhớ (`forget`). analyze.rs: Report / Verdict thêm serde (spg `#[serde(skip)]`).
- CPU / RAM: lần đầu mỗi bài vẫn soi; từ lần hai (kể cả sau khi tắt mở app) gần 0. Đĩa: vài chục KB / bài (PNG phổ đồ lớn nhất). Tăng VER trong speccache.rs khi đổi cách tính. CHƯA đo.
- File: library/speccache.rs, library/mod.rs, library/techscan.rs, ui/now/now_page.rs, audio/analyze.rs, Cargo.toml / Cargo.lock (0.4.18). Chưa cài 0.4.17 vẫn dùng được: update.py luôn đủ src/.

## 2026-12-06 - v0.4.19: ghi quy tắc hiệu năng mới + khung đo CPU (CHƯA biên dịch)
- Người dùng hỏi nguyên nhân thất thoát CPU (soi phổ / ảnh / quét tính lại) và duyệt đề xuất khắc phục. Nguyên nhân: B3 chỉ có cache bộ nhớ, thiếu điều khoản cache đĩa, không xả cache khi đổi tab, quét tăng dần; đo CPU chỉ là hướng dẫn cho người dùng sau khi giao; mỗi lượt chỉ nhìn tính năng của lượt đó.
- QUY_TAC.md B3.8-B3.12 (mới): tính một lần lưu ra đĩa; không xả cache khi đổi tab; quét lại tăng dần; mỗi tính năng nặng ghi dòng "tính khi nào / lưu ở đâu / tính lại khi nào"; ~5 lượt có 1 lượt chỉ rà hiệu năng toàn app. (Quy tắc chung Phần A không đổi.)
- Khung đo: platform/perf.rs (mới), runner.rs đo ms giao diện + vẽ mỗi khung, app.rs / keymap.rs `PERF_KEY` Ctrl+Shift+P: CPU % (như Task Manager), khung/giây, ms giao diện + vẽ, khung chậm nhất, cập nhật mỗi giây. Tắt mặc định, tắt thì không tốn gì. Chỉ Windows đo được CPU (hệ khác = 0).
- Chưa làm: rà danh sách bài hát (cuộn 2-12%): chờ số đo từ khung đo mới để biết tốn ở giao diện hay vẽ, không đoán nữa. File: platform/perf.rs, platform/mod.rs, platform/runner.rs, input/keymap.rs, app.rs, QUY_TAC.md, DAC_TA_TINH_NANG.md, Cargo.toml / Cargo.lock (0.4.19). CHƯA biên dịch.

## 2026-12-06 - v0.4.20: soi phổ hiện nhanh hơn + soi sẵn cả thư viện (CHƯA biên dịch)
- Số đo khung đo v0.4.19 (người dùng chụp, bản đã tắt Mica): cuộn danh sách bài hát CPU 8.5%, lưới Nghệ sĩ 4.6%, 60 khung/s; giao diện 0.7-1.2 ms, vẽ + swap 13.6-15.1 ms / khung (phần lớn là chờ đồng bộ dọc 60 Hz, KHÔNG phải CPU thật); khung chậm nhất 17-84 ms (84 ms lúc mở bài mới). Cache đĩa đã làm CPU cuộn giảm so với 10-15% trước đó. Người dùng chê "Xem phổ" hiện lâu (bài chưa có bản nhớ).
- Nguyên nhân chậm: luồng soi phổ chạy MỨC NỀN Windows + nghỉ hệ số 2 => chậm ~3 lần; bài chưa soi trước đó (techcache có nhưng chưa có bản nhớ phổ) phải soi lúc bấm.
- Sửa: soi do người dùng bấm xem chạy mức thường (`shell::normal_priority`) + nghỉ hệ số 1; quét nền (techscan.rs) giờ cũng soi cả bài đã có techcache mà chưa có bản nhớ phổ (`speccache::has`) => một lần chạy nền sau khi cài, xong thì MỌI bài mở Xem phổ ngay (trừ hình phổ đồ lần đầu). Thanh tab hiện "Quét thông số x/y" trong lúc đó.
- Tính khi nào: lần đầu nền / lần đầu bấm; lưu data/specs; tính lại khi file đổi hoặc nút Soi lại. CPU: nền ~33% một lõi (10% khi đang phát) chỉ một lần; bấm xem ~50% một lõi trong vài giây.
- Nghi vấn mở: CPU cuộn 5-8% có thể do trình điều khiển đồ họa chờ đồng bộ dọc (SwapInterval::Wait) - chưa xác minh; thử SwapInterval::DontWait + tự giới hạn 60 khung ở lượt rà hiệu năng. File: platform/shell.rs, ui/now/now_page.rs, library/speccache.rs, library/techscan.rs, audio/analyze.rs, Cargo.toml / Cargo.lock (0.4.20; lượt kế 0.5.0).

## 2026-12-06 - v0.5.0 (lượt RÀ HIỆU NĂNG theo B3.12: đo đúng CPU + bớt RAM / giành CPU khi quét thông số)
- Người dùng hỏi: app có tốn CPU hơn MotlySCL không; số CPU trong khung đo (Ctrl+Shift+P) lệch Task Manager (khung đo 5.1% / 7.4% / 2.3% so với TM 20.5% / 22.7% / 14.4%, khi đang "Quét thông số" 3-19/198).
- Kết luận từ code: (1) MotlySCL KHÔNG có soi phổ (không giải mã cả bài + FFT), chỉ đọc tag => so CPU lúc đang quét thông số là so khập khiễng; (2) khung đo cũ dùng GetProcessTimes (tính theo nhịp ~15 ms, đo THIẾU khi luồng hay ngủ-thức như luồng giao diện 60 khung/s và luồng quét có nghỉ) => số trong app thấp hơn Task Manager (nguyên nhân: Có khả năng cao, CHƯA xác minh trên máy người dùng); (3) soi do người dùng bấm "Xem phổ" chạy CÙNG LÚC quét nền => hai luồng giải mã giành CPU; (4) soi giữ cả bài mono trong RAM (40-90 MB mỗi bài) => RAM tăng 190 -> 242 MB khi quét.
- Làm: platform/perf.rs đổi sang đếm chu kỳ CPU (QueryProcessCycleTime / QueryThreadCycleTime chia chu kỳ TSC cùng khoảng thời gian), hiện "CPU x% (giao diện y% + nền z%)" để biết quét nền tốn bao nhiêu; chữ khung đo đổi sang font thường (font đơn cách thiếu dấu tiếng Việt: "diɔn", "chɔm"). audio/analyze.rs: phổ trung bình tính CUỐN CHIẾU (struct Stream), chỉ giữ cả bài khi cần phổ đồ (want_img) => quét không còn giữ 40-90 MB / bài; kết quả y hệt cách cũ (đã thử riêng hàm Stream so với bản cũ, sai lệch 0 với bài dài 5000-100000 mẫu); soi nền tạm DỪNG khi người dùng đang chờ soi tay (biến FG, FgGuard) rồi tự chạy tiếp.
- Tính khi nào / lưu ở đâu / khi nào tính lại / CPU: không đổi (xem v0.4.20); riêng quét nền nhẹ RAM hơn và không tranh CPU với soi tay.
- Ảnh hưởng CPU / RAM: kỳ vọng RAM khi quét giảm (chưa đo); CPU thật không đổi nhiều, nhưng số trong app sẽ KHỚP Task Manager hơn (Chưa xác minh).
- Kiểm thử: CHƯA biên dịch (môi trường chat không có crate); chỉ chạy thử riêng Stream (rustc) so với bản cũ: giống hệt. File: platform/perf.rs, audio/analyze.rs, Cargo.toml / Cargo.lock (0.5.0).
- Còn lại: người dùng đo lại (đứng yên, đang phát, cuộn Thư viện, quét thông số) xem số trong app có khớp Task Manager; nếu vẫn cao thì xét tắt soi nền khi đang cuộn / SwapInterval (nghi vấn mở ở v0.4.20).

## 2026-12-06 - v0.5.1 (giới hạn khung hình để bớt CPU khi cuộn nhanh)
- Số đo v0.5.0 (khung đo đã khớp Task Manager, i5-6500 4 lõi): đứng yên 0.2%, phát nhạc 1.3%, chuyển bài 2.5% rồi tụt, cuộn Nghệ sĩ 4-8%, cuộn Bài hát nhanh 10-14% (cuộn chậm 1-2%, buông chuột là về ~0). Chỗ cao: luồng giao diện ~11% dù tính toán ~1 ms / khung, vẽ + swap ~15 ms => nghi card Intel chờ đồng bộ dọc bằng vòng lặp (CHƯA xác minh).
- Làm: runner.rs tắt đồng bộ dọc (SwapInterval::DontWait) và tự nghỉ cho đủ 16.7 ms mỗi khung (`std::thread::sleep`) khi bật cfg.fps_cap (mặc định bật, áp dụng ngay, không cần mở lại app); Cài đặt > Cửa sổ có ô "Tiết kiệm CPU khi cuộn" để tắt nếu giật (tắt = đồng bộ dọc như cũ). File: platform/runner.rs, core/config.rs, core/defaults.rs, ui/settings/settings_win.rs, app.rs, Cargo.toml / Cargo.lock (0.5.1).
- Ảnh hưởng CPU / RAM: kỳ vọng cuộn nhanh giảm (CHƯA đo); RAM không đổi. Rủi ro: cuộn kém mượt / xé hình nếu máy khác; có công tắc tắt.
- Kiểm thử: CHƯA biên dịch. Người dùng đo lại cuộn Bài hát nhanh, bật / tắt ô để so.

## 2026-12-06 - v0.5.2 (COMIC bước 1/5: trang Khám phá; lượt này CHỈ làm lưới, chia nhỏ theo yêu cầu người dùng)
- Yêu cầu người dùng: "tiếp tục là build trang khám phá và popup chi tiết truyện + bình luận ... khi cuộn ở comic rất lag do nhiều bìa, làm về comic phải tối ưu hiệu năng nhất có thể mà vẫn giữ giao diện ... chia nhỏ việc ra làm tránh hết token". Chia COMIC thành 5 bước (xem HANDOFF): 1 lưới Khám phá (lượt này), 2 cửa sổ truyện, 3 bình luận, 4 tìm kiếm + Theo dõi cục bộ, 5 Trình đọc.
- Làm (dựng từ code app cũ, không thiết kế lại): lấy "Cập nhật gần đây" qua /api/v2/home/filter?value=all (lỗi trang 0 thì đọc HTML trang chủ) theo cm_gtt.py; thử lần lượt 4 tên miền, nhớ tên miền chạy được; lưới bìa theo cm_app.css (.cma-grid cột tối thiểu 140, thẻ bo 14, tên truyện chữ trắng đậm TRÊN bìa có dải tối, "Chương N" DƯỚI bìa có dải tối, rê chuột bìa sáng lên 80% -> 100%); cuộn vô hạn (tải thêm khi còn ~8 hàng, bỏ thẻ lẻ cuối để hàng cuối luôn đủ cột, 3 trang liền không thêm truyện mới thì dừng); nút Về đầu trang (hiện khi đã cuộn > 400 px); hiện cache trước, quá 5 phút hỏi lại ở nền, truyện mới lên đầu (cm_app.js refreshRecent).
- Quyết định số đo (ĐÍNH CHÍNH so với mặc định code cũ): code cũ mặc định khe 14 px, chiều cao bìa 150%; ảnh app cũ 3.3.12 người dùng gửi đo được khe ~8 px, bìa cao ~170% (thẻ ~154 x 252, 12 cột) nên bản Rust lấy 8 và 170 (core/defaults.rs COMIC_GAP, COMIC_AR) để giống thứ người dùng đang thấy. Khi làm khối Tùy chỉnh giao diện của COMIC sẽ cho chỉnh (cm_tune.js: cw 100-300, ar 120-200, gp 4-30).
- HIỆU NĂNG (lý do dựng lại): chỉ dựng thẻ trong vùng nhìn thấy (show_rows) + 1 mesh gradient / dải thay vì nhiều lớp; ảnh bìa giải mã + thu nhỏ rộng tối đa 260 px ở 4 luồng nền, hàng chờ mới-nhất-trước (tối đa 60), tối đa 6 ảnh lên GPU mỗi khung, texture trong LRU trần 144 (core/defaults.rs COMIC_COVER_CAP: ~12 cột x 4 hàng nhìn thấy + 2 hàng đệm; ~400 KB / bìa => ~58 MB); tên truyện cắt "…" tính một lần mỗi cỡ thẻ (không tính lại mỗi khung); không xả cache khi đổi tab, chỉ xả khi ẩn / thu nhỏ (release_memory).
- Tính khi nào / lưu ở đâu / khi nào tính lại / CPU: (1) bìa: lần đầu hiện thẻ -> tải + thu nhỏ ở nền -> data/comic_cache/covers/<khóa FNV của địa chỉ ảnh>.jpg (~20-40 KB); địa chỉ ảnh đổi thì khóa đổi nên tự tải bìa mới; lần sau và sau khi mở lại app chỉ đọc file (không mạng, không thu nhỏ lại); trần 2 GB, quá thì xóa file cũ nhất đến 90% (kiểm tra mỗi 40 bìa mới); (2) danh sách trang đầu: data/comic_cache/recent.json, hỏi lại khi quá 5 phút; (3) tên miền chạy được: data/comic_cache/host.txt. CPU: giải mã + thu nhỏ chỉ ở luồng nền lần đầu mỗi bìa.
- Ảnh hưởng CPU / RAM: CHƯA đo. Mục tiêu B1: cuộn Khám phá < 8% CPU, RAM có lưới < ~150 MB.
- File: comic/mod.rs, comic/api.rs, comic/cache.rs, comic/covers.rs (MỚI); ui/comic/mod.rs, ui/comic/explore.rs (MỚI); app.rs (trang 3 = Khám phá, xả bìa khi ẩn); core/paths.rs, core/defaults.rs, ui/mod.rs, main.rs; Cargo.toml (0.5.2; bật tính năng `webp` của thư viện image đã duyệt vì bìa có thể là WebP, app cũ dùng Pillow đọc được), Cargo.lock (cargo tự thêm image-webp lúc build; cần mạng lần đầu).
- Không chép file nào từ MotlySCL ở lượt này (cách LRU + hàng chờ + cache đĩa theo library/thumbs.rs của chính dự án).
- Kiểm thử: CHƯA biên dịch (môi trường chat không có cargo / crate); đã soát tay kiểu dữ liệu và mượn biến. API website CHƯA xác minh trên mạng thật (app cũ ghi website từng trả 403 cho client ngoài: nếu gặp, trang hiện lỗi rõ + nút Thử lại).
- Còn lại / chưa làm ở bước này: bấm thẻ CHƯA mở truyện (bước 2; tooltip tạm chỉ hiện tên truyện); ô tìm truyện; chương mới + giờ đăng + chấm Mới / tim Theo dõi trên thẻ; Tùy chỉnh giao diện COMIC; Cài đặt nhóm COMIC; dòng tooltip chi tiết ở DAC_TA_TOOLTIP_ICON đã ghi.

## v0.5.3 (2026-12-06) - COMIC bước 2/5: Cửa sổ truyện + cách qua lỗi 403
- Việc đã xử lý: (1) Người dùng báo Khám phá lỗi 403 ở cả 4 tên miền (vui41 / vui31 / vui30 / vui24). Đối chiếu app cũ: app cũ cũng bị Cloudflare chặn client ngoài nên lấy dữ liệu BÊN TRONG khung website (WebView, nút "Mở website để xác minh", host_fetch.py). App Rust không có WebView (B2) nên thêm hộp "Kết nối website" ở trang Khám phá khi gặp 403: người dùng dán lệnh "Copy as cURL (bash)" từ trình duyệt (F12 > Network), app lấy Cookie + User-Agent của đúng trình duyệt đó, lưu `data/comic_cache/access.json`, gắn vào mọi yêu cầu tới website (và tải bìa cùng website), thêm đầu đề Sec-Fetch-*. (2) Cửa sổ truyện (bấm thẻ): bìa lớn (cache sẵn), tên, trạng thái (· tác giả), chip thể loại, giới thiệu cuộn (tối đa 10,85 em + 22), lưới chương 3 cột mới nhất trước (ảo hóa theo hàng), nút Theo dõi (lưu cục bộ `follows.json`), Đọc từ đầu, Bình luận, Đóng (Esc). Nền tối 50%, bấm nền không đóng (B4), lưới phía dưới không ăn lăn chuột / bấm khi cửa sổ mở. (3) API trang truyện dựng từ cm_gtt.py `_raw` / `_info` / `chapters`: GET /truyen/<mã> (id số, tên, bìa, trạng thái, tác giả, giới thiệu, thể loại, danh sách chương dự phòng) + GET /api/comic/<id>/chapter?offset=0&limit=-1.
- File: comic/api.rs (Access, parse_curl, dress, get_req, Detail, Chap, detail), comic/cache.rs (access, detail, follows), comic/covers.rs (get_req), platform/shell.rs (open_url), ui/comic/detail.rs (MỚI), ui/comic/explore.rs (bấm thẻ, khóa cuộn, hộp Kết nối), ui/comic/mod.rs, Cargo.toml / Cargo.lock (0.5.3). Không thêm thư viện.
- Tính khi nào / lưu ở đâu / khi nào tính lại / CPU: trang truyện: lần đầu bấm thẻ -> mạng ở luồng nền -> `data/comic_cache/detail/<mã>.json` (vài KB - vài chục KB); mở lại hiện ngay từ file, quá 10 phút mới hỏi lại ở nền; không tính lại khi mở lại trong 10 phút. Tên chương cắt "…" tính một lần mỗi cỡ cột. Cửa sổ chỉ vẽ khi có thao tác (không animation). Chưa có trần số file detail (mỗi file nhỏ; ghi vào việc còn lại).
- Ảnh hưởng CPU / RAM: CHƯA đo. Thêm: texture bìa lớn dùng chung LRU bìa (không thêm RAM đáng kể); danh sách chương nằm RAM chỉ khi cửa sổ mở.
- Số đo cửa sổ lấy từ css/comic/cm_app.css (.cma-pop*): rộng tối đa 900, đệm 14x16, bo 16, khe 12, cột trái 272, khe cột 18, ô chương cao 34 khe 6 cột tối thiểu 170, chip 11,5 px cao 22. RIÊNG bề ngang bìa lớn = 260 đo từ ảnh app cũ 3.3.12 (code cũ dùng biến --cma-cv mặc định 170 nhưng người dùng đã chỉnh): chưa xác nhận.
- Kiểm thử: CHƯA biên dịch (môi trường chat không có cargo / mạng); đã soát tay kiểu dữ liệu, mượn biến, cân ngoặc. Cách qua 403 CHƯA xác minh trên mạng thật (Cloudflare có thể ràng buộc cf_clearance với IP + UA: dùng đúng trình duyệt / máy đã lấy; nếu vẫn 403 thì phải chọn cách khác: cầu nối WebView ẩn hoặc thư viện giả vân tay TLS, cần người dùng duyệt thư viện mới).
- Còn lại: bình luận (bước 3); Đọc từ đầu + bấm chương (trình đọc, bước 5; hiện nút mờ, tooltip nói rõ chưa dùng được); ô dán Cookie nên chuyển vào Cài đặt > COMIC khi làm nhóm đó (bước 4); trần số file detail; chấm "đã đọc / chưa đọc" của chương (cần lịch sử đọc, bước 5).

## v0.5.4 (2026-12-07) - Sửa tải thêm trang Khám phá báo "Không tải được" sau khi đã dán Cookie
- Hiện tượng (người dùng báo + ảnh): trang đầu hiện (có Cookie) nhưng cuộn xuống báo "Không tải được. Bấm để thử lại"; người dùng chưa gửi nội dung tooltip.
- Nguyên nhân nghi (đối chiếu modules/comic/host_fetch.py JS_RUN): app cũ gọi API với `X-Requested-With: XMLHttpRequest`, `Accept: application/json, text/plain, */*` và `Authorization: Bearer <JWT>` (lấy từ localStorage / cookie). App Rust chưa gửi các đầu đề này. CHƯA xác minh là nguyên nhân thật.
- Đã làm: comic/api.rs: đường /api/ gửi X-Requested-With + Accept json; Access thêm `auth` (lấy từ dòng authorization trong cURL, không có thì tìm JWT eyJ... trong cookie); gắn Authorization khi gửi tới website. ui/comic/explore.rs: nút lỗi hiện luôn nguyên nhân (không cần rê chuột). Tương thích file access.json cũ (serde default).
- Còn lại: nếu vẫn lỗi, đọc dòng nguyên nhân trên nút để chọn hướng; Authorization có thể nằm trong yêu cầu POST/GET khác của Firefox (chọn dòng có cột Tập tin chứa "filter").
- Kiểm thử: CHƯA biên dịch. CPU / RAM: không đổi.

## v0.5.5 (2026-12-07) - Dán lại Cookie khi đã có truyện + báo "hết hạn"
- Người dùng gửi ảnh nút lỗi: "Phiên làm việc đã hết hạn, vui lòng tải lại." => website nhận yêu cầu nhưng mã phiên / Authorization cũ hoặc thiếu (header API v0.5.4 có tác dụng: website trả lời được).
- Đã làm: bấm nút lỗi (khi lỗi là 403 / hết hạn / đăng nhập) mở cửa sổ "Kết nối website" ngay trên lưới để dán lại cURL; api::is_blocked nhận thêm "hết hạn" và "đăng nhập"; hướng dẫn nhắc chọn dòng GET có chữ filter. File: comic/api.rs, ui/comic/explore.rs, Cargo.toml/lock (0.5.5).
- Còn lại: CHƯA xác minh cách lấy mã phiên; nếu dán cURL dòng filter mới vẫn hết hạn thì mã phiên sinh bởi JavaScript của website (cần WebView ẩn hoặc đăng nhập Google), HỎI người dùng. Kiểm thử: CHƯA biên dịch.

## v0.5.6 (2026-12-07) - 403 trở lại sau khi dán cURL mới
- Người dùng gửi ảnh: 4 tên miền đều "mã 403" (trước đó là "Phiên làm việc đã hết hạn"). Nghi: Cookie mới thiếu cf_clearance / UA, hoặc mã Authorization trong cURL làm WAF chặn. CHƯA xác minh.
- Đã làm: comic/api.rs: yêu cầu bị 403 mà có Authorization thì tự thử lại KHÔNG kèm Authorization; `describe()`; ui/comic/explore.rs: sau khi bấm Lưu hiện tóm tắt đã đọc được (độ dài Cookie, có cf_clearance không, có User-Agent không, có mã đăng nhập không). Cargo 0.5.6. Kiểm thử: CHƯA biên dịch.
- Còn lại: nếu vẫn 403 dù có cf_clearance + UA đúng: Cloudflare có thể ràng buộc cookie với vân tay TLS của trình duyệt => cần WebView ẩn hoặc thư viện giả TLS (HỎI người dùng).

## v0.5.7 (2026-12-07) - Ghi số đo người dùng gửi (chỉ tài liệu, không đổi code)
- Kết quả thử v0.5.6: dán cURL xong Khám phá chạy được; người dùng nói tối qua cũng chạy, sáng nay bị 403 như trước => Cookie của website HẾT HẠN theo thời gian (nửa ngày) và phải dán lại mỗi lần hết (đã có cửa sổ dán khi bấm nút lỗi). Chưa xác minh thời hạn chính xác.
- Số đo (Task Manager + khung Ctrl+Shift+P, người dùng gửi 2 ảnh, bản 0.5.6, đang cuộn Khám phá): justk-rs.exe CPU 11,4-14,4%, RAM 170,7-172,6 MB. Khung đo: CPU 8,8% (giao diện 2,4% + nền 6,5%), 58 khung/s, khung chậm nhất 41,5 ms (giao diện 0,7 ms + vẽ 2,1 ms). Cuộn nhanh thì nhiều thẻ còn xám "đang tải".
- Đánh giá (CHƯA xác minh bằng profiler): mục tiêu B1 cuộn < 8% CPU và RAM ~150 MB: KHÔNG đạt (11-14%, 171-173 MB). Phần "nền" 6,5% là luồng tải + giải mã + thu nhỏ bìa (4 luồng, covers.rs); giao diện chỉ 2,4%. Khung 41,5 ms nhưng giao diện + vẽ chỉ ~3 ms => nghi tải texture lên GPU (tối đa 6 ảnh / khung) hoặc chờ đồng bộ dọc. Người dùng: app cũ cũng rất tốn CPU ở trang COMIC.
- Việc sẽ làm (lượt rà hiệu năng COMIC, trước bước 3): giảm luồng bìa 4 -> 2 và đặt mức ưu tiên nền; bìa đã có trên đĩa thì đọc rồi giải mã nhỏ; tối đa 2 ảnh lên GPU / khung; khi cuộn nhanh bỏ hàng chờ ô đã trôi qua (đã có MAX_QUEUE 60: thử 24); thu nhỏ bằng bộ lọc nhanh; ghi lại số đo trước / sau. RAM: hạ COMIC_COVER_CAP 144 nếu vẫn > 150 MB.
- Kiểm thử: không đổi code nên không cần biên dịch lại; Cargo 0.5.7.

## v0.5.8 (2026-12-07) - "Phiên làm việc đã hết hạn" lặp lại
- Người dùng gửi ảnh: nút lỗi "Phiên làm việc đã hết hạn, vui lòng tải lại." (giao diện 1,1% + nền 1,1%, 35 khung/s lúc đứng yên). Website trả lời được (qua Cloudflare) nhưng phiên cũ. Trình duyệt thật tự làm mới phiên; app chưa có.
- Đã làm (comic/api.rs): (1) nhận Set-Cookie của website, cùng tên thì thay, lưu access.json (cookie sống như trình duyệt); mã eyJ... trong cookie đặt làm Authorization; (2) khi API trả "hết hạn": mở trang chủ để xin phiên mới (cookie + tìm mã eyJ trong HTML), rồi thử lại đúng một lần. Không thêm thư viện. CHƯA xác minh: nếu mã phiên do JavaScript của trang tự sinh thì vẫn hết hạn (khi đó cần WebView ẩn: HỎI người dùng). Kiểm thử: CHƯA biên dịch. CPU: không đổi (thêm 1 yêu cầu trang chủ khi hết hạn).
- Việc rà hiệu năng cuộn (TIEN_DO_FIX v0.5.7) dời sang 0.5.9.

## v0.5.9 (2026-12-07) - Chữ giới thiệu bị lệch dấu ("teencode")
- Người dùng gửi ảnh: giới thiệu truyện hiện dấu lệch (ví dụ "Co˙ Trươ˙ng") trong khi website hiện đúng. Nguyên nhân (khớp ảnh): website gửi chữ Việt dạng rời (NFD: chữ + dấu kết hợp); trình duyệt tự ghép, font egui của app không ghép dấu rời.
- Đã làm: core/nfc.rs (MỚI): `nfc_vi` ghép lại thành chữ dựng sẵn bằng bảng 178 dòng sinh từ Unicode NFC (đã kiểm Python: mọi chữ Việt NFD -> NFC khớp, 100%); không thêm thư viện. Áp dụng: comic/api.rs (vstr: tên truyện / chương; html_text: giới thiệu, thể loại, trạng thái, tác giả; tên truyện ở trang truyện), comic/cache.rs detail_load (bản nhớ cũ ghép lại khi đọc). Quy ước mới: mọi chữ lấy từ website phải qua nfc_vi.
- Số đo mới (người dùng gửi, 0.5.8, đang cuộn Khám phá): CPU 15,1% (khung đo: giao diện 3,3% + nền 6,9% = 10,2%), RAM 170,9 MB, 56 khung/s, chậm nhất 5,7 ms; nhiều thẻ còn xám khi cuộn nhanh. Vẫn chưa đạt mục tiêu B1; kế hoạch giảm ở v0.5.7 (dời sang 0.5.10).
- Kiểm thử: CHƯA biên dịch; logic ghép đã kiểm bằng Python tương đương. CPU: không đổi đáng kể (duyệt chuỗi một lần khi tải).

## v0.5.10 (2026-12-07) - Rà hiệu năng cuộn Khám phá (đợt 1)
- Căn cứ: đo 0.5.8 (CPU 15,1%; giao diện 3,3% + nền 6,9%; RAM 170,9 MB). Làm theo kế hoạch v0.5.7, chỉ đụng tải bìa.
- Đã làm: covers.rs: luồng bìa 4 -> 3 và đặt mức ưu tiên "dưới thường" (shell::below_normal MỚI: giao diện / nhạc được ưu tiên); tối đa 3 ảnh lên GPU / khung (trước 6); hàng chờ tối đa 36 (trước 60: ô đã cuộn qua bị bỏ sớm hơn, cuộn nhanh đỡ giải mã ảnh không còn nhìn thấy); defaults.rs COMIC_COVER_CAP 144 -> 120 (vẫn >= ~12 cột x 4 hàng + đệm 2 hàng) để giảm RAM ~10 MB.
- Tính khi nào / lưu ở đâu / khi nào tính lại: không đổi (bìa lưu data/comic_cache/covers/, tính một lần).
- Ảnh hưởng CPU / RAM: CHƯA đo. Kỳ vọng: nền < 6,9%, RAM ~160 MB; đổi lại bìa hiện chậm hơn một chút khi cuộn rất nhanh. Người dùng đo lại: Task Manager + Ctrl+Shift+P khi cuộn nhanh Khám phá.
- Còn lại nếu vẫn chưa đạt (< 8% CPU, ~150 MB): hạ cỡ bìa lưu 260 -> 200 px; giải mã dùng bộ lọc nhanh hơn; bỏ làm mới texture khi rê chuột; đo bằng profiler.
- Kiểm thử: CHƯA biên dịch.

## v0.5.11 (2026-12-07) - Bớt khổ khi phải dán lại cURL + gọn lại hộp Kết nối
- Người dùng gửi ảnh: vẫn phải dán lại cURL sau một lúc; hộp dán quá dài (ô nhập phình theo nội dung); yêu cầu "fix mạnh". Trong cURL người dùng gửi thấy: `Authorization: Bearer eyJ...` (JWT), cookie `X-TOKEN`, `cf_clearance`, `usid`; yêu cầu mẫu `/api/user/getCountReminder` có `X-Requested-With`, `Sec-Fetch-*`.
- Đã làm: ui/comic/explore.rs: hộp gọn (3 bước), nút "Dán và lưu" lấy cURL thẳng từ bộ nhớ tạm (platform/clip::read_text) => mỗi lần chỉ F5, chuột phải Sao chép như cURL, bấm một nút; ô dán tay thu trong mục xổ, tự lưu khi dán; hiện tóm tắt đang dùng. comic/api.rs: đọc hạn mã JWT (trường exp, tự giải mã base64url, không thêm thư viện) và hiện "còn X giờ Y phút" / "ĐÃ hết hạn"; nhận mã mới từ đầu đề phản hồi (authorization / x-token / x-auth-token / token) nếu website gửi (CHƯA xác minh có gửi).
- Nguyên nhân chưa giải quyết triệt để: app không tự lấy được mã JWT mới vì chưa biết website cấp mã ở đâu (JavaScript của trang). Cách triệt để cần HOẶC (a) WebView ẩn (trái B2 / tốn RAM, cần người dùng duyệt), HOẶC (b) biết đường lấy mã mới: HỎI người dùng gửi cURL của yêu cầu cấp / làm mới mã (lọc "token", "refresh", "auth" trong tab Mạng khi mới mở trang). Xem hạn JWT trong hộp để biết mã sống bao lâu.
- Kiểm thử: CHƯA biên dịch.

## v0.5.12 (2026-12-07) - Dán cURL xong vẫn "hết hạn": thiếu mã đăng nhập
- Người dùng gửi ảnh hộp Kết nối: "Đã lưu: Cookie 548 ký tự (có cf_clearance), User-Agent có, mã đăng nhập không." rồi vẫn báo "Phiên làm việc đã hết hạn". Kết luận (khớp ảnh): dòng cURL đã chọn là trang HTML (document), KHÔNG có `Authorization: Bearer`; API cần mã này (cURL getCountReminder trước đó có). Tab Mạng khi tải trang không có yêu cầu nào cấp mã (người dùng lọc token / refresh / auth: không có) => mã không đổi mỗi lần mở trang; hạn thật của mã: CHƯA đo (bản 0.5.11 hiện hạn trong hộp).
- Đã làm: hướng dẫn bước 2 đổi thành lọc XHR + dòng có /api/ (không chọn document); `api::merge_auth` giữ mã cũ nếu dòng mới không có; nếu vẫn thiếu thì hiện cảnh báo "THIẾU mã đăng nhập". File: comic/api.rs, ui/comic/explore.rs, Cargo 0.5.12. Kiểm thử: CHƯA biên dịch.
- Còn lại: xác minh hạn JWT (dòng "Đang dùng: ... còn X giờ"); nếu mã sống lâu thì chỉ cần dán MỘT lần.

## v0.5.13 (2026-12-07) - Nút Kết nối hiện thời gian đăng nhập còn lại
- Người dùng hỏi làm sao xem còn bao lâu (đo 0.5.12: justk-rs CPU 11,4%, RAM 169,1 MB lúc đứng cuộn; nhiều bìa còn xám "Đang tải…").
- Đã làm: ui/comic/explore.rs: nút ở góc dưới trái ghi "Đăng nhập: còn X giờ Y phút" / "ĐÃ hết hạn" / "Thiếu mã đăng nhập" / "Chưa kết nối" (làm mới mỗi 20 giây, không tính mỗi khung); bấm mở hộp Kết nối. comic/api.rs: `status_label`. Tooltip ghi vào DAC_TA_TOOLTIP_ICON. Kiểm thử: CHƯA biên dịch. CPU: không đáng kể.


## v0.5.14 (2026-12-07) - Giảm CPU khi cuộn Khám phá (đợt 2) + khảo sát cách MangaYouKnow vẽ bìa
- Khảo sát MangaYouKnow (desktop-0.9.31, Tauri + Svelte): bìa chỉ là thẻ `<img>` cỡ cố định 146x224 (components/common/Image.svelte, cards/LibraryCard.svelte), nguồn là địa chỉ web hoặc file trên máy, lỗi thì hiện ảnh thay thế myk.png; KHÔNG ảo hóa, KHÔNG thu nhỏ, KHÔNG cache riêng (nhờ trình duyệt WebView lo) và chỉ vẽ thư viện nhỏ của người dùng. Không có kỹ thuật nào đáng chép; cách của app Rust (ảo hóa, thu nhỏ ở nền, cache đĩa, LRU có trần) đã tốt hơn. Cái đáng giữ: có ảnh thay thế khi lỗi (app Rust đã có ô xám).
- Căn cứ: đo 0.5.12/0.5.13 (CPU 11-15%, RAM ~169-171 MB khi cuộn; nhiều thẻ còn xám). Chưa có profiler: các điểm dưới là đọc code, CHƯA đo.
- Đã làm: ui/comic/explore.rs: `fade` (dải đen mờ mép thẻ) từ ~13+10 hàng đỉnh còn 6 hàng mỗi dải (nhìn y hệt, nội suy màu tuyến tính); bỏ vẽ nền bo góc thừa dưới bìa khi bìa đã có (chỉ vẽ khi ô còn xám). comic/covers.rs: luồng bìa 3 -> 2; ảnh lên GPU tối đa 2 / khung (trước 3); đổi RGBA ở luồng nền (luồng giao diện không đổi định dạng). core/defaults.rs: COMIC_COVER_W 260 -> 220 (bìa mới nhỏ hơn ~28%: giải mã nhanh hơn, RAM texture giảm; bìa cũ 260 trên đĩa vẫn đọc được). Cargo 0.5.14.
- Tính khi nào / lưu ở đâu / khi nào tính lại: không đổi (bìa tính một lần khi lần đầu thấy, lưu data/comic_cache/covers/). Bìa cũ 260 không bị tính lại; muốn thu nhỏ hết để giảm RAM thêm thì xóa thư mục covers (tự tải lại dần).
- Ảnh hưởng CPU / RAM: CHƯA đo. Kỳ vọng nền < 5%, tổng cuộn < 10%, RAM ~150-160 MB; đổi lại bìa hiện chậm hơn chút khi cuộn rất nhanh.
- Còn lại: nếu vẫn > 8%: nạp trước 1 hàng bên dưới (đặt TRƯỚC lưới để ô đang thấy luôn làm trước); đo bằng profiler; hạ COMIC_COVER_CAP.
- Kiểm thử: CHƯA biên dịch (môi trường chat không có cargo).

## v0.5.15 (2026-12-07) - Hết phải bấm nút khi dán lại cURL
- Người dùng: để một lúc rồi mở lại app là phải sao chép cURL và dán lại; thanh góc trái cũng không hiện thời gian; muốn fix mạnh. Người dùng TỪ CHỐI WebView ẩn (A); đọc cookie Firefox (B) không chắc ăn vì chính người dùng vẫn gặp Cloudflare kiểm tra trong Firefox (cf_clearance hết hạn); chọn giữ dán cURL nhưng bỏ thao tác.
- Đã làm: ui/comic/explore.rs: `auto_clip`: CHỈ khi đang báo lỗi hoặc đang mở hộp Kết nối, mỗi 2 giây đọc bộ nhớ tạm; thấy cURL MỚI (khác lần trước) thì tự lưu và tải lại; bình thường không chạy gì. Chữ hướng dẫn bước 3 đổi tương ứng. Cargo 0.5.15.
- Giới hạn: vẫn phải F5 + Sao chép như cURL (dòng /api/) trong Firefox mỗi khi hết hạn (~nửa ngày); thời gian hiện ở nút chỉ có khi dòng cURL có Authorization.
- Ảnh hưởng CPU / RAM: không đáng kể (đọc bộ nhớ tạm 2 giây/lần chỉ lúc lỗi). Kiểm thử: CHƯA biên dịch.

## v0.5.16 (2026-12-07) - THỬ trình duyệt nhúng (WebView2) mở khi cần, để khỏi dán cURL
- Người dùng hỏi app cũ làm sao khỏi dán cURL: khảo sát code app cũ (modules/comic/host_fetch.py, cm_gtt.py, host_profile.py): app cũ chạy fetch() TRONG khung WebView2 (hồ sơ data/comic_edge, nhớ cookie Cloudflare + đăng nhập), lấy mã JWT từ localStorage / cookie; bìa thì tải thẳng (urllib). Không có cách nào khác qua Cloudflare nếu thiếu trình duyệt thật. Người dùng đồng ý THỬ, "không được thì xóa" (B2 duyệt thêm thư viện wry cho việc này).
- Đã làm: platform/webfetch.rs (MỚI): `fetch(host, path)` từ luồng nền gửi yêu cầu lên luồng giao diện (UserEvent::Web); `pump` tạo khung WebView2 ẨN (wry, con của cửa sổ chính) vào trang website, chạy fetch() trong trang (JS lấy JWT như app cũ), nhận kết quả qua ipc; rảnh 30 giây thì ĐÓNG HẲN khung. platform/runner.rs: sự kiện Web + đăng ký đánh thức. comic/api.rs get1: CHỈ khi reqwest bị 403 mới thử qua trình duyệt nhúng (có cURL dán thì không mở gì); nút góc trái ghi "Tự động (trình duyệt nhúng)" khi đã lấy được. Cargo: wry 0.52 (chỉ Windows) + 0.5.16.
- Tính khi nào / lưu ở đâu / khi nào tính lại: không đổi (danh sách / bìa như cũ). Hồ sơ trình duyệt nhúng nằm cạnh file exe (thư mục .WebView2), tự do WebView2 quản lý.
- Ảnh hưởng CPU / RAM: CHƯA đo. Dự kiến: chỉ tốn trong lúc khung mở (vài giây, RAM thêm ~60-100 MB); đóng sau 30 giây rảnh; cuộn lưới không đụng tới khung này (bìa tải bằng Rust như cũ).
- Rủi ro chưa xác minh: (1) CHƯA biên dịch, tên hàm / kiểu của wry có thể lệch phiên bản (người dùng chép lỗi biên dịch gửi lại); (2) Cloudflare có thể đòi bấm xác minh thật trong khung (khung đang ẨN nên sẽ lỗi 403 tiếp: nếu gặp thì cần bước hiện khung); (3) khung ẩn có thể không tải được trang. Nếu không dùng được: xóa platform/webfetch.rs, dòng wry trong Cargo.toml, đoạn `if blocked` trong api.rs get1, UserEvent::Web trong runner.rs.
- Kiểm thử: CHƯA biên dịch.

## v0.5.17 (2026-12-07) - Trình duyệt nhúng: hiện lý do lỗi + tự hiện khung để xác minh Cloudflare
- Kết quả thử v0.5.16 (người dùng gửi ảnh): biên dịch và chạy được, nhưng vẫn lỗi: "trình duyệt nhúng: mã 0" (fetch trong trang văng lỗi, không có mã HTTP; nghi khung ẩn không vào được trang hoặc bị Cloudflare chặn: CHƯA xác minh).
- Đã làm: platform/webfetch.rs: lỗi kèm tiêu đề trang / địa chỉ trang (để biết khung đang ở đâu); khi lỗi mã 0 hoặc 403 thì HIỆN khung website (giữa cửa sổ) để người dùng bấm xác minh Cloudflare, thành công thì tự ẩn lại; khung đang hiện thì không tự đóng. comic/api.rs get1: thử tối đa 2 tên miền qua trình duyệt nhúng, dừng sớm khi cần xác minh. Cargo 0.5.17.
- Cách thử: mở Khám phá, khung hiện lên, bấm xác minh (nếu có), rồi bấm thanh lỗi dưới đáy để thử lại. Nếu khung trống / báo lỗi trang thì chụp gửi lại.
- Ảnh hưởng CPU / RAM: CHƯA đo (chỉ khi khung mở). Kiểm thử: CHƯA biên dịch bản này.

## v0.5.18 (2026-12-07) - Trình duyệt nhúng: fetch cùng nguồn + nút Đóng khung
- Kết quả thử v0.5.17 (ảnh người dùng): khung website HIỆN và vào được trang chủ, người dùng đã đăng nhập (có ảnh đại diện); nhưng danh sách vẫn báo lỗi và không có cách đóng khung. Nguyên nhân nghi (CHƯA xác minh): website chuyển khung sang tên miền khác với tên miền app gọi, nên fetch bằng địa chỉ tuyệt đối thành chéo nguồn (mã 0).
- Đã làm: platform/webfetch.rs: fetch dùng ĐƯỜNG DẪN TƯƠNG ĐỐI (luôn cùng nguồn với trang đang mở); bỏ chuyển trang theo tên miền; thêm `hide()` / `shown()`. comic/api.rs: chỉ 1 lần thử qua trình duyệt nhúng. ui/comic/explore.rs: khi khung đang hiện có nút "Đóng khung website" (dưới đáy, bên phải): đóng khung và tải lại. Cargo 0.5.18.
- Ảnh hưởng CPU / RAM: CHƯA đo. Kiểm thử: CHƯA biên dịch bản này.

## v0.5.19 (2026-12-07) - Trình duyệt nhúng chạy được; giảm thời gian giữ khung
- Kết quả thử v0.5.18 (người dùng): tắt app mở lại thì Khám phá chạy (đăng nhập được hồ sơ trình duyệt nhúng nhớ). Số đo (cuộn Khám phá): justk-rs.exe CPU 16,4%, RAM 168,9 MB (dòng gộp, CHƯA mở rộng để xem tiến trình con msedgewebview2); nhiều thẻ còn xám "Đang tải…".
- Nghi vấn (CHƯA xác minh): trong lúc cuộn mỗi lần tải trang kế lại gia hạn khung nhúng (IDLE) nên khung không đóng, trang website (có băng chuyền ảnh) chạy nền => CPU.
- Đã làm: platform/webfetch.rs: IDLE 30 -> 8 giây. Cargo 0.5.19.
- Cần đo: mở rộng dòng justk-rs.exe trong Task Manager xem có tiến trình con msedgewebview2 và CPU của từng dòng khi cuộn.
- Kiểm thử: CHƯA biên dịch bản này.

## v0.5.20 (2026-12-07) - Nghi bản chạy thử (debug) làm CPU cao + cấu hình dev
- Ảnh người dùng (bản 0.5.19, đang cuộn Khám phá): justk-rs.exe CPU 15,1%, RAM 166,3 MB; KHÔNG thấy tiến trình msedgewebview2 trong danh sách => khung nhúng đã đóng, CPU là của app. Có cửa sổ Terminal tên "justk-rs" => nghi người dùng chạy bằng chay.bat (cargo run = bản debug, chậm nhiều lần). CHƯA xác minh.
- Đã làm: Cargo.toml: [profile.dev] opt-level 1 và [profile.dev.package."*"] opt-level 3; Cargo 0.5.20. Số đo CPU / RAM theo B3.7 PHẢI lấy từ bản release (build.bat, target\\release\\justk-rs.exe), không dùng chay.bat.
- Cần người dùng: build.bat rồi chạy target\\release\\justk-rs.exe, cuộn Khám phá, chụp Task Manager + Ctrl+Shift+P.
- Kiểm thử: CHƯA biên dịch bản này.
- ĐÍNH CHÍNH v0.5.20: người dùng cho biết họ chạy file exe từ build.bat (bản release) nên giả thuyết "bản debug" ở trên SAI; profile.dev vẫn giữ (vô hại, chỉ giúp chay.bat). CPU ~15% khi cuộn là của bản release. Đã thêm bộ đếm chẩn đoán bìa (comic/covers.rs `stat`): số bìa đọc từ đĩa / tải mạng / lỗi kể từ lúc mở app, hiện trong tooltip của nút "Đăng nhập…" góc dưới trái Khám phá (ui/comic/explore.rs). Nghi vấn (CHƯA xác minh): bìa tải lỗi (403) nên bị thử lại và còn xám, gây tốn mạng + CPU nền. Người dùng cuộn Khám phá rồi rê chuột lên nút đó, gửi dòng "Bìa: …" cùng khung Ctrl+Shift+P.

## v0.6.0 (2026-12-07) - Hết hạn phiên cũng chuyển qua trình duyệt nhúng
- Người dùng (bản 0.5.20): quay lại vòng lỗi "Phiên làm việc đã hết hạn, vui lòng tải lại." (ảnh). Nguyên nhân (khớp ảnh, suy từ code): cookie cũ không còn bị 403 nhưng JWT thiếu / hết hạn => website trả lời "hết hạn" (không phải 403); trình duyệt nhúng chỉ được gọi khi 403 nên không chạy.
- Đã làm: comic/api.rs `get`: sau khi làm mới phiên mà vẫn "hết hạn" thì gọi trình duyệt nhúng (trang website tự có mã mới trong localStorage), nhận kết quả nếu không còn "hết hạn". Cargo 0.6.0 (đúng luật B6: Z=20 -> 0.6.0).
- Còn lại / chưa xác minh: nếu chính trang trong khung nhúng cũng báo hết hạn thì cần tải lại trang trong khung trước khi fetch (bước kế). CHƯA biên dịch.


## v0.6.1 (2026-12-07) - Khám phá: hàng phía dưới hiện ngay, không chờ mạng từng trang
- Người dùng: vào COMIC mất vài giây mới hiện các hàng bên dưới (ảnh: chỉ 2 hàng, nút "Đang tải..."); app cũ không bị.
- Nguyên nhân (đọc code, CHƯA đo): (1) recent.json chỉ lưu TRANG ĐẦU (~22 truyện) nên mở app chỉ có 2 hàng, phần còn lại phải xin mạng; (2) tải thêm từng trang MỘT, nối tiếp (mỗi lần chờ xong mới xin trang kế), cửa sổ rộng 11 cột cần 3-4 trang; (3) bìa phía dưới chỉ bắt đầu tải khi hàng vào khung nhìn. App cũ (cm_app.js 2.7.7): lần mở đầu nạp 3 trang cùng lúc + `warm` bìa trước.
- Đã làm: comic/cache.rs: recent.json lưu tối đa COMIC_LIST_KEEP = 240 truyện đầu + số trang đã nạp (`next`), ghi file tạm rồi đổi tên; comic/api.rs `recent_multi`: tải COMIC_PAR = 3 trang CÙNG LÚC, nối đúng thứ tự (lỗi trang sau thì giữ phần đã có); ui/comic/explore.rs: dùng cả hai, `persist` lưu đĩa ở nền (chỉ khi danh sách nhớ còn ngắn hơn 240), nạp sẵn bìa AHEAD_ROWS (8) hàng phía dưới; comic/covers.rs: `warm` + hàng chờ phụ (chỉ chạy khi không có ô đang nhìn thấy cần tải; chỉ tải + thu nhỏ + lưu đĩa, KHÔNG dựng texture), PER_FRAME 2 -> 3. core/defaults.rs: COMIC_LIST_KEEP, COMIC_PAR. Cargo 0.6.1.
- Tính khi nào / lưu ở đâu / khi nào tính lại: danh sách: mỗi lần tải thêm trang, lưu data/comic_cache/recent.json (quá 5 phút thì làm mới trang đầu ở nền, truyện mới lên đầu); bìa nạp sẵn lưu data/comic_cache/covers/ một lần (như cũ).
- Ảnh hưởng CPU / RAM: CHƯA đo. Mở app lần sau: không chờ mạng, hiện đủ hàng ngay. Lần đầu (chưa có bìa trên đĩa): mạng + giải mã nền tăng lúc đầu vì bìa phía dưới tải trước (2 luồng, mức nền, nhường ô đang nhìn); từ lần sau bìa đọc từ đĩa. Cần đo: đứng yên, cuộn Khám phá, lần mở đầu và lần mở thứ hai.
- Còn lại / chưa xác minh: tải 3 trang cùng lúc qua trình duyệt nhúng (khi 403) chưa thử; nếu website chặn vì quá nhiều yêu cầu thì đặt COMIC_PAR = 2. CHƯA biên dịch (môi trường chat không có cargo).

## v0.6.2 (2026-12-07) - Kéo hẹp cửa sổ: hết bị đè nút (Thư viện, Thanh phát, Đang phát)
- Người dùng (ảnh): thu hẹp cửa sổ thì nút đè nhau ở 3 chỗ: hàng nút Thư viện nhạc (Bài hát / Bài trùng / Nghệ sĩ), nhóm nút bên phải Thanh phát (Lặp, Thích, Cài đặt, Âm lượng), hàng tab trang Đang phát (Tiếp theo / Xem phổ / Sửa lời đè công cụ lời). Người dùng nhắc: KHÔNG giảm trải nghiệm, chỉ tối ưu hiệu năng (nên ý "giảm 3 trang song song / hoãn tải bìa" của v0.6.1 chưa làm, chờ số đo sạch).
- Nguyên nhân (đọc code): các hàng đặt vị trí theo bề ngang cố định (nhóm phải xếp từ mép phải, nhóm trái từ mép trái) và không tính chỗ trống khi cửa sổ hẹp.
- Đã làm: ui/library/lib_page.rs + lib_widgets.rs (`seg_w`): tính chỗ trống bên phải nhóm Album | Bài hát | Nghệ sĩ; nút nào không đủ chỗ thì ẩn theo ưu tiên Trộn > Phát > ô tìm (co 280 -> 150) > Bài trùng > Sắp xếp > Làm mới; rộng ra thì hiện lại. ui/common/playbar.rs: thanh âm lượng co 144 -> 70 px, rồi cụm Ngẫu nhiên / Trước / Phát / Kế / Lặp khít lại (khe x0,6), thanh tua cũng co theo; cửa sổ rộng thì y hệt cũ. ui/now/now_page.rs: khe giữa 4 tab co 34 -> 12 px; còn chật thì công cụ lời bớt: mức 1 bỏ "- giây +", mức 2 chỉ còn Toàn màn hình; rộng ra thì đủ lại. Cargo 0.6.2.
- Ảnh hưởng CPU / RAM: không đổi (chỉ tính vài phép cộng mỗi khung). Không có tính toán nặng mới.
- Còn lại / chưa xác minh: CHƯA biên dịch, CHƯA thử tay ở nhiều cỡ cửa sổ; các nút do người dùng dời bằng Tùy chỉnh giao diện vẫn theo vị trí đã dời. Nơi khác có thể còn đè khi hẹp (Cài đặt, Nghệ sĩ, Mini-Player, thanh tab trên cùng): người dùng báo thêm nếu gặp.

## v0.6.3 (2026-12-07) - COMIC bước 3a: xem Bình luận trong cửa sổ truyện
- Làm theo kế hoạch HANDOFF (bước 3). Dựng TỪ CODE app cũ: modules/comic/cm_cmt.py (đường GET /api/comic/comments?value=<mã số truyện>&extraData=<chương>&p=<trang>, làm sạch nội dung), js/comic/cm_cmt.js + css/comic/cm_cmt.css (khung, thứ tự, ẩn bớt trả lời), cm_app.js (.cma-cmp: rộng min(400px, 92%), phủ mép phải, Esc đóng khung trước).
- Đã làm: comic/cmt.rs (MỚI: mạng + phân tích + làm sạch, @@mã@@ -> #tên, nfc_vi); ui/comic/comments.rs (MỚI: khung bình luận, nhớ bình luận của 8 truyện gần nhất trong RAM); ui/comic/detail.rs (nút Bình luận bật được, Esc, khung phủ mép phải, lăn chuột trong khung không cuộn lưới chương); comic/api.rs (`get`, `unesc` thành pub). Cargo 0.6.3.
- CHƯA làm (để bước 3b, cần đăng nhập nên chưa xác minh): gửi bình luận (5-500 ký tự), Trả lời, Tag tên, cảm xúc (app chưa nạp phông emoji nên chip cảm xúc đang hiện CHỮ: Thích / Thương / Haha / Buồn / Giận), xóa, báo cáo. Cũng chưa: bình luận theo chương (cùng bước trình đọc).
- Tính khi nào / lưu ở đâu / khi nào tính lại: bình luận tải khi mở khung lần đầu mỗi truyện, nhớ trong RAM (8 truyện), KHÔNG lưu đĩa (đổi liên tục, B3.8 áp dụng cho kết quả tính nặng). Tải thêm khi bấm nút.
- Ảnh hưởng CPU / RAM: đứng yên 0 (không vẽ liên tục); khung chỉ vẽ khi mở; một trang tối đa 60 bình luận gốc dựng bằng widget (chưa ảo hóa theo hàng vì chiều cao khác nhau; nếu cuộn khung bị nặng thì đo rồi ảo hóa). Cần đo: mở khung, cuộn khung.
- Chưa xác minh: xem được không cần đăng nhập (nếu website bắt đăng nhập thì khung báo lỗi + nút Thử lại). CHƯA biên dịch.


## v0.6.4 (2026-12-07): ô Cấu hình đúng vị trí + bật / tắt + PageUp/PageDown; giảm CPU khi kéo thanh cuộn Khám phá
- Yêu cầu người dùng: (1) kéo thanh cuộn liên tục lúc phát nhạc thì CPU nhảy (ảnh: justk-rs ~14%); (2) dùng ô Cấu hình thì cỡ cửa sổ chưa chắc đúng và VỊ TRÍ sai; (3) nút bật / tắt từng ô (tắt 1 thì còn 2); (4) phím PageUp / PageDown chuyển ô.
- Nguyên nhân (2): ô chỉ lưu cỡ, không lưu vị trí; khi dùng ô thì giữ vị trí cũ. Đã làm: runner cập nhật `app.geom` (vị trí + cỡ thật, không phóng to / thu nhỏ) mỗi khung; Lưu ô ghi cả x, y, w, h; Dùng ô gửi `WinReq::Geom` (đặt cỡ + vị trí, kẹp trong màn hình hiện tại).
- (3) `cfg.slot_on: [bool; 3]` (mặc định bật hết, là thiết lập chung, không nằm trong ô); menu Cấu hình có ô tích; ô tắt thì nút Dùng mờ. (4) `keymap.rs` SLOT_PREV_KEY / SLOT_NEXT_KEY; `App::cycle_slot` đi vòng qua các ô BẬT và đã lưu; không chạy khi đang gõ chữ.
- (1) comic/covers.rs `hold` + explore.rs `delta`: kéo / cuộn quá 1,5 hàng mỗi khung thì chưa xin bìa mới (hết giải mã hàng loạt ô chỉ lướt qua); dừng ~0,15 giây thì tải. Bìa đã có sẵn vẫn hiện bình thường. Tính khi nào / lưu ở đâu: không đổi (bìa vẫn cache đĩa).
- File: core/config.rs, core/slots.rs, input/keymap.rs, app.rs, platform/runner.rs, ui/common/top_menus.rs, comic/covers.rs, ui/comic/explore.rs. Cargo 0.6.4.
- Ảnh hưởng CPU / RAM: giảm CPU khi kéo thanh cuộn nhanh (chưa đo); phần còn lại không đổi. Hoàn tác: chép lại bản zip V0_6_3.
- Chưa biên dịch (môi trường chat không có cargo). Chưa xác minh: vị trí cửa sổ khi dùng ô trên màn hình khác độ phân giải.
- Lưu ý: ô đã lưu TRƯỚC v0.6.4 chưa có vị trí đúng: bấm Lưu lại một lần cho mỗi ô.


## v0.6.5 (2026-12-07): sửa logic ô Cấu hình sau thử v0.6.4 + CPU kéo thanh cuộn đợt 2
- Người dùng báo (ảnh đo: CPU 13,3% = giao diện 2,6% + NỀN 10,6%): (1) bỏ nút Lưu kích thước & vị trí cửa sổ; (2) mở app lại phải theo ô Cấu hình đã chọn (đang mở ra cửa sổ cũ); (3) lưu ô rồi mở lại vẫn hở so với taskbar; (4) từ Mini-Player bật lên phải về cấu hình; (5) CPU vẫn cao khi kéo núm cuộn nhanh.
- (1) settings_win.rs: bỏ 2 nút + dòng "Đã lưu"; thay bằng một dòng ghi chú trỏ tới menu Cấu hình. (2) `cfg.cur_slot` (nhớ ô đang dùng, không nằm trong ô); runner.rs khi mở app lấy cỡ + vị trí từ file ô đó; chưa chọn ô thì dùng mặc định / giá trị cũ. Nguyên nhân cũ: mở app đọc geometry "Lưu kích thước" cũ (1790x906 tại 44,83).
- (3) Nguyên nhân (suy ra từ code, Chưa xác minh trên máy): (a) mở app dùng geometry cũ; (b) WinReq::Geom kẹp thừa 48 px đáy + trừ 96 px chiều cao => dời cửa sổ lên khi thanh tác vụ thấp hơn 48 px. Đã bỏ phần thừa, kẹp theo đúng khung màn hình.
- (4) set_mini: lưu `pre_mini`; ra Mini thì gửi WinReq::Geom theo ô đang dùng (nếu ô có cỡ + vị trí), không thì theo `pre_mini`.
- (5) Nguyên nhân: v0.6.4 chỉ chặn bìa tải ngay; phần NỀN còn nạp sẵn (warm) cả đoạn lướt qua. Đã làm: kéo nhanh thì `Covers::cancel` bỏ hàng chờ (bìa chờ + nạp sẵn), không nạp sẵn khi đang nhanh, và khi nhảy xa chỉ nạp sẵn từ vùng đang nhìn trở xuống. File: comic/covers.rs, ui/comic/explore.rs.
- File: core/config.rs, core/slots.rs, platform/runner.rs, ui/settings/settings_win.rs, app.rs, comic/covers.rs, ui/comic/explore.rs. Cargo 0.6.5. Hoàn tác: bản zip V0_6_4.
- Ảnh hưởng CPU / RAM: giảm phần nền khi kéo nhanh (chưa đo). Chưa biên dịch. Việc người dùng: Lưu lại ô một lần (ô cũ vẫn giữ geometry cũ), thử tắt / mở app, thử Mini-Player, đo CPU kéo núm cuộn.


## v0.6.6 (2026-12-07): sửa lỗi biên dịch v0.6.5
- Lỗi người dùng gửi: E0451 `TopMenus` có trường riêng tư, không dựng bằng `..Default::default()` từ app.rs. Sửa: thêm `TopMenus::new(cur)` (ui/common/top_menus.rs), app.rs gọi hàm này. Chỉ 1 lỗi, còn lại là cảnh báo cũ (không chặn). Cargo 0.6.6. Chưa biên dịch lại. Cảnh báo mới do 0.6.4-0.6.5: `win_req` không dùng ở settings_win.rs, biến thể WinReq::SaveGeom / ClearGeom / Size không còn dùng (để dọn ở lượt rà soát).


## v0.6.7 (2026-12-07): khung tên bài kéo dài được + sửa chữ lỗi trong Bình luận
- Người dùng báo: (1) nhấn hotkey thì Windows kêu "ting ting"; (2) muốn kéo khung tiêu đề dài thêm (trang Đang phát và Thanh phát); (3) hỏi ảnh bìa / tag / giới thiệu truyện có lưu máy được không; (4) Bình luận lỗi chữ (&agrave; &oacute; ...).
- (2) Đã làm: các khối n.title, n.artist, n.album (Đang phát) và b.meta (Thanh phát) dùng `xf_wh` + mã khung f.ntitle / f.nartist / f.nalbum / f.bmeta (free_layout.rs `frame_of`, `wh_key`; now_page.rs; playbar.rs). Cách dùng: Shift+` (Tùy chỉnh giao diện), chọn khối, kéo CHẤM GÓC sang phải để dài thêm; lăn chuột vẫn đổi cỡ chữ; "Đặt lại khối" xóa cả độ dài. Nguyên nhân cũ: khối dời trái thì hộp vẫn giữ độ rộng cũ nên chữ bị cắt "...".
- (4) Nguyên nhân: `api::unesc` chỉ giải mã 5 thực thể (&quot; &lt; &gt; &amp; &#39;). Viết lại: giải mã mọi thực thể số (&#7843; &#x1EA3;) và tên Latin-1 (à á â ã è é ê ì í ò ó ô õ ù ú ý ...), cmt.rs giải mã 2 lượt (phòng mã hóa kép). &nbsp; thành dấu cách. Ảnh hưởng chung: mọi chữ từ website (tên truyện, giới thiệu) cũng được giải mã đúng hơn.
- (3) Đã CÓ từ v0.5.3 (comic/cache.rs `detail_load` / `detail_save`): trang truyện (tên, thể loại, giới thiệu, danh sách chương) lưu đĩa theo truyện, mở lại hiện ngay, quá 10 phút mới hỏi lại ở nền; bìa lưu đĩa (comic/covers.rs). Lần ĐẦU mở mỗi truyện vẫn phải tải. Chưa làm: tải sẵn trang truyện cho cả lưới (tốn mạng / CPU, cần người dùng quyết).
- (1) CHƯA xác minh nguyên nhân (code không có chỗ nào gọi tiếng bíp; chưa rõ phím nào). Đã hỏi người dùng: phím nào, và xảy ra khi đổi ô hay mọi phím.
- File: ui/now/free_layout.rs, ui/now/now_page.rs, ui/common/playbar.rs, comic/api.rs, comic/cmt.rs. Cargo 0.6.7. Chưa biên dịch. Ảnh hưởng CPU / RAM: không đổi (giải mã chuỗi một lần khi tải bình luận). Hoàn tác: bản zip V0_6_6.


## v0.6.8 (2026-12-07): tải sẵn trang truyện khi rê chuột (mở truyện nhanh)
- Người dùng báo: tải thông tin / tag / chương trong cửa sổ truyện khá lâu. Nguyên nhân: mỗi truyện cần 2 yêu cầu mạng nối tiếp (trang truyện lấy mã, rồi API chương), lần đầu mở mới phải chờ (lần sau đã lưu đĩa từ v0.5.3).
- Đã làm: `cache::detail_prefetch` (comic/cache.rs): rê chuột trên thẻ ~0,3 giây thì tải sẵn và lưu đĩa; mỗi lần 1 truyện, luồng mức thấp, mỗi truyện thử 1 lần mỗi phiên, bỏ qua truyện đã nhớ dưới 10 phút, không chạy khi đang kéo cuộn nhanh hoặc cửa sổ truyện đang mở. explore.rs ghi nhận thẻ đang rê (`hov`).
- Tính khi nào / lưu ở đâu / khi nào tính lại: khi rê chuột; lưu comic/detail/<truyện>.json (như cũ); tính lại sau 10 phút khi mở. Ảnh hưởng CPU / RAM: cộng 1 luồng mạng nhẹ chỉ khi rê chuột; chưa đo. Chưa biên dịch. Hoàn tác: bản zip V0_6_7.
- Tiếp theo (kế hoạch COMIC bước 4a): tìm truyện (ô Tìm nhanh khi ở COMIC, theo cm_search.js: /api/v2/search, hiện bìa + tên + chương mới nhất).


## v0.6.9 (2026-12-07): COMIC bước 4a: Tìm truyện
- Làm theo cm_search.js + cm_gtt.py `search` của app cũ. Ctrl+K hoặc bấm ô Tìm nhanh khi đang ở trang COMIC (phím 4-6) mở ô Tìm truyện; các trang khác vẫn tìm nhạc như cũ. Gõ, ngừng 0,3 giây thì tìm (/api/v2/search?p=0&searchValue=...), hiện tối đa 8 kết quả (bìa, tên, "Truyện tranh · Chương N"); bấm hoặc Enter mở cửa sổ truyện ở Khám phá; Esc / bấm ra ngoài đóng.
- File mới: ui/comic/search.rs. Sửa: comic/api.rs (`search`, dùng lại `parse_filter`), ui/comic/explore.rs (`covers_mut`, `open_item`), ui/comic/mod.rs, app.rs (`toggle_search`, `csearch`). Cargo 0.6.9.
- Tính khi nào / lưu ở đâu: tìm khi ngừng gõ, KHÔNG lưu đĩa (kết quả đổi theo chữ gõ); bìa dùng chung cache đĩa + LRU của Khám phá. Ảnh hưởng CPU / RAM: đứng yên 0; chỉ vẽ khi ô mở; mỗi lần tìm 1 luồng mạng ngắn. Chưa đo, chưa biên dịch. Hoàn tác: bản zip V0_6_8.
- Chưa làm (4b+): Enter xem tất cả kết quả ở trang chủ, trang Theo dõi (follows.json đã có), chấm Mới / tim trên thẻ, Tùy chỉnh giao diện COMIC, Cài đặt nhóm COMIC. Chưa xác minh: phản hồi /api/v2/search giống home/filter (theo app cũ là cùng cấu trúc result.data).


## v0.6.10 (2026-12-07): sửa kẹt phím 1-6 sau khi bấm truyện + Backspace kiểu app cũ
- Người dùng báo: thanh tìm kiếm hiếm khi bấm vào mà không gõ được / không nháy con trỏ; nguyên nhân tìm ra: sau khi bấm một truyện thì phím 1-6 không chuyển trang.
- Nguyên nhân (suy ra từ code, Chưa xác minh trên máy): egui chặn mọi phím tắt khi còn BẤT KỲ phần tử giữ tiêu điểm (`wants_keyboard_input`). Ô Tìm nhanh / Tìm truyện đã đóng hoặc thẻ truyện vừa bấm vẫn giữ tiêu điểm. App cũ tự blur nút sau khi bấm (app.js).
- Sửa (app.rs): mỗi khung, ô tìm đã đóng thì trả tiêu điểm; khi cửa sổ truyện mở thì trả tiêu điểm (cửa sổ truyện không có ô gõ). Ô Tìm nhanh / Tìm truyện (quick.rs, comic/search.rs) có id cố định và tự lấy lại tiêu điểm khi đang mở (luôn có con trỏ nháy).
- Backspace theo app cũ (core/nav_back.js, comic/cm_app.js): trang COMIC = đóng cửa sổ truyện (lên một cấp); trang MUSIC = về trang đã xem trước đó (lịch sử tối đa 60, `hist` ở app.rs); không bắt khi đang gõ chữ, có hộp thoại / menu / Tùy chỉnh giao diện; trang Nghệ sĩ vẫn lùi như cũ. Space đã có (phát / tạm dừng, không bắt khi đang gõ); phần "blur sau khi bấm" của app cũ nay có nhờ dọn tiêu điểm ở trên.
- File: app.rs, ui/common/quick.rs, ui/common/top_menus.rs (`cur_open`), ui/comic/search.rs, ui/comic/detail.rs (`close`), ui/comic/explore.rs (`detail_open`, `close_detail`). Cargo 0.6.10.
- Ảnh hưởng CPU / RAM: không đổi. Chưa biên dịch (môi trường chat không có cargo). Hoàn tác: bản zip V0_6_9.
- Chưa làm: Backspace trong Trình đọc (chưa có Trình đọc, bước 5); lịch sử chưa nhớ album / thư mục Thư viện (app cũ có).


## v0.6.11 (2026-12-07): đính chính v0.6.10, kẹt bàn phím do trình duyệt nhúng
- Người dùng báo v0.6.10 VẪN lỗi: ô tìm không gõ được, phím 1-6 và Shift+` không chạy, chuột vẫn bấm được, sau khi mở / đóng bảng truyện.
- Đính chính: cách sửa v0.6.10 (dọn tiêu điểm egui) không đủ. Nghi vấn chính (Chưa xác minh trên máy): mở truyện gọi website, khi API bị chặn thì tạo khung WebView2 (platform/webfetch.rs) và nó chiếm bàn phím cấp Windows nên cửa sổ app không nhận phím (chuột vẫn chạy) và sau khi đóng khung vẫn không trả lại.
- Sửa (webfetch.rs): tạo khung với `with_focused(false)`; khung ẩn luôn `focus_parent()` (trả bàn phím về app) mỗi lần bơm việc, khi ẩn và trước khi đóng hẳn. Giữ phần sửa v0.6.10.
- Ảnh hưởng CPU / RAM: không đổi. Chưa biên dịch. Hoàn tác: bản zip V0_6_10.
- Còn mở: nếu vẫn kẹt thì nguyên nhân khác; cần người dùng cho biết ở bước nào kẹt (vừa mở truyện hay sau khi đóng, có hiện chữ lỗi mạng / khung website không).


## v0.6.12 (2026-12-07): ghi quy tắc Tùy chỉnh giao diện theo trang (chỉ tài liệu, không đổi code)
- Người dùng báo bản v0.6.11 tạm ổn (hết kẹt bàn phím, chưa thấy lỗi), và yêu cầu: (1) đem mọi thiết lập giao diện ở Cài đặt vào chế độ Tùy chỉnh giao diện; (2) menu Tùy chỉnh chỉ hiện thiết lập của trang đang mở + chung; (3) chỉnh UI / font độc lập từng khối hoặc cả trang; (4) thêm quy tắc: build trang nào cũng phải có chế độ Tùy chỉnh trang đó. Nhắc lại việc cũ chưa làm: độ đậm chữ riêng từng khối (TIEN_DO_FIX v0.0.62 chỉ làm độ đậm NỀN khung).
- Đã làm: thêm QUY_TAC B10; thêm kế hoạch T1-T5 vào KE_HOACH_BUILD. Code chưa đổi (Cargo 0.6.12 chỉ để đánh số lượt).
- Còn lại: T1 (độ đậm chữ từng khối) làm ở lượt kế, rồi T2-T5. Hoàn tác: không cần (chỉ tài liệu).


## v0.6.13 (2026-12-07): T1 độ đậm chữ riêng từng khu (QUY_TAC B10)
- Làm: bảng Tùy chỉnh giao diện (Shift+`) có hàng "Độ đậm chữ": ô chọn Mặc định / Thường / Đậm / Mỏng cho CẢ TRANG và RIÊNG TỪNG KHU, chỉ hiện khu của trang đang mở (Đang phát: Thông số, Tên bài, Hàng tab; Thư viện: Hàng nút, Cây thư mục, Danh sách; Nghệ sĩ: Đầu trang, Cột thông tin, Cột Album) cộng Thanh phát, Tên bài thanh phát, Thanh tab.
- Cách làm: lưu ở phần tử [1] của mã khu f.fs* trong bố cục (cfg.now_ui.layout), khu chưa chọn thì theo cả trang (f.fsnow / f.fslib / f.fsart / f.fsbar). theme.rs: `set_page`, `weight_of`, `ZW/PW`; `plain` / `bold` / `semi` đổi họ font theo độ đậm. Thêm họ font "light" = Segoe UI Light (segoeuil.ttf; không có thì dùng font thường). Thư viện: `zone` dùng `set_zone`. app.rs đặt độ đậm cả trang cùng chỗ đặt cỡ chữ.
- File: ui/common/theme.rs, ui/now/free_layout.rs (`wsel`), ui/library/lib_page.rs, app.rs. Cargo 0.6.13.
- Giới hạn: chỉ 3 mức (egui không đổi độ đậm mượt); chữ vẽ bằng `.size()` / nhãn mặc định của egui (không qua plain / bold) chưa đổi đậm (ví dụ thanh công cụ Tùy chỉnh, một số nút). Nút "Mặc định" của cỡ chữ cũng xóa luôn độ đậm của khu đó.
- Tính khi nào / lưu ở đâu: không tính nặng; lưu trong cấu hình. Ảnh hưởng CPU / RAM: không đổi (thêm 1 font Light ~ vài trăm KB khi nạp). Chưa biên dịch, chưa thử. Hoàn tác: bản zip V0_6_12.
- Chưa làm: T2 (chuyển thiết lập giao diện khỏi Cài đặt), T3 (lọc menu theo trang, mới lọc phần độ đậm), T4 COMIC, T5.


## v0.6.14 (2026-12-07): tách khu chữ tên bài / nghệ sĩ / album + T2 chuyển thiết lập giao diện sang Tùy chỉnh (QUY_TAC B10)
- Người dùng báo: tên bài, nghệ sĩ, album - năm là KHÁC NHAU, không được gộp chung một khu; yêu cầu tiếp tục kế hoạch.
- Đính chính v0.6.13: khu `f.fsntitle` trước đây gom cả 3 dòng. Nay tách 3 khu chữ riêng (cỡ + độ đậm): `f.fsntitle` (tên bài), `f.fsnartist` (nghệ sĩ), `f.fsnalbum` (album và năm); ai đã chỉnh `f.fsntitle` cũ thì giờ chỉ còn áp cho tên bài (đặt lại hai khu kia nếu cần). File: ui/now/now_page.rs.
- T2 (làm): bảng Tùy chỉnh giao diện (Shift+`) có thêm vùng cuộn "Chữ của trang này" (cỡ chữ % + độ đậm từng khu của trang đang mở, cộng độ đậm cả trang) và "Chung (mọi trang)" (Thanh tab, Thanh phát, thanh tua theo màu bìa, hiện số thời gian, kiểu giao diện, nền kính trong suốt, độ phủ tối, cỡ giao diện); trang Đang phát có thêm "Nền ngả theo màu bìa". Cài đặt: đã XÓA các thiết lập giao diện này (chỉ còn ghi chú trỏ sang Tùy chỉnh) và hàm `fs_row` (mã chết). Cỡ giao diện chỉ áp dụng khi thả chuột; kiểu giao diện đổi ngay.
- T3 (một phần): vùng chữ chỉ hiện khu của trang đang mở + phần chung (Đang phát / Thư viện / Nghệ sĩ). Các trang khác (Trang chủ, Khám phá, Theo dõi) chưa có khu chữ riêng.
- File: ui/now/free_layout.rs (`Misc`, `fsel`, `wsel`, vùng chữ), ui/now/now_page.rs, ui/settings/settings_win.rs, app.rs (truyền / ghi ngược `Misc`). Cargo 0.6.14.
- Ảnh hưởng CPU / RAM: không đổi. Chưa biên dịch, chưa thử. Hoàn tác: bản zip V0_6_13.
- Còn lại: T4 bảng Tùy chỉnh COMIC (Khám phá / Theo dõi / cửa sổ truyện), T5 rà lại Cài đặt (nhóm COMIC khi có). Giới hạn cũ: chữ vẽ bằng .size() chưa đổi độ đậm.


## v0.6.15 (2026-12-07): T4 bảng Tùy chỉnh giao diện COMIC (Khám phá + cửa sổ truyện) (QUY_TAC B10)
- Làm: ở trang Khám phá, Shift + ` mở bảng nổi "Tùy chỉnh: Khám phá" (thay vì bảng của trang nhạc). Dựng từ cm_tune.js app cũ (nhóm G.list, G.detail, cùng khoảng giá trị): Độ rộng bìa 100-300 px, Chiều cao bìa 120-200 %, Khoảng cách thẻ 4-30 px, Hiệu ứng rê chuột 0-150 % (0 = tắt), Cỡ chữ trên bìa 80-150 %; Cửa sổ truyện: Độ rộng 500-1400 px, Chiều cao 50-100 %, Độ rộng bìa lớn 100-260 px. Nút Đặt lại / Xong (Esc cũng đóng). Áp ngay, lưu trong cấu hình (`cfg.cm_ui`, mặc định ở core/defaults.rs `COMIC_*`).
- Đính chính: mặc định Chiều cao bìa giữ 170 % và Độ rộng bìa lớn 260 px theo số người dùng đang dùng (code cũ 150 % / 170 px); ghi ở defaults.rs.
- File: ui/comic/tune.rs (MỚI), ui/comic/explore.rs (lưới đọc `cu`; thẻ nhận `hv`, `fs`), ui/comic/detail.rs (nhận `ComicUi`; bỏ hằng POP_W, COVER_W), core/config.rs (`ComicUi`), core/defaults.rs, app.rs (gọi bảng khi trang >= 3 và chế độ Tùy chỉnh bật; gán `explore.cu`). Cargo 0.6.15.
- Giới hạn: Hiệu ứng rê chuột chỉ làm bìa sáng lên (chưa phóng to nhẹ như app cũ); chưa có độ đậm chữ riêng khu COMIC (T1 cho COMIC); chưa có Theo dõi / Lịch sử / Trình đọc nên chưa có bảng riêng cho chúng (làm cùng lúc khi dựng các trang đó).
- Tính khi nào / lưu ở đâu: không tính nặng; chỉ đổi số đo lưới. Đổi cỡ chữ thì cắt lại tên truyện một lần (cache `short`). Ảnh hưởng CPU / RAM: không đổi. Chưa biên dịch (môi trường chat không có cargo), chưa thử. Hoàn tác: bản zip V0_6_14.
- Còn lại: thử tay v0.6.14 + v0.6.15; T5 rà Cài đặt (nhóm COMIC khi có); COMIC bước 4b / 3b / 5.


## v0.6.16 (2026-12-07): sửa tách dấu tiếng Việt toàn app + dựng trang Theo dõi (COMIC 4b, bản cục bộ)
- Người dùng báo (ảnh lời bài hát): dấu tiếng Việt bị tách rời khỏi chữ ("phả i", "mô.t") và yêu cầu kiểm tra MỌI khu vực. Nguyên nhân: dữ liệu ở dạng NFD (chữ + dấu kết hợp), font app không ghép dấu rời. Trước đây chỉ COMIC có `core::nfc::nfc_vi`; phía nhạc chưa chuẩn hóa.
- Sửa (chuẩn hóa ngay ở đầu vào, tính một lần): library/scan.rs (tag tên bài / nghệ sĩ / album / thể loại, tên file dự phòng), library/cache.rs (`load` chuẩn hóa bản lưu cũ, không cần quét lại), library/lyrics.rs (`parse`: file .lrc, lời nhúng, lời tải từ LRCLIB), library/artist_store.rs (`load`: tiểu sử nghệ sĩ), library/playlists.rs (`load`: tên danh sách phát). Dữ liệu người dùng gõ trong app là NFC sẵn. Chưa kiểm: tên thư mục trong cây Thư viện (lấy từ đường dẫn hệ thống), văn bản website ngoài COMIC.
- Theo dõi: trang 5 (cfg.page == 4) dựng mới ui/comic/follow.rs: lưới thẻ bìa các truyện đã theo dõi (follows.json), cùng thẻ với Khám phá (`explore::card`), ảo hóa theo hàng, dùng chung bộ bìa (`Covers`) của Khám phá, bấm thẻ mở cửa sổ truyện (nút Theo dõi / Bỏ theo dõi; đóng cửa sổ thì danh sách nạp lại). Rời trang thì nạp lại lần sau (`leave`). Trống thì hiện lời nhắc như app cũ. `DetailWin` luôn nạp lại follows khi mở (Khám phá và Theo dõi cùng ghi một file). Tùy chỉnh giao diện Theo dõi: bảng riêng (cm_fl: bìa rộng / cao, khoảng cách, rê chuột, cỡ chữ), cửa sổ truyện dùng chung cm_ui (B10.1).
- File: core/nfc.rs (không đổi), library/{scan,cache,lyrics,artist_store,playlists}.rs, ui/comic/{follow(MỚI),explore,detail,tune,mod}.rs, core/config.rs (`cm_fl`), app.rs. Cargo 0.6.16.
- Chưa làm (Theo dõi): chấm "Mới" và tiến độ đọc (cần lịch sử đọc), đồng bộ danh sách theo dõi từ website (app cũ báo "Không đồng bộ được Theo dõi từ website" khi phiên hết hạn; cần API follow của website, chưa khảo sát), bảng thông báo chương mới.
- Tính khi nào / lưu ở đâu: chuẩn hóa dấu tính một lần khi quét / nạp (chuỗi ngắn, không ảnh hưởng CPU đáng kể); bản lưu cũ chuẩn hóa mỗi lần nạp (vài chục ms cho ~vài nghìn bài, Chưa đo). Theo dõi: không tính nặng. Ảnh hưởng CPU / RAM: không đổi đáng kể. Chưa biên dịch, chưa thử. Hoàn tác: bản zip V0_6_15.

## 2026-12-07 - v0.6.17: bỏ Trang chủ / Lịch sử, Esc theo thứ tự, Backspace quay lại
- Yêu cầu người dùng: app cũ đã đồng bộ Theo dõi + lịch sử đọc với website (đối chiếu code: cm_lib_web.py `cm_fav_sync` / `cm_web_sync`, cm_push_web.py; ghi chú HANDOFF cũ "chưa khảo sát" là chưa đúng); bỏ Trang chủ và Lịch sử; Esc đóng bảng theo thứ tự mở; Backspace quay lại trang đã xem.
- File: input/esc.rs (MỚI), input/mod.rs, input/keymap.rs (PAGE_KEYS 5), app.rs, core/defaults.rs (PAGE = 1), ui/common/tabbar.rs (5 chấm, viên thuốc 104 px), ui/common/edge_nav.rs (xoay vòng trang 1-4), top_menus.rs, quick.rs, ui/comic/search.rs, tune.rs, detail.rs, ui/audio/audio_center.rs, ui/now/free_layout.rs; Cargo.toml 0.6.17; tài liệu: QUY_TAC B12, DAC_TA_TINH_NANG, DAC_TA_TOOLTIP_ICON, BAN_DO_APP, CAU_TRUC, KE_HOACH_BUILD, HANDOFF.
- Kết quả: mở app luôn vào trang 1-5 (cfg.page = 0 cũ tự về 1); Thanh phát luôn hiện; dọn mã `page != 0`. Esc: `Stack::sync` đầu mỗi khung hình, mỗi bảng chỉ đóng khi `esc::hit` (là bảng mở sau cùng). Backspace: đóng cửa sổ truyện trước, không thì lùi trang đã xem (mọi trang, kể cả COMIC).
- Kiểm thử: CHƯA BIÊN DỊCH (không có cargo); đã soát ngoặc app.rs cân bằng. Lỗi biên dịch có thể gặp: import `Key` thừa ở quick.rs / search.rs (chỉ cảnh báo).
- Ảnh hưởng CPU / RAM: không đổi (Stack chỉ vài phép so sánh mỗi khung). Tính nặng: không có. Hoàn tác: bản zip V0_6_16.
- Còn lại: Esc chưa theo thứ tự cho vài lớp nhỏ trong trang (khung quy tắc lời, hộp cắt ảnh nghệ sĩ, đổi tên danh sách, Karaoke); đồng bộ website cho Theo dõi / tiến độ (việc kế tiếp).

### 2026-12-07 - v0.6.18 - COMIC: đồng bộ Theo dõi với website (bước nhỏ 1/3)
- Việc: kéo Theo dõi của tài khoản website về app (cm_fav_sync, phần Theo dõi) và đẩy bật / tắt Theo dõi của app lên website (cm_push_web.follow / cm_gtt.follow_set). Chia nhỏ theo yêu cầu người dùng để không hết token: bước 2 = tiến độ đọc + chấm Mới (cm_web_sync), bước 3 = đẩy chương đã đọc (cm_push_web.track) khi có Trình đọc.
- File: src/comic/sync.rs (MỚI), comic/api.rs (`follows_page`, `post_form`), comic/mod.rs, ui/comic/follow.rs (dòng trạng thái + nút "Đồng bộ website", tự chạy MỘT lần mỗi lần mở app khi vào trang), ui/comic/detail.rs (`toggle_fav` gọi `sync::on_toggle` ở luồng nền), Cargo.toml 0.6.18; tài liệu.
- Kết quả (logic như app cũ): thêm truyện mới từ website (trừ truyện đã bỏ theo dõi ở app, khóa unf); cập nhật bìa + chương mới; bỏ khỏi app truyện đã bỏ theo dõi trên website (chỉ truyện từng có ở website, cờ ws; chỉ khi đọc hết danh sách và danh sách không rỗng); xếp theo thứ tự trang Theo dõi website, truyện chỉ có ở app xếp cuối. Đẩy lên: chỉ gửi khi trạng thái website khác (POST /api/comic/follow: comicId, push=false, followSessionId rỗng). Dữ liệu mới: data/comic_cache/follow_meta.json (ws, unf), sync_debug.json (chẩn đoán, không có mã đăng nhập).
- Khác app cũ: chưa làm `rd` (tiến độ đọc kèm mục Theo dõi) và cm_web_sync (localStorage website: native Chưa xác minh cách lấy, xem bước 2); bình luận / Khám phá không đổi.
- Kiểm thử: CHƯA BIÊN DỊCH (không có cargo); đã soát cân ngoặc 4 file sửa. Chưa thử trên website thật.
- Tính nặng (B3.11): Tính khi nào = vào trang Theo dõi lần đầu mỗi lần mở app + bấm nút; chỉ tải trang danh sách (~vài trang JSON), không giải mã ảnh; lưu ở follows.json + follow_meta.json; chỉ ghi đĩa khi có thay đổi thật (B3.10); luồng nền mức thấp, giao diện không chờ.
- Ảnh hưởng CPU / RAM: gần như không đổi (một luồng nền ngắn lúc đồng bộ; đứng yên 0%). Hoàn tác: bản zip V0_6_17.
- Còn lại: bước 2 cm_web_sync + chấm Mới; thử trên máy người dùng (xem HANDOFF).

### 2026-12-07 - v0.6.19 - COMIC: làm mới như trình duyệt (QUY_TAC B13)
- Việc: người dùng thấy nút Đồng bộ / ngưỡng 5 phút rườm rà; muốn như lướt web: vào trang là cập nhật, F5 là làm mới, cho cả Khám phá và Theo dõi.
- File: ui/comic/explore.rs (`leave`, vào trang luôn làm mới trang đầu ở nền, F5; bỏ ngưỡng FRESH_SECS), ui/comic/follow.rs (bỏ nút + chữ "Đã đồng bộ"; vào trang và F5 thì đồng bộ ngay, chỉ hiện lỗi), app.rs (gọi `explore.leave()` khi rời trang 3), input/keymap.rs (`REFRESH_KEY` = F5), ui/settings/settings_win.rs (dòng F5 ở Phím tắt), Cargo.toml 0.6.19; tài liệu (QUY_TAC B13, DAC_TA_TINH_NANG, DAC_TA_TOOLTIP_ICON, HANDOFF).
- Kết quả: cuộn / vị trí Khám phá về đầu mỗi lần vào lại trang (như mở lại trang web); làm mới Khám phá dùng đường cũ (truyện mới lên đầu, truyện cũ giữ phía sau). Đồng bộ Theo dõi như v0.6.18 nhưng chạy mỗi lần vào trang và F5.
- Kiểm thử: CHƯA BIÊN DỊCH; đã soát cân ngoặc app.rs, explore.rs, follow.rs.
- Tính nặng (B3.11): Tính khi nào = vào trang COMIC hoặc F5; tải 1 trang danh sách (Khám phá) hoặc các trang Theo dõi (JSON nhỏ); lưu recent.json / follows.json chỉ khi có đổi; luồng nền. Ảnh hưởng CPU / RAM: không đáng kể (đứng yên 0%). Hoàn tác: bản zip V0_6_18.
- Còn lại: như HANDOFF (bước 2 chương đã đọc + chấm Mới).

### 2026-12-07 - v0.6.20 - COMIC: đăng nhập trong khung website nhúng, bỏ việc dán Cookie
- Việc: người dùng hỏi vì sao phải dán Cookie trong khi app cũ không cần. Nguyên nhân: app cũ lấy dữ liệu qua khung website nhúng đã đăng nhập; app Rust gọi thẳng website nên website không biết bạn là ai, và chỉ chuyển sang khung nhúng khi lỗi 403 / "hết hạn" (không có trường hợp "cần đăng nhập" của Theo dõi).
- File: platform/webfetch.rs (`post`, `login`; JS hỗ trợ POST; yêu cầu "__login__" hiện khung ngay; `apply` dùng chung), comic/api.rs (`need_web` = "hết hạn" hoặc "cần đăng nhập" thì đi qua khung nhúng; `post_form` có mã dán thì gửi thẳng, không thì gửi qua khung), comic/sync.rs + ui/comic/follow.rs (bỏ điều kiện bắt buộc có Cookie; nút "Đăng nhập website" khi lỗi cần đăng nhập; nút "Xong, đóng khung website" khi khung đang hiện), ui/comic/explore.rs (`pill` dùng chung), Cargo.toml 0.6.20; tài liệu (QUY_TAC B13.4, DAC_TA_TINH_NANG, DAC_TA_TOOLTIP_ICON, HANDOFF).
- Cách dùng: lỗi cần đăng nhập thì bấm "Đăng nhập website", đăng nhập trong khung, bấm "Xong, đóng khung website" (tự đồng bộ lại). Các lần sau tự chạy. Bật / tắt Theo dõi ở cửa sổ truyện tự gửi qua khung nhúng.
- Kiểm thử: CHƯA BIÊN DỊCH; đã soát cân ngoặc 5 file sửa. Chưa xác minh: hồ sơ WebView2 nhớ đăng nhập qua các lần mở app (app cũ ghi nhớ; ghi chú v0.5.19 cũng nói hồ sơ nhớ); POST qua khung nhúng chưa thử trên website thật.
- Tính nặng (B3.11): khung nhúng chỉ mở khi cần, tự đóng sau ~8 giây rảnh (như v0.5.19). Ảnh hưởng CPU / RAM: có tăng ngắn lúc khung mở; đứng yên 0%. Hoàn tác: bản zip V0_6_19.

### 2026-12-07 - v0.7.0 - COMIC > Theo dõi: thẻ giống app cũ + bảng Tùy chỉnh giống app cũ
- Việc: người dùng gửi ảnh app cũ 3.3.12 (Theo dõi + menu Tùy chỉnh) yêu cầu dựng lại đúng. Dựng từ code cũ: cm_app.js (`card`, `ago`, `rdn`), cm_app.css (.cma-card, .cma-rows, .cma-cr, .cma-tag, .cma-ov), cm_gtt.py (`_filter`: chapterLatest + chapterLatestDate, latts), cm_tune.js (G.lib, G.detail, PG, fill), cm_tune.css (#cm-tune).
- Thẻ Theo dõi: khung bo 14 nền đen 22%, bìa + tên trên bìa, tim tròn nền màu nhấn góc phải, dưới bìa 2 hàng chương mới nhất (chấm đỏ #d33, số chương, giờ đăng căn phải; "N ngày trước" tính lại theo thời gian trôi qua, cache chuỗi mỗi phút).
- Bảng Tùy chỉnh: chỉ hiện thiết lập của trang đang mở (Theo dõi / Khám phá: nhóm lưới; đang mở cửa sổ truyện: nhóm Trang truyện, như PG.detail) - trước đây Theo dõi lẫn nhóm cửa sổ truyện sai với app cũ; mỗi thanh: nhãn trái, số phải, thanh trượt đầy ngang; "Cỡ chữ" (nhãn như app cũ); nút Xong / Đặt lại căn phải. Mặc định riêng Theo dõi theo app cũ G.lib: bìa cao 150%, khoảng cách 14 px (cấu hình đã lưu giữ nguyên).
- File: comic/api.rs (Item thêm `lat`, `latts`; `parse_filter` đọc chapterLatest / chapterLatestDate), comic/sync.rs (chép `lat` khi đổi), ui/comic/follow.rs (`card_fav`, `ago`), ui/comic/explore.rs (`fade` thành pub(super)), ui/comic/tune.rs (viết lại), core/config.rs (`ComicUi::lib`), app.rs (truyền cờ cửa sổ truyện), Cargo.toml (0.7.0).
- Phiên bản: HANDOFF cũ ghi "lượt kế 0.6.21" là SAI theo QUY_TAC B6 (Z đã 20 thì tăng Y): lượt này là 0.7.0.
- Kiểm thử: CHƯA BIÊN DỊCH (không có cargo trong phiên); đã soát cân ngoặc 6 file sửa (api.rs, sync.rs, config.rs lệch sẵn do dấu ngoặc trong chuỗi, bằng bản 0.6.20).
- Chưa làm / khác app cũ: chấm chương ĐÃ ĐỌC (xám) cần dữ liệu đồng bộ bước 2 nên mọi chấm đang đỏ; chấm "Mới"; bìa phóng to nhẹ khi rê chuột (chỉ sáng lên); bấm hàng chương chưa đọc thẳng chương (chưa có Trình đọc).
- Tính nặng (B3.11): Tính khi nào = lúc vẽ thẻ nhìn thấy, chuỗi giờ đăng tính lại mỗi phút / thẻ; lưu ở RAM (không ghi đĩa); `lat` lưu cùng follows.json, chỉ ghi khi đổi. Ảnh hưởng CPU / RAM: không đáng kể (thẻ ảo hóa, đứng yên 0%). Hoàn tác: bản zip V0_6_20.

### 2026-12-07 - v0.7.1 - COMIC: sửa lỗi build v0.7.0 + chấm chương ĐÃ ĐỌC (đồng bộ bước 2)
- Lỗi build v0.7.0 (người dùng gửi): `tune::show` không tìm thấy, vì lượt trước ghi tune.rs thành MỘT dòng chú thích (ký tự \n thay vì xuống dòng). Đã ghi lại đúng 57 dòng; soát các file .rs khác không bị. Người dùng: KHÔNG làm hiệu ứng phóng to khi rê chuột (bỏ khỏi việc còn lại).
- Việc: chấm chương đã đọc (xám) trên thẻ Theo dõi như app cũ `rdn`. Nguồn: localStorage `read_chapter` của website {mã truyện: "31,30,29"} đọc qua khung website nhúng (app cũ cm_gtt.py `webread`, host_fetch.py `storage`).
- File: platform/webfetch.rs (`storage`, JS `LS` chỉ đọc), comic/sync.rs (`pull_read`, `read_load`, `pull_all`), ui/comic/follow.rs (nạp `read`, chấm xám / đỏ), Cargo.toml (0.7.1).
- Kết quả: vào Theo dõi / F5 thì kéo Theo dõi rồi kéo chương đã đọc; website trả rỗng (chưa đăng nhập) thì giữ dữ liệu cũ, không báo lỗi (ghi sync_debug.json `doc_loi`). Chưa làm: nhập `history_info`, chấm "Mới", đẩy chương đã đọc lên website (bước 3, cần Trình đọc).
- Kiểm thử: CHƯA BIÊN DỊCH; đã soát cân ngoặc 3 file. Chưa xác minh: website có lưu `read_chapter` đúng dạng app cũ ghi nhận (2.8.14) và khung nhúng đọc được localStorage.
- Tính nặng (B3.11): Tính khi nào = mỗi lần vào Theo dõi / F5, ở luồng nền; lưu read_web.json chỉ khi đổi; ảnh hưởng CPU / RAM: không đáng kể (khung nhúng mở ngắn như v0.6.20). Hoàn tác: bản zip V0_7_0.

## v0.7.2 (2026-12-07) - COMIC Trình đọc bước 1 + toàn màn hình chỉ bằng phím F
- Yêu cầu người dùng: app cũ bấm vào đọc là toàn màn hình, Esc mới ra; đổi thành chỉ khi bấm F trong trang đọc mới toàn màn hình (QUY_TAC B14). Tra code app cũ: cm_app.js `fs()` / `dock()` (tự toàn màn hình + phủ kín), modules/window/fullscreen_web.py, cm_gtt.py `pages` / `img` / `track`, modules/comic/reader_js/keys.py (← → chương, ↑ ↓ cuộn).
- Đã làm: Trình đọc cuộn dọc (ui/comic/reader.rs MỚI): phủ kín cửa sổ, chỉ dựng trang đang thấy + đệm, ảnh tải nền thu nhỏ rộng <= 1100 px, LRU 10 ảnh; chuyển chương (nút, ← →), ↑ ↓ cuộn, nút Chương sau cuối chương, báo website đã đọc (api::track). F = WinReq::Fullscreen (runner.rs); Esc thoát toàn màn hình trước rồi đóng; Backspace đóng. Bảng Tùy chỉnh "Trình đọc" (tune.rs; ComicUi rw / rg / rb). Bấm chương hoặc nút "Đọc từ đầu" ở cửa sổ truyện mở Trình đọc. Bảng Tùy chỉnh nay nổi trên Trình đọc (Order::Tooltip).
- File: comic/api.rs (`pages`, `page_bytes`, `track`), ui/comic/reader.rs (MỚI), ui/comic/detail.rs (bấm chương, `take_read`), explore.rs / follow.rs (`take_read`), ui/comic/tune.rs, core/config.rs + core/defaults.rs, input/esc.rs (Ov::Reader), input/keymap.rs (READER_FULL_KEY), app.rs (WinReq::Fullscreen, nối Reader, chặn phím 1-5 / ← → nhạc / Backspace khi đang đọc), platform/runner.rs, ui/settings/settings_win.rs (danh sách phím).
- Tính nặng (B3.11): ảnh trang tải + giải mã khi cuộn tới, tối đa 4 ảnh cùng lúc ở luồng nền mức thấp, KHÔNG lưu đĩa (app cũ cũng không lưu; ảnh chương lớn, xóa khi đóng chương), RAM trần 10 ảnh ~ <= 40 MB. Ảnh hưởng CPU / RAM: chỉ khi đang đọc; đo Task Manager khi cuộn một chương dài (Chưa đo).
- Kiểm thử: CHƯA BIÊN DỊCH (không có cargo); đã soát cân ngoặc. Chưa xác minh: API loadAll trả đúng định dạng trên website thật; egui 0.33 `ScrollArea::vertical_scroll_offset`, `Context::content_rect`, `Window::order`; ảnh WebP/AVIF (AVIF chưa bật trong image).
- Còn lại: chấm "Mới" + history_info; đọc chương liên tục; nhớ vị trí cuộn; đẩy tiến độ cũ (bước 3) đã có `track` cho chương đang đọc, chưa cập nhật chấm xám ngay tại thẻ.

## v0.7.3 (2026-12-07) - Sửa lỗi Trình đọc "Website trả dữ liệu lạ" + khung thẻ Theo dõi dễ thấy
- Nguyên nhân: comic/api.rs `check_status` cắt nội dung còn 200 ký tự nên JSON loadAll bị hỏng. Sửa: trả đủ nội dung.
- Thẻ Theo dõi: nền thẻ đậm hơn (alpha 56 -> 90 tối / 70 sáng), viền dùng đủ màu line (ui/comic/follow.rs `card_fav`).
- Kiểm thử: CHƯA BIÊN DỊCH. Ảnh hưởng CPU / RAM: không đáng kể.

## v0.7.4 (2026-12-07) - Trình đọc: bỏ thanh trên, giữ thanh phát, đọc liên tục, nút tròn đổi chương, chấm chọn chương, nền Mica / Sáng / Tối; sửa khung trả lời bình luận
- Yêu cầu người dùng: (1) trả lời bình luận nhìn lạ; (2) bỏ thanh trên Trình đọc; (3) hai mũi tên mép trong để đổi chương; (4) đọc chương sau tự nối; (5) icon chấm tròn rê vào ra bảng chọn chương (không miniplayer); (6) trang đọc vẫn có thanh phát; (7) bảng Tùy chỉnh có nền Mica / Sáng / Tối.
- Đã làm: ui/comic/reader.rs viết lại (vẽ trong khung trang `page_rect` của app.rs nên thanh tab + thanh phát còn; Seg nhiều chương nối nhau, `push_seg` khi cuộn gần cuối nếu `rc`; báo website đã đọc khi chương thành chương đang đọc; nút tròn `circ`; chấm tròn + bảng chọn chương ảo hóa, mới nhất trên cùng, chương đang đọc tô đậm; nút "Truyện" thoát). Tùy chỉnh (tune.rs): nền Mica / Sáng / Tối, đọc liên tục Bật / Tắt, độ rộng + cỡ chữ ngăn chương (ComicUi rbg / rc / chw / cfs). comments.rs: khung trả lời chốt bề ngang trước (hết chữ rớt từng chữ).
- Chưa làm: bình luận THEO CHƯƠNG trong Trình đọc (cần tra app cũ cm_cmt.js / cm_app.js xem hiện ở đâu), nạp trước ảnh chương sau.
- Kiểm thử: CHƯA BIÊN DỊCH; đã soát cân ngoặc. Chưa xác minh: `ScrollArea::enable_scrolling`, `Shape::line`. Ảnh hưởng CPU / RAM: như v0.7.2 (LRU 10 ảnh), thêm vài chương nối trong bộ nhớ chỉ là danh sách địa chỉ.

## v0.7.5 (2026-12-07) - Trình đọc: bình luận riêng của từng chương (như app cũ)
- Tra app cũ: cm_app.js `blk` đặt khung bình luận (`section.cmt data-ch`) dưới các trang của MỖI chương, cm_cmt.js nhớ theo truyện / chương, nút Xem thêm.
- Đã làm: ui/comic/reader.rs: mỗi chương nối có khung "Bình luận" dưới trang, tải khi cuộn tới gần (cmt::comments(cid, số chương, trang)), đo chiều cao thật để xếp chỗ, Xem thêm / Thử lại; dùng lại `comments::one` (nay `pub`) với bảng màu theo nền Mica / Sáng / Tối.
- Chưa làm: gửi bình luận, nạp trước ảnh chương sau, nhớ vị trí cuộn.
- Kiểm thử: CHƯA BIÊN DỊCH; đã soát cân ngoặc. Chưa xác minh: API bình luận theo chương trả đúng trên website thật. Ảnh hưởng CPU / RAM: thêm 1 yêu cầu mạng nền mỗi chương khi cuộn tới; danh sách bình luận nhỏ.

## v0.7.6 (2026-12-07) - Trình đọc: toàn màn hình thật + toàn app + tốc độ cuộn
- Yêu cầu người dùng (nguyên văn): "full screen là full giống vậy nè full nguyên cái desktop. còn full app thì cho full khung đừng còn viền phía sau bạn. thêm 1 setting cho chỉnh tốc độ scroll".
- Nguyên nhân: v0.7.2-0.7.5 bấm F chỉ phóng cửa sổ lên toàn màn hình nhưng Trình đọc vẫn vẽ trong khung trang (`page_rect`) nên còn thanh tab, thanh phát, khe viền và góc bo.
- Đã làm: ui/comic/reader.rs: hai chế độ: F = toàn màn hình CẢ DESKTOP (cửa sổ borderless như cũ + Trình đọc phủ kín `content_rect`, bỏ góc bo, nền đặc); Shift + F = TOÀN APP (không đổi cửa sổ, Trình đọc phủ kín cả cửa sổ app, che thanh tab / thanh phát / viền). Hai chế độ loại trừ nhau; Esc thu lại đúng MỘT bước (toàn màn hình -> hoặc toàn app -> rồi mới đóng Trình đọc). Nền Mica khi phủ kín dùng màu đặc để không lộ thanh tab phía sau. Tốc độ cuộn: nhân `smooth_scroll_delta.y` (lăn chuột và ↑ ↓) với `ComicUi.rs`%. Cài đặt > COMIC > Trình đọc truyện: thanh trượt Tốc độ cuộn 20-400% (mặc định 100) + nút Đặt lại tốc độ (settings_win.rs mục 7, nhóm COMIC mới). input/keymap.rs `READER_APP_KEY`; core/config.rs + core/defaults.rs `rs` / `COMIC_RS`; Cargo.toml 0.7.6.
- Kiểm thử: CHƯA BIÊN DỊCH (Claude không có cargo); đã soát cân ngoặc. Chưa xác minh: tên trường `Modifiers::shift`, `Context::content_rect` ở egui 0.33; việc nhân `smooth_scroll_delta` có ăn với ScrollArea của egui 0.33.
- Ảnh hưởng CPU / RAM: không đáng kể (không thêm tính toán nặng, không thêm bộ nhớ). Không tính nặng nào mới (B3.11 không áp dụng).
- Còn lại: nhớ vị trí cuộn, nạp trước ảnh chương sau, gửi bình luận.

## v0.7.7 (2026-12-07) - ĐÍNH CHÍNH v0.7.6: bỏ Shift + F, chế độ đọc thường tự phủ kín khung
- Người dùng: "Shift + F để làm gì, người ta đang nói trong chế độ đọc bình thường làm nó full trang mà?". Mình hiểu sai ở v0.7.6 (thêm chế độ toàn app); đính chính, không xóa mục v0.7.6 (A6.1.4).
- Đã làm: ui/comic/reader.rs: bỏ `fa` / Shift + F; chế độ đọc thường nay phủ KÍN khung (rect = page_rect nở thêm 7/5/7/8 px = đúng khe viền của CentralPanel trong app.rs, bỏ góc bo), thanh tab + thanh phát vẫn còn; F = toàn màn hình desktop phủ kín cả cửa sổ. input/keymap.rs bỏ `READER_APP_KEY`; Cài đặt > Phím tắt bỏ dòng Shift + F; QUY_TAC B14.5 sửa lại (xem dưới). Giữ nguyên tốc độ cuộn (Cài đặt > COMIC).
- Kiểm thử: CHƯA BIÊN DỊCH. Chưa xác minh: khe 7/5/7/8 khớp app.rs `inner_margin` (đọc từ code). Ảnh hưởng CPU / RAM: không đổi.

## v0.7.8 (2026-12-07) - Bỏ trang "Chương đang đọc"; Trình đọc nhớ vị trí đọc dở; tải trước chương sau
- Yêu cầu người dùng: "bỏ trang chương đang đọc đi" + tiếp kế hoạch (nhớ vị trí cuộn, nạp trước ảnh chương sau).
- Bỏ trang 5: ui/common/tabbar.rs (4 chấm, viên thuốc rộng 87 px, PAGE_NAMES / PAGE_TIPS còn 5 phần tử gồm mục rỗng), input/keymap.rs (PAGE_KEYS 4 phím), app.rs (trang hợp lệ 1-4), settings_win.rs (Phím tắt "1-4"), edge_nav.rs (chú thích). Cấu hình cũ đang ở trang 5 tự về trang 1.
- Nhớ vị trí: comic/cache.rs `pos_load` / `pos_save` -> data/comic_cache/read_pos.json (mỗi truyện: số chương, trang, phần trang 0..1; tối đa 400 truyện; ghi bằng luồng nền, file tạm rồi đổi tên). reader.rs: ghi mỗi >= 3 giây khi vị trí đổi và khi đóng Trình đọc; mở lại ĐÚNG chương đó thì chờ ảnh các trang phía trên có kích thước thật rồi cuộn về (không lệch). Mở chương khác thì bắt đầu từ đầu.
- Tải trước: 2 trang đầu của chương nối tiếp được tải khi còn cách ~3500 px; danh sách trang chương sau được xin sớm hơn (còn cách ~4000 px thay vì 2600).
- Tính nặng: không có. Vị trí: tính khi cuộn (rẻ) / lưu ở read_pos.json / ghi lại khi vị trí đổi sau >= 3 giây / CPU không đáng kể (B3.11). Ảnh hưởng CPU / RAM: thêm tối đa 2 ảnh trang tải trước (LRU vẫn trần 10).
- Kiểm thử: CHƯA BIÊN DỊCH; đã soát cân ngoặc. Chưa xác minh: cuộn về đúng chỗ trên website thật; đọc file read_pos.json một lần lúc mở chương chạy ở luồng giao diện (file rất nhỏ).
- Còn lại: gửi bình luận; đồng bộ chấm Mới / chấm xám; T5 / T1.

## v0.7.9 (2026-12-07) - Gửi bình luận (cửa sổ truyện + từng chương trong Trình đọc); sửa bố cục khung trả lời
- Yêu cầu người dùng: làm tiếp (gửi bình luận) + "fix mấy cái cmt trả lời bị kì ... layout đáng lý nó phải ở dưới chứ?" (ảnh: chữ trả lời nằm cùng hàng với tên, chip "Thích 1" bị bóp thành cột dọc).
- Nguyên nhân bố cục: khung trả lời nằm trong `ui.horizontal_top`, nên `Frame` bên trong thừa hưởng bố cục NGANG; tên, chữ, chip xếp cùng hàng. Sửa: ui/comic/comments.rs bọc nội dung trong `ui.vertical` (tên -> chữ -> chip cảm xúc ở dưới). Dùng chung cho cửa sổ truyện và Trình đọc.
- Gửi bình luận: comic/cmt.rs `send` (app cũ cm_cmt.py `send`: POST /api/user/addComment, comicId = mã số truyện, chapterNumber = số chương hoặc "", 5-500 ký tự; website báo `wait` thì hiện lời báo, không đăng). comments.rs `compose` (ô nhập + nút Gửi + dòng báo) dùng ở: khung Bình luận của cửa sổ truyện (CmtPanel) và dưới nhãn "Bình luận" của MỖI chương trong Trình đọc (reader.rs `send_cmt`, chữ viết dở giữ riêng từng chương). Thành công: chèn bình luận "Bạn - Vừa xong" lên đầu danh sách, xóa ô nhập. Chưa đăng nhập: `api::post_form` tự mở khung đăng nhập website (B13.4).
- Chưa làm: trả lời bình luận, cảm xúc, xóa, báo cáo (bước sau); chưa có khung nhập ở trang chi tiết ngoài khung Bình luận.
- Kiểm thử: CHƯA BIÊN DỊCH; đã soát cân ngoặc. Chưa xác minh trên website thật (đăng nhập qua khung nhúng, định dạng trả lời addComment).
- Ảnh hưởng CPU / RAM: không đáng kể (một yêu cầu mạng nền khi bấm Gửi). Không tính nặng (B3.11 không áp dụng).

## v0.7.10 (2026-12-07) - Sửa gõ bình luận, độ rộng riêng cho toàn màn hình, phím 1-4 trong Trình đọc, màu thẻ Theo dõi
- Yêu cầu người dùng: (1) độ rộng trang của full screen khác với full app, 2 setting không chung; (2) gõ vào khung không có gì xảy ra, nhấn loạn xạ thì lâu lâu mới lưu 1 chữ; (3) trong trang đọc có thể chuyển trang khác, phím 1-4 đổi trang; (4) thiết kế lại màu khung (thẻ Theo dõi) đồng nhất app hơn, hiện lạc tông và đậm.
- Nguyên nhân (2): app.rs mỗi khung hình bỏ tiêu điểm của MỌI ô khi cửa sổ truyện mở (dòng "cửa sổ truyện không có ô gõ") nên ô bình luận mới thêm ở v0.7.9 mất tiêu điểm liên tục. Sửa: comments.rs `compose` ghi id ô đang giữ tiêu điểm vào ctx.data ("cm_compose_focus"); app.rs chỉ bỏ tiêu điểm của ô KHÁC; áp dụng cả khi Trình đọc mở.
- (1) core/config.rs ComicUi thêm `rwf` (mặc định defaults::COMIC_RWF = 70, cấu hình cũ tự lấy mặc định nhờ serde default); reader.rs dùng `rwf` khi F, `rw` khi đọc thường; tune.rs hai thanh trượt riêng + Đặt lại.
- (3) app.rs: phím 1-4 không còn bị chặn khi Trình đọc mở; thêm `reader_page`: Trình đọc mở ở trang nào, đổi sang trang khác (phím hoặc bấm chấm tab) thì tự đóng (đang F thì tự thu về cửa sổ thường).
- (4) follow.rs card_fav: nền thẻ từ đen đậm (alpha 90/70) sang trắng mờ (tối 14 / sáng 52); mỗi hàng chương là viên trắng mờ (rê chuột sáng thêm); viền thẻ nhạt bớt (x0.7). Chấm đỏ / xám giữ nguyên.
- Tính nặng: không có (B3.11 không áp dụng). Ảnh hưởng CPU / RAM: không đổi.
- Kiểm thử: CHƯA BIÊN DỊCH (Claude không có cargo); đã soát cân ngoặc. Chưa xác minh: `ctx.data(..get_temp)` kiểu Id; màu thẻ trên Mica thật.
- Còn lại: trả lời bình luận, cảm xúc, xóa, báo cáo; đồng bộ chấm Mới; T5 / T1.

## v0.7.11 (2026-12-07) - Cửa sổ truyện: nút X bình luận, cỡ chữ, bìa nét đúng tỉ lệ
- Yêu cầu người dùng: icon nút đóng bảng bình luận ở chi tiết truyện; tùy chỉnh giao diện cỡ chữ trang chi tiết truyện; kiểm tra tỉ lệ ảnh bìa trong chi tiết truyện (cảm giác mờ, không đúng tỉ lệ).
- Nút X: ui/comic/comments.rs `CmtPanel::ui` vẽ icon Close góc phải trên, tooltip (A5.1).
- Cỡ chữ: ComicUi.dfs (mặc định defaults::COMIC_DFS = 100, serde default); tune.rs nhóm Cửa sổ truyện thêm thanh Cỡ chữ + Đặt lại; detail.rs nhân `f` cho tên, meta, thể loại, giới thiệu, chương; chiều cao ô chương / chip nở theo f khi f > 1. Nút bấm giữ cỡ cũ.
- Bìa: nguyên nhân mờ = bìa lưu đĩa rộng tối đa 220 px (cho lưới) bị phóng lên ~260 px x DPI; khung cố định tỉ lệ 170% nên ảnh còn bị cắt. Sửa: covers.rs `get_big` (khóa riêng = khóa bìa ^ hằng, địa chỉ ảnh gắn tiền tố \u{1} để luồng nền thu nhỏ tối đa COMIC_BIG_W = 560); detail.rs lấy tỉ lệ cao/rộng từ ảnh thật (kẹp 1.0-2.2), chưa tải xong thì tạm dùng bìa lưới.
- Tính khi nào / lưu ở đâu / khi nào tính lại / CPU (B3.11): tải + thu nhỏ một lần khi mở cửa sổ truyện lần đầu của truyện đó, lưu data/comic_cache (cùng thư mục bìa, bị prune_covers dọn chung), đổi địa chỉ ảnh mới tính lại; CPU không đáng kể. RAM: thêm 1 texture lớn (~560x840) mỗi truyện đang mở, nằm trong LRU.
- Kiểm thử: CHƯA BIÊN DỊCH; đã soát cân ngoặc. Chưa xác minh: bìa lớn trên website thật; cỡ chữ 150% vừa khung.
- Còn lại: trả lời bình luận, cảm xúc, xóa, báo cáo (comic/cmt.rs `act` + addComment parentCommentId + thẻ @@); đồng bộ chấm Mới; T5 / T1.

## v0.7.12 (2026-12-07) - Tiến độ đọc cập nhật ngay (chấm đỏ -> xám, chương đã đọc ở cửa sổ truyện), ghi chẩn đoán báo website
- Yêu cầu người dùng: bấm đọc một chương mà app không đổi chấm đỏ sang xám; trang chi tiết không phân biệt chương đã đọc / chưa đọc; đọc ở app không thấy cập nhật lên web (ông dùng goctruyentranh41 đã đăng nhập trên trình duyệt thường); câu "30 với 24 ko có xài đâu" (CHƯA RÕ nghĩa, đã hỏi lại).
- Nguyên nhân: thẻ Theo dõi chỉ dùng read_web.json (kéo từ localStorage của khung website NHÚNG, chỉ cập nhật khi đồng bộ); app không tự ghi chương vừa đọc (app cũ có hist.read + cm_hist_set). Cửa sổ truyện chưa dùng trạng thái đọc.
- Đã làm: comic/readstate.rs MỚI (bộ nhớ + read_app.json ghi nền, tối đa 1500 chương / truyện; `mark`, `state`: đã đọc = có trong web, trong app, hoặc số chương <= chương đọc gần nhất, như `rdn` cũ); reader.rs `track` gọi `readstate::mark` ngay (đổi trạng thái tức thì) rồi báo website nền; comic/api.rs `track` trả Result; kết quả (hoặc lỗi) ghi sync_debug.json khóa "track"; sync.rs `pull_read` nạp lại readstate khi kéo được chương mới; follow.rs chấm xám = web HOẶC app; detail.rs: chương đã đọc mờ không viền, chưa đọc mới hơn đậm + vạch accent.
- Tính khi nào / lưu ở đâu / khi nào tính lại / CPU (B3.11): ghi nhận khi mở / chuyển chương; read_app.json (ghi nền, file tạm rồi đổi tên); không tính lại; tra trạng thái mỗi khung hình là tra bảng băm trong bộ nhớ (rất nhẹ). RAM: vài trăm KB tối đa.
- Chưa xác minh / điểm nghi: (a) website có nhận /api/user/tracking từ khung nhúng không (app cũ gọi `_raw(mid)` trước khi POST; bản Rust chưa làm bước đó): xem sync_debug.json "track" sau khi đọc một chương; (b) "đồng bộ ngược" web -> app chỉ khi vào Khám phá / Theo dõi hoặc bấm F5 (B13); (c) khung nhúng có thể đăng nhập KHÁC tài khoản trình duyệt thường.
- Kiểm thử: CHƯA BIÊN DỊCH; đã soát cân ngoặc.
- Còn lại: trả lời bình luận, cảm xúc, xóa, báo cáo; chấm "Mới" + history_info; T5 / T1.

## v0.7.13 (2026-12-07) - ĐÍNH CHÍNH v0.7.12: sửa lỗi biên dịch
- Lỗi người dùng gửi: src\comic\api.rs `track` thiếu dấu `}` đóng hàm (do mình sửa chữ ký hàm làm mất ngoặc). Đã thêm lại. Không đổi tính năng; nội dung v0.7.12 giữ nguyên.
- Kiểm thử: CHƯA BIÊN DỊCH lại; đã soát hàm `track`.

## v0.7.14 (2026-12-07) - Tài khoản luôn dùng goctruyentranhvui41.com
- Người dùng: chỉ đăng nhập / đọc ở goctruyentranhvui41; 30 và 24 không có phiên đăng nhập; đọc 386 ở app nhưng web 41 vẫn báo chưa đọc; lịch sử app và web không đồng nhất. Thẻ app hiện 25/24 và 386/385 xám trong khi web 41 hiện đã đọc khác (thẻ xám lấy từ read_web.json kéo ở tên miền khác).
- Nguyên nhân (suy từ code, chưa xác minh bằng log): `api::host()` trả tên miền "chạy được gần nhất" lưu trong cache (có thể là 30 / 24), nên báo đã đọc, đăng nhập khung nhúng và đọc localStorage `read_chapter` đi tới tên miền KHÔNG có phiên đăng nhập.
- Đã làm: api.rs `host()` luôn trả HOSTS[0] (41); QUY_TAC B16. Tên miền dự phòng (hosts()) giữ cho việc đọc.
- Việc người dùng cần làm sau khi cài: vào Theo dõi bấm Đăng nhập website, đăng nhập 41 MỘT lần trong khung nhúng (hồ sơ nhúng riêng, khác trình duyệt thường); đọc 1 chương; gửi data/comic_cache/sync_debug.json (khóa "track", "doc").
- Kiểm thử: CHƯA BIÊN DỊCH. Chưa xác minh: website 41 nhận /api/user/tracking; bước `_raw(mid)` của app cũ.

## v0.7.15 (2026-12-07) - Chương đọc ở trình duyệt thường về app; báo đọc lên web đúng cách app cũ
- Yêu cầu người dùng: đọc 1 chap ở trình duyệt, về app đổi tab qua lại không thấy cập nhật; đọc ở app không lên web.
- Nguyên nhân (suy từ code, chưa xác minh bằng log): (1) app mới chỉ lấy chương đã đọc từ localStorage của khung NHÚNG (trình duyệt thường không ghi vào đó) và bỏ qua trường chương-đã-đọc server trả kèm danh sách Theo dõi (app cũ cm_gtt.py `_readnum` -> `rd`, cm_lib_web.py nhập vào hist); (2) `api::track` thiếu bước mở trang truyện trước (`_raw(mid)` của app cũ).
- Đã làm: api.rs Item.rd + `read_num` (tìm trường dạng chapterRead / lastReadChapter như `_RK` cũ) + `LAST_KEYS`; sync.rs `pull` nhập rd qua readstate::import_last (chỉ khi mới hơn, B3.10), ghi khóa mẫu vào sync_debug.json khóa "khoa" và đếm "rd_server" ở khóa "pull"; readstate.rs `import_last`; api.rs `track` mở /truyen/<slug> trước khi POST.
- Vào lại trang Theo dõi / F5 vẫn là lúc đồng bộ (B13, không đổi).
- Tính khi nào / lưu ở đâu / khi nào tính lại / CPU (B3.11): mỗi lần vào Theo dõi / F5 (nền); read_app.json chỉ ghi khi chương mới hơn; CPU không đáng kể. Ảnh hưởng RAM: không đổi.
- Kiểm thử: CHƯA BIÊN DỊCH (môi trường Claude không có cargo); đã soát cân ngoặc. Chưa xác minh: tên trường thật server trả (nếu "rd_server=0" thì xem khóa "khoa" để chỉnh `read_num`).
- Hoàn tác: bản zip V0_7_14.

## v0.7.16 (2026-12-07) - Chương chưa đọc không còn bị mờ như đã đọc
- Người dùng (ảnh): truyện "Thiên Tài Nhìn Thấu Thế Giới", web chỉ #68 và #56 đã đọc, app mờ gần hết chương.
- Nguyên nhân (suy từ code): readstate::state coi mọi chương có số <= chương đọc gần nhất là đã đọc (luật `rdn` app cũ), nên đọc chương lớn thì cả truyện mờ. Website chỉ đánh dấu đúng chương đã mở.
- Đã làm: readstate.rs `state` chỉ coi là đã đọc khi chương nằm trong danh sách đã đọc của web hoặc app. Chương chưa đọc cũ hơn chương đọc gần nhất hiện bình thường; mới hơn thì đậm + vạch màu (không đổi).
- ĐÍNH CHÍNH v0.7.15: ghi chú app cũ 2.8.14 (.doc cũ) đã xác minh server KHÔNG trả chương đã đọc qua API; trạng thái đọc của website nằm trong localStorage của TRÌNH DUYỆT (read_chapter, history_info). Hướng `rd` của v0.7.15 không có cơ sở (vô hại, giữ làm chẩn đoán). Hai chiều app <-> trình duyệt thường CHƯA có cách xác minh; cần data/comic_cache/sync_debug.json (khóa "track", "khoa", "doc").
- Kiểm thử: CHƯA BIÊN DỊCH. CPU / RAM: không đổi.

## v0.7.17 (2026-12-07) - Trình đọc trống ảnh: tải ảnh dự phòng + ghi lý do lỗi
- Người dùng (ảnh): app v0.7.15, đọc "Chương 1201" thấy trang trống, không có ảnh; web vẫn không cập nhật.
- Nguyên nhân: CHƯA XÁC ĐỊNH (ảnh lỗi bị nuốt im lặng trong reader.rs `decode`). Nghi vấn: máy chủ ảnh chỉ nhận Referer một tên miền (từ v0.7.14 luôn dùng tên miền 41), hoặc ảnh định dạng chưa bật (AVIF / GIF), hoặc chương cần đăng nhập.
- Đã làm: api.rs `page_bytes` thử Referer của tối đa 4 tên miền (hosts()), bỏ qua phản hồi dạng chữ không phải ảnh, trả lỗi cuối; reader.rs `decode` ghi lý do (tải lỗi / giải mã lỗi + địa chỉ ảnh) vào sync_debug.json khóa "img".
- Kiểm thử: CHƯA BIÊN DỊCH. CPU / RAM: không đổi (chỉ thêm lần thử khi ảnh lỗi).
- Còn lại: nếu khóa "img" cho thấy AVIF / GIF thì bật tính năng trong `image`; hai chiều đọc app <-> web vẫn chờ sync_debug.json.

## v0.7.17 - ĐÍNH CHÍNH (2026-12-07): Cargo.toml bị rỗng
- Lỗi người dùng gửi: "manifest is missing either a [package] or a [workspace]". Nguyên nhân: lúc đặt số phiên bản 0.7.17 em ghi đè Cargo.toml trước khi đọc nên file thành 0 byte và vào update.py. Đã khôi phục từ bản gốc, chỉ đổi version 0.7.17; đã kiểm tra mọi file trong update.py không rỗng. Nội dung tính năng v0.7.17 không đổi.

## v0.7.18 (2026-12-07) - Đọc lịch sử đọc của web: chờ trang nhúng tự đồng bộ trước khi đọc localStorage
- Dữ liệu người dùng gửi (sync_debug.json, nằm ở %APPDATA%\justk\JustKRS\data\comic_cache, KHÔNG phải thư mục dự án): "track" = {status true, code 200, result false} (đúng như website tự báo, theo ghi chú app cũ: result false là bình thường => server NHẬN báo đã đọc); "khoa": danh sách Theo dõi KHÔNG có trường chương đã đọc (rd_server=0) => hướng `rd` v0.7.15 vô ích, giữ làm chẩn đoán; "doc": truyen_da_doc=410 => khung nhúng có lịch sử đọc của tài khoản (do website nạp vào localStorage khi tải trang).
- Nguyên nhân nghi (Chưa xác minh): khung nhúng mở trang xong là đọc localStorage ngay, trước khi website kịp nạp lịch sử mới từ server nên app thấy bản cũ.
- Đã làm: webfetch.rs chờ 4 giây sau khi trang tải xong mới đọc localStorage (READY_AT, LS_WAIT; khung nhúng tự đóng sau ~8s rảnh nên vẫn kịp); sync.rs ghi thêm số chương đã đọc ("chuong") và xóa "pull_loi" cũ khi kéo thành công.
- Chiều app -> web: server đã nhận báo; web trình duyệt thường chỉ hiện sau khi website nạp lại lịch sử từ server (ghi chú app cũ: có nút \"Đồng Bộ Dữ Liệu Thiết Bị\" của website). Chưa xác minh.
- Kiểm thử: CHƯA BIÊN DỊCH. CPU / RAM: khung nhúng mở thêm ~4 giây mỗi lần đồng bộ (nền, chỉ khi vào Theo dõi / F5).

## v0.7.19 (2026-12-07) - build.bat / chay.bat tự thử máy chủ dự phòng khi không tải được thư viện
- Lỗi người dùng gặp: `Could not resolve host: index.crates.io` (DNS Windows; trình duyệt vẫn vào được), build.bat còn báo nhầm "XONG" do file .exe cũ còn sót.
- Đã làm: build.bat và chay.bat thử lần lượt crates.io, rsproxy.cn, mirrors.ustc.edu.cn (cargo --config, không đổi Cargo.toml / Cargo.lock); chỉ báo XONG khi cargo thành công (errorlevel); đặt CARGO_NET_RETRY=1 cho đỡ lặp cảnh báo.
- Mã app không đổi. Kiểm thử: CHƯA BIÊN DỊCH (Chưa xác minh máy chủ dự phòng truy cập được từ máy người dùng). CPU / RAM: không đổi.

## v0.7.20 (2026-12-07) - Đọc chương ở web (trình duyệt thường) về app: thêm nguồn bộ lọc `history`
- Người dùng (ảnh): web đã đánh dấu đọc Thiên Ma Quy Hoàn #150, app đổi tab qua lại vẫn không đánh dấu; app -> web vẫn không đồng bộ.
- Căn cứ: app cũ cm_lib_web.py `cm_fav_sync` có đọc thêm bộ lọc `history` của website (`pull(mod, "history")`, lấy `rd` = chương đã đọc) mà app Rust chưa làm; `readstate::import_last` đã có sẵn. Chưa xác minh server có trả `rd` trong bộ lọc này.
- Đã làm: api.rs `history_page` (GET /api/v2/home/filter?value=history); sync.rs `pull_hist` (gọi trong `pull_all`, nhập `rd` qua `readstate::import_last`, chỉ khi mới hơn, B3.10) + ghi chẩn đoán sync_debug.json khóa "hist" (số truyện, số có rd, mẫu id:chap:rd), "hist_khoa", "hist_loi".
- Chiều app -> web: KHÔNG đổi (server đã nhận báo, track code 200); web trình duyệt thường chỉ hiện khi website tự nạp lại lịch sử. Chưa xác minh.
- Tính khi nào / lưu ở đâu / khi nào tính lại / CPU (B3.11): mỗi lần vào Theo dõi / F5 (nền, tối đa 10 yêu cầu nhẹ); read_app.json chỉ ghi khi chương mới hơn; CPU / RAM không đáng kể.
- Kiểm thử: CHƯA BIÊN DỊCH (không có cargo). Nếu "hist" báo co_rd=0 thì hướng này không có dữ liệu: cần chọn cách khác (xem HANDOFF).
- Hoàn tác: bản zip V0_7_19.

## v0.7.21 (2026-12-07) - Chẩn đoán: khung nhúng có thấy chương đọc ở trình duyệt thường không
- Dữ liệu người dùng (sync_debug.json v0.7.20): "hist" = truyen=0 co_rd=0 => bộ lọc `history` KHÔNG trả dữ liệu (hướng v0.7.20 vô ích, vô hại; giữ làm lịch sử, 1 yêu cầu nhẹ mỗi lần đồng bộ). "doc" truyen_da_doc=410, "pull" rd_server=0.
- Kết luận có căn cứ: server không đưa chương đã đọc qua API app gọi được. Còn nghi: trạng thái đọc ở trình duyệt thường nằm trong localStorage của trình duyệt đó, app không đọc được; khung nhúng chỉ thấy nếu website tự nạp từ server (Chưa xác minh).
- Đã làm: sync.rs `pull_read` ghi khóa "doc_mau" (truyện có 'thien-ma': số chương đã đọc + 6 số mới nhất của khung nhúng). Chỉ chẩn đoán, không đổi hành vi. CHƯA BIÊN DỊCH. CPU / RAM: không đổi.

## v0.8.0 (2026-12-07) - F5 ở Theo dõi: sync_debug.json không đổi ngày sửa khi bấm F5
- Người dùng báo: bấm F5 ở Theo dõi, file data/comic_cache/sync_debug.json KHÔNG đổi "ngày sửa" (nghĩa là đồng bộ không chạy hoặc chạy rất lâu mới ghi).
- Căn cứ trong code: `follow.rs start_sync` thoát ngay khi `busy = true`; `busy` chỉ về false khi luồng nền trả kết quả. Mỗi yêu cầu qua khung nhúng chờ tối đa 40 giây (`webfetch::run`), một lần đồng bộ gồm nhiều yêu cầu + chờ 4 giây (v0.7.18) => có thể treo hàng phút, trong lúc đó F5 bị bỏ qua im lặng. File chỉ được ghi ở cuối `pull()` nên không thấy đổi. Chưa xác minh trên máy người dùng (CHƯA BIÊN DỊCH).
- Đã làm: (1) bấm F5 ghi ngay khóa "f5" (giờ Unix + đang_chạy) vào sync_debug.json => file đổi ngày sửa NGAY khi app nhận phím; (2) đồng bộ ghi "sync_bat_dau" lúc bắt đầu và "sync_xong" (số giây + thành công / lỗi) lúc kết thúc; (3) đồng bộ treo quá 15 giây thì F5 được chạy lại thay vì bị bỏ qua; (4) khóa Mutex khi ghi sync_debug.json để nhiều luồng không đè nhau. Giờ ghi là giây Unix.
- File: src/ui/comic/follow.rs (busy_at, start_sync, F5), src/comic/sync.rs (`now_s`, `DUMP_LOCK`), Cargo.toml.
- ĐÍNH CHÍNH phiên bản: v0.7.21 ở trên SAI luật B6 (0.7.20 đã đạt Z = 20, lượt kế phải là 0.8.0). Bản này là 0.8.0; các mục v0.7.21 giữ nguyên làm lịch sử.
- Tính khi nào / lưu ở đâu / khi nào tính lại / CPU (B3.11): chỉ ghi 3 dòng nhỏ mỗi lần bấm F5 hoặc vào Theo dõi (luồng nền). Ảnh hưởng CPU / RAM: không đáng kể.
- Kiểm thử: CHƯA BIÊN DỊCH (môi trường không có cargo). Hoàn tác: bản zip V0_7_21.
- Còn lại: nếu bấm F5 mà khóa "f5" vẫn không xuất hiện => app không nhận phím F5 (nghi khung website nhúng giữ bàn phím): đổi cách bắt phím.


## v0.8.1 (2026-12-07) - App tự đọc chương đã đọc từ trình duyệt thường
- Việc: website không gửi chương đã đọc qua API (rd_server=0); chương đọc nằm trong localStorage `read_chapter` của Chrome/Edge/Brave/Cốc Cốc, khung nhúng của app là hồ sơ riêng nên không thấy. Làm: app đọc thẳng thư mục `%LOCALAPPDATA%\\<trình duyệt>\\User Data\\<hồ sơ>\\Local Storage\\leveldb` (chỉ đọc).
- File: MỚI src/comic/brread.rs (đọc .log + .ldb, tự giải nén snappy, không thêm thư viện; gộp mọi hồ sơ); SỬA src/comic/sync.rs `pull_read` (ưu tiên brread, không có mới hỏi khung nhúng; ghi khóa "doc_tt" vào sync_debug.json); src/comic/mod.rs; Cargo.toml / Cargo.lock 0.8.1.
- Kết quả: CHƯA BIÊN DỊCH (không có cargo), chưa thử trên máy thật. Cần người dùng build và thử: đọc 1 chương ở Chrome, đợi ~5 giây (Chrome ghi trễ), bấm F5 ở Theo dõi.
- Còn lại: nếu file bị trình duyệt khóa thì bỏ qua (chưa xác minh trên máy thật); Firefox chưa hỗ trợ; quét leveldb mỗi lần F5 chưa có cache theo ngày sửa file (B3.8) - ghi nhận làm sau nếu chậm.
- Ảnh hưởng CPU / RAM: chỉ chạy ở luồng nền khi F5 / vào Theo dõi; đọc vài tệp nhỏ, vài MB RAM tạm thời. Chưa đo.


## v0.8.2 (2026-12-07) - Thêm đọc Zen / Firefox
- Việc: người dùng đọc truyện bằng trình duyệt Zen (nền Firefox); v0.8.1 chỉ đọc Chrome/Edge/Brave/Cốc Cốc nên không thấy.
- File: SỬA src/comic/brread.rs (thêm đọc SQLite `%APPDATA%\\zen|Mozilla\\Firefox|librewolf|Waterfox\\Profiles\\*\\storage\\default\\https+++<host>\\ls\\data.sqlite` + tệp -wal, tự viết, không thư viện mới, hỗ trợ trang tràn và nén snappy); Cargo.toml 0.8.2.
- Kết quả: logic SQLite đã thử bằng bản port Python trên db mẫu giống Firefox (giá trị ~19 KB, có trang tràn: đúng). Rust CHƯA BIÊN DỊCH, chưa thử trên Zen thật. Đường dẫn hồ sơ Zen `%APPDATA%\\zen\\Profiles` là Chưa xác minh.
- Còn lại: Firefox/Zen ghi localStorage ra đĩa trễ (có thể vài giây tới khi đóng tab); chưa có cache theo ngày sửa file (B3.8).
- Ảnh hưởng CPU / RAM: nền, khi F5 / vào Theo dõi; đọc 1 tệp sqlite nhỏ, tạm vài MB. Chưa đo.

## v0.8.3 (2026-12-08) - Thêm nguồn truyện HentaiVnx (CHƯA BIÊN DỊCH)
- Việc: thêm nguồn https://www.hentaivnx.com bên cạnh Góc Truyện Tranh. Trên thanh tab, sau số phiên bản (chỉ ở trang 3 Khám phá / 4 Theo dõi) có 2 nút icon: G (Góc Truyện) và H (HentaiVnx); bấm để đổi nguồn, Khám phá và Theo dõi nạp lại theo nguồn đó, giao diện lưới / cửa sổ truyện / Trình đọc giữ y như cũ. Nguồn đang chọn nhớ ở data/comic_cache/source.txt.
- File: MỚI src/comic/src.rs (nguồn, hậu tố cache), src/comic/hvn.rs (đọc HTML website: danh sách ?page=N, trang truyện, trang chương `var cdn1`, Theo dõi); SỬA comic/api.rs (rẽ nhánh theo nguồn / mã "hv:"), cache.rs (recent_hv.json, follows_hv.json), covers.rs (Referer), cmt.rs (HentaiVnx chưa có bình luận), sync.rs, mod.rs, ui/comic/explore.rs (`reset`, `epoch`), follow.rs (`reset`, đăng nhập theo nguồn), ui/common/tabbar.rs (2 nút), app.rs (phát hiện đổi nguồn); Cargo.toml 0.8.3.
- Đăng nhập: cùng khung website nhúng, cùng tài khoản Google (đăng nhập hentaivnx.com trong khung nhúng một lần).
- Chưa xác minh / còn lại: (1) CHƯA biên dịch, cần build.bat; (2) icon hiện là chữ G / H tô màu, chưa phải favicon thật (không có mạng để lấy); (3) tìm truyện dùng /tim-truyen?keyword= (đoán theo mẫu website); (4) trang Theo dõi /Secure/ComicFollowed.aspx chưa có mẫu HTML; (5) nút Theo dõi (tim) và báo đã đọc của HentaiVnx CHƯA có địa chỉ gửi: chỉ lưu trong máy, F5 có thể ghi đè bằng danh sách website; (6) bình luận HentaiVnx chưa làm; (7) ảnh chương lấy cdn1, dự phòng cdn2 (duckduckgo).
- Tính khi nào / lưu ở đâu: danh sách khi vào trang / F5, lưu recent_hv.json (tối đa như Góc Truyện); Theo dõi lưu follows_hv.json. Ảnh hưởng CPU / RAM: không đáng kể, chưa đo.

## v0.8.4 (2026-12-08) - Theo dõi: báo F5 + sửa báo nhầm lỗi khi đổi nguồn (CHƯA BIÊN DỊCH)
- Việc: (1) trang Theo dõi hiện viên thuốc dưới giữa như Khám phá: đang đồng bộ "Đang tải…", xong "Đã làm mới" 2 giây (người dùng yêu cầu để biết F5 có chạy; thay điều "không chữ báo đã đồng bộ" ở B13.2 CHỈ cho dòng 2 giây này); (2) đổi nguồn G/H: kết quả đồng bộ của nguồn cũ bị bỏ (epoch), trước đó lỗi 403 của Góc Truyện hiện nhầm ở HentaiVnx.
- File: src/ui/comic/follow.rs (`epoch`, `done_at`), Cargo.toml 0.8.4.
- Chưa xác minh: chưa biên dịch; trang Theo dõi HentaiVnx vẫn trống nếu chưa đăng nhập hoặc bố cục /Secure/ComicFollowed.aspx khác dự đoán (cần mẫu HTML trang đó).
- Ảnh hưởng CPU / RAM: không đáng kể (chỉ vẽ lại 2 giây sau khi xong).

## v0.8.5 (2026-12-08) - Mở truyện nhanh, Tab đổi nguồn, hiện % tải (CHƯA BIÊN DỊCH)
- Việc (yêu cầu người dùng): (1) bấm vào truyện chờ lấy tag + giới thiệu rất lâu; (2) học Kotatsu: cache RAM 100 truyện, tải chung khi trùng, tải sẵn ảnh chương đầu, rê chuột 0,15 giây; (3) phím Tab ở COMIC đổi Góc Truyện <-> HentaiVnx; (4) hiện % khi đang tải.
- Nguyên nhân chậm (đọc code, Chưa đo): `detail_prefetch` chỉ chạy khi có Cookie dán tay (`has_access`) nên người đăng nhập bằng khung nhúng không được tải sẵn; `detail()` chờ HAI yêu cầu nối tiếp (trang HTML rồi danh sách chương) mới hiện tag / giới thiệu; rê chuột rồi bấm ngay thì tải hai lần; chỉ 1 truyện tải sẵn một lúc.
- File: MỚI src/comic/pf.rs, src/comic/prog.rs; SỬA comic/api.rs (`detail_with` gọi `on_head` ngay khi trang truyện về, `pages_net` / `page_bytes_net`, `recent` đếm bước), cache.rs (RAM trước đĩa, `detail_prefetch` bỏ điều kiện Cookie, tối đa 2 truyện, tắt khi gặp 403), hvn.rs, sync.rs (bước %), ui/comic/detail.rs (phần đầu hiện trước, hẹn tải sẵn ảnh sau 0,24 s, % trong ô giới thiệu), explore.rs (150 ms, %), follow.rs (%), input/keymap.rs (`SRC_KEY`), app.rs (Tab), ui/common/tabbar.rs (tooltip), ui/settings/settings_win.rs (dòng phím Tab), Cargo.toml 0.8.5.
- Tính khi nào / lưu ở đâu: trang truyện: RAM LRU 100 (mất khi tắt app) + đĩa detail/<slug>.json như cũ, tính lại khi quá 10 phút; danh sách ảnh chương LRU 16 + 6 ảnh đầu (mỗi ảnh <= 4 MB, dùng một lần rồi nhả) chỉ trong RAM, một lần mỗi chương mỗi phiên. Ảnh hưởng CPU / RAM: RAM tăng tối đa khoảng 10-30 MB (100 truyện + <= 24 MB ảnh); mạng thêm 1 yêu cầu danh sách + 2 ảnh mỗi lần mở trang truyện; luồng nền mức thấp; vẽ lại 150 ms một lần CHỈ khi đang hiện "Đang tải…". Chưa đo.
- Chưa xác minh: CHƯA biên dịch (không có cargo); nghi API egui `Memory::focused` / `surrender_focus` (dùng bỏ tiêu điểm sau Tab); % là số bước đã xong / tổng bước (list: 2 bước mỗi trang; truyện: phần đầu + chương), không phải phần trăm byte; Tab có thể làm egui nhảy tiêu điểm, đã bỏ tiêu điểm ở khung sau (cần thử tay: Tab rồi Space không được bấm nhầm nút).
- Hoàn tác: dùng bản zip V0_8_4.

## v0.8.6 (2026-12-08) - Sửa đồng bộ kẹt 0%, mở truyện ~12 giây, tốc độ lấy danh sách (CHƯA BIÊN DỊCH)
- Việc (người dùng gửi ảnh bản 0.8.5): đồng bộ báo "mã 403 ... trình duyệt nhúng không phản hồi", chữ "Đang tải" kẹt 0%; mở 1 truyện mất ~12 giây mới có thông tin + tag trong khi lướt web thì hiện ngay; tốc độ lấy danh sách + Theo dõi thua Kotatsu.
- Nguyên nhân (đọc code, Chưa đo): website chặn yêu cầu trực tiếp của app (403 cả 4 tên miền) nên mọi yêu cầu rơi sang khung nhúng; (1) `get1` thử 4 tên miền NỐI TIẾP (mỗi tên miền tới ~20 giây nếu treo) rồi mới tới khung nhúng; (2) khung nhúng tự đóng sau 8 giây rảnh nên mỗi lần mở truyện phải khởi động lại khung + trang + Cloudflare (~10 giây); (3) khung nhúng treo 40 giây rồi MỖI yêu cầu sau lại chờ lại; (4) Theo dõi tải từng trang nối tiếp, % chỉ nhích khi cả danh sách xong nên thấy 0%.
- Sửa: comic/api.rs `get1` (tên miền gần nhất đi trước, quá 2,5 giây hoặc lỗi thì 3 tên miền còn lại chạy CÙNG LÚC, cái về trước thắng; chặn hết thì nhớ 20 giây báo lỗi ngay, `clear_down` khi F5 / vào trang; `PREFER_WEB`: lần trước phải qua khung nhúng thì lần sau đi thẳng khung nhúng), platform/webfetch.rs (`keep_alive`: khung ẩn giữ 180 giây khi bị chặn, bình thường 8 giây), comic/sync.rs (`web_list` trang đầu rồi 3 trang cùng lúc; % thêm bước), ui/comic/follow.rs, explore.rs (xóa mốc chặn khi F5), Cargo.toml 0.8.6.
- Tính khi nào / lưu ở đâu: không thêm tính toán nặng, không thêm cache. Ảnh hưởng CPU / RAM: khi bị chặn, khung WebView2 ẩn nằm lâu hơn (180 giây thay 8 giây): thêm khoảng vài chục - 150 MB RAM trong lúc đó, CPU ~0% khi rảnh; chưa đo. Mạng: tối đa 4 yêu cầu song song khi tên miền đầu chậm.
- Chưa xác minh: chưa biên dịch; khung nhúng vẫn "không phản hồi" nếu Cloudflare đòi bấm xác minh (bấm "Đăng nhập website" để hiện khung và bấm xác minh một lần); chưa có Cookie cf_clearance đưa sang reqwest (cách Kotatsu dùng, nhanh nhất nhưng cần API cookie của wry, làm lượt sau nếu vẫn chậm).
- Hoàn tác: zip V0_8_5.

## v0.8.7 (2026-12-08) - Chỉ dùng goctruyentranhvui41.com (CHƯA BIÊN DỊCH)
- Việc: người dùng chỉ đọc ở vui41 nhưng lỗi liệt kê cả vui31 / 30 / 24 (HOSTS có 4 tên miền, `hosts()` thử hết + tên miền nhớ trong host.txt). Sửa: `hosts()` chỉ trả HOSTS[0]; thêm B17 vào QUY_TAC.
- File: src/comic/api.rs (`hosts`), .doc/QUY_TAC.md, Cargo.toml 0.8.7. Hệ quả: lỗi 403 chỉ còn một dòng vui41; ít yêu cầu mạng thừa; tải ảnh chương chỉ gắn Referer vui41.
- Chưa xác minh: chưa biên dịch. Nếu vui41 bị chặn 403 thì vẫn qua khung nhúng như 0.8.6 (không còn tên miền dự phòng). Ảnh hưởng CPU / RAM: giảm nhẹ. Hoàn tác: zip V0_8_6.

## v0.8.8 (2026-12-08) - Sửa Theo dõi HentaiVnx báo 404 (CHƯA BIÊN DỊCH)
- Việc: nút H (HentaiVnx) trang Theo dõi báo "mã 404 ... path /Secure/ComicFollowed.aspx". Người dùng gửi ảnh website thật: địa chỉ www.hentaivnx.com/Secure/ComicFollowed.aspx ĐÚNG (đính chính điều \"đoán\" ở v0.8.3), trang hiện bảng "Truyện đang theo dõi" (Tên truyện / Xem gần nhất / Chap mới nhất / Bỏ theo dõi).
- Nguyên nhân (đọc code): khung nhúng WebView2 chỉ có MỘT khung, giữ 180 giây (v0.8.6) và gọi fetch() bằng đường dẫn tương đối nên luôn đi vào website khung đang mở (goctruyentranhvui41). Đổi G -> H trong lúc khung còn sống thì yêu cầu HentaiVnx rơi vào Góc Truyện => 404 dạng JSON.
- Sửa: platform/webfetch.rs `pump` (khung ẩn đang mở khác website của yêu cầu thì đóng và mở lại đúng website); Cargo.toml 0.8.8. Sửa tối thiểu 1 dòng.
- Tính khi nào / lưu ở đâu: không thêm tính toán, không cache. Ảnh hưởng CPU / RAM: đổi nguồn G <-> H mở lại khung (~vài giây, vài chục MB) rồi như cũ; chưa đo. Hoàn tác: zip V0_8_7.
- Chưa xác minh: chưa biên dịch; trang Theo dõi HentaiVnx có đọc ra truyện không (cột Tên truyện là bảng, khác dạng <figure> của trang chủ nên `hvn::follows` có thể vẫn ra danh sách trống: cần HTML thật trang Theo dõi, file trong Downloads.zip chưa có trang này).

## v0.8.9 (2026-12-08) - Theo dõi HentaiVnx hiện cả đống truyện thay vì 1 (CHƯA BIÊN DỊCH)
- Việc: người dùng theo dõi 1 truyện trên website nhưng app hiện cả lưới. Nguyên nhân (đọc code, suy luận từ ảnh): `hvn::follows` dùng `parse_items` (đọc thẻ <figure> của trang chủ) nên khi khung nhúng trả trang chủ (chưa đăng nhập / bị đưa về) thì lấy cả danh sách trang chủ.
- Sửa: src/comic/hvn.rs `follows`: đọc BẢNG (<tr>: liên kết /truyen-hentai/<slug>, ảnh, "Chapter" xem gần nhất = rd, chap mới nhất); không có chữ "đang theo dõi" thì báo lỗi cần đăng nhập thay vì đọc nhầm. Cargo.toml 0.8.9.
- Chưa xác minh: chưa biên dịch; cách tách cột dựa ảnh chụp, CHƯA có HTML thật (thứ tự 2 chương trong hàng giả định: xem gần nhất trước, mới nhất sau). Bản lưu cũ follows_hv.json có thể còn danh sách sai đến khi F5 thành công. Ảnh hưởng CPU / RAM: không đổi. Hoàn tác: zip V0_8_8.

## v0.8.10 (2026-12-08) - Theo dõi HentaiVnx bị lẫn truyện Góc Truyện (CHƯA BIÊN DỊCH)
- Việc: trang Theo dõi của H hiện cả truyện Góc Truyện (ảnh người dùng). Đính chính v0.8.9: số phiên bản đúng luật B6 là 0.8.9 -> 0.8.10 (không phải 0.9.0, HANDOFF v0.8.9 ghi "lượt kế 0.9.0" là sai).
- Nguyên nhân (đọc code): tên file cache và `follow_meta.json` lấy theo nguồn ĐANG chọn lúc ghi; lần kéo Theo dõi của Góc Truyện chạy dở rồi đổi sang H thì kết quả ghi vào follows_hv.json; `follow_meta.json` dùng chung hai nguồn.
- Sửa: comic/cache.rs `follows_load` / `follows_save` (mỗi nguồn chỉ giữ mã đúng nguồn: hv: hay không; tự dọn file đang lẫn), comic/sync.rs (`pull` bỏ kết quả nếu nguồn đã đổi giữa chừng; `follow_meta` tách theo nguồn: follow_meta_hv.json). Cargo.toml 0.8.10.
- Tính khi nào / lưu ở đâu: không thêm tính toán; thêm file follow_meta_hv.json. Ảnh hưởng CPU / RAM: không đổi. Hoàn tác: zip V0_8_9.
- Chưa xác minh: chưa biên dịch. follow_meta cũ (dùng chung) giữ cho Góc Truyện; H bắt đầu meta mới.

## v0.8.11 (2026-12-08) - Theo dõi HentaiVnx chỉ lưu trong máy (CHƯA BIÊN DỊCH)
- Việc (người dùng yêu cầu): danh sách Theo dõi của HentaiVnx vẫn không giống website => bỏ đồng bộ website, chỉ theo dõi cục bộ (tim ở cửa sổ truyện lưu vào data/comic_cache/follows_hv.json). Điều này THAY mục \"Theo dõi /Secure/ComicFollowed.aspx\" ở v0.8.3 và v0.8.8-0.8.10 cho nguồn H (giữ nguyên làm lịch sử).
- File: comic/sync.rs `pull_all` (nguồn H trả về ngay, không gọi mạng), comic/api.rs `follows_page` (bỏ nhánh H), comic/hvn.rs (xóa hàm `follows`, mã chết); Cargo.toml 0.8.11. Góc Truyện không đổi.
- Tính khi nào / lưu ở đâu: không tính gì thêm; H dùng follows_hv.json. Ảnh hưởng CPU / RAM: giảm nhẹ (H không gọi mạng khi vào Theo dõi / F5). Hoàn tác: zip V0_8_10.
- Chưa xác minh: chưa biên dịch. Danh sách H còn lại trong máy chính là những truyện bạn đã bấm tim ở app. Nút Đăng nhập website ở H không còn tác dụng với Theo dõi (có thể dọn sau).

## v0.8.12 (2026-12-08) - Chốt quyết định người dùng + rà T5 Cài đặt (CHƯA BIÊN DỊCH)
- Người dùng xác nhận: v0.8.11 chạy được (build xong); tìm truyện HentaiVnx xong. QUYẾT ĐỊNH: HentaiVnx KHÔNG làm bình luận, KHÔNG báo đã đọc lên website, Theo dõi chỉ cục bộ; bỏ việc đọc truyện Zen/Firefox; T1 Tùy chỉnh giao diện COMIC \"đủ dùng rồi\"; đo CPU kéo thanh cuộn \"ổn rồi\"; đồng bộ chương đã đọc hai chiều app <-> web: \"từ từ\" (hoãn). YÊU CẦU LÀM: (1) bình luận Góc Truyện: xóa, cảm xúc, báo cáo; (2) T5 dọn Cài đặt; (3) WASAPI Exclusive.
- T5: rà settings_win.rs: Cài đặt chỉ còn thiết lập hành vi / hệ thống (thư mục nhạc, khay, giới hạn khung hình, khóa cửa sổ, tốc độ cuộn Trình đọc, phím tắt); thiết lập giao diện đã nằm ở Tùy chỉnh giao diện (B10.3). Chỉ sửa thụt lề một dòng; coi T5 XONG, chờ người dùng xác nhận khi thử.
- File: src/ui/settings/settings_win.rs, Cargo.toml 0.8.12. Ảnh hưởng CPU / RAM: không đổi.
- Còn lại: (1) bình luận xóa / cảm xúc / báo cáo cần địa chỉ API THẬT (file cm_cmt.py app cũ không có trong zip; không đoán); (2) WASAPI Exclusive cần thư viện mới (QUY_TAC B2 chỉ cho thư viện đã duyệt) - chờ người dùng chọn.

## v0.8.13 (2026-12-08) - Bình luận Góc Truyện: xóa, cảm xúc, báo cáo (CHƯA BIÊN DỊCH)
- Việc (người dùng yêu cầu): làm xóa / cảm xúc / báo cáo bình luận. Địa chỉ lấy từ app cũ modules/comic/cm_cmt.py `act` + web/js/comic/cm_cmt.js `act` (justkapp.zip), không đoán: POST /api/user/deleteComment {id = mã gốc, childId}, /api/user/reportComment {index, commentId}, /api/user/addReactComment {index, commentId, type = LIKE|CARE|HAHA|SAD|ANGRY} (result 01 thêm / đổi, 02 gỡ, 00 không nhận). index: 0 = bình luận gốc, i = trả lời thứ i từ 1.
- File: comic/cmt.rs (hàm `act`), ui/comic/comments.rs (hàng nút dưới mỗi bình luận, xác nhận Xóa / Báo cáo ngay tại chỗ không dùng hộp hệ điều hành, trạng thái dùng chung `acts()` nên Trình đọc cũng có), DAC_TA_TOOLTIP_ICON.md, Cargo.toml 0.8.13.
- Làm theo app cũ: chỉ bình luận của mình có Xóa, bình luận người khác có Báo cáo; bình luận vừa gửi (mã "me…") chưa có nút; bình luận đã xóa ẩn ngay. Cảm xúc hiện chữ (chưa có phông emoji). Chưa làm: Trả lời, Tag tên (không nằm trong yêu cầu lượt này).
- Tính khi nào / lưu ở đâu: không tính nặng, không cache; mỗi bấm = một yêu cầu mạng ở luồng nền. Ảnh hưởng CPU / RAM: không đáng kể. Hoàn tác: zip V0_8_12.
- Chưa xác minh: chưa biên dịch; chưa thử với tài khoản thật (cần đăng nhập). Số cảm xúc trên chip không tự cộng / trừ sau khi bấm (chỉ hiện dòng báo), tải lại bình luận mới thấy số mới.

## v0.8.14 (2026-12-08) - Bình luận: sửa tên lạ làm ô vuông + icon cảm xúc (CHƯA BIÊN DỊCH)
- Việc (người dùng báo, kèm 2 ảnh app Rust v0.8.x + website): tên kiểu trang trí (dấu rời, chữ IPA như ɴ ȼ, ký tự tàng hình) hiện ô vuông; cảm xúc chỉ là chữ, không có icon.
- File: core/nfc.rs (nfc_vi sắp lại thứ tự dấu rời rồi mới ghép, hàm mới `clean_name`), comic/cmt.rs (`nshort` cho tên + huy hiệu + tên trong thẻ #tag), ui/common/theme.rs (nạp thêm phông dự phòng Segoe UI Historic, Segoe MDL2, Nirmala, Ebrima nếu máy có), ui/comic/react_icon.rs (MỚI: vẽ 5 icon cảm xúc bằng nét vẽ egui, nút chọn + chip đếm), ui/comic/comments.rs (dùng icon), mod.rs, Cargo.toml 0.8.14.
- Kết quả dự kiến: tên website hiện được phần chữ đọc được, bỏ ký tự không có trong phông (không còn ô vuông do dấu rời / ký tự tàng hình); chữ hiếm không có trong mọi phông vẫn có thể thiếu. Icon cảm xúc là hình vẽ (không phải ảnh Emoji màu của Windows).
- Tính khi nào / lưu ở đâu: làm sạch tên MỘT lần khi nhận bình luận (luồng nền), không cache thêm. Ảnh hưởng CPU: không đáng kể (icon vẽ vài hình tròn / nét). RAM: thêm vài MB do nạp 4 phông dự phòng (chưa đo; đo Task Manager khi mở trang COMIC).
- Chưa xác minh: chưa biên dịch; chưa thử trên máy thật (cần so lại tên "chuyển luân thánh vương" ở truyện Món Đồ Chơi). Không sửa tên trong nội dung bình luận (chỉ tên người dùng, huy hiệu, #tag).
- Còn lại: WASAPI Exclusive (người dùng đã nhắn "làm tiếp" = duyệt hướng windows-sys, không thêm thư viện); Trả lời / Tag tên; số cảm xúc tự cập nhật. Hoàn tác: zip V0_8_13.

## v0.8.15 (2026-12-08) - WASAPI Exclusive thật (CHƯA BIÊN DỊCH, CHƯA THỬ TRÊN MÁY)
- Việc: chế độ đầu ra 0 (Bit-Perfect) và 1 (Exclusive + DSP) nay chiếm thiết bị thật. Người dùng nhắn "làm tiếp đi" sau đề xuất dùng thư viện Microsoft có sẵn => coi là DUYỆT thêm `windows` 0.54 (cùng bản cpal đã dùng, MIT/Apache-2.0; ghi ở QUY_TAC B2 / THIRD_PARTY_NOTICES).
- File: audio/wasapi_x.rs (MỚI: mở thiết bị mặc định Exclusive theo sự kiện, thử 24 / 16 / 32-bit / float, luồng riêng kéo mẫu từ bộ trộn rodio), audio/engine.rs (enum `Out` Shared / Exclusive, `open_out`, `file_rate`, Cmd::Mode, Evt::Note), player.rs (`out_note`, `set_out_exclusive`), ui/audio/actions.rs `set_mode` gửi chế độ, ui/audio/audio_center.rs (dòng báo trạng thái), audio/mod.rs, Cargo.toml (windows 0.54, version 0.8.15).
- Cách chạy: đổi chế độ => áp dụng từ bài kế tiếp (mở lại thiết bị). Mỗi bài mở thiết bị đúng tần số file (đổi tần số thì mở lại); bài nối sẵn (Gapless) khác tần số bị đổi mẫu. Không mở được Exclusive (thiết bị bận, không hỗ trợ) thì lùi về Shared và báo ở Trung tâm âm thanh, nhạc vẫn phát. Exclusive dùng thiết bị MẶC ĐỊNH của Windows (chọn thiết bị theo tên chỉ áp dụng cho Shared); lúc đó app khác hết tiếng.
- Tính khi nào / lưu ở đâu: không cache; chỉ mở thiết bị khi đổi bài khác tần số hoặc đổi chế độ. Ảnh hưởng CPU / RAM: thêm 1 luồng ưu tiên cao kéo mẫu mỗi chu kỳ thiết bị (chưa đo; đo Task Manager khi phát ở Exclusive, so với Shared).
- Chưa xác minh: chưa biên dịch (nghi API `windows` 0.54: Activate, Initialize, GetBuffer, CreateEventA; thiếu feature thì thêm theo thông báo lỗi); chưa thử với DAC thật; chưa thử Exclusive + tua / Crossfade (Crossfade dùng Sink thứ hai, cùng bộ trộn nên lý thuyết chạy được).
- Còn lại: thử tay; Trả lời / Tag tên bình luận; số cảm xúc tự cập nhật. Hoàn tác: zip V0_8_14.

## 2026-12-08 - v0.8.16: Công cụ hàng loạt (Thư viện) + COMIC mặc định vào Góc Truyện
- Việc đã xử lý: (1) Nút "Hàng loạt" trên hàng nút Thư viện (Album / Bài hát / Đã thích / Danh sách phát; ẩn ở Nghệ sĩ) mở cửa sổ "Công cụ hàng loạt" với 3 việc lấy từ trang Sửa tag app cũ: Tải bìa hàng loạt (modules/tag/tag_bulk_cover_web.py + tag_cover_web.py `p4_cover_search`), Điền thể loại (modules/genre/genre_core.py + genre_web.py), Xóa cụm chữ (tag_text_web.py `p2b_cut_text`). Cách chạy giống app cũ: Bước 1 tìm / xem trước (CHƯA ghi), tick từng bài, Bước 2 Áp dụng có hộp xác nhận rồi mới ghi vào file; xong thì Làm mới thư viện (quét tăng dần chỉ đọc lại bài đã đổi). (2) Bấm vào Khám phá / Theo dõi (từ trang khác, hoặc mở app đang ở đó) luôn vào Góc Truyện Tranh; đổi sang HentaiVnx bằng Tab / nút H vẫn giữ trong lúc còn ở COMIC.
- File: library/tagwrite.rs (MỚI, ghi tag bằng `lofty`), library/bulk.rs (MỚI, luồng nền: iTunes / Deezer, điểm khớp, tải + chuẩn hóa bìa, tra thể loại, xóa cụm), ui/library/lib_bulk.rs (MỚI, cửa sổ, danh sách ảo hóa), ui/library/lib_page.rs (nút + gọi cửa sổ), input/esc.rs (`Ov::Bulk`), app.rs (danh sách Esc, `cm_in`), Cargo.toml (lofty 0.22, 0.8.16).
- Khác app cũ (ghi rõ): Rust chưa có chọn nhiều bài nên công cụ áp dụng cho CẢ DANH SÁCH ĐANG XEM (lọc thư mục / album / ô tìm trước rồi bấm); chưa có thumbnail so sánh / chọn ảnh khác từng bài (chỉ tick bỏ bài không muốn); chưa có ô nhập tay thể loại cho bài "không thấy"; không lọc tag rác (`is_junk_tag`).
- Tính khi nào / lưu ở đâu / khi nào tính lại / ảnh hưởng CPU: chỉ khi người dùng bấm Bắt đầu tìm / Áp dụng; không lưu cache (kết quả chỉ nằm trong cửa sổ); luồng nền mức thấp, nghỉ 0,3 giây giữa các bài khi tra thể loại; đứng yên không tốn CPU. Cấp phát: chụp danh sách bài một lần lúc mở. Ảnh hưởng CPU / RAM: chưa đo; đo Task Manager khi chạy Tải bìa trên ~200 bài (ảnh được giải mã từng bài rồi bỏ, không giữ).
- Chưa xác minh: CHƯA BIÊN DỊCH (Claude không có cargo). Nghi API: lofty 0.22 (`TaggedFile::save_to_path`, `Picture::new_unchecked`, `remove_picture`), image 0.25 (`ImageReader::into_dimensions`, `JpegEncoder::encode`), egui 0.33 (`Button::selected`, `Label::truncate`). File nhạc đang phát bị khóa khi ghi (Windows) => báo lỗi, dừng phát rồi thử lại. `lofty` là thư viện mới ngoài danh sách B2: xem QUY_TAC B8 (cần người dùng duyệt).
- Còn lại: thử tay; chọn nhiều bài; thumbnail / ảnh thay thế từng bài; nhập tay thể loại. Hoàn tác: zip V0_8_15.

## 2026-12-08 - v0.8.17: Thư viện > Panel thông tin bài hát (người dùng yêu cầu)
- Việc: BỎ 3 cột Định dạng / Thời gian / Tim ở danh sách bài; chỗ trống bên phải thành panel bài đang chọn: bìa, dòng cỡ bìa (rộng×cao · dung lượng), các ô tag sửa được (Tên bài, Nghệ sĩ, Album, Năm, Thể loại, Ghi chú, ReplayGain Gain / Peak + nút Xóa thông số ReplayGain), nút Lưu tag và Xóa bài. Bố cục theo MÔ TẢ của người dùng (ảnh chụp chỉ để hình dung thông tin, không bê layout app cũ).
- File: `ui/library/lib_info.rs` (MỚI, panel), `ui/library/lib_views.rs` (bỏ cột, bấm bài = chọn + phát, nền hàng được chọn, "Thích / Bỏ Thích" chuyển vào menu chuột phải), `ui/library/lib_page.rs` (chia danh sách | panel khi rộng >= 760), `library/tagwrite.rs` (`read_info`, `write_fields`), `platform/shell.rs` (`recycle` = Thùng rác qua SHFileOperationW), `ui/now/free_layout.rs` + `ui/settings/settings_win.rs` (khối `n.libinfo` / `f.libinfo` trong Tùy chỉnh giao diện, B10.5), `ui/library/lib_widgets.rs` (bỏ `fmt_color` hết dùng), Cargo.toml (0.8.17; windows-sys thêm tính năng `Win32_UI_Shell`, cùng thư viện đã duyệt).
- Hành vi: panel theo bài được bấm; chưa bấm thì theo bài đang phát. Đọc / ghi tag chạy luồng nền; Lưu tag xong tự quét lại tăng dần (chỉ đọc lại bài đã đổi). Xóa bài: hỏi lại ("Xóa thật" / "Hủy"), file vào Thùng rác (khôi phục được); bài đang phát không xóa được (nút mờ + tooltip). Ô Năm không phải số => báo lỗi, không ghi. Ghi vào bài đang phát có thể bị Windows khóa => báo lỗi trong panel.
- Tính khi nào / lưu ở đâu / khi nào tính lại / ảnh hưởng CPU: đọc tag MỘT lần khi đổi bài được chọn (luồng nền, không lưu cache, bìa dùng thumbnail có sẵn); đứng yên không tốn CPU; không cấp phát chuỗi trong vòng vẽ ngoài các ô nhập. Ảnh hưởng CPU / RAM: chưa đo.
- Khác app cũ / còn thiếu: chưa đổi ảnh bìa, xuất file, tìm bìa online ở panel (app cũ có Đổi ảnh / Xuất file / Tìm Online); chưa chọn nhiều bài; sửa dở rồi bấm bài khác thì mất phần chưa lưu. Dưới 760 px ngang: không hiện panel.
- Chưa xác minh: CHƯA BIÊN DỊCH (máy Claude không tải được thư viện cargo); chỉ kiểm cú pháp bằng rustfmt (đạt). Nghi API: lofty 0.22 (`Accessor::set_year / remove_year / comment`, `Tag::insert_text / remove_key`, `ItemKey::ReplayGainTrackGain`), windows-sys 0.59 (`SHFILEOPSTRUCTW`, kiểu `fFlags`), egui 0.33 (`TextEdit::font`, `columns`). Hoàn tác: zip V0_8_16.

## 2026-12-08 - v0.8.18: Panel thông tin bài: bấm 1 / bấm 2 + Đổi ảnh / Xuất file / Tìm Online (người dùng yêu cầu)
- Việc: (1) Danh sách bài: bấm 1 lần = CHỌN bài (hiện thông tin ở panel), bấm 2 lần = PHÁT (thay v0.8.17: bấm 1 lần là phát). (2) Panel thêm 3 nút dưới cỡ bìa: Đổi ảnh (hộp chọn ảnh Windows, ghi bìa vào file nhạc; JPEG / PNG giữ nguyên, định dạng khác đổi JPEG, không đổi cỡ), Xuất file (lưu bìa nhúng cạnh bài nhạc, tên trùng thì thêm "-bia", rồi mở thư mục), Tìm Online (mở Bing Ảnh theo nghệ sĩ + album).
- File: `ui/library/lib_views.rs` (`song_list`), `ui/library/lib_info.rs` (nút, `poll` viết lại tránh mượn chồng), `library/tagwrite.rs` (`cover_bytes`, `set_cover_from_file`), Cargo.toml (0.8.18). Dùng lại `platform/filedlg.rs::pick_image`.
- Tính khi nào / lưu ở đâu: chỉ khi bấm nút; luồng nền; không cache; đổi bìa xong xả thumbnail một lần (`thumbs.clear`) để bìa mới hiện; đứng yên 0% CPU. Ảnh hưởng CPU / RAM: chưa đo.
- Chưa xác minh: CHƯA BIÊN DỊCH (chỉ rustfmt đạt). Hộp chọn ảnh vẫn ghi tiêu đề "Chọn ảnh nghệ sĩ". Còn thiếu: chọn nhiều bài; sửa dở bấm bài khác mất phần chưa lưu. Hoàn tác: zip V0_8_17.

## 2026-12-08 - v0.8.19: Panel thông tin: hỏi khi sửa dở mà bấm bài khác
- Việc: sửa dở ô tag rồi bấm bài khác thì panel KHÔNG chuyển ngay, hiện hỏi: Lưu rồi chuyển / Bỏ thay đổi / Ở lại (hết mất dữ liệu sửa dở). File: `ui/library/lib_info.rs` (`ask`), Cargo.toml 0.8.19.
- Tính / CPU: không tính gì thêm; 0% khi đứng yên. Chưa biên dịch (rustfmt đạt). Còn lại: chọn nhiều bài (chưa làm, hỏi người dùng có cần). Hoàn tác: zip V0_8_18.

## 2026-12-08 - v0.8.20: Bảng Tìm ảnh bìa Online cho 1 bài (Bước 1 của Đợt 5, người dùng yêu cầu)
- Việc: nút Tìm Online ở panel bài không mở Bing nữa mà mở bảng "Tìm ảnh bìa Online" trong app: ô từ khóa gợi sẵn (nghệ sĩ chính + album, không có album thì tên bài), nút Tìm kiếm / Enter, lưới ảnh bìa (tối đa 30, mỗi ảnh có tên + nghệ sĩ), bấm chọn rồi "Dùng ảnh này" (hoặc bấm đúp) để ghi bìa vào file; Esc / X đóng. LỌC RÁC: mỗi kết quả phải chứa đủ từ khóa (ít nhất 60% từ khi từ khóa >= 3 từ, đủ tất cả khi 1-2 từ; so khớp không dấu), nên các kết quả như "Schubert: Lieder" khi tìm "Lăng LD 11" bị loại; kết quả khớp gọn nhất xếp đầu. Nguồn: Apple Music (iTunes, kho VN + US, album + bài) và Deezer, chạy song song.
- File: library/covsearch.rs (MỚI), ui/library/lib_cover.rs (MỚI), ui/library/lib_info.rs (`cov`, `cover_ui`, nút Tìm Online), ui/library/lib_page.rs (gọi `cover_ui`, `cover_open`), ui/library/mod.rs, library/mod.rs, library/bulk.rs (mở `pub(crate)`: norm, main_artist, client, get_json, s, download, to_std), input/esc.rs (`Ov::Cover`), app.rs (danh sách Esc), Cargo.toml (0.8.20).
- Tính khi nào / lưu ở đâu / khi nào tính lại / ảnh hưởng CPU: chỉ khi mở bảng hoặc bấm Tìm kiếm; luồng nền (4 yêu cầu song song + 6 luồng tải ảnh nhỏ); KHÔNG lưu cache đĩa (kết quả tìm là tạm, theo từ khóa người dùng gõ); ảnh nhỏ giải mã + thu nhỏ 200 px ở nền, lưới ảo hóa theo hàng, đóng bảng là thả hết texture; đứng yên 0% CPU. Ảnh hưởng CPU / RAM: chưa đo (đo Task Manager khi mở bảng với 30 ảnh).
- Chưa làm / khác yêu cầu: TIDAL và QOBUZ CHƯA làm: hai nơi này cần khóa API / token, Claude không có mạng để kiểm chứng cách lấy nên không bịa; hiện chỉ Apple Music + Deezer. Cần người dùng quyết định (xem HANDOFF). Chưa làm: bảng nhiều bài, bảng thể loại, bảng xóa cụm chữ (Bước 2-4), sửa logic Tìm lời (Bước 5).
- Chưa xác minh: CHƯA BIÊN DỊCH (máy Claude không có cargo / rustfmt, không có mạng). Nghi API: egui 0.33 (`Painter::layout_job`, `TextWrapping::truncate_at_width`, `Painter::galley`, `load_texture`), `std::thread::scope` với reqwest blocking Client. Hoàn tác: zip V0_8_19.

## 2026-12-08 - v0.8.21: Bước 2 Đợt 5: chọn nhiều bài + bảng Tải bìa hàng loạt có ảnh
- Việc: (1) Thư viện > Bài hát: Ctrl + bấm thêm / bớt, Shift + bấm chọn dải, bấm thường chọn một bài (xóa chọn nhiều), bấm đúp phát (xóa chọn nhiều). Từ 2 bài trở lên panel bên phải thành "Đã chọn N bài" với Tải bìa / Điền thể loại / Xóa cụm chữ / Bỏ chọn; ba công cụ chạy đúng trên bài đã chọn. (2) Bảng Tải bìa hàng loạt: mỗi dòng có tick, bìa Hiện tại, bìa Đề xuất (ảnh nhỏ tải nền), tên bài, cỡ Trước, trạng thái "≥1200 · ..."; bấm tên bài (dòng Sẵn sàng hoặc Không thấy) mở bảng Tìm ảnh bìa Online ở chế độ CHỌN, bấm Chọn ảnh này thì dòng đó đổi sang ảnh bạn chọn (tick sẵn, chưa ghi). Áp dụng vẫn hỏi xác nhận rồi mới ghi.
- File: ui/library/lib_views.rs, lib_page.rs, lib_bulk.rs, lib_cover.rs, library/bulk.rs (`Row.before`, `scan_cover` bọc `scan_cover0`), library/covsearch.rs (`thumb_of`), Cargo.toml (0.8.21).
- Tính khi nào / lưu ở đâu / khi nào tính lại / ảnh hưởng CPU: ảnh nhỏ cột Đề xuất tải 1 lần sau khi quét xong (nền, 6 luồng, thu nhỏ 200 px), không lưu đĩa, thả hết khi đóng bảng hoặc đổi việc; cột Trước đọc cỡ bìa 1 lần lúc quét (thêm 1 lần đọc tag mỗi bài, cùng luồng nền); bìa Hiện tại dùng thumbnail có sẵn (LRU); danh sách ảo hóa 44 px/dòng. Ảnh hưởng CPU / RAM: chưa đo (đo khi quét ~100 bài).
- Khác yêu cầu / còn thiếu: bảng thể loại và bảng xóa cụm chữ CHƯA thiết kế lại (vẫn bảng cũ, nay chạy được trên bài đã chọn); chưa có cột "Sau" cỡ thật (ghi ≥1200); Tidal / Qobuz vẫn chưa làm; chưa sửa Tìm lời. Chọn nhiều chỉ ở danh sách Bài hát.
- Chưa xác minh: CHƯA BIÊN DỊCH. Nghi API egui 0.33: `Label::sense`, `Ui::add_sized`, `modifiers.command`; mượn field trong closure lồng nhau (lib_bulk.rs hàng bìa). Hoàn tác: zip V0_8_20.

## 2026-12-08 - v0.8.22: Bước 3 Đợt 5: bảng Điền thể loại thiết kế lại + quyết định của người dùng
- Quyết định: DUYỆT thư viện `lofty`; KHÔNG có Tidal / Qobuz nên chỉ dùng Apple Music + Deezer (ghi ở QUY_TAC cuối file).
- Việc: bảng Điền thể loại chia 2 phần: "Tìm thấy" (tick từng bài, hiện thể loại tra được) và "Không tìm thấy" gom theo nghệ sĩ chính (nhiều bài nhất lên đầu): tick nghệ sĩ + bấm một thể loại có sẵn trong thư viện (tối đa 18 nút) để gán cả nhóm, hoặc gõ riêng từng nhóm. Áp dụng (hỏi xác nhận) ghi bài đã tick + các nhóm đã tick có thể loại. Bớt rối hơn app cũ: không còn ô "Thể loại cho các bài đã chọn" + "Ghi nhóm" từng hàng.
- File: ui/library/lib_bulk.rs, Cargo.toml (0.8.22), .doc/*.
- Tính khi nào / lưu ở đâu / CPU: gom nhóm 1 lần khi quét xong (không mạng, vài trăm bài là tức thì), không lưu đĩa; danh sách ảo hóa; đứng yên 0%. Ảnh hưởng CPU / RAM: chưa đo.
- Chưa làm: chưa có gợi ý thể loại theo nghệ sĩ đã biết trong thư viện; Bước 4 (Xóa cụm chữ), Bước 5 (Tìm lời). Chưa xác minh: CHƯA BIÊN DỊCH (mượn field trong closure `show_rows`). Hoàn tác: zip V0_8_21.

## 2026-12-08 - v0.8.23: Bước 4 Đợt 5: bảng Xóa cụm chữ gọn, xem trước tức thì
- Việc: gõ cụm chữ là danh sách hiện ngay (không cần nút Xem trước): mỗi dòng tick + tên cũ → tên mới; Chọn hết / Bỏ chọn; Áp dụng (hỏi xác nhận) mới ghi đè tên bài vào file. Hoạt động trên bài đã chọn (panel nhiều bài) hoặc cả danh sách.
- File: ui/library/lib_bulk.rs, Cargo.toml (0.8.23), .doc/*.
- Tính khi nào / lưu ở đâu / CPU: tính lại `cut_rows` chỉ khi ô gõ đổi (thuần chữ, không mạng, không lưu đĩa); danh sách ảo hóa; đứng yên 0%. Ảnh hưởng CPU / RAM: chưa đo.
- Chưa xác minh: CHƯA BIÊN DỊCH. Còn lại: Bước 5 Tìm lời. Hoàn tác: zip V0_8_22.

## 2026-12-08 - v0.8.24: Bước 5 Đợt 5: Tìm lời chỉ giữ bài đúng tên + đúng nghệ sĩ
- Nguyên nhân (đọc code): lrclib.rs có cách hỏi "chỉ tên bài" và NetEase lọc lỏng nên lời của bài khác nghệ sĩ lọt vào danh sách. Lưu ý: Apple Music / Deezer KHÔNG có lời nên không dùng để lấy lời; nguồn lời vẫn là tag + LRCLIB + NetEase.
- Việc: thêm hàm `relevant` (lrclib.rs): kết quả chỉ giữ khi tên bài khớp (không dấu, bằng nhau hoặc chứa nhau, bỏ phần trong ngoặc / feat) VÀ nghệ sĩ khớp (nếu ô Nghệ sĩ có chữ; tách nhiều nghệ sĩ bằng `bulk::artists`). Lời trong tag của file luôn giữ. Bảng báo "đã ẩn N bài không khớp tên / nghệ sĩ". Muốn xem rộng hơn: xóa ô Nghệ sĩ rồi bấm Tìm.
- File: library/lrclib.rs (`relevant`, `Res.hidden`), library/bulk.rs (`artists` thành pub(crate)), ui/now/lyric_find.rs (dòng trạng thái), Cargo.toml (0.8.24), .doc/*.
- Tính khi nào / lưu ở đâu / CPU: lọc chữ trên tối đa vài chục dòng sau khi mạng trả về, luồng nền, không lưu đĩa; đứng yên 0%. Ảnh hưởng CPU / RAM: không đáng kể (chưa đo).
- Chưa xác minh: CHƯA BIÊN DỊCH. Còn lại Đợt 5: trang Sửa tag, Soi phổ, Cắt, Ghép, Sắp xếp. Hoàn tác: zip V0_8_23.

## 2026-12-08 - v0.8.25: Chốt phạm vi công cụ (QUY_TAC B20) + đổi tên tab Xem phổ thành Thông tin
- Người dùng chốt: Sửa tag làm trong Thư viện (không trang riêng); Soi phổ không cần, tab "Xem phổ" ở Đang phát đổi tên "Thông tin"; Cắt / Ghép / Sắp xếp hoãn lâu dài. Đính chính: v0.8.16 / v0.8.24 ghi "còn lại: trang Sửa tag, Soi phổ, Cắt, Ghép, Sắp xếp" nay KHÔNG còn là việc cần làm.
- File: ui/now/now_page.rs (nhãn + tooltip tab), ui/common/top_menus.rs + tabbar.rs (menu Công cụ bỏ mục Sửa tag & Soi phổ), Cargo.toml (0.8.25), .doc/QUY_TAC, DAC_TA_TOOLTIP_ICON, KE_HOACH_BUILD, HANDOFF.
- Ảnh hưởng CPU / RAM: không (chỉ đổi chữ). Chưa xác minh: CHƯA BIÊN DỊCH. Hoàn tác: zip V0_8_24.

## 2026-12-08 - v0.8.26: Sửa panel thông tin bài (Thư viện) theo 7 yêu cầu của người dùng
- Người dùng xác nhận 3 nút hàng loạt (Tải bìa, Điền thể loại, Xóa cụm chữ) ĐÃ CHẠY ĐƯỢC (build v0.8.2x) => coi xong; yêu cầu mới: sửa panel thông tin (ảnh chụp v0.8.19).
- Việc: (1) ô tag rộng tối đa 250 px, căn giữa panel, không dài tràn hết khung; (2) thêm dòng thông số chỉ đọc dưới bìa: ĐỊNH DẠNG · bit · kHz · kbps, rồi dung lượng · BPM (lofty `properties()` + tag IntegerBpm / Bpm; chưa có BPM hiện "BPM —"); (3) 3 nút Đổi ảnh / Xuất file / Tìm Online căn giữa, cùng cỡ; (4) ô nhập + nút đổi kiểu cho hợp app: bo góc 8, nền xám nhạt theo màu app, không viền (`InfoPanel::style`); (5) bìa bo góc 14; (6) gạch mỏng dọc giữa danh sách và panel (lib_page.rs); (7) nút "Tìm lyric" (dưới 3 nút) mở bảng Tìm lyric: dùng lại `ui/now/lyric_find.rs`, Áp dụng = lưu `<tên bài>.lrc` cạnh file nhạc; Esc đóng theo thứ tự (Ov::Lyric).
- File: ui/library/lib_info.rs, ui/library/lib_page.rs, library/tagwrite.rs (`Tech`), input/esc.rs, app.rs, Cargo.toml (0.8.26), .doc/*.
- Tính khi nào / lưu ở đâu / CPU: thông số kỹ thuật đọc cùng lúc đọc tag khi bấm chọn bài (luồng nền, không lưu đĩa, chỉ đọc đầu file); danh sách / panel không thêm vòng vẽ liên tục. Ảnh hưởng CPU / RAM: không đáng kể (chưa đo).
- Chưa xác minh: CHƯA BIÊN DỊCH (nghi API: lofty `properties().bit_depth()/audio_bitrate()`, `ItemKey::IntegerBpm/Bpm`, egui `Ui::scope_builder`, `Margin::symmetric(i8,i8)`, `CornerRadius::same(u8)`). BPM chỉ ĐỌC, chưa cho sửa. Hoàn tác: zip V0_8_25.

## 2026-12-08 - v0.8.27: Panel thông tin: bỏ BPM, lưới thông số gọn, gạch dọc tùy chỉnh được
- Người dùng thử v0.8.26 (ảnh chụp): panel chạy, bìa bo góc OK; yêu cầu: bỏ BPM, thiết kế lại phần thông số (đang rối), cho tùy chỉnh gạch dọc mới thêm.
- Việc: (1) BỎ BPM (`Tech.bpm` xóa; đính chính v0.8.26 mục 2 "BPM"); (2) thay 3 dòng chữ rời bằng MỘT khung bo góc 3 cột x 2 hàng, mỗi ô nhãn nhỏ + giá trị: Định dạng | Độ sâu | Tần số / Tốc độ | Dung lượng | Bìa (kích thước + KB), thiếu dữ liệu hiện "—", mỗi ô có tooltip (`InfoPanel::cells`, `info_grid`); (3) gạch dọc là khối Tùy chỉnh giao diện `n.libdiv2` / `f.libdiv2` ("Thư viện: Gạch ngăn panel thông tin": kéo dời, đổi dài / ngắn, đặt lại), đăng ký ở ui/now/free_layout.rs (`two_d`, `no_wheel`, `wh_key`) + nút Đặt lại bố cục ở Cài đặt (B10.5).
- File: library/tagwrite.rs, ui/library/lib_info.rs, ui/library/lib_page.rs, ui/now/free_layout.rs, ui/settings/settings_win.rs, Cargo.toml (0.8.27), .doc/*.
- Tính khi nào / lưu ở đâu / CPU: lưới chỉ vẽ 6 ô chữ từ dữ liệu đã đọc cùng lúc với tag (luồng nền); vị trí gạch lưu trong cấu hình layout như các khối khác. Ảnh hưởng CPU / RAM: không đáng kể (chưa đo).
- Chưa xác minh: CHƯA BIÊN DỊCH (v0.8.26 người dùng đã chạy được nên phần đọc thông số lofty đã ổn; mới: `Painter::hline`, `Ui::interact`). Hoàn tác: zip V0_8_26.

## 2026-12-08 - v0.8.28: Bỏ ô chọn sắp xếp bài hát, đặt sắp xếp mặc định ca sĩ -> album -> tên bài
- Người dùng yêu cầu (ảnh ô thả xuống Mặc định / Tên bài / Nghệ sĩ / Album / Định dạng / Thời lượng / Mới thêm): bỏ các lựa chọn đó; mặc định sắp xếp theo ca sĩ A-Z, tiêu đề A-Z, album A-Z; bài chung album phải nằm gần nhau.
- Việc: (1) BỎ ô chọn sắp xếp ở thanh trên tab Bài hát (khối Tùy chỉnh `l.sort` / `f.lsort` gỡ khỏi free_layout.rs; hằng `SONG_SORTS` xóa; `sort_combo` chỉ còn cho lưới Album); (2) sắp xếp mặc định trong `refilter` (lib_page.rs): khóa = (ca sĩ chính, album, tên bài) không dấu / không phân biệt hoa thường. Vì hai yêu cầu "tiêu đề A-Z" và "bài cùng album cạnh nhau" mâu thuẫn nếu xếp ca sĩ -> tiêu đề -> album, làm theo ca sĩ -> album -> tên bài (trong album xếp theo tên bài A-Z, chưa có số thứ tự track trong dữ liệu). Mỗi album dùng ca sĩ chính phổ biến nhất của nó làm khóa chung nên album nhiều ca sĩ (vd "24k.Right, Gducky, LVK") vẫn liền nhau; ca sĩ chính = nghệ sĩ đầu tiên trước dấu , ; / &; bài không có ca sĩ xuống cuối. Danh sách phát giữ thứ tự riêng; "Bài trùng" vẫn xếp theo tên bài. Bấm tiêu đề cột TÊN BÀI / CA SĨ / ALBUM vẫn dùng được, bấm lần ba về mặc định mới. Bỏ nhánh sắp xếp Định dạng / Thời lượng / Mới thêm của bài (không còn cách chọn).
- File: ui/library/lib_page.rs, ui/library/lib_views.rs (tooltip tiêu đề cột), ui/now/free_layout.rs, Cargo.toml (0.8.28), .doc/*.
- Tính khi nào / lưu ở đâu / CPU: tính lại khi danh sách lọc đổi (`refilter`, không mỗi khung hình), một lần gom + sắp xếp O(n log n) trên vài trăm đến vài nghìn bài, không lưu đĩa. Ảnh hưởng CPU / RAM: không đáng kể (chưa đo).
- Chưa xác minh: CHƯA BIÊN DỊCH. Hoàn tác: zip V0_8_27.

## 2026-12-08 - v0.8.29: Thiết kế lại bố cục panel thông tin bài (Thư viện)
- Người dùng (ảnh chụp v0.8.28): bố cục + UX rối, không đẹp, yêu cầu thiết kế lại. Nhận xét: lưới 6 ô chữ chật, 3 nút + 1 nút lệch hàng, ReplayGain chiếm chỗ, Lưu tag nằm cuối phải cuộn mới thấy.
- Thiết kế mới (từ trên xuống): (1) bìa bo góc + dòng mờ "rộng×cao · KB"; (2) thông số dạng chip bo tròn căn giữa, tự xuống dòng (định dạng nổi nhẹ, bit, kHz, kbps, dung lượng; thiếu thì ẩn chip); (3) 4 nút xếp lưới 2×2 đúng bề rộng ô nhập: Đổi ảnh | Xuất file / Tìm bìa Online | Tìm lyric; (4) vạch mảnh; (5) ô tag (Tên bài, Nghệ sĩ, Album, Năm | Thể loại, Ghi chú); ReplayGain thu gọn mặc định (bấm mở); (6) THANH ĐÁY CỐ ĐỊNH ngoài vùng cuộn: Lưu tag (nút đậm khi có thay đổi, mờ khi không) + Xóa bài; bấm Xóa bài thì đổi thành Hủy | Xóa thật; nhắc "sửa dở" và thông báo nằm ngay trên thanh đáy.
- File: ui/library/lib_info.rs (`chips`, `centered`; bỏ `cells`, `info_grid`), Cargo.toml (0.8.29), .doc/*. Không đổi dữ liệu / logic ghi tag.
- Tính khi nào / lưu ở đâu / CPU: chỉ đo chữ 5 chip khi vẽ panel (không vòng lặp liên tục, không lưu đĩa). Ảnh hưởng CPU / RAM: không đáng kể (chưa đo).
- Chưa xác minh: CHƯA BIÊN DỊCH (nghi API: `CollapsingHeader::id_salt`, `ScrollArea::max_height`, `Painter::layout_no_wrap`). Hoàn tác: zip V0_8_28.

## 2026-12-08 - v0.8.30: Tag #tên xanh, icon cảm xúc, thanh tab, cỡ chữ bình luận Trình đọc
- Người dùng yêu cầu: (1) trong trả lời bình luận phân biệt #tên được tag với nội dung như website; (2) đưa chấm Mini-Player + Cấu hình ra trước chấm trắng, xóa chấm Công cụ; (3) cảm xúc đã thả phải hiện emoji/icon chứ không phải chữ; (4) thêm cỡ chữ bình luận trong trang đọc.
- Làm: (1) comic/cmt.rs `clean` bọc #tên bằng U+E000/U+E001; comments.rs `text_job` tô xanh đoạn đó (sáng 22,96,214 / tối 86,156,250). (2) tabbar.rs: viên thuốc 2 chấm đứng đầu, viên thuốc chấm trang kế sau, phiên bản sau nữa; bỏ chấm Công cụ + `Acts.tools` + nhánh Công cụ top_menus.rs + app.rs. (3) comments.rs: đã chọn thì hiện icon `react_icon::button` (tooltip có tên), bỏ chữ "Cảm xúc: Haha" và thông báo "Đã chọn: Haha". (4) ComicUi.rfs (mặc định 100%, 70-200%) ở Tùy chỉnh: Trình đọc > Bình luận; reader.rs gọi `comments::one_s`; áp cho tên, chữ, huy hiệu, nút.
- File: comic/cmt.rs, ui/comic/{comments,reader,tune}.rs, ui/common/{tabbar,top_menus}.rs, app.rs, core/{config,defaults}.rs, Cargo.toml (0.8.30), .doc/*.
- Tính khi nào / lưu ở đâu / CPU: chỉ dựng chữ khi vẽ bình luận đang hiện; cỡ chữ lưu trong cấu hình; không đụng cache. Ảnh hưởng CPU / RAM: không đáng kể (chưa đo).
- Còn lại: chip đếm cảm xúc chưa tự tăng ngay sau khi thả (chỉ đổi khi tải lại bình luận) - Chưa xác minh. CHƯA BIÊN DỊCH (nghi API: `LayoutJob::append`, `ui.style_mut().text_styles`). Hoàn tác: zip V0_8_29.

## 2026-12-08 - v0.8.31: Sửa tag #tên chưa xanh trong Trình đọc
- Người dùng (ảnh chụp v0.8.30): #tên trong trả lời vẫn chữ thường. Nguyên nhân: website gửi "#Tên" thuần chữ hoặc trong thẻ HTML, không qua `@@mã@@`, nên v0.8.30 không đánh dấu được.
- Làm: comic/cmt.rs `strip` bọc nội dung thẻ <a>/<span> bắt đầu bằng "#" (tối đa 80 ký tự); `clean` thêm cách dự phòng: text mở đầu "#" + tên người trong cụm bình luận (cha / anh em, tên dài nhất khớp) thì bọc. `short` / `nshort` lọc ký tự đánh dấu.
- File: src/comic/cmt.rs, Cargo.toml (0.8.31), .doc/*. Tính khi nào: lúc tải bình luận; không lưu đĩa; CPU / RAM không đáng kể (chưa đo).
- Chưa xác minh: CHƯA BIÊN DỊCH; còn sai nếu website gửi tag mà tên người được tag không có trong cụm đang hiện (ví dụ cha nằm ở trang khác). Khi đó cần người dùng gửi mẫu dữ liệu. Hoàn tác: zip V0_8_30.

## 2026-12-08 - v0.8.32: Nút nguồn truyện dời kế nút thu nhỏ, hiện icon website
- Người dùng yêu cầu: dời icon Góc Truyện / Hentai sang kế nút thu nhỏ; chỉ hiện icon của web đang dùng; là icon theo web, không phải chữ.
- Làm: ui/common/tabbar.rs: bỏ 2 ô chữ G / H cạnh số phiên bản; thêm MỘT icon bên trái nút thu nhỏ (chỉ trang 4-5). Góc Truyện: nền xanh + bong bóng thoại; HentaiVnx: nền cam + giọt trắng. Bấm = đổi nguồn (Tab vẫn đổi).
- Lưu ý: icon do app VẼ, chưa phải logo thật của website (máy Claude không có mạng để lấy favicon). Muốn logo thật: tải favicon của từng web một lần, lưu đĩa - chờ người dùng quyết.
- File: ui/common/tabbar.rs, Cargo.toml (0.8.32), .doc/*. Vẽ mỗi khung hình vài hình đơn giản; CPU / RAM không đáng kể (chưa đo). CHƯA BIÊN DỊCH. Hoàn tác: zip V0_8_31.

## 2026-12-08 - v0.8.33: Vẽ lại icon nguồn truyện theo logo thật
- Người dùng gửi 2 logo (Góc Truyện Tranh: chữ xanh; HentaiVN: chữ xanh + bé chibi tóc xanh nhạt, nơ đỏ), yêu cầu vẽ lại cho hợp app; chưa cài v0.8.32 nên làm thay luôn.
- Làm: ui/common/tabbar.rs: ô nền tối bo góc; Góc = chữ "Góc" xanh đậm (font đậm) + 2 vạch; HentaiVN = mặt chibi, tóc xanh nhạt, 2 bím, nơ đỏ. Vẫn 1 icon kế nút thu nhỏ, chỉ trang 4-5; tooltip ghi HentaiVN.
- File: ui/common/tabbar.rs, Cargo.toml (0.8.33), .doc/*. Vẽ vài hình đơn giản mỗi khung hình; CPU / RAM không đáng kể (chưa đo). CHƯA BIÊN DỊCH. Hoàn tác: zip V0_8_32 (hoặc V0_8_31 nếu chưa cài 0.8.32).

## 2026-12-08 - v0.8.34: Lượt xem (icon mắt) trên bìa Góc Truyện
- Người dùng yêu cầu: thêm icon mắt + số lượt xem ở góc dưới trái bìa, dưới hàng số chương; KHÔNG cần icon người + số theo dõi. Chưa cài v0.8.33 nên gộp vào cùng gói.
- Làm: Item.vw (comic/api.rs, tự lưu cache). Đọc: JSON danh sách (`view_json`: khóa có "view", loại chương / đã đọc / theo dõi) và HTML trang chủ (`view_html`: số đầu tiên sau chữ "eye"); `fmt_views` thêm dấu phẩy nghìn. Vẽ: ui/comic/explore.rs `views` (mắt vẽ bằng nét + chữ xám), thẻ Khám phá: "Chương N" nâng lên một hàng, lượt xem ở đáy; thẻ Theo dõi: dải tối + lượt xem ở đáy bìa. HentaiVN không có số này => không hiện.
- File: comic/{api,hvn}.rs, ui/comic/{explore,follow}.rs, Cargo.toml (0.8.34), .doc/*. Tính khi nào: lúc tải danh sách; lưu theo cache danh sách; vẽ thêm vài nét mỗi thẻ, CPU / RAM không đáng kể (chưa đo).
- Chưa xác minh: CHƯA BIÊN DỊCH và CHƯA biết tên khóa thật của website (máy Claude không có mạng) => đoán theo "view" / "eye". Nếu bìa chưa hiện số: cần mẫu dữ liệu (xem LAST_KEYS trong api.rs). Danh sách cũ trong cache hiện số sau khi tải lại. Hoàn tác: zip V0_8_33 (hoặc cũ hơn nếu chưa cài).

## 2026-12-08 - v0.8.35: thay logo 2 nguồn truyện bằng ảnh thật
- Việc: người dùng gửi 2 ảnh logo (Góc Truyện Tranh, HentaiVN) => nút nguồn truyện trên thanh tab dùng ảnh thật thay hình vẽ tay v0.8.33.
- File: mới src/ui/common/src_logo.rs, src/ui/common/logos/goc.png (168x56), hvn.png (137x56); sửa tabbar.rs (cuối `show`), ui/common/mod.rs, Cargo.toml.
- Kết quả: chưa biên dịch (máy Claude không có cargo). Logo cao 24 px trên nền trắng mờ, tooltip giữ nguyên.
- Tính khi nào / lưu ở đâu: giải mã PNG nhỏ MỘT lần lúc thanh tab COMIC vẽ lần đầu, giữ texture trong bộ nhớ egui; không cache đĩa (ảnh nhúng sẵn, đã thu nhỏ trước).
- Ảnh hưởng CPU / RAM: không đáng kể (~70 KB texture).

## 2026-12-08 - v0.8.36: lập kế hoạch bản Android (chỉ tài liệu)
- Người dùng chọn đưa chính app Rust lên Android (không dùng lại bản mobile web cũ); cần đồng bộ nhạc Google Drive + lịch sử đọc / Theo dõi.
- File: KE_HOACH_BUILD.md (mục Kế hoạch Android A1-A5), QUY_TAC.md (B21), HANDOFF.md, Cargo.toml. Không đổi code.
- Khóa Drive API: người dùng chưa có (đang làm lại SIM) => A5 chờ.
- Ảnh hưởng CPU / RAM: không.

## 2026-12-08 - v0.8.37: Android A1 (khung chạy + GitHub Actions)
- Việc: bước A1 của Kế hoạch Android. Tách `src/lib.rs` (khai báo module + `android_main`), `src/main.rs` chỉ gọi `justk_rs::platform::runner::run()`; `runner.rs` thêm `run_android(AndroidApp)` dùng chung `run_with` (cùng khung chạy winit/glutin/egui_glow); Cargo.toml thêm [lib] cdylib+rlib, [[bin]], phụ thuộc chỉ-Android (`android-activity` 0.6, winit feature android-native-activity), metadata APK, version 0.8.37; mới `.github/workflows/android.yml` (cargo-apk, chạy tay "Run workflow", ký khóa debug).
- Kết quả: CHƯA biên dịch (máy Claude không có cargo / NDK). Bản PC không đổi hành vi (chỉ đổi gốc crate). Nghi vấn: biên dịch Android có thể lỗi vì mã dùng nhiều thứ Windows (rodio/cpal Android, `directories` trên Android, `wry`/`windows` đã gate theo Windows); cargo-apk release + khóa debug Chưa xác minh.
- Chưa làm (A2): bố cục chạm; thư mục dữ liệu Android; âm thanh nền (A4).
- Ảnh hưởng CPU / RAM: bản PC không đổi.

## 2026-12-08 - v0.8.38: Lượt xem khi cuộn, khung lượt xem trong cửa sổ truyện, logo trong suốt
- Việc: (1) Truyện tải thêm / nhớ từ bản cũ không có lượt xem: `explore.rs` bổ sung `vw` cho truyện trùng đã nhớ, và nếu danh sách nhớ bị lẫn (đầu có, đuôi không) thì tải lại từ đầu một lần. (2) `detail.rs`: thêm khung "Lượt xem" (icon mắt + số) ngay dưới bìa, có tooltip; bìa tự thu nhỏ chút để vừa. (3) Logo nguồn truyện (goc.png, hvn.png): nền trong suốt, có viền trắng mảnh làm sẵn trong ảnh; `tabbar.rs` bỏ ô nền trắng, logo cao 28 px.
- Kết quả: CHƯA biên dịch (máy Claude không có cargo). Chưa thử tay.
- Còn lại: người dùng thử Khám phá (cuộn xuống vẫn có lượt xem; lần đầu có thể tự tải lại danh sách), mở cửa sổ truyện xem khung lượt xem, xem logo trên thanh tab.
- Ảnh hưởng CPU / RAM: không đổi đáng kể (khung lượt xem vẽ 1 hình chữ nhật + 1 dòng chữ; logo nhỉnh hơn vài KB). Tính nặng mới: không có.

### 2026-12-09 - v0.8.39: sửa lỗi build Android (GitHub Actions #3)
- Lỗi: `E0433` + 4 lỗi `use windows::...` ở audio/wasapi_x.rs vì mod này không bọc theo Windows nên Android không biên dịch được (thư viện `windows` chỉ có trên Windows).
- Sửa: audio/mod.rs chỉ nạp wasapi_x.rs khi `cfg(windows)`; hệ khác nạp audio/wasapi_x_stub.rs (open luôn báo lỗi, engine tự dùng đầu ra Shared). Cargo.toml 0.8.39.
- Kiểm thử: CHƯA biên dịch được trong phiên (không có Android NDK); chỉ khớp log Actions (5 lỗi = 5 dòng `use windows::`). Có thể còn lỗi khác lộ ra sau khi 5 lỗi này hết: gửi log mới.
- Ảnh hưởng CPU / RAM: không (không đổi bản PC).
- Cách hoàn tác: zip V0_8_38.

### 2026-12-09 - v0.8.40: sửa ký APK Android (GitHub Actions)
- Kết quả #4: mã Rust BIÊN DỊCH THÀNH CÔNG (v0.8.39 đã sửa đúng), chỉ lỗi ký APK: Cargo.toml `path = "$HOME/..."` không được cargo-apk thay `$HOME`, ghép thành đường dẫn sai.
- Sửa: keystore tạo ngay thư mục dự án (`debug.keystore`, android.yml) và Cargo.toml `path = "debug.keystore"`. Cargo.toml / Cargo.lock 0.8.40.
- Kiểm thử: chưa chạy Actions bản này. Ảnh hưởng CPU / RAM: không.
- Việc còn lại: chạy lại android; nếu ra APK thì thử cài điện thoại, rồi A2.

### 2026-12-09 - v0.8.41: Android mở lên bị tắt ngay; thêm workflow thử bằng máy ảo
- Hiện tượng: APK cài được nhưng mở là tắt liền (người dùng không đọc được log trên điện thoại). Chưa biết nguyên nhân (Chưa xác minh).
- Làm: (1) .github/workflows/android-test.yml: build x86_64, chạy máy ảo Android trên Actions, mở app, xuất logcat (in lỗi chính + file full_log.txt); (2) core/paths.rs: Android dùng /data/data/com.justk.rs/files/justk_rs thay đường dẫn tương đối (không ghi được). Cargo.toml / Cargo.lock 0.8.41.
- Kiểm thử: chưa chạy. Ảnh hưởng CPU / RAM: không (bản PC không đổi).
- Việc kế: chạy workflow android-test, đọc lỗi trong log, sửa đúng chỗ.

### 2026-12-09 - v0.8.42: sửa app Android tắt ngay khi mở (tìm ra nguyên nhân bằng máy ảo)
- Log android-test: `dlopen failed: cannot locate symbol "__cxa_pure_virtual"` khi nạp libjustk_rs.so. Nguyên nhân: oboe-sys (cpal, âm thanh) viết bằng C++ nhưng không nối libc++ (dòng nối đã bị comment trong build.rs của oboe-sys 0.6.1).
- Sửa: thêm build.rs (chỉ Android) nối `c++_static` + `c++abi`. Cargo.toml / Cargo.lock 0.8.42.
- Kiểm thử: chưa chạy lại Actions. Ảnh hưởng CPU / RAM: không (bản PC không đổi).
- Việc kế: chạy lại android-test; còn lỗi thì đọc log tiếp (có thể lộ lỗi mới ở bước khởi động app / OpenGL).

### 2026-12-09 - v0.8.43: Android A2 (phần 1) - chữ, thanh hệ thống, bỏ chữ phím tắt
- Kết quả v0.8.42: app mở được trên điện thoại thật (ảnh người dùng), hiện giao diện PC; lỗi: ô vuông thay dấu tiếng Việt, thanh trên / dưới đè thanh trạng thái, còn chữ "phím 3" / "ctrl K", thanh phát chồng chữ.
- Sửa: ui/common/theme.rs nạp font hệ thống Android (Roboto / Noto) trước khi dựng họ đậm; app.rs chừa 2 dải trên / dưới theo `content_rect` (không có thì 34 / 50 dp), platform/runner.rs giữ `ANDROID_APP`; ẩn chữ "ctrl K" (tabbar, quick, comic/search) và đổi câu "phím 3" ở now_page.rs trên Android. Cargo.toml / Cargo.lock 0.8.43.
- Kiểm thử: CHƯA biên dịch (không có NDK). Ảnh hưởng CPU / RAM: Android thêm 1 font (~0,5 MB); PC không đổi.
- Còn lại A2: thanh phát nhạc hẹp (chồng chữ), thanh tab trên màn dọc, cuộn / chạm, cỡ chữ lớn. Hỏi người dùng gửi ảnh sau khi cài lại.

### 2026-12-09 - v0.8.44: đổi hướng Android sang bản điện thoại cũ (WebView)
- Người dùng: app cũ đã có giao diện điện thoại xong; yêu cầu dùng lại. Đã đọc app cũ: web/mobile (82 KB; truyện, theo dõi, bình luận, đăng nhập, nhạc chọn file từ máy; Google Drive nhạc chưa có) + tools/mobile_app (Capacitor) + tools/mobile_worker (Cloudflare Worker).
- Làm: chép web/mobile, tools/mobile_app, tools/mobile_worker, tools/build_mobile_worker.py từ app cũ; đổi appId vn.justk.rs, tên "just.k RS"; thêm .github/workflows/mobile.yml. Ghi B22 vào QUY_TAC.md. Cargo.toml / Cargo.lock 0.8.44.
- Kiểm thử: CHƯA chạy workflow mobile (cần người dùng khai báo WORKER_URL). Ảnh hưởng CPU / RAM: bản PC không đổi.
- Việc kế: chạy mobile.yml, cài thử; đồng bộ Theo dõi / lịch sử với app mới; nhạc Google Drive (cần khóa API).

### 2026-12-09 - v0.8.45: tự đưa Worker lên Cloudflare
- Làm: thêm .github/workflows/deploy_worker.yml (ghép worker.js, tạo wrangler.toml từ WORKER_NAME / KV_ID, gắn kho HIST, wrangler deploy); .gitignore thêm tools/mobile_worker/wrangler.toml. Cargo.toml / Cargo.lock 0.8.45. Tham khảo mô tả deploy_worker.yml của app cũ (file gốc không có trong zip, viết lại theo mô tả: Chưa xác minh giống 100%).
- Kiểm thử: CHƯA chạy. Người dùng cần tạo lại 2 Secrets + 3 Variables ở repo mới (repo app cũ Jusk-comic-music đã có đủ; không sao chép tự động được).
- Lưu ý: dùng cùng WORKER_NAME `justk` thì repo mới GHI ĐÈ Worker của app cũ (nội dung giao diện giống nhau).


### 2026-12-09 - v0.8.46: Rust Android A2 phần 2 (thanh tab + thanh phát gọn)
- Người dùng quay lại hướng Rust (sau khi hiểu WebView khác gì). Ảnh v0.8.43: chữ có dấu và thanh hệ thống đã đúng; còn nút cửa sổ PC, thanh phát chồng chữ.
- Làm: ui/common/tabbar.rs (Android: bỏ nút thu nhỏ / phóng to / đóng, bỏ số phiên bản, ô tìm thành nút kính lúp bên phải); ui/common/playbar.rs thêm `compact` (hàng trên: bìa + tên bài + Trước / Phát / Kế; hàng dưới: thời gian + thanh tua; bỏ Thích / Âm lượng / Trung tâm âm thanh trên điện thoại). Cargo.toml / Cargo.lock 0.8.46.
- Kiểm thử: CHƯA biên dịch (không có NDK); bản PC không đổi đường chạy (`cfg!` chỉ đổi khi Android).
- Còn lại A2: các trang bên trong (Thư viện, Khám phá, Theo dõi) chưa chỉnh cho màn dọc; cần ảnh chụp sau khi cài.


### 2026-12-09 - v0.8.47: Android A2 - sửa dải trống thừa phía trên
- Ảnh người dùng (v0.8.46): chữ có dấu, thanh tab gọn (2 chấm + 4 chấm + kính lúp), thanh phát gọn (bìa, tên, Trước / Phát / Kế, thanh tua) ĐÃ ĐÚNG; còn dải trống phía trên quá cao (~130 px thừa dưới thanh trạng thái), phía dưới ổn.
- Làm: src/app.rs chặn chiều cao dải chừa phía trên tối đa 40 pt (trước 120). Cargo.toml / Cargo.lock 0.8.47.
- Kiểm thử: CHƯA biên dịch (không có NDK). Nguyên nhân gốc (content_rect trả quá lớn?) Chưa xác minh; nếu còn thừa cần ảnh mới.
- Ảnh hưởng CPU / RAM: không. Tính nặng: không có.
- Việc kế: A2 các trang trong (Thư viện, Khám phá, Theo dõi) cho màn dọc.


### 2026-12-09 - v0.8.48: Android bỏ thanh tab, chỉ còn ô tìm + logo nguồn
- Yêu cầu người dùng (kèm 4 ảnh PC làm mẫu bố cục): bỏ thanh tab trên Android, chỉ giữ ô tìm chung và (trang Khám phá / Theo dõi) logo nguồn truyện ở góc phải; giữ thanh phát; 4 trang theo ảnh PC. Người dùng chọn tự cập nhật cách 2 (làm bước sau).
- Làm: ui/common/tabbar.rs thêm `show_and` (Android: ô tìm cả bề ngang + logo, không chấm / nút cửa sổ); app.rs: thanh trên Android cao 46 pt, thêm VUỐT NGANG đổi trang 1-4 (bỏ vùng thanh phát / thanh trên, tắt khi mở bảng / Trình đọc / Nghệ sĩ). QUY_TAC B23. Cargo.toml / Cargo.lock 0.8.48. Bản PC không đổi.
- Kiểm thử: CHƯA biên dịch (không có NDK). Cách điều hướng vuốt là mặc định tự chọn (Chưa xác minh người dùng ưng).
- Ảnh hưởng CPU / RAM: không; không tính nặng.
- Việc kế: xem ảnh ssau khi cài; chỉnh bố cục trong từng trang (Thư viện, Khám phá, Theo dõi) cho màn dọc; sau đó tự cập nhật (Releases + kiểm tra trong app).


### 2026-12-09 - v0.8.49: Android sửa lỗi đen màn hình sau khi tắt / mở máy + thanh tìm liền với thanh trạng thái
- Lỗi người dùng báo: tắt màn hình rồi mở lại thì đen, phải thoát app vào lại. Nguyên nhân (suy luận, Chưa xác minh trên máy): Android hủy cửa sổ gốc khi tắt màn hình, mà runner.rs trước đây bỏ qua `resumed` lần hai nên bề mặt vẽ cũ chết.
- Làm (platform/runner.rs): `Gl.surface` thành Option; thêm `suspended` (bỏ bề mặt, nhả ngữ cảnh GL); `resumed` lần sau tạo lại bề mặt từ cửa sổ hiện tại, giữ nguyên ngữ cảnh GL, egui và App; `redraw` bỏ qua khi chưa có bề mặt.
- Giao diện (app.rs): bỏ dải chừa trên riêng (and_ins_t); thanh tìm nay cao 46 pt + chiều cao thanh trạng thái, cùng một nền liền khối, ô tìm nằm ngay dưới giờ / pin. Dải chừa dưới (and_ins_b) giữ nguyên. PC không đổi (and_t = 0).
- Kiểm thử: CHƯA biên dịch. Nghi API: glutin 0.32 `make_not_current_in_place`, `ctx.config()`; winit `window_handle()` sau khi hệ thống cấp cửa sổ mới (Chưa xác minh). Nếu vẫn đen: cần ghi nhật ký (logcat) hoặc tạo lại cả cửa sổ.
- Ảnh hưởng CPU / RAM: không; không tính nặng.
- Việc kế: chỉnh bố cục trong từng trang cho màn dọc; rồi tự cập nhật (Releases).


### 2026-12-09 - v0.8.50: Android tự cập nhật (cách 2, người dùng chọn)
- PHÁT HIỆN LỖI CŨ: android.yml tạo khóa ký MỚI mỗi lần dựng, nên bản sau khác chữ ký bản trước, Android sẽ không cho cập nhật đè (QUY_TAC B23 ghi sai là khóa cố định). Sửa: tạo `debug.keystore` MỘT lần, đưa vào repo (khóa debug mật khẩu android, chỉ để tự dùng); workflow chỉ tạo khi thiếu.
- Làm: platform/update.rs (mới, chỉ Android): lúc mở app hỏi api.github.com/repos/{GITHUB_REPOSITORY}/releases/latest ở luồng nền; tag lớn hơn bản đang chạy thì app.rs hiện thanh "Có bản mới vX [Cập nhật] [Để sau]"; Cập nhật = mở link APK bằng trình duyệt (JNI Intent ACTION_VIEW), người dùng bấm Cài đặt. android.yml: quyền contents write, bước `gh release create vX justk_rs.apk --latest`. Cargo.toml: jni 0.21 (Android), quyền INTERNET (trước đó THIẾU, nay thêm), 0.8.50.
- Giới hạn: kho GitHub phải CÔNG KHAI (riêng tư cần token, chưa làm). Android không cho cài ngầm nên vẫn bấm Cài đặt một lần.
- Kiểm thử: CHƯA biên dịch. Nghi API: jni 0.21 (from_raw, call_method), android-activity 0.6 (vm_as_ptr, activity_as_ptr), egui 0.33 Area::anchor. option_env GITHUB_REPOSITORY chỉ có khi dựng bằng Actions.
- Ảnh hưởng CPU / RAM: một yêu cầu mạng lúc mở app; không tính nặng.
- Việc kế: chỉnh bố cục từng trang cho màn dọc.


### 2026-12-09 - v0.8.51: sửa bước đăng Releases (android.yml)
- Ảnh người dùng: dựng APK xong (cargo apk build OK, 1m37s) nhưng bước đăng Releases lỗi `cp: target 'justk_rs.apk': No such file or directory`. Nguyên nhân: dấu * khớp từ 2 file APK trở lên nên `cp` coi file cuối là thư mục đích.
- Sửa: in danh sách file; chọn đúng `justk_rs.apk`, thiếu thì lấy file .apk đầu tiên. Chỉ đổi workflow + Cargo.toml / Cargo.lock 0.8.51. Mã app không đổi.
- Kiểm thử: CHƯA chạy lại workflow. Nếu còn lỗi, xem dòng `ls -la` trong nhật ký để biết tên file thật.


### 2026-12-09 - v0.8.52: Android A2 - trang Thư viện gọn cho màn dọc
- Làm (ui/library/lib_page.rs): thêm `side_open`; Android ẨN cột Thư mục / Danh sách phát mặc định (chiếm 190 pt trên màn ~360 pt), có nút "Thư mục" (ưu tiên đầu hàng nút) để hiện / ẩn; PC không đổi (side_open = true). Bảng bài hát đã tự bỏ cột Album khi hẹp (SongCols::new) nên không sửa.
- Kiểm thử: CHƯA biên dịch / chưa xem ảnh. Chưa xác minh: bảng bài hát trên màn dọc có đủ đẹp (ảnh bìa + tên + ca sĩ).
- Ảnh hưởng CPU / RAM: không.
- Việc kế: ảnh người dùng trang Thư viện; rồi Khám phá, Theo dõi, Đang phát. Kiểm tra tự cập nhật (Releases).


### 2026-12-09 - v0.8.53: sửa vuốt ngang đổi trang Android (app.rs)
- Ảnh người dùng: app mở vào trang Đang phát trống ("Vào Thư viện nhạc và chạm một bài") nhưng KHÔNG có cách sang Thư viện (đã bỏ thanh tab ở v0.8.48).
- Nguyên nhân (đọc egui 0.33.3 input_state/mod.rs dòng 1241): `press_origin` bị xóa ngay khung nhả tay, nên mã vuốt v0.8.48 (`press_origin().zip(latest_pos())` lúc nhả) luôn là None => vuốt KHÔNG BAO GIỜ chạy. Đính chính v0.8.48 ("vuốt ngang đổi trang").
- Sửa (app.rs, khối vuốt Android): tự nhớ điểm chạm đầu và điểm cuối bằng ctx.data (temp) khi đang đè, dùng lúc nhả. Ngưỡng cũ giữ nguyên (ngang > 90 pt, lệch dọc < nửa).
- Kiểm thử: CHƯA biên dịch, chưa thử trên máy. Chưa xác minh: vuốt có trùng cuộn ngang ở trang khác.
- Ảnh hưởng CPU / RAM: không.
- Việc kế: người dùng thử vuốt trái sang Thư viện, chụp ảnh Thư viện; nếu vuốt vẫn khó dùng thì hỏi người dùng có muốn thêm thanh 4 nút dưới đáy (trái B23, cần duyệt).


### 2026-12-09 - v0.8.53 (bổ sung): 4 chấm trang Android
- Người dùng: vuốt ngang OK; muốn dựng lại khung 4 chấm bên trái ô Tìm nhanh, ô tìm ngắn bớt.
- Làm (ui/common/tabbar.rs `show_and`): thêm viên thuốc 4 chấm (87x26 pt, như PC), chạm chấm = đổi trang, tooltip PAGE_TIPS; ô tìm bắt đầu sau viên thuốc. `page` đổi sang &mut. Ghi QUY_TAC B23 (đính chính), DAC_TA_TOOLTIP_ICON.
- Kiểm tra lưới Khám phá (explore.rs): số cột đã tự tính theo bề rộng (cols = (aw+gap)/(cw+gap)) nên chưa sửa; chờ ảnh thật.
- Kiểm thử: CHƯA biên dịch. Chưa xác minh: ô tìm còn đủ rộng cho logo nguồn truyện ở trang 3-4.
- Ảnh hưởng CPU / RAM: không.
- Việc kế: ảnh Thư viện / Khám phá / Theo dõi để chỉnh A2.


### 2026-12-09 - v0.8.54: đính chính số phiên bản (bản 4 chấm trang)
- Người dùng báo: app Android đã là 0.8.53 nên bản giao lại cùng số 0.8.53 (4 chấm trang) bị trùng, tự cập nhật không thấy bản mới. Lỗi của AI: vi phạm B6 (mỗi lần giao Z + 1).
- Sửa: Cargo.toml / Cargo.lock = 0.8.54. Nội dung code giống mục "v0.8.53 (bổ sung)": 4 chấm trang là của v0.8.54. Mục v0.8.53 giữ nguyên làm lịch sử.
- Quy tắc nhớ: MỖI lần giao update.py đều phải tăng số, kể cả giao lại sau phản hồi.
- Kiểm thử: CHƯA biên dịch. Ảnh hưởng CPU / RAM: không.

## 2026-12-09 - v0.8.55: Android lấy truyện qua Worker (Khám phá / Theo dõi báo "không kết nối được")
- Nguyên nhân (đọc code + ảnh người dùng): website chặn kết nối trực tiếp (Góc Truyện: mã 403 Cloudflare; HentaiVN: không có nội dung), mà cách vượt trên PC là trình duyệt nhúng WebView2 (platform/webfetch.rs) CHỈ có trên Windows; Android trả lỗi "trình duyệt nhúng chỉ có trên Windows". Chưa xác minh bằng log máy thật.
- Sửa: THÊM src/platform/proxy.rs (chỉ không-Windows): gọi Cloudflare Worker `WORKER_URL/api/p?path=` (Góc Truyện, Worker đã có từ app cũ) hoặc `/api/h?path=` (HentaiVN, MỚI). webfetch.rs bản không-Windows gọi proxy::run (callers api.rs get1 / hvn.rs get giữ nguyên). Địa chỉ Worker: biến GitHub WORKER_URL đưa vào lúc dựng APK (android.yml, env JUSTK_WORKER_URL) hoặc file data/worker_url.txt (ghi đè).
- Worker: tools/mobile_worker/worker_core.js thêm hàm `hvn` + route /api/h (chỉ GET, chỉ www.hentaivnx.com); sinh lại worker.js bằng build_mobile_worker.py. Cần deploy_worker.yml chạy (hoặc dán worker.js lên Cloudflare) thì /api/h mới có.
- Chưa làm (cần trình duyệt nhúng): đăng nhập, đọc localStorage (chương đã đọc), Theo dõi qua tài khoản trên Android; báo lỗi rõ thay vì treo.
- Còn mở: HentaiVN có thể vẫn bị Cloudflare chặn từ Worker (Chưa xác minh); Worker ra Góc Truyện đã chạy được ở app điện thoại cũ.
- File: Cargo.toml / Cargo.lock 0.8.55, src/platform/{proxy.rs,mod.rs,webfetch.rs}, .github/workflows/android.yml, tools/mobile_worker/{worker_core.js,worker.js}, .doc/*.
- Kiểm thử: CHƯA biên dịch (không có cargo trong môi trường); worker.js qua `node --check` OK. Ảnh hưởng CPU / RAM: không đổi (yêu cầu mạng ở luồng nền, như cũ).


## 2026-12-09 - v0.8.56: sửa lỗi cú pháp workflow android.yml
- Lỗi (ảnh người dùng): GitHub báo "Invalid workflow file, lỗi YAML dòng 17". Nguyên nhân: tên bước `Dung APK (WORKER_URL: Worker lay truyen, v0.8.55)` có dấu `: ` nên YAML hiểu thành khóa/giá trị (v0.8.55 gây ra). Đã kiểm tra bằng PyYAML: chỉ android.yml lỗi, 4 workflow còn lại OK.
- Sửa: đặt tên bước trong dấu nháy kép (.github/workflows/android.yml). Không đổi mã Rust / Worker.
- Kiểm thử: PyYAML đọc android.yml OK sau sửa. Rust vẫn CHƯA biên dịch. Ảnh hưởng CPU / RAM: không.
- File: .github/workflows/android.yml, Cargo.toml / Cargo.lock 0.8.56, .doc/{TIEN_DO_FIX,HANDOFF,BAN_DO_APP}.md.
- Việc kế: chạy lại workflow android, dựng APK, thử Khám phá / Theo dõi (xem HANDOFF).


## 2026-12-09 - v0.8.57: HentaiVN trên Android chưa hiện truyện (Góc Truyện đã hiện)
- Người dùng: Góc Truyện hiện OK; HentaiVN chưa hiện truyện. Chưa có ảnh lỗi nên nguyên nhân CHƯA xác minh; nghi: Cloudflare chặn Worker, hoặc tải thẳng trả trang thử thách không có chữ "Just a moment", hoặc ảnh bìa bị chặn Referer.
- Sửa (phòng nhiều nguyên nhân): (1) comic/hvn.rs `get`: chỉ nhận trang tải thẳng khi không có dấu hiệu thử thách và đủ dài, ngược lại đi qua Worker; (2) worker_core.js `hvn`: header giống Chrome, thử `www.hentaivnx.com` rồi `hentaivnx.com`, nhận trang nếu có `<figure`, báo lý do rõ khi bị chặn (vd "Cloudflare thử thách (mã 403)"); (3) Worker `/img?h=hvn` gắn Referer hentaivnx; platform/proxy.rs `img_hvn`; covers.rs `download` và hvn.rs `page_bytes` lùi về Worker khi tải thẳng lỗi (chỉ không-Windows). Sinh lại worker.js.
- Kiểm thử: `node --check` worker.js OK; Rust CHƯA biên dịch. Ảnh hưởng CPU / RAM: không (chỉ khi tải thẳng lỗi mới gọi Worker, ở luồng nền).
- Việc kế: người dùng deploy Worker mới, dựng APK 0.8.57, mở HentaiVN; nếu vẫn trống gửi ảnh dòng chữ lỗi (cho biết Worker bị Cloudflare chặn hay không). Nếu bị chặn hẳn thì cần hướng khác (Chưa xác minh).
- File: src/comic/{hvn,covers}.rs, src/platform/proxy.rs, tools/mobile_worker/{worker_core,worker}.js, Cargo.toml / Cargo.lock, android.yml, .doc/*.

## 2026-12-09 - v0.8.58: sửa deploy Worker, bỏ nhãn trình duyệt nhúng, Thư viện Android
- Lỗi người dùng gửi: GitHub deploy_worker báo "Chua khai bao bien WORKER_NAME" => Worker KHÔNG được cập nhật => HentaiVN báo "Worker mã 404: Không có trang này" (đó là câu 404 của Worker CŨ chưa có route /api/h, worker_core.js dòng 124).
- Sửa: `.github/workflows/deploy_worker.yml` thiếu WORKER_NAME thì tự lấy tên từ biến WORKER_URL.
- Bỏ nhãn "Tự động (trình duyệt nhúng)" (src/ui/comic/explore.rs): Android không vẽ nút Kết nối; PC ẩn khi đang ở chế độ tự động, vẫn hiện khi Chưa kết nối / hết hạn.
- Thư viện Android (A2): thư mục nhạc mặc định /storage/emulated/0/Music khi chưa đặt (core/config.rs); thêm quyền READ_MEDIA_AUDIO / READ_EXTERNAL_STORAGE (Cargo.toml); chữ hướng dẫn riêng cho điện thoại (lib_page.rs). Chưa xác minh: hộp xin quyền lúc chạy chưa có, người dùng có thể phải cấp quyền Âm nhạc trong Cài đặt điện thoại.
- Kiểm thử: Rust CHƯA biên dịch; YAML chưa chạy thật. Ảnh hưởng CPU / RAM: không.
- Việc kế: người dùng bấm Run workflow deploy_worker (hoặc push), dựng APK 0.8.58, thử HentaiVN + Thư viện; tiếp A2 (Đang phát, lưới Theo dõi).
- File: .github/workflows/deploy_worker.yml, src/ui/comic/explore.rs, src/core/config.rs, src/ui/library/lib_page.rs, Cargo.toml, .doc/*.

## 2026-12-09 - v0.8.59: A5 Nhạc Google Drive (nghe trực tuyến, không lưu về máy) - Chưa biên dịch
- Yêu cầu người dùng: điện thoại ít dung lượng, muốn nghe nhạc trực tuyến từ thư mục Google Drive; đã đưa liên kết thư mục + khóa API.
- Đã làm: `src/library/gdrive.rs` (mới): liệt kê thư mục Drive qua Drive API v3 + khóa (kể cả thư mục con, thư mục con = album khi tag trống); `HttpRange` đọc + tua qua HTTP Range (đoạn 256 KB khi quét tag, 1 MB khi phát, tải trước đoạn kế ở luồng riêng) => rodio / symphonia phát trực tiếp, không lưu file. Bài Drive có `Track.path` = `gd://<fileId>/<tên>`; thư viện Drive có "thư mục nhạc" = `gd:<mã thư mục>`.
- scan.rs: `spawn` nhận `gd:`; `spawn_drive` quét tăng dần (cùng ngày sửa + dung lượng thì dùng lại, B3.10); `read_track` tách `read_track_src` dùng chung cho file máy và Drive. engine.rs / symsrc.rs / cover.rs / lyrics.rs mở file qua `gdrive::open_media`.
- Cấu hình: `drive_folder`, `drive_key` (Cài đặt > Thư viện nhạc, PC). Android không có Cài đặt nên lấy từ biến lúc dựng APK: Secret `DRIVE_KEY` + Variable `DRIVE_FOLDER` (android.yml, `JUSTK_DRIVE_KEY`, `JUSTK_DRIVE_FOLDER`). Có đủ khóa + thư mục thì Thư viện dùng Drive thay cho nhạc trên máy.
- Tính khi nào / lưu ở đâu / tính lại khi nào / CPU: tag + thời lượng đọc một lần khi quét, lưu library_cache.json (khóa = `gd:<mã>`), quét lại chỉ bài mới / đã đổi. Soi phổ (techscan) BỎ QUA bài Drive (phải tải cả file). Mạng: mỗi lần quét 1 yêu cầu liệt kê + ~2-4 yêu cầu nhỏ mỗi bài mới; phát = 1 yêu cầu dung lượng + đoạn 1 MB liên tục.
- Giới hạn đã biết (Chưa xác minh trên máy): MP3 không có Xing có thể thiếu thời lượng (thanh tua); bài Drive không có ReplayGain, Soi phổ, Sửa tag; m4a có moov ở cuối cần thêm yêu cầu tua; mất mạng giữa bài thì dừng; `lib_dir()` tính mỗi khung ở trang Thư viện (chuỗi ngắn, cần cache nếu đo thấy tốn).
- Kiểm thử: Rust CHƯA biên dịch (không có cargo trong phiên); YAML qua PyYAML OK. Nghi API: reqwest `query` / `without_url`, `Decoder::new(BufReader<Box<dyn MediaSource>>)`.
- File: src/library/gdrive.rs (mới), mod.rs, scan.rs, cover.rs, lyrics.rs, src/audio/engine.rs, symsrc.rs, src/core/config.rs, src/app.rs, src/ui/settings/settings_win.rs, .github/workflows/android.yml, Cargo.toml, .doc/*.

## 2026-12-09 - v0.8.60: sửa lỗi biên dịch E0599 của v0.8.59
- Nguyên nhân (suy ra từ log, chưa thấy dòng lỗi gốc): `reqwest::blocking::Response::json()` cần tính năng `json` mà Cargo.toml không bật. Sửa: src/library/gdrive.rs đọc `text()` rồi `serde_json::from_str`. Rust vẫn CHƯA biên dịch trong phiên; nếu Actions còn lỗi, gửi dòng `error[...]` đầu tiên.


## 2026-12-09 - v0.8.61: Thư viện trống phải nói rõ lý do; Theo dõi Android báo chưa đồng bộ
- Người dùng: "không thấy nhạc trong app; Theo dõi truyện không thấy báo là chưa đồng bộ".
- Nguyên nhân (suy ra từ code, CHƯA xác minh trên máy): (1) lỗi Drive / thiếu khóa chỉ hiện ở Cài đặt (Android không có Cài đặt) nên Thư viện trống im lặng; quét Drive lỗi lần đầu còn lưu cache RỖNG, lần mở sau đọc cache rỗng và không quét lại. (2) `pull_all` trên Android không báo gì khi chưa nối được tài khoản website (B24).
- Sửa: gdrive.rs thêm `status()` (câu dễ hiểu: lỗi Drive hoặc APK thiếu khóa, chỉ nói thiếu khóa trên Android); lib_page.rs: thư viện trống và không đang quét thì hiện câu đó; app.rs: cache rỗng thì quét lại; comic/sync.rs `pull_all`: Android trả lỗi "bản điện thoại chưa nối được tài khoản website..." (hiện ở dòng đầu trang Theo dõi, không xóa danh sách trong máy; câu không chứa chữ kích hoạt nút đăng nhập PC).
- Kiểm thử: Rust CHƯA biên dịch (không có cargo). Ảnh hưởng CPU / RAM: không.
- Việc kế: dựng APK 0.8.61, mở Thư viện nhạc: nếu hiện câu lỗi thì làm theo câu đó (thường là thiếu Secret DRIVE_KEY / Variable DRIVE_FOLDER, hoặc Drive trả 403 / 404).
- File: src/library/gdrive.rs, src/ui/library/lib_page.rs, src/app.rs, src/comic/sync.rs, Cargo.toml, .doc/*.


## 2026-12-09 - v0.8.62: APK nhận khóa Drive từ cả Secrets lẫn Variables
- Người dùng gửi ảnh: DRIVE_KEY nằm ở tab Variables, trong khi android.yml chỉ đọc `secrets.DRIVE_KEY` => APK dựng thiếu khóa, app báo "chưa có khóa" (đúng nguyên nhân đã nghi ở v0.8.61).
- Sửa: android.yml `JUSTK_DRIVE_KEY: ${{ secrets.DRIVE_KEY || vars.DRIVE_KEY }}`. Nên chuyển khóa sang Secrets (Variables hiện chữ trần, khóa còn lộ trong ảnh / chat: nên tạo khóa mới giới hạn Drive API).
- Kiểm thử: chưa chạy workflow. Ảnh hưởng CPU / RAM: không. File: .github/workflows/android.yml, Cargo.toml, .doc/*.


## 2026-12-09 - v0.8.63: Thư viện báo "đang quét" + gói đầu nhỏ hơn
- Người dùng gửi ảnh: Thư viện Android vẫn trống, có tiêu đề cột, không có câu báo lỗi => hoặc APK cũ, hoặc đang quét Drive (lần đầu đọc tag từng bài qua mạng, gói 20 bài nên lâu mới hiện): Chưa xác minh.
- Sửa: lib_page.rs hiện "Đang quét nhạc, đợi một chút..." khi trống và đang quét; scan.rs `spawn_drive` gửi gói 5 bài (trước 20). Kiểm thử: Rust CHƯA biên dịch. CPU / RAM: không đáng kể.
- Việc kế: người dùng dựng APK 0.8.63 (kiểm số phiên bản cạnh logo / trong app), đợi 1-2 phút; nếu vẫn trống gửi câu báo hiện ra.
- File: src/ui/library/lib_page.rs, src/library/scan.rs, Cargo.toml, .doc/*.


## 2026-12-09 - v1.1.2: ĐÍNH CHÍNH phiên bản (không đổi code)
- Người dùng báo các lượt trước đánh số sai luật B6 (Z vượt 20). Đếm lại từ nhật ký: 0.0.1-0.0.92 là lượt 1-92 (0.4.8 đúng); 0.4.9-0.4.20 = lượt 93-104; 0.5.x = 105-125; 0.6.x = 126-146; 0.7.0-0.7.21 = 147-168; 0.8.0-0.8.63 = 169-232. Theo công thức B6 mới: lượt 232 (ghi 0.8.63) = 1.1.1; lượt này (233) = 1.1.2.
- Đã làm: Cargo.toml + Cargo.lock = 1.1.2; QUY_TAC B6 nối thêm công thức đếm; HANDOFF ghi đè. Mọi ghi chú "v0.8.xx" cũ trong tài liệu là lịch sử, giữ nguyên.
- Trả lời người dùng: tag sửa trên PC, Android CÓ đọc được từ file Drive (scan.rs `spawn_drive` đọc đầu file 256 KB qua HTTP Range) nhưng chỉ đọc lại bài khi Drive báo ngày sửa / dung lượng đổi; sau khi Drive đồng bộ file mới, mở lại / quét lại Thư viện là nhận. Chưa xác minh trên máy thật. Lỗi ".flac: Drive: error sending request" là lỗi mạng lúc phát, không liên quan tag.
- Kiểm thử: Rust CHƯA biên dịch (không có cargo); không đổi mã Rust. Ảnh hưởng CPU / RAM: không.
- File: Cargo.toml, Cargo.lock, .doc/QUY_TAC.md, .doc/TIEN_DO_FIX.md, .doc/HANDOFF.md, update.py.


## 2026-12-09 - v1.1.3: nhạc Drive không đọc tag / không phát (chẩn đoán + chặn dữ liệu lạ)
- Người dùng gửi ảnh (23:56): bài Drive vẫn không bìa, không tag (tên bài = tên file, "Không rõ nghệ sĩ"), bấm không phát; lỗi đỏ đổi từ "error sending request" (v1.1.1 trở về trước) sang "Không giải mã được file .flac: unsupported feature: core (probe): no suitable format reader found". Nghĩa là mạng đã thông nhưng cả 3 đường đọc (scan.rs, rodio, symsrc.rs) đều không nhận ra định dạng => dữ liệu đầu file nhận về nhiều khả năng KHÔNG phải FLAC (nguyên nhân cụ thể: Chưa xác minh, không có mạng Drive trong phiên).
- Sửa (src/library/gdrive.rs): `HttpRange::open` tải đoạn đầu ngay và kiểm bằng `bad_head` (fLaC, ID3, OggS, RIFF, ftyp, khung MP3 / AAC); sai thì lỗi hiện nguyên văn đoạn chữ Drive gửi về + số byte, để biết lý do thật. `fetch` thêm Accept-Encoding: identity (tránh nén làm sai byte) và nhớ lý do lỗi (mã / lỗi mạng) vào `last_err`. Đoạn đầu dùng luôn cho đọc tag / phát (không tải thêm).
- Kiểm thử: Rust CHƯA biên dịch (không có cargo). CPU / RAM: không đáng kể (đoạn đầu đã được tải sẵn, không thêm yêu cầu mạng).
- Việc kế: người dùng dựng APK 1.1.3, mở bài, gửi ảnh câu lỗi mới. Nếu hiện "Drive trả dữ liệu không phải nhạc: ..." thì sửa theo chữ đó; nếu đầu file đúng mà vẫn lỗi probe thì nghi seek / ID3 trong HttpRange.
- File: src/library/gdrive.rs, Cargo.toml, Cargo.lock, .doc/*.


## 2026-12-10 - v1.1.4: Drive 403 khi tải đoạn nhạc
- Người dùng báo: "lỗi drive 403 khi tải đoạn nhạc". Mở danh sách / hỏi dung lượng vẫn được, riêng tải nội dung (alt=media) bị 403 => không phải lỗi khóa API; nghi: (a) hạn mức tải của file / thư mục Drive bị vượt (downloadQuotaExceeded), (b) chủ file tắt "Người xem có thể tải xuống", (c) gọi quá nhanh (rateLimitExceeded). Chưa xác minh cái nào.
- Sửa (src/library/gdrive.rs): `why()` đọc lý do thật trong thân trả lời Drive (reason + message) và hiện ra thay vì chỉ "403"; `fetch` thử lại tối đa 4 lần có nghỉ khi lỗi là quá nhanh (rateLimit / 429), lỗi quyền / hạn mức thì dừng ngay; lỗi hỏi dung lượng cũng hiện lý do.
- Kiểm thử: Rust CHƯA biên dịch. CPU / RAM: không đáng kể.
- Việc kế: người dùng dựng APK 1.1.4, gửi câu lỗi mới (có chữ reason). Gợi ý chữa theo reason: downloadQuotaExceeded = đợi 24 giờ hoặc chép thư mục sang Drive riêng rồi chia sẻ lại; cannotDownloadFile = chủ file bật cho người xem tải xuống; rateLimitExceeded = đã tự thử lại.
- File: src/library/gdrive.rs, Cargo.toml, Cargo.lock, .doc/*.

## 2026-12-10 - v1.1.5: Cửa sổ truyện tràn ngang trên điện thoại
- Người dùng báo (kèm ảnh Android): "bảng chi tiết tràn UI" - cột phải (tên truyện, tác giả, thể loại, giới thiệu, danh sách chương) bị cắt mép phải.
- Nguyên nhân (đọc code): src/ui/comic/detail.rs cột trái cố định LEFT_W = 272 nên trên màn hẹp (~400 pt) cột phải còn ~50 pt, bị ép tối thiểu 140 => tràn ra ngoài cửa sổ.
- Sửa (detail.rs, tối thiểu): `lw` = LEFT_W nhưng không quá 45% bề rộng trong cửa sổ (tối thiểu 110); cột phải `rw` = phần còn lại (tối thiểu 100); bìa không rộng hơn `lw`; nút Theo dõi / Đọc từ đầu / Bình luận không rộng hơn `lw`. Màn rộng (PC): 45% lớn hơn 272 nên giữ nguyên 272, không đổi gì.
- Kiểm thử: Rust CHƯA biên dịch (không có cargo); chưa thử trên điện thoại. CPU / RAM: không đáng kể (chỉ đổi phép tính bố cục).
- Việc kế: dựng APK 1.1.5, mở một truyện, kiểm tra không còn tràn. Lỗi nhạc Drive 403 (v1.1.4) vẫn mở, làm sau theo yêu cầu.
- File: src/ui/comic/detail.rs, Cargo.toml, Cargo.lock, .doc/*.

## 2026-12-10 - v1.1.6: Thiết kế lại cửa sổ truyện trên màn hẹp
- Người dùng gửi ảnh (v1.1.5 hết tràn nhưng phí chỗ trống) và yêu cầu: "thiết kế lại layout; số lượt xem khó thấy; làm bảng giới thiệu ngang qua xong mới đến hàng các khung: lượt xem / theo dõi / đọc từ đầu / bình luận; danh sách chương vừa khung 1 cột"; thêm: lượt xem nhiều đè lên chữ "Lượt xem" => bỏ chữ, chỉ hiện số.
- Sửa: src/ui/comic/detail.rs - chế độ `narrow` (cửa sổ < 560): hàng đầu = bìa (36%, tối đa 150) + tên / trạng thái / chip; giới thiệu rộng hết cửa sổ (tối đa ~6 dòng, cuộn); hàng nút xếp ngang tự xuống dòng (Lượt xem · Theo dõi · Đọc từ đầu · Bình luận); lưới chương dùng cả bề rộng (1 cột). PC (>= 560) giữ bố cục cũ. Khung lượt xem: bỏ chữ "Lượt xem", icon mắt + số dùng màu chữ giao diện (trước là xám nhạt trên nền sáng nên khó thấy) - hàm mới `explore::views_c` (có tham số màu; `views` cũ vẫn dùng cho thẻ bìa).
- Kiểm thử: Rust CHƯA biên dịch (không có cargo); đã kiểm cân bằng ngoặc. Chưa thử trên điện thoại. CPU / RAM: không đáng kể.
- Việc kế: dựng APK 1.1.6, mở truyện nhiều lượt xem, kiểm bố cục. Nhạc Drive 403 vẫn mở.
- File: src/ui/comic/detail.rs, src/ui/comic/explore.rs, Cargo.toml, Cargo.lock, .doc/*.

## 2026-12-10 - v1.1.7: Chương 3 cột + đăng nhập website trên điện thoại bằng mã 8 số
- Người dùng yêu cầu: "danh sách chương chia làm 3 cột" và "fix lỗi đăng nhập trên app: báo bản đt chưa kết nối được website".
- Chương (src/ui/comic/detail.rs): màn hẹp = 3 cột; ô chỉ hiện "Chương N" (bỏ tên chương và ngày vì ô hẹp; tooltip vẫn đủ).
- Nguyên nhân lỗi đăng nhập: sync.rs chặn cứng Android ("chưa nối được tài khoản website"); điện thoại không có trình duyệt nhúng, không dán được Cookie / cURL.
- Cách sửa (theo cách app cũ: tạo mã trên PC, nhưng rút gọn thành 8 số vì egui Android không dán được):
  - Worker (tools/mobile_worker/worker_core.js + worker.js sinh lại): route mới /api/link qua KV HIST, POST gửi mã đăng nhập nhận 8 số, GET ?c= đổi 8 số lấy mã; hết hạn 10 phút, dùng 1 lần.
  - src/platform/link.rs (mới): địa chỉ Worker (data/worker_url.txt hoặc WORKER_URL), `make` (PC), `redeem` (điện thoại).
  - src/ui/comic/phone_login.rs (mới): PC = nút "Tạo mã điện thoại" cuối hộp Kết nối website (có ô nhập địa chỉ Worker một lần); điện thoại = khung nhập 8 số đầu trang Theo dõi (Góc Truyện), trạng thái "Đã đăng nhập (còn ...)", nút Đăng xuất.
  - comic/api.rs: jwt / jwt_ok / jwt_status / set_jwt / clear_jwt; platform/proxy.rs gửi header x-auth cho Worker; comic/sync.rs chỉ chặn Android khi chưa có mã.
- Cách dùng: (1) PC đã đăng nhập website; Khám phá > Kết nối website > nhập địa chỉ Worker (lần đầu) > Tạo mã điện thoại; (2) điện thoại: trang Theo dõi > nhập 8 số > Đăng nhập. Phải đẩy mã lên GitHub (deploy_worker.yml tự đưa Worker mới lên Cloudflare) hoặc dán tools/mobile_worker/worker.js thủ công.
- Kiểm thử: Rust CHƯA biên dịch (không có cargo); worker.js qua `node --check` OK. Chưa thử trên máy thật; việc Theo dõi / chương đã đọc đồng bộ qua Worker: Chưa xác minh. Mã đăng nhập hết hạn thì tạo mã mới.
- CPU / RAM: không đáng kể (chỉ gọi mạng khi bấm nút).
- Việc kế: người dùng thử trên điện thoại; nhạc Drive 403 vẫn mở.
- File: src/ui/comic/{detail,explore,follow,mod,phone_login}.rs, src/platform/{link,proxy,mod}.rs, src/comic/{api,sync}.rs, tools/mobile_worker/{worker_core,worker}.js, Cargo.toml, Cargo.lock, .doc/*.


## 2026-12-10 - v1.1.8: Liên kết điện thoại một lần, không nhập mã 10 phút nữa
- Người dùng: "k chấp nhận việc hết 10p phải chép mã... đi ra ngoài thì sao". Đã hỏi, người dùng chọn hướng A (liên kết 1 lần ở nhà).
- Worker (tools/mobile_worker/worker_core.js, worker.js sinh lại): /api/link nhận khóa k; POST ?k= lưu `sess:<k>` 90 ngày và trả mã 8 số (hạn 1 giờ, dùng 1 lần, trước đây 10 phút); POST ?k=&s=1 PC cập nhật im lặng; GET ?c= trả khóa + mã đăng nhập; GET ?k= trả mã đăng nhập mới nhất.
- src/platform/link.rs: khóa liên kết (PC tự tạo, data/link_key.txt), `push`, `renew`; `redeem` lưu khóa. comic/sync.rs: PC đẩy mã mới một lần mỗi lần mở app; Android hết hạn thì tự `renew`. ui/comic/phone_login.rs: Android tự thử `renew` khi mở trang Theo dõi; chữ hướng dẫn mới.
- Cách dùng: đẩy GitHub (Worker tự cập nhật) hoặc dán worker.js lên Cloudflare; PC tạo mã (đã đăng nhập website); điện thoại nhập 8 số MỘT lần. Từ đó PC mở app là điện thoại tự có mã mới.
- Kiểm thử: Rust CHƯA biên dịch (không có cargo); worker.js qua `node --check` OK. Chưa thử máy thật. Hạn mã đăng nhập website: Chưa xác minh; PC lâu không mở thì có thể hết hạn.
- Tính khi nào / lưu ở đâu / ảnh hưởng: chỉ gọi mạng khi mở Theo dõi / đồng bộ; CPU / RAM không đáng kể.
- File: src/platform/link.rs, src/comic/sync.rs, src/ui/comic/phone_login.rs, tools/mobile_worker/{worker_core,worker}.js, Cargo.toml, Cargo.lock, .doc/*.

## 2026-12-10 - v1.1.9: Android: trình đọc khít màn hình, chạm mở/đóng danh sách chương, 3 bìa mỗi hàng
- Người dùng yêu cầu: (1) trang đọc bản điện thoại khít bề ngang màn hình như web; (2) chấm tròn danh sách chương: chạm hiện, chạm lần nữa tắt; (3) Khám phá và Theo dõi 3 bìa một hàng (đang 2).
- ui/comic/reader.rs: Android `pw` = bề ngang khung (không theo % Độ rộng trang); chấm tròn nhận chạm (`list_tog`), chọn chương thì đóng; PC giữ nguyên rê chuột. ui/comic/explore.rs, follow.rs: Android `cols` = 3 (PC giữ cách tính theo Độ rộng bìa).
- Kiểm thử: Rust CHƯA biên dịch (không có cargo); chưa thử máy thật. CPU / RAM: không đổi.
- Việc kế: người dùng dựng APK 1.1.9, kiểm 3 điểm trên. Lỗi Worker 404 mã 1042 trên điện thoại: nghi WORKER_URL trỏ nhầm Worker `justk` (cần https://justk-rs.ktdester238.workers.dev), Chưa xác minh.
- File: src/ui/comic/{reader,explore,follow}.rs, Cargo.toml, Cargo.lock, .doc/*.

## 2026-12-10 - v1.1.10: Android: nút Back hệ thống + đè giữ 3 giây để làm mới
- Người dùng yêu cầu: (1) nút Back trên thanh 3 nút Android hoạt động như Esc (đóng bảng) và Backspace (quay lại); (2) cuộn tới đầu danh sách, đè giữ 3 giây = F5.
- input/keymap.rs `BACK_KEY` (Key::BrowserBack); input/esc.rs `hit` nhận cả Esc và Back (mỗi lần đóng đúng MỘT bảng mở sau cùng, kể cả Trình đọc, cửa sổ truyện, Cài đặt); app.rs: không còn bảng nào thì Back = Backspace (về trang đã xem). input/hold.rs (mới): `tick` đếm 3 giây đè giữ ngón tay đứng yên (xê quá 24 px thì tính lại), thanh tiến độ mảnh mép trên; ui/comic/explore.rs, follow.rs gọi `tick` khi danh sách ở đầu và không mở cửa sổ truyện. Chỉ Android; PC không đổi.
- Kiểm thử: Rust CHƯA biên dịch (không có cargo); chưa thử máy thật. Chưa xác minh: winit Android có gửi nút Back thành Key::BrowserBack hay không (nếu Back vẫn không phản hồi: cần đọc log, hướng khác là bắt qua android-activity). Đè giữ xong thả tay trên một thẻ truyện có thể mở truyện đó: Chưa xác minh.
- CPU / RAM: chỉ vẽ lại ~8 lần/giây trong lúc đè giữ; đứng yên không đổi.
- File: src/input/{hold,keymap,esc,mod}.rs, src/app.rs, src/ui/comic/{explore,follow}.rs, Cargo.toml, Cargo.lock, .doc/*.

## 2026-12-10 - v1.1.11: Bìa to hơn trên điện thoại + đồng bộ PC <-> điện thoại (không qua website)
- Người dùng yêu cầu: (1) Khám phá và Theo dõi điện thoại: bìa to hơn, bớt khoảng trống giữa truyện và hai mép; (2) lịch sử đọc / Theo dõi của app PC và điện thoại phải giống nhau (không cần giống website).
- Bố cục (ui/comic/explore.rs, follow.rs): Android lề trái 3 / phải 0 (PC 18 / 4), khe giữa bìa 5 px (`PHONE_GAP`), chiều rộng khả dụng trừ 2 (PC trừ 16). PC không đổi.
- Đồng bộ: Worker /api/dsync (tools/mobile_worker/worker_core.js, worker.js sinh lại) giữ một khối JSON theo khóa liên kết (B27), 180 ngày. comic/devsync.rs (mới): `run` kéo khối, gộp chương đã đọc (hợp; chương cuối = lớn nhất) và Theo dõi (bản đổi MỚI HƠN theo `fts` thắng; máy chưa từng đồng bộ thì gộp, không mất truyện), đẩy lại nếu khác; `kick` hẹn đồng bộ sau 6 giây (gộp nhiều lần); `bump` đánh dấu Theo dõi vừa đổi. Gọi từ: sync.rs `pull_all` (vào trang Theo dõi / F5), `on_toggle` (bật / tắt Theo dõi), `pull` (website thêm / bớt truyện), readstate.rs `mark` (đọc chương). readstate.rs `export` / `merge_remote`; sync.rs `unf_load` / `unf_set`; platform/link.rs `linked_key`. Điện thoại chưa đăng nhập website vẫn nhận danh sách từ PC.
- Điều kiện: PC đã Tạo mã điện thoại và điện thoại đã nhập mã (cùng khóa liên kết, B27); chỉ nguồn Góc Truyện (HentaiVnx chỉ lưu trong máy, B12). Cần dán worker.js mới / chạy deploy_worker.
- Tính khi nào / lưu ở đâu: khi mở Theo dõi, đổi Theo dõi, đọc chương (sau 6 giây); lưu Worker KV `ds:<khóa>` và data/comic_cache/devsync_fts.txt; chỉ ghi KV khi nội dung khác (giữ trong hạn mức 1000 lần ghi / ngày của gói miễn phí). CPU: không đáng kể.
- Kiểm thử: Rust CHƯA biên dịch (không có cargo); worker.js qua `node --check` OK; chưa thử máy thật. Chưa đồng bộ: vị trí đọc dở trong chương (read_pos.json), chương đã đọc lấy từ website.
- File: src/comic/{devsync,readstate,sync,mod}.rs, src/platform/link.rs, src/ui/comic/{explore,follow}.rs, tools/mobile_worker/{worker_core,worker}.js, Cargo.toml, Cargo.lock, .doc/*.

## 2026-12-10 - v1.1.12 (lượt 243)
- Việc đã xử lý: (1) Android: đè giữ làm mới 3 giây -> 1,5 giây (input/hold.rs); thêm cho Trình đọc (tải lại hình chương, reader.rs) và Thư viện nhạc (lib_views.rs / lib_page.rs `hold_rescan` = quét lại). (2) Android: bấm truyện ở Theo dõi = đọc tiếp từ chương đang đọc gần nhất (detail.rs `open_resume`, follow.rs). (3) PC: bỏ 2 chấm Mini / Cấu hình ở thanh tab; Mini-Player thành biểu tượng ở Thanh phát (playbar.rs `b.mini`); Cấu hình chuyển vào Cài đặt > Cấu hình (settings_win.rs `take_slots`, app.rs); viên thuốc chấm trắng dời sang đầu thanh, nguồn truyện ngay sau, số phiên bản sang bên phải (tabbar.rs). (4) Cả hai app: sửa nút "Đọc từ đầu" không bấm được (nút bị đặt tắt trong detail.rs); thêm nút "Đã đọc" (đến chương mới nhất / đến chương chọn) dùng readstate.rs `mark_many`.
- File ảnh hưởng: src/input/hold.rs, src/comic/readstate.rs, src/ui/comic/{detail,follow,reader}.rs, src/ui/library/{lib_page,lib_views}.rs, src/ui/common/{tabbar,playbar}.rs, src/ui/settings/settings_win.rs, src/app.rs, Cargo.toml, Cargo.lock, .doc/*.
- Ảnh hưởng CPU / RAM: không thêm vòng vẽ mới; hold::tick chỉ chạy khi đang đè ngón tay ở đầu danh sách (Android). Tính khi nào / lưu ở đâu / khi nào tính lại: "Đã đọc" ghi một lần read_app.json (nền) và đẩy sang máy kia qua devsync; không tính lại.
- Giả định cần xác nhận: "chương hiện tại" ở nút Đã đọc = chương mới nhất hiện có của truyện; nút Đã đọc chỉ báo website chương cuối.
- Kiểm thử: Rust CHƯA biên dịch (không có cargo); đã kiểm cân ngoặc các file sửa. Cần thử máy thật. Nghi API: `egui::Frame::popup`, `ScrollAreaOutput.state.offset`, `ctx.content_rect()`.

## 2026-12-10 - v1.1.13 (lượt 244)
- Việc đã xử lý: bỏ "bấm truyện Theo dõi = đọc tiếp" (follow.rs); khung đăng nhập điện thoại thêm vào Khám phá, ẩn khi đã đăng nhập (phone_login.rs `showing`, `OK_AT`), viên thuốc tiến độ không đè khung đăng nhập (explore.rs, follow.rs); hold.rs không reset khi tay trượt; detail.rs bỏ vạch đen + viền accent + chữ đậm của chương chưa đọc.
- File: src/input/hold.rs, src/ui/comic/{phone_login,explore,follow,detail}.rs, Cargo.toml, Cargo.lock, .doc/*.
- Ảnh hưởng CPU / RAM: không đáng kể. Kiểm thử: Rust CHƯA biên dịch; cần thử máy thật.

## 2026-12-10 - v1.1.14 (lượt 245)
- Việc đã xử lý (người dùng báo: bài Drive không phát / tag tên-nghệ sĩ sai / thiếu bìa / thanh tua kẹt 100%, 0:00): (a) gdrive.rs: 3 đường tải, tự chuyển khi 403; lỗi không rõ lý do thì hiện đoạn nội dung Drive trả về; (b) scan.rs: bài Drive thời lượng 0 được quét lại (trước đây lần quét lỗi bị nhớ mãi, nên không tag / không bìa); ước tính thời lượng MP3 thiếu Xing theo dung lượng / bitrate; (c) player.rs `frac()`, `seek` bỏ qua khi chưa biết thời lượng; playbar.rs + mini_page.rs: thanh ở 0, số cuối `--:--`. KHÔNG lấy tag từ tên file (B33).
- File: src/library/{gdrive,scan}.rs, src/player.rs, src/ui/common/playbar.rs, src/ui/mini/mini_page.rs, Cargo.toml, Cargo.lock, .doc/*.
- Tính khi nào / lưu ở đâu / tính lại: ước tính MP3 tính lúc quét Drive, lưu trong danh sách bài (cache thư viện); tính lại khi file đổi hoặc thời lượng vẫn 0. Ảnh hưởng CPU / RAM: không đáng kể (thêm tối đa 1-2 yêu cầu mạng mỗi bài MP3 chưa rõ thời lượng).
- Kiểm thử: Rust CHƯA biên dịch (không có cargo). Nguyên nhân 403 gốc: Chưa xác minh; nếu cả 3 đường đều bị chặn thì lỗi nằm ở quyền chia sẻ / hạn mức Drive.

## 2026-12-10 - v1.1.15 (lượt 246)
- Việc đã xử lý: v1.1.14 người dùng thử vẫn sai tag, thiếu bìa, không có thời lượng (Drive chặn khi dò từng bài). Làm danh mục dùng chung: src/library/musiccat.rs (PC `kick` / `publish` gửi tag + bìa 256 px + thời lượng lên Worker; điện thoại `refresh` / `find` / `cover` / `track`); scan.rs `spawn_drive` dùng danh mục trước khi dò Drive; cover.rs `embedded_picture` lấy bìa bài Drive từ danh mục; app.rs gọi `kick` sau khi quét xong; Worker thêm /api/cat (worker_core.js, worker.js sinh lại).
- File: src/library/{musiccat,scan,cover,mod}.rs, src/app.rs, tools/mobile_worker/{worker_core,worker}.js, Cargo.toml, Cargo.lock, .doc/*.
- Tính khi nào / lưu ở đâu / tính lại / CPU: PC tính lúc quét xong nếu chữ ký đổi (luồng nền mức thấp), lưu Worker KV + data/musiccat_sig.txt; điện thoại lưu data/musiccat.json. Phát nhạc vẫn qua Drive (B25).
- Kiểm thử: Rust CHƯA biên dịch. Worker: node --check không có lỗi cú pháp (xem báo cáo). Việc cần người dùng: dán worker.js lên Cloudflare (hoặc đẩy GitHub), PC đã liên kết điện thoại.

## 2026-12-10 - v1.1.16 (lượt 247)
- Việc đã xử lý: người dùng không biết danh mục đã gửi chưa (không file musiccat_sig.txt, không báo lỗi). Thêm dòng trạng thái + tiến độ + lý do lỗi (musiccat.rs `status`, mọi nhánh thoát đều ghi lý do) và nút "Gửi danh mục ngay" ở Cài đặt > Thư viện nhạc (settings_win.rs); app.rs gọi `kick` khi bấm nút.
- File: src/library/musiccat.rs, src/ui/settings/settings_win.rs, src/app.rs, Cargo.toml, Cargo.lock, .doc/*.
- Ảnh hưởng CPU / RAM: không đáng kể (vẽ lại 700 ms chỉ khi đang gửi và đang mở Cài đặt). Kiểm thử: Rust CHƯA biên dịch.
- Còn lại: nguyên nhân v1.1.15 không gửi được: Chưa xác minh (dòng trạng thái mới sẽ cho biết).

## 2026-12-10 - v1.1.17 (lượt 248)
- Việc đã xử lý (người dùng: tag đã đúng; còn bài phát chậm, nhiều bài thiếu bìa, thanh tua không dùng được): (a) thumbs.rs: bài Drive không ghi `.none`; musiccat `load_saved` gọi ở app.rs trước khi vẽ (nguyên nhân nghi: bìa bị ghi "không có" khi danh mục chưa nạp: Chưa xác minh); (b) gdrive.rs: MP3 khi phát bỏ qua thẻ ID3, dung lượng lấy từ danh mục (bớt một lượt hỏi Drive); (c) tua MP3 Drive mở lại từ byte ước tính (engine.rs `fast_seek`), thay cho giải mã từ đầu.
- File: src/library/{gdrive,musiccat,thumbs}.rs, src/audio/engine.rs, src/app.rs, Cargo.toml, Cargo.lock, .doc/*.
- Ảnh hưởng CPU / RAM: giảm tải mạng khi phát / tua MP3 Drive. Kiểm thử: Rust CHƯA biên dịch; tốc độ thực tế: Chưa xác minh.

## 2026-12-10 - v1.1.18 (lượt 249)
- Việc đã xử lý (người dùng: tag + bìa đã đúng; còn mở bài ALAC .m4a từ Apple Music chờ ~25 giây, có bài m4a báo không đọc được, tua trước / sau không dùng được): gdrive.rs: bộ đệm 3 đoạn, tải trước chỉ khi tuần tự, tải song song phần cuối file M4A, nhớ đường tải tốt (GOOD), số liệu tải `stats()` hiện ở settings_win.rs. Nguyên nhân chậm: nghi nhảy giữa moov (cuối file) và mdat (đầu file) tải lại mỗi lần; Chưa xác minh (cần dòng số liệu mới). Bài m4a báo lỗi: Chưa xác minh, cần nguyên văn dòng lỗi đỏ (có thể là Dolby Atmos / codec không hỗ trợ).
- File: src/library/gdrive.rs, src/ui/settings/settings_win.rs, Cargo.toml, Cargo.lock, .doc/*.
- Kiểm thử: Rust CHƯA biên dịch. Ảnh hưởng RAM: thêm tối đa ~3 MB đệm mỗi bài đang phát.

## 2026-12-10 - v1.1.19 (lượt 250)
- Việc đã xử lý: người dùng muốn bớt thao tác build Android thủ công. android.yml thêm kích hoạt khi push lên main với tên commit dạng u44 / u-44 (B37). Không cần cài thêm gì.
- File: .github/workflows/android.yml, Cargo.toml, Cargo.lock, .doc/*. Kiểm thử: Chưa xác minh (chỉ chạy được trên GitHub); cú pháp YAML chưa chạy thử.

## 2026-12-10 - v1.1.20 (lượt 251)
- Việc đã xử lý: người dùng báo 1.1.18 mở bài ~6s, khựng 3-4s một lần. gdrive.rs: tải trước 5 đoạn song song, đoạn 512 KB, kho "tải sẵn" bài kế (`warm`, `take_warm`, `harvest`); player.rs gọi `warm` khi bài phát quá 8 giây (B38). Hiệu quả thực tế: Chưa xác minh.
- File: src/library/gdrive.rs, src/player.rs, Cargo.toml, Cargo.lock, .doc/*. Ảnh hưởng RAM: thêm tối đa ~10 MB đệm khi phát + 2 bài tải sẵn (~7 MB). Kiểm thử: Rust CHƯA biên dịch. Mạng: tải thêm khoảng 3 MB đầu bài kế dù người dùng có nghe hay không.

## 2026-12-10 - v1.2.0 (lượt 252)
- Việc đã xử lý: (a) Bluetooth: bộ canh luồng âm thanh Android trong engine.rs + `gdrive::busy()`; (b) số liệu Drive hiện trên danh sách Bài hát (Android) vì điện thoại không có Cài đặt; (c) danh sách bài hát hai dòng, bìa sát lề trái (lib_views.rs). Người dùng báo lỗi (a): nối tai nghe Bluetooth thì app không phát (0:00).
- File: src/audio/engine.rs, src/library/gdrive.rs, src/ui/library/lib_views.rs, Cargo.toml, Cargo.lock, .doc/*. Kiểm thử: Rust CHƯA biên dịch; Bluetooth: Chưa xác minh trên máy thật. Ảnh hưởng CPU: bộ canh chỉ so một số mỗi vòng lặp engine (không đáng kể).

## 2026-12-10 - v1.2.1 (lượt 253)
- Việc đã xử lý: (a) NHẠC VỀ MÁY (B40): file mới src/library/offline.rs chép toàn bộ nhạc Drive về bộ nhớ điện thoại chạy nền (đoạn 1 MB, tiếp tục được nếu bị ngắt), đồng bộ mỗi lần quét Drive (`scan.rs spawn_drive` gọi `offline::sync`): bài mới tải thêm, bài xóa / đổi file trên Drive xóa khỏi máy. `gdrive.rs`: `open_media` phát từ file trong máy nếu có, `fast_seek` / `warm` bỏ qua bài đã lưu, thêm `fetch_range`, `idle_secs`, `urls_of`. Tạm nghỉ tải khi đang nghe trực tuyến (8 giây). Dòng trạng thái "Đang lưu nhạc về máy: x/y bài" ở danh sách Bài hát (lib_views.rs). (b) LƯỚI NGHỆ SĨ (artists_grid.rs): màn hẹp (< 560) cố định 3 nghệ sĩ / hàng, ô bố trí vừa khít (làm tròn), chiều cao hàng theo cỡ ảnh; ô tìm + sắp xếp xuống hai dòng cho vừa màn hình (nguyên nhân lệch: hàng đầu quá rộng làm khung tràn phải). PC giữ nguyên.
- Tính khi nào / lưu ở đâu / tính lại: tải khi mở app (sau quét Drive), lưu `<data>/offline/<id>~<dung lượng>~<ngày sửa>.<đuôi>`, tải lại khi Drive đổi dung lượng / ngày sửa. Ảnh hưởng CPU: nền, ưu tiên thấp, giao diện chỉ vẽ lại mỗi 3 giây khi đang tải. Dung lượng máy: ~ bằng thư viện Drive (~9 GB); đầy bộ nhớ thì dừng và báo. Mạng: tải cả thư viện lần đầu (có thể vài giờ), chưa có tùy chọn "chỉ Wi-Fi" (cần JNI, chưa làm).
- File: src/library/offline.rs (mới), gdrive.rs, scan.rs, mod.rs, src/ui/library/lib_views.rs, src/ui/artist/artists_grid.rs, Cargo.toml, Cargo.lock, .doc/*. Kiểm thử: xem báo cáo cargo check lượt này (cuối mục). Chưa thử trên điện thoại.
- Còn lại: người dùng thử APK 1.2.1: mở app, đợi dòng "Đang lưu nhạc về máy" chạy, thử mở bài đã lưu (tức thì, tua mượt, tắt mạng vẫn nghe); xem lưới Nghệ sĩ 3 cột. Nếu Android hệ thống kill app khi tải nền: Chưa xác minh (có thể cần dịch vụ nền).

## 2026-12-10 - v1.2.2 (lượt 254)
- Người dùng báo sau khi thử 1.2.1: (1) dòng "Đang lưu nhạc về máy" không hiện (chỉ thấy "Drive: 8 lượt tải, 4.2 MB, 0.14 MB/giây"); (2) nghệ sĩ không có hình; (3) tắt màn hình thì nhạc dừng.
- Đã xử lý: (1) NGUYÊN NHÂN: mở app bằng danh sách đã lưu thì không quét Drive nên `offline::sync` không chạy. Thêm `offline::sync_tracks` gọi ngay ở app.rs khi nạp danh sách đã lưu. (2) Ảnh nghệ sĩ là dữ liệu dán tay trên PC, điện thoại không có: artist_photo.rs dùng bìa bài đầu tiên của nghệ sĩ làm ảnh thay thế (`set_fallback`, chỉ Android). (3) Mới thêm giữ CPU thức (WAKE_LOCK qua JNI, src/platform/wake.rs) khi đang phát hoặc đang lưu nhạc; app.rs `update` gọi. Chưa có dịch vụ nền / thông báo điều khiển: nếu máy vẫn dừng nhạc khi tắt màn hình thì cần làm tiếp (Chưa xác minh).
- Số liệu 0.14 MB/giây (4.2 MB / 8 lượt) là tốc độ Drive đo được: chậm hơn bitrate nhạc lossless, đây là lý do khựng khi nghe trực tuyến; lưu về máy là cách khắc phục.
- File: src/library/offline.rs, src/app.rs, src/platform/wake.rs (mới), src/platform/mod.rs, src/ui/artist/artist_photo.rs, artists_grid.rs, Cargo.toml (quyền WAKE_LOCK), Cargo.lock. Kiểm thử: Rust CHƯA biên dịch (môi trường chat thiếu thư viện winit).

## 2026-12-10 - v1.2.3 (lượt 255)
- Người dùng: ảnh nghệ sĩ phải lấy từ PC đem sang điện thoại. Đã làm: PC gửi kèm ảnh nghệ sĩ (thu nhỏ 192 px, JPEG) trong danh mục lên Worker (`musiccat.rs` `Cat.p`, `photo_thumb`; chữ ký gửi lại khi ảnh đổi); điện thoại lấy qua `musiccat::artist_pic` (artist_photo.rs), không có thì dùng bìa bài đầu (v1.2.2). Mở app bằng danh sách đã lưu thì nền tải lại danh mục (`refresh`) rồi `bump_photo_ver` để lưới nạp ảnh. Không đổi Worker (danh mục là một chuỗi, dung lượng trần ~20 MB gồm bìa + ảnh).
- Tính khi nào: PC khi thư viện / ảnh đổi (nền); lưu: danh mục Worker + musiccat.json trên điện thoại. Ảnh hưởng RAM/CPU: ~1-2 MB thêm trong danh mục.
- File: src/library/musiccat.rs, artist_store.rs, src/ui/artist/artist_photo.rs, src/app.rs, Cargo.toml/lock. Kiểm thử: Rust CHƯA biên dịch. Cần: PC mở app 1.2.3 (đã liên kết) vài phút để gửi lại danh mục, rồi mở app điện thoại.

## 2026-12-10 - v1.2.3 đính chính (lượt 255)
- GitHub báo lỗi E0015 (gọi hàm không hằng trong static): `static FALLBACK = Mutex::new(HashMap::new())` ở artist_photo.rs. Sửa bằng OnceLock + `fallback()`. Các static khác kiểm lại: `Mutex::new(String::new())` / `Mutex::new(None)` / `Mutex::new(Vec::new())` là hợp lệ.

## 2026-12-10 - v1.2.4 (lượt 256)
- Người dùng: (a) tốc độ tải nhạc trên Android quá chậm (đo 0.14 MB/giây); (b) thiết kế lại trang Đang phát cho điện thoại: tab Lời bài hát / Tiếp theo / Thông tin, bỏ Sửa lời.
- Đã xử lý: (a) offline.rs tải 6 đoạn 2 MB SONG SONG mỗi file (trước: 1 đoạn 1 MB tuần tự), ghi đúng thứ tự, lỗi thì tiếp tục từ chỗ đã ghi. Hiệu quả thực tế: Chưa xác minh (dòng "Đang lưu nhạc về máy" cho thấy tiến độ). (b) now_page.rs, nhánh `phone` (chỉ Android): bìa nhỏ bên trái + tên bài / nghệ sĩ / album bên phải, nhãn kỹ thuật + 3 nút ngay dưới, rồi hàng 3 tab và nội dung chiếm hết phần còn lại; bỏ tab Sửa lời. PC giữ nguyên.
- File: src/ui/now/now_page.rs, src/library/offline.rs, Cargo.toml/lock. Kiểm thử: Rust CHƯA biên dịch. Cần người dùng: xem trang Đang phát trên điện thoại; chụp ảnh nếu còn lệch.

## 2026-12-10 - v1.2.5 (lượt 257)
- Người dùng (ảnh điện thoại): (a) tab Thông tin báo "Không đọc được - No such file or directory"; (b) tab Tiếp theo bị tràn xuống dưới thanh phát; (c) tốc độ tải nhạc vẫn như ảnh (Drive 0.11 MB/giây, lưu về máy 2/314 bài).
- Nguyên nhân (a): bài Drive có đường dẫn `gd://<id>/<tên>` (không phải file thật) nhưng luồng soi phổ mở thẳng đường dẫn đó. (b): nội dung tab Tiếp theo không nằm trong ScrollArea nên vẽ lố khung.
- Đã xử lý: (a) now_page.rs (luồng soi): bài `gd://` thì soi file đã chép về máy (`offline::local`); chưa chép thì hiện "Chưa lưu về máy" + lời giải thích thay cho lỗi hệ thống. (b) now_page.rs: danh sách Tiếp theo nằm trong ScrollArea (id `upnext`), cuộn được, không tràn. (c) offline.rs: tải 10 đoạn song song (trước 6) và dòng trạng thái hiện "tốc độ thật x MB/giây" (tổng mọi luồng, đo theo đồng hồ); gdrive.rs `stats()` ghi rõ "MB/giây mỗi luồng" (số 0.11 cũ là tốc độ MỖI lượt, cộng các lượt song song nên không phải tổng).
- Ảnh hưởng CPU / RAM: không đổi (ScrollArea chỉ dựng phần nhìn thấy, 5 hàng; tải thêm luồng chỉ tốn mạng, mỗi đoạn 2 MB x 10 = ~20 MB RAM tạm khi đang chép). Không có tính toán nặng mới (B3.11).
- File: src/ui/now/now_page.rs, src/library/offline.rs, src/library/gdrive.rs, Cargo.toml/lock. Kiểm thử: Rust CHƯA biên dịch. Hiệu quả tăng tốc: Chưa xác minh (nếu mạng giới hạn mỗi kết nối thì 10 luồng nhanh hơn; nếu Drive chặn thì có thể gặp 403, xem dòng lỗi). Cần người dùng: dựng APK, xem tab Thông tin / Tiếp theo, gửi dòng "tốc độ thật".

## 2026-12-10 - v1.2.6 (lượt 258)
- Người dùng (ảnh bản 1.2.5): tốc độ tải vẫn như ảnh; bìa bài cuối danh sách tràn ra khe giữa khung và Thanh phát; yêu cầu thêm nút Lặp lại, Ngẫu nhiên, Thêm vào danh sách phát, và chọn danh sách phát cho Thanh phát (điện thoại).
- Số đo từ ảnh: "tốc độ thật" 1.17 MB/giây (trước 1.2.5 chỉ ~0.14), lưu về máy 5/314 bài sau vài phút; không đổi mã tải ở lượt này.
- Đã xử lý: (a) lib_views.rs `bot_cut`: vùng cuộn Bài hát / Album / Danh sách thấp hơn khung 12 px trên Android, hết tràn. (b) playbar.rs `compact` (chỉ Android): 3 hàng = bìa + tên + nút `b.padd` (+) và `b.plist` (thư mục); hàng nút Ngẫu nhiên / Trước / Phát / Kế / Lặp lại; thanh tua. Menu nổi phía trên nút: thêm bài vào danh sách (hoặc danh sách mới), hoặc chọn "Tất cả bài hát" / một danh sách để phát (`play_list`). Nút thư mục sáng màu khi đang phát theo danh sách (`player.queue_is_list`). app.rs: thanh phát Android cao 131 (trước 91). PC giữ nguyên.
- Ảnh hưởng CPU / RAM: không đổi (menu chỉ vẽ khi mở).
- File: src/ui/common/playbar.rs, src/ui/library/lib_views.rs, src/app.rs, src/player.rs, Cargo.toml/lock, DAC_TA_TOOLTIP_ICON.md. Kiểm thử: Rust CHƯA biên dịch. Giới hạn: menu đóng bằng chọn mục / bấm lại nút / Esc (Back chưa đăng ký vào esc::hit, B12.2).

## 2026-12-10 - v1.2.7 (lượt 259)
- Người dùng (ảnh 1.2.6): thanh phát điện thoại quá cao và dày; chỉ cần ảnh bìa (bỏ tên bài, nghệ sĩ); thiết kế lại gọn và đẹp.
- Đã xử lý: playbar.rs `compact` (chỉ Android) còn 2 hàng: bìa vuông bên trái, giữa chiều cao (bấm mở Đang phát); bên phải hàng 7 nút chia đều (Ngẫu nhiên, Trước, Phát, Kế, Lặp, +, Danh sách phát) và hàng thanh tua có thời gian hai đầu. Bỏ tên bài / nghệ sĩ. app.rs: chiều cao thanh phát Android 84 (1.2.6: 131; PC 91 giữ nguyên). Menu nổi giữ nguyên.
- Ảnh hưởng CPU / RAM: không đổi. File: src/ui/common/playbar.rs, src/app.rs, Cargo.toml/lock. Kiểm thử: Rust CHƯA biên dịch. Cần người dùng: chụp ảnh thanh phát mới.


## 2026-12-10 - v1.2.8 (lượt 260)
- Android: bảng nhạc trên màn hình khóa (MediaStyle + MediaSession: tên bài, ca sĩ, thanh thời gian; chạm = mở app) và bảng tiến độ "Đang lưu nhạc về máy x/y bài". File mới src/platform/notify.rs (luồng nền 2 giây/lần, chạy cả khi tắt màn hình, gọi wake::set). Quyền POST_NOTIFICATIONS (xin một lần), ACCESS_WIFI_STATE.
- wake.rs: thêm giữ Wi-Fi thức (WifiLock) cùng lúc giữ CPU.
- CHƯA làm: nút Phát / Dừng / Kế trên màn hình khóa và dịch vụ nền (foreground service) - cần phần Java mà cargo-apk không dựng được; Android có thể vẫn dừng app ở nền lâu (Chưa xác minh).
- Thư viện (điện thoại): bỏ Sắp xếp / Thập niên / Chất lượng / Cỡ bìa, chỉ còn nút Năm trên bìa (lib_page.rs sort_row); bỏ nút Thư mục. Khe khung trang - thanh phát 14 (app.rs bm).
- Bìa nét hơn: điện thoại thumbs 400 px (khóa cache mới), bài Drive đã lưu về máy lấy bìa gốc trong file (cover.rs embedded_picture).
- Thanh phát điện thoại: 3 nhóm có gạch mỏng ngăn [Ngẫu nhiên, Lặp] | [Trước, Phát (nền tròn), Kế] | [+, Danh sách] (playbar.rs compact).
- Đang phát > Tiếp theo (điện thoại): hàng cao 56, chữ 15 / 12.5.
- Ảnh hưởng CPU / RAM: luồng thông báo thức 2 giây/lần (rất nhẹ); bìa 400 px tốn ~640 KB/ảnh trong LRU (gấp 4). Tính khi nào / lưu ở đâu: bìa thu nhỏ tính 1 lần, lưu data/thumbs (khóa mới có cỡ 400 + đã lưu về máy hay chưa).
- Kiểm thử: CHƯA biên dịch (không có cargo); chưa thử trên điện thoại.

## 2026-12-10 - v1.2.9 (lượt 261)
- Màn hình khóa (người dùng: bảng thô, gửi ảnh mẫu iPhone để tham khảo): notify.rs thêm bìa bài (ALBUM_ART + largeIcon, 320 px, dựng lại chỉ khi đổi bài); bảng lưu nhạc ghi "Lưu nhạc về máy · x%", "d/t bài · a/b GB", thanh theo dung lượng, cập nhật mỗi ~20 MB.
- Drive tải lỗi ("error sending request"): offline.rs đoạn lỗi tải lại riêng 5 lần; mỗi bài thử 8 lần chờ tăng dần (10 giây -> 2 phút); hết danh sách thử lại bài lỗi thêm 2 vòng.
- Vẫn CHƯA có nút điều khiển trên màn hình khóa (cần phần Java, xem HANDOFF).
- Ảnh hưởng CPU / RAM: 1 ảnh bìa 320 px (~400 KB) khi đổi bài, luồng nền.
- Kiểm thử: CHƯA biên dịch.

## 2026-12-10 - v1.2.10 (lượt 262)
- Màn hình khóa có nút Trước / Phát-Dừng / Kế và tua (người dùng: bảng v1.2.9 không giống ảnh mẫu, thiếu nút). Thêm lớp Java java/com/justk/rs/MediaCb.java (MediaSession.Callback ghi lệnh vào trường tĩnh); android.yml dịch bằng javac + d8, gắn classes.dex vào APK, zipalign, ký lại bằng debug.keystore; Cargo.toml has_code = true. notify.rs: setCallback + setActions, đọc lệnh 4 lần / giây, gửi MediaAction vào app (media.rs set_ctl); khi đang phát đánh thức app mỗi 2 giây để tắt màn hình vẫn sang bài kế và bảng cập nhật bài mới (app.rs background gọi set_now).
- Drive: mở app trên điện thoại là quét lại Drive (bài bỏ thùng rác biến mất, không tải lại); bỏ sync_tracks từ danh sách cũ trên Android. Lưu về máy 6 luồng (10 luồng hay lỗi error sending request).
- Ảnh hưởng CPU: luồng thông báo thức 4 lần / giây (1 lệnh JNI đọc trường tĩnh), rất nhẹ; mở app thêm 1 lần liệt kê Drive.
- Kiểm thử: CHƯA biên dịch; bước gắn Java trong android.yml chưa chạy thử (nếu lỗi: xem log bước "Gan lop Java MediaCb").

## 2026-12-10 - v1.2.11 (lượt 263) - chỉ Android
- Đang phát: bỏ 3 nút Thích / Thêm danh sách / Thư mục, hàng tab xích lên, gạch mỏng ngăn thông số và hàng tab (now_page.rs).
- Khung trang không tràn đè thanh phát (app.rs: giới hạn cỡ + cắt vẽ khung trang).
- Lưới Nghệ sĩ: bỏ số nghệ sĩ, ô sắp xếp, ô tìm (artists_grid.rs).
- QUY_TAC B41: yêu cầu giao diện mặc định là Android.
- Ảnh hưởng CPU / RAM: không đổi. Kiểm thử: CHƯA biên dịch.

## 2026-12-10 - v1.2.12 (lượt 264) - chỉ Android
- Người dùng: (1) thiết kế lại Đang phát theo ảnh mẫu, giữ màu app, bấm Lời thì lời thay ảnh bìa; (2) thanh phát dính sát khung trang ở trang Album; (3) bỏ khung xám bo góc của các trang cho nội dung hòa vào nền.
- Đã làm: (1) file mới src/ui/now/phone_now.rs; now_page.rs gọi nó khi Android (PC giữ nguyên). Trang Đang phát điện thoại ẩn thanh phát (nút nằm trong trang). Chưa có nút mũi tên xuống / 3 chấm như ảnh mẫu (không có chức năng tương ứng, A5). (2)+(3) app.rs: Android khung trang trong suốt, không bo góc; thanh phát cách nội dung 8 px phía trên.
- Ảnh hưởng CPU / RAM: không đổi (chỉ vẽ lại, bìa hé dùng thumbnail có sẵn). Kiểm thử: CHƯA biên dịch (không có cargo trong phiên).

## 2026-12-10 - v1.2.13 (lượt 265) - chỉ Android (gộp chung bản 1.2.12 chưa cài)
- Người dùng: khe giữa nội dung trang và thanh phát quá to. Đã làm: app.rs khe dưới khung trang 14 -> 3 px, lề trên thanh phát 8 -> 3 px (tổng ~6 px).
- Ảnh hưởng CPU / RAM: không đổi. Kiểm thử: CHƯA biên dịch.

## 2026-12-10 - v1.2.14 (lượt 266) - chỉ Android (gộp 1.2.12 + 1.2.13 chưa cài)
- Người dùng: tải nhạc về máy chậm / kém ổn hơn tải trực tiếp từ Drive; tua giật; muốn vuốt bìa đổi bài.
- Đã làm: gdrive.rs `stream_to` (một kết nối liền mạch, thời gian chờ theo dung lượng), `playing_id`; offline.rs tải liền mạch + ưu tiên bài đang nghe; phone_now.rs vuốt bìa; app.rs không đổi trang khi vuốt trên bìa.
- Ảnh hưởng CPU / RAM: ít hơn (1 luồng tải thay 6, bộ đệm 256 KB + 1 MB). Kiểm thử: CHƯA biên dịch. Tốc độ thật chưa đo (B36: đối chiếu dòng số liệu Drive).

## 2026-12-10 - v1.2.15 (lượt 267) - chỉ Android (gộp 1.2.12-1.2.14 chưa cài)
- Người dùng: vuốt bìa phải như xoay địa cầu; bìa mờ; lời nằm trong khung xám; sửa tag có cập nhật không; trang Nghệ sĩ không có thông tin từ PC và bố cục chưa hợp điện thoại.
- Đã làm: B43. Kiểm tra sửa tag: mở app / đè giữ làm mới = quét lại Drive + tải danh mục mới (scan.rs, musiccat::refresh): tag đổi được nếu PC đã gửi danh mục mới; bìa nhỏ trước đây KHÔNG làm lại (khóa chỉ theo đường dẫn) -> đã sửa (thumbs.rs).
- Ảnh hưởng CPU / RAM: bìa 768 px ~2,4 MB RAM (một ảnh). Kiểm thử: CHƯA biên dịch.

## 2026-12-10 - v1.2.16 (lượt 268) - chỉ Android (gộp 1.2.12-1.2.15 chưa cài)
- Người dùng: ẩn app / tắt màn hình thì Drive ngừng tải, phải kết nối lại. Đã làm: B44 (KeepAlive.java, wake.rs gọi start / stop, android.yml vá manifest).
- Ảnh hưởng CPU / RAM: không đáng kể. Kiểm thử: CHƯA biên dịch, CHƯA chạy GitHub Actions (bước vá manifest có thể lỗi đường dẫn: xem log bước "Gan lop Java").

## 2026-12-10 · v1.2.17 (lượt 269)
- Lỗi người dùng báo (Android): tắt nhạc còn phát thêm vài giây, tua vài giây sau mới nhảy (cả màn hình khóa lẫn trong app).
- Nghi nguyên nhân (Chưa xác minh trên máy): rodio mở luồng với bộ đệm mặc định, "Dừng" chỉ ngừng đưa tiếng mới, phần đã đệm vẫn phát hết.
- Sửa: audio/android_out.rs (mới) tự mở cpal, bộ đệm ~0,2 giây, Dừng = dừng cả luồng; audio/engine.rs dùng nó trên Android. PC không đổi.
- Còn lại: bài Drive chưa lưu về máy vẫn trễ khi tua do chờ mạng; nạp sẵn bài kế qua mạng (10 giây cuối) có thể làm lệnh chờ.
- Ảnh hưởng CPU / RAM: bộ đệm nhỏ nên thức dậy dày hơn chút; chưa đo. Chưa biên dịch.

## 2026-12-10 · v1.2.18 (lượt 270)
- Lỗi: Android mở lại app thì trắng tinh.
- Nghi nguyên nhân (Chưa xác minh trên máy): tiến trình còn sống (dịch vụ nền B44), android_main chạy lần hai, winit không tạo lại được vòng lặp.
- Sửa: platform/runner.rs: lần hai thì thoát tiến trình. Gồm cả bản 1.2.17. Ảnh hưởng CPU / RAM: không. Chưa biên dịch.

## 2026-12-10 · v1.2.19 (lượt 271)
- Lỗi: Android đóng app (nhạc đang chạy) rồi mở lại: màn trắng, không phản hồi. Bản 1.2.18 không chữa được.
- Nguyên nhân (đọc mã winit 0.30.13): MainEvent::Destroy bị bỏ qua, android_main không thoát, luồng giao diện Java chờ mãi nên đoạn kiểm tra chạy lần hai của 1.2.18 không bao giờ tới.
- Sửa: KeepAlive.watch (onActivityPreDestroyed, Android 10+) tắt hẳn tiến trình khi app bị đóng; wake.rs `watch_close`, runner.rs gọi lúc khởi động; Cargo.toml thêm config_changes để đổi giao diện máy không làm tắt app.
- File: java/com/justk/rs/KeepAlive.java, platform/wake.rs, platform/runner.rs, Cargo.toml, Cargo.lock.
- Hệ quả: đóng app thì nhạc dừng. Ảnh hưởng CPU / RAM: không. Kiểm thử: CHƯA biên dịch, CHƯA thử máy.

## 2026-12-11 · v1.2.20 (lượt 272)
- Điện thoại: thanh tua kéo núm không tua (nhấc tay không còn tọa độ nên tua về chỗ cũ). Sửa: nhớ vị trí khi kéo, nhấc tay tua theo vị trí đó; vùng chạm cao hơn (ui/now/phone_now.rs).
- Điện thoại: nút Trung tâm âm thanh (góc phải dưới trang Đang phát) mở bảng gọn ReplayGain (Track / Album / Auto), Crossfade (giây), Crossfeed, Gapless (ui/audio/audio_center.rs `phone`, app.rs `take_audio_req`). Engine Android có chạy các hiệu ứng này không: Chưa xác minh.
- PC: bỏ cửa sổ cmd đen (main.rs `windows_subsystem`); dòng báo panic rodio "Seek errors should not occur during initialization" không in nữa (engine.rs vốn đã bắt lại và chuyển sang symsrc nên nhạc vẫn phát).
- Bìa hàng loạt: thêm iTunes US (trước chỉ iTunes VN + Deezer; Thể loại vốn đã dùng iTunes + Deezer) (library/bulk.rs). Tìm lời: thêm nguồn Lời Việt loiviet.com (library/loiviet.rs mới, chỉ lời thường, cách đọc trang Chưa xác minh).
- Khung website (xác minh Cloudflare): trang tải xong mà không còn là trang xác minh thì tự đóng ở mọi trang; đóng khung thì Khám phá / Theo dõi xóa dòng lỗi cũ và tải lại (platform/webfetch.rs `closed_gen`, ui/comic/explore.rs, follow.rs). Khung mở để Đăng nhập thì không tự đóng.
- Ảnh hưởng CPU / RAM: không đáng kể (một lần chạy JS kiểm tra khi trang tải xong). Kiểm thử: CHƯA biên dịch (không có cargo), CHƯA thử máy.

## 2026-12-11 · v1.3.0 (lượt 273)
- Xác thực Hi-Res (chép Mornye 5.5.1): src/audio/hires.rs + src/audio/hires/ (đọc FLAC bằng claxon, WAV; kiểm MD5, bit thật, cắt tần, khung MP3 / AAC / Vorbis; 7 mức kết luận). Sửa: đường dẫn module, một chỗ `if let ... && let` sang if lồng (edition 2021), bỏ mod tests / reference.
- Giao diện: ui/now/hires_view.rs thẻ "Xác thực Hi-Res" đầu tab Thông tin (trang Đang phát), nút Kiểm tra / Kiểm tra lại; bài Drive chưa có trên máy thì báo không kiểm được.
- Tính khi nào / lưu ở đâu / khi nào tính lại / CPU: chỉ khi bấm Kiểm tra; đọc cả file ở luồng nền mức thấp; lưu data/hirescache.json (khóa đường dẫn + cỡ + ngày sửa); file đổi thì tính lại; CPU cao trong vài giây lúc kiểm, đứng yên 0.
- Thư viện mới: claxon, md-5 (Cargo.toml). Mã dùng `is_multiple_of` (cần Rust >= 1.87): Chưa xác minh bản Rust máy người dùng.
- Kiểm thử: CHƯA biên dịch, CHƯA thử. Còn lại: nút kiểm hàng loạt ở Thư viện; ReplayGain EBU R128; AAudio Exclusive.

## v1.3.1 (2026-12-11, lượt 274)
- Sửa lỗi biên dịch PC + APK: 2 chỗ "let chains" trong audio/hires/inspect.rs.
- Gỡ phân tích âm thanh / đánh giá cũ, chỉ giữ bộ Mornye (audio/hires). Xóa: audio/analyze.rs, ui/now/spec_view.rs, library/speccache.rs, techcache.rs, techscan.rs; bỏ ô Cutoff / DR / RG ở Đang phát và dòng "Quét thông số". Phát nhạc theo ReplayGain (dsp.rs) giữ nguyên.
- Phổ đồ của Mornye CHƯA chuyển sang (tạm không có phổ đồ).
- Tính khi nào / lưu ở đâu: bấm Kiểm tra; hirescache.json; tính lại khi file đổi. Ảnh hưởng CPU / RAM: bớt quét nền (chưa đo).
- Kiểm thử: CHƯA biên dịch.

## 2026-12-11 - v1.3.2 (lượt 275): tab Thông tin tự kiểm tra Hi-Res, thẻ Tệp nguồn, phổ trung bình, soi nền cả thư viện (ui/now/hires_view.rs, library/hirescache.rs v2); điện thoại có nút Thông tin (ui/now/phone_now.rs)
- File: thêm app.rs (gọi soi nền).
- Tính khi nào: mở tab / sau khi danh sách đổi (tạm dừng khi đang phát); lưu hirescache.json; tính lại khi file đổi. Ảnh hưởng CPU / RAM: chưa đo.
- Kiểm thử: chưa biên dịch.
- Còn lại: phổ đồ, độ lớn âm lượng (LUFS, đỉnh, DR) của Mornye.

## 2026-12-11 - v1.3.3 (lượt 276): thêm phổ đồ màu, LUFS, đỉnh, RMS, dải động, vỡ tiếng từng kênh (audio/loud.rs, ui/now/loud_view.rs; hirescache v3, phổ đồ ở thư mục gram/)
- Tính khi nào: cùng lượt soi Hi-Res; lưu hirescache.json + gram/*.bin; tính lại khi file đổi. CPU / RAM: chưa đo.
- Kiểm thử: chưa biên dịch.

## 2026-12-11 - v1.3.4 (lượt 277): LUFS + đỉnh thực bằng ebur128; dải động / chạm đỉnh theo công thức Mornye; nút Sao chép báo cáo; hirescache v4
- File: audio/loud.rs, ui/now/loud_view.rs, library/hirescache.rs, Cargo.toml.
- Kiểm thử: chưa biên dịch. CPU / RAM: chưa đo.
- Còn lại: so sánh 2 file.

## 2026-12-11 - v1.3.5 (lượt 278): dựng lại tab Thông tin theo mẫu Mornye (ui/now/loud_view.rs: nhóm thẻ, phổ đồ có trục và thang màu, phổ trung bình tô màu, MD5; hirescache v5)
- Người dùng đã build được v1.3.4. Bản này chưa biên dịch. CPU / RAM: chưa đo.
- Còn lại: nhóm Đang xử lý, Đầu ra, ReplayGain; so sánh 2 file.

## 2026-12-11 - v1.3.6 (lượt 279): tab Thông tin thêm Độ lớn (tag ReplayGain), Đang xử lý và đầu ra, So sánh hai file (PC; audio/nulltest.rs, platform/filedlg.rs pick_audio)
- Tính khi nào: so sánh chỉ khi bấm, không lưu. Chưa biên dịch. CPU / RAM: chưa đo.

## 2026-12-11 - v1.3.7 (lượt 280): tab Thông tin: Xác thực Hi-Res lên đầu; ô cỡ chữ + độ đậm riêng (Tùy chỉnh giao diện > Đang phát > Tab Thông tin, mã f.fsninfo); tự phân tích sẵn bài đang phát (hires_view::prefetch) để mở tab là có kết quả.
- Yêu cầu người dùng (đợt 1/2): tăng cỡ chữ tab thông tin trong Tùy chỉnh giao diện; lưu kết quả từng bài để lần sau khỏi chờ; đem xác nhận Hi-Res lên đầu. Đợt 2: làm lại khung / mẫu phổ đồ theo app cũ.
- Vì sao chờ: kết quả đã lưu ra đĩa (hirescache) nhưng chỉ bắt đầu tính khi MỞ tab, và quét nền tạm dừng lúc đang phát. Nay bài đang phát được tính sẵn ngầm sau 3 giây (thread ưu tiên thấp, bài đã nhớ thì bỏ qua; mở tab giữa chừng thì chờ kết quả, không tính lại).
- File: ui/now/hires_view.rs, ui/now/loud_view.rs (mọi cỡ chữ nhân theo `fz`, thẻ Xác thực Hi-Res đứng đầu), ui/now/now_page.rs, ui/now/free_layout.rs, app.rs, Cargo.toml, Cargo.lock.
- Kiểm thử: CHƯA biên dịch (môi trường giao không có Rust); đã soát cú pháp bằng tay, cặp ngoặc cân bằng. CPU / RAM: chưa đo; thêm 1 lần phân tích mỗi bài (giống mở tab), không vòng lặp mới.
- Còn lại: đợt 2 (phổ đồ).

## 2026-12-11 - v1.3.8 (lượt 281): tab Thông tin: sửa file m4a (ALAC) không hiện thông tin; thêm khung xác nhận Hi-Res cạnh "Thông tin âm thanh"; làm lại khung / màu phổ đồ theo app cũ
- Yêu cầu người dùng: "file m4a (alac) ko hiện ra các thông tin, cần thêm 1 khung xác nhận chất lượng hires kế bên chữ thông tin âm thanh (cao cỡ 2 dòng)"; "chia việc ra mà làm" (B47).
- Nguyên nhân m4a: bộ kiểm tra Hi-Res chỉ nhận FLAC / WAV nên m4a báo lỗi, không có bit / codec / kết luận. Nay file khác FLAC / WAV đọc thông số khai báo bằng symphonia (hires_view::basic: codec, tần số, bit; ALAC lấy bit từ cookie nếu thiếu) và ước tính cutoff từ phổ đồ (hires_view::est_cut). Thẻ Hi-Res dạng thông số (loud_view::basic_card): không kết luận MD5 / bit thật / dấu vết nén.
- Khung Hi-Res (loud_view::badge): cạnh tiêu đề, 2 dòng (kết luận + "Xác thực chất lượng Hi-Res"), xanh khi ổn, cam khi cảnh báo; có tooltip.
- Phổ đồ (loud_view::gram + heat): nền tối, khung mảnh, thang 0 Hz đến ~1,25 x Nyquist, vạch Nyquist cam, Cutoff xanh lá nét đứt, mốc 16k / 20k nét chấm, thang màu bên phải (0 đến -120 dB), dòng "codec/tần số/bit/kênh |Cutoff |LOSSLESS", rê chuột xem thời gian / tần số / dB.
- File: ui/now/loud_view.rs, ui/now/hires_view.rs, library/hirescache.rs (VER 6: kết quả cũ tự tính lại một lần), Cargo.toml, Cargo.lock, tài liệu .doc.
- Tính khi nào / lưu ở đâu / khi nào tính lại / ảnh hưởng CPU: giống v1.3.7 (một lần mỗi bài, hirescache + gram/, tính lại khi đổi file hoặc VER); thêm đọc thông số bằng symphonia (vài ms) và ước tính cutoff trên 240 x 96 byte (không đáng kể). Ảnh hưởng CPU / RAM: texture phổ đồ như cũ, thêm 23 KB giữ dữ liệu cho tooltip; chưa đo bằng Task Manager.
- Kiểm thử: CHƯA biên dịch (môi trường giao không có Rust); đã soát cú pháp bằng tay, cặp ngoặc cân bằng. Phổ đồ chưa so ảnh thật.
- Còn lại: bước 2 của B47 (ba tab con + Phóng to + Phân tích lại); trang điện thoại (phone_now.rs) chưa chỉnh phổ đồ.

## 2026-12-11 - v1.3.9 (lượt 282): tab Thông tin: ba tab con + Phóng to + Phân tích lại (B47 bước 2)
- Yêu cầu người dùng: "phổ đồ là đem vào tab con phổ đồ, ấn vào thì mới hiện ra, tiếp tục".
- File: ui/now/loud_tabs.rs (mới), audio/specx.rs (mới), ui/now/loud_view.rs, ui/now/mod.rs, audio/mod.rs, Cargo.toml, Cargo.lock, tài liệu .doc.
- Kết quả: mặc định ẩn; bấm tab con mới hiện, bấm lại để ẩn. Nhãn phổ đồ ghi FFT 1024 (đúng số đang dùng, app cũ ghi 2048).
- Tính khi nào / lưu ở đâu / tính lại / CPU: đường cong và bit chỉ đo khi mở hai tab đó (đọc cả file một lần, luồng nền ưu tiên thấp), giữ RAM cho một bài, đổi bài hoặc bấm Phân tích lại thì đo lại. Đứng yên không thêm tải. Chưa đo CPU / RAM.
- Kiểm thử: hai file mới đã biên dịch được trong crate thử (Linux, egui 0.33, phần còn lại giả lập); specx chạy thử với ALAC 16 bit và FLAC 24 bit tạo bằng ffmpeg. CHƯA biên dịch cả app (winit không hỗ trợ môi trường này), chưa xem giao diện.
- Còn lại: người dùng thử trên Windows; chỉnh riêng cho điện thoại nếu cần.

## 2026-12-11 - v1.3.10 (lượt 283): thu gọn khung Hi-Res; hết quét nền cả thư viện
- Người dùng: khung xác nhận dài dư bên phải; CPU 31% khi đang dừng nhạc.
- Nguyên nhân (đọc từ code): từ v1.3.2 app phân tích Hi-Res cả thư viện mỗi khi không phát nhạc. Đã bỏ.
- Khung Hi-Res đặt sát tiêu đề, rộng vừa chữ.
- File: app.rs, ui/now/hires_view.rs, ui/now/loud_view.rs, Cargo.toml, Cargo.lock, tài liệu.
- Kiểm thử: CHƯA biên dịch; CPU sau sửa chưa đo.
- Yêu cầu REPO (tiện ích tải nhạc từ Mornye): không làm phần tải nhạc.

## 2026-12-11 - v1.3.11 (lượt 284): quét chất lượng một lần, lưu lại, chuyển sang điện thoại
- Người dùng cho phép quét cả thư viện một lần, yêu cầu lưu và đem sang điện thoại.
- File: app.rs, ui/now/hires_view.rs, ui/now/loud_view.rs, ui/settings/settings_win.rs, library/musiccat.rs, Cargo.toml, Cargo.lock.
- Tính một lần mỗi bài, lưu hirescache.json; tính lại khi file đổi hoặc đổi VER. CPU chỉ cao trong lần quét đầu (nghỉ 0,5 s giữa bài, dừng khi phát).
- Kiểm thử: cargo check cả app trên Linux (bật tạm x11) đạt; chưa build Windows / Android, chưa chạy thử đồng bộ.
- Yêu cầu chép REPO tải nhạc: không làm.

## 2026-12-11 - v1.3.12 (lượt 285): bộ máy Kho tiện ích (Extension Repository)
- Yêu cầu: nền tảng quản lý tiện ích độc lập: nhiều kho do người dùng tự thêm, đọc registry, danh sách + biểu tượng + chi tiết, cài / gỡ / kiểm tra phiên bản / cập nhật, kiểm tra SHA256, lưu trạng thái ổn định, xử lý lỗi + kiểm tra toàn vẹn gói. Không làm tiện ích cụ thể, không hardcode kho. Tài liệu Mornye (REPO) chỉ để tham khảo cách tổ chức; không chép mã, định dạng kho tự định nghĩa theo mô tả ở src/extensions/model.rs.
- File mới: src/extensions/{mod, ver, model, net, store, hub}.rs, src/ui/settings/ext_view.rs. Sửa: core/paths.rs (ext_dir), lib.rs, ui/settings/{mod, settings_win}.rs (nhóm TIỆN ÍCH, mục Kho tiện ích, xả texture khi đóng), Cargo.toml + Cargo.lock (sha2, 1.3.12), tài liệu.
- Kết quả: có đủ chức năng ở trên; chưa chạy mã tiện ích (giai đoạn sau). Gói chỉ được lưu nguyên vẹn sau khi SHA256 khớp.
- Tính khi nào / lưu ở đâu / tính lại khi nào / CPU: registry tải khi bấm Thêm / Làm mới, lưu extensions/registry/; biểu tượng tải khi hiện trong danh sách, lưu extensions/icons/ (xóa khi Làm mới tất cả); SHA256 tính lúc tải và khi bấm Kiểm tra. Đứng yên ~0% (không vòng lặp, không kiểm tra định kỳ); chỉ vẽ lại khi xong việc hoặc khi đang tải (300 ms).
- Ảnh hưởng CPU / RAM: chỉ khi mở Cài đặt > Kho tiện ích; danh sách ảo hóa; texture <= 200 (64 px) và xả khi đóng Cài đặt.
- Kiểm thử: CHƯA biên dịch (người dùng yêu cầu gửi update trước). Cần build.bat và báo lỗi nếu có.
- Còn lại / việc kế: giải nén + nạp gói theo loại tiện ích; thử với một kho thật do người dùng cung cấp.
