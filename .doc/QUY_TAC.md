# QUY TẮC LÀM VIỆC VỚI JUST.K RS

File này gồm hai phần: PHẦN A là quy tắc chung (chép đầy đủ nguyên văn từ `QUY_TAC_THIET_KE_CODE.md` / `RULE.md` của JUST.K bản web, không lược bỏ); PHẦN B là quy tắc riêng của dự án dựng lại bằng Rust. Quy tắc riêng chỉ bổ sung, không vô hiệu hóa quy tắc chung.

# PHẦN A. QUY TẮC CHUNG (từ RULE.md)

## A1. Tiếp nhận và kiểm tra dự án
- Đọc `RULE.md` này trước khi bắt đầu.
- Tự kiểm tra cấu trúc thư mục, công nghệ, điểm khởi chạy, tình trạng code và tài liệu hiện có.
- Tôn trọng kiến trúc, công nghệ, quy ước code và trải nghiệm hiện tại.
- Chủ động tiếp quản công việc; không yêu cầu người dùng tự kiểm kê hoặc chỉ định file cần đọc/sửa.
- Không kết luận về chức năng, kiến trúc hoặc tiến độ nếu chưa có căn cứ từ code hay tài liệu đã kiểm chứng.

## A2. Thiết lập bộ tài liệu MD cho dự án
Mỗi dự án cần có bộ tài liệu tối thiểu:
- `QUY_TAC.md`: Quy tắc phát triển riêng của dự án.
- `CAU_TRUC_HE_THONG.md`: Kiến trúc, cấu trúc thư mục và quan hệ giữa các thành phần.
- `BAN_DO_APP.md`: Bản đồ chức năng, khu vực code và vị trí các file liên quan.
- `TIEN_DO_FIX.md`: Tiến độ thực tế, việc đã hoàn thành, lỗi còn tồn tại và việc cần làm tiếp.
- `HANDOFF.md`: Tờ bàn giao ngắn cho phiên làm việc kế tiếp (đúng A7); ghi đè cuối mỗi lượt. (2.7.3: thay `HUONG_DAN_SU_DUNG.md`, đã bỏ theo yêu cầu người dùng.)

Nếu dự án đã có tài liệu tương đương thì kế thừa, chuẩn hóa và cập nhật; không tạo file trùng lặp chỉ vì tên khác.

### A2.1. Tạo tài liệu lần đầu
1. Khảo sát cấu trúc và code để hiểu dự án trước khi viết tài liệu.
2. Xác định tài liệu nào đã có, tài liệu nào còn thiếu.
3. Tạo tài liệu còn thiếu ở vị trí phù hợp. Nếu dự án có `docs/` thì ưu tiên đặt trong đó; nếu đã có quy ước vị trí khác thì làm theo quy ước hiện tại.
4. Viết dựa trên thông tin đã xác minh; không bịa chức năng, đường dẫn, kiến trúc, lệnh chạy, kết quả kiểm thử hoặc tiến độ.
5. Thông tin chưa xác minh phải ghi rõ `Chưa xác minh` hoặc `Cần kiểm tra`, không trình bày suy đoán như sự thật.
6. Kiểm tra chéo các tài liệu để bảo đảm không mâu thuẫn và khớp với code hiện tại.

### A2.2. Yêu cầu bắt buộc đối với `QUY_TAC.md`
- `QUY_TAC.md` phải chứa đầy đủ toàn bộ quy tắc chung trong `RULE.md` này, sau đó mới bổ sung quy tắc riêng của dự án.
- Không được chỉ ghi “Tuân theo RULE.md” hoặc chỉ dẫn chiếu sang file khác.
- Không được tóm tắt, lược bỏ, làm yếu đi hoặc thay đổi ý nghĩa quy tắc chung khi sao chép vào `QUY_TAC.md`.
- Quy tắc riêng chỉ được bổ sung hoặc làm rõ cách áp dụng cho dự án; không được vô hiệu hóa quy tắc chung.
- Nếu có vẻ xung đột, giữ nguyên quy tắc chung và nêu rõ điểm cần người dùng quyết định; không tự ý xóa hoặc sửa quy tắc chung.
- Khi quy tắc chung thay đổi, đồng bộ phần tương ứng trong `QUY_TAC.md`.

## A3. Workflow tiết kiệm token
Khi bắt đầu hoặc tiếp tục công việc:
1. Đọc `HANDOFF.md` (nếu có), rồi `RULE.md` và `QUY_TAC.md`.
2. Tra `BAN_DO_APP.md` để xác định khu vực liên quan.
3. Chỉ đọc phần liên quan trong `CAU_TRUC_HE_THONG.md`, và `TIEN_DO_FIX.md`.
4. Chỉ mở code cần thiết; lần theo phụ thuộc khi có căn cứ.
5. Phân tích, lập kế hoạch ngắn gọn, sửa code và kiểm thử.
6. Cập nhật tài liệu bị ảnh hưởng và sinh lại `BAN_DO_APP.md` sau lượt sửa code.

Không đọc toàn bộ mã nguồn, thư mục hoặc tất cả file MD một cách máy móc. Không đọc lại nội dung đã nắm rõ nếu không có thay đổi. Tìm theo chức năng, tên file, tiêu đề hoặc từ khóa; chỉ mở phần cần thiết. Tài liệu dùng để định hướng, không thay thế việc kiểm tra code thực tế. Nếu bản đồ ứng dụng thiếu hoặc sai, kiểm tra khu vực liên quan rồi cập nhật.

## A4. Quy tắc sửa code
- Ưu tiên sửa tối thiểu (Minimal Diff).
- Không viết lại toàn bộ file khi chỉ cần sửa một phần.
- Không tự ý sửa chức năng ngoài phạm vi; giữ nguyên chức năng đang hoạt động tốt.
- Không tự ý thay đổi kiến trúc hoặc thêm tính năng không được yêu cầu.
- Nếu phát hiện phụ thuộc cần sửa để yêu cầu hoạt động đúng, chủ động xử lý trong phạm vi cần thiết.
- Kiểm tra ảnh hưởng tới khu vực liên quan trước và sau khi sửa.
- Không tạo file sao lưu (`*.bak`, thư mục `_backup_update/`, bản chép `*_old`...) trong thư mục app. Thay đổi có rủi ro thì sửa tối thiểu, thử trên bản sao nằm ngoài thư mục app và nêu rõ cách hoàn tác trong báo cáo.
- Không xóa dữ liệu hoặc file quan trọng nếu chưa có căn cứ và phương án khôi phục an toàn.

## A5. Quy tắc giao diện và chức năng
- Bảo đảm giao diện và hành vi nhất quán giữa các khu vực.
- Chức năng hoặc hiệu ứng có thể tùy chỉnh phải có thiết lập tương ứng.
- Thiết lập hiệu ứng được tổ chức theo khu vực hoặc tính năng sở hữu hiệu ứng đó; không gom thiết lập không liên quan vào một nơi.
- Không tạo tùy chọn, công tắc hoặc hiệu ứng không có chức năng thực tế.
- Không tự ý thêm hiệu ứng, thư viện, biểu tượng hoặc tính năng ngoài yêu cầu.
- Không để thay đổi một khu vực ảnh hưởng ngoài ý muốn đến khu vực khác.

### A5.1. Quy tắc Tooltip trên toàn bộ ứng dụng

1. Tooltip là quy chuẩn giao diện áp dụng trên toàn bộ ứng dụng, không giới hạn ở một trang, module hoặc khu vực cụ thể.
2. Các nút, biểu tượng có thể tương tác, công cụ, hành động và thành phần điều khiển có chức năng chưa rõ ràng phải có tooltip giải thích ngắn gọn, đúng chức năng thực tế.
3. Tooltip phải dùng cách diễn đạt nhất quán, dễ hiểu, ưu tiên mô tả hành động hoặc kết quả khi người dùng kích hoạt; không dùng nội dung chung chung hoặc gây hiểu nhầm.
4. Tooltip phải hoạt động nhất quán khi rê chuột và hỗ trợ hiển thị khi điều hướng bằng bàn phím nếu nền tảng giao diện cho phép.
5. Không để tooltip bị cắt, nằm ngoài vùng hiển thị hoặc che khuất nội dung quan trọng; cần xử lý vị trí và độ trễ hiển thị thống nhất.
6. Không tạo tooltip thừa cho nội dung đã tự giải thích rõ ràng hoặc khiến giao diện rối mắt. Không dùng tooltip thay thế nhãn hoặc hướng dẫn bắt buộc đối với thao tác quan trọng.
7. Khi thêm hoặc sửa thành phần tương tác ở bất kỳ khu vực nào, phải kiểm tra và bổ sung tooltip tương ứng trong cùng lượt thực hiện.
8. Khi rà soát hoặc nâng cấp giao diện, phải kiểm tra phạm vi toàn ứng dụng để phát hiện thành phần tương tác còn thiếu tooltip; không chỉ kiểm tra trang đang sửa.

## A6. Quy tắc cập nhật tài liệu
Mỗi lượt sửa code phải rà soát và cập nhật tài liệu trong cùng lượt:
- `QUY_TAC.md`: Khi quy tắc phát triển thay đổi.
- `CAU_TRUC_HE_THONG.md`: Khi kiến trúc, cấu trúc thư mục hoặc quan hệ thành phần thay đổi.
- `TIEN_DO_FIX.md`: Sau mỗi lượt thay đổi; ghi việc đã làm, kết quả kiểm thử và việc còn lại.
- `HANDOFF.md`: Ghi đè toàn bộ ở cuối mỗi lượt giao (đúng A7).
- `BAN_DO_APP.md`: Sinh lại sau mỗi lượt sửa code để phản ánh đúng chức năng và vị trí file hiện tại.

Chỉ cập nhật tài liệu liên quan, không sửa lan man. Nội dung phải khớp code; không ghi việc chưa làm thành đã hoàn thành. Không xóa lịch sử tiến độ hữu ích. Nếu tài liệu cũ sai, sửa dựa trên kiểm tra thực tế.

### A6.1. Quy tắc duy trì lịch sử trong `TIEN_DO_FIX.md`

`TIEN_DO_FIX.md` là nhật ký lịch sử xử lý lâu dài của dự án, không chỉ là bản tổng kết trạng thái hiện tại.

1. Mỗi lần sửa code, hoàn thành tính năng, sửa lỗi, tối ưu hoặc thay đổi kiến trúc phải bổ sung một mục mới vào cuối nhật ký.
2. Không xóa, ghi đè, rút gọn hoặc thay thế các mục lịch sử trước đó chỉ để cập nhật trạng thái mới.
3. Mỗi mục cập nhật cần ghi rõ:
   - Ngày cập nhật.
   - Công việc hoặc vấn đề đã xử lý.
   - File hoặc module bị ảnh hưởng.
   - Kết quả thực hiện.
   - Vấn đề còn tồn tại hoặc việc cần làm tiếp (nếu có).
4. Nếu một nội dung lịch sử cũ không còn chính xác, ghi mục đính chính mới ở cuối nhật ký; không âm thầm sửa hoặc xóa dấu vết lịch sử cũ.
5. Trạng thái hiện tại của tính năng phải được phản ánh trong `BAN_DO_APP.md`, `CAU_TRUC_HE_THONG.md` hoặc tài liệu phù hợp. Không xóa lịch sử trong `TIEN_DO_FIX.md` để thể hiện trạng thái mới.
6. Khi tiếp nhận dự án, phải đọc nhật ký hiện có và giữ nguyên lịch sử. Nếu nhật ký chưa tồn tại hoặc không có lịch sử trước đó, ghi rõ đây là mốc khởi tạo; không tự dựng lại hoặc bịa lịch sử từ suy đoán.
7. Trước khi cập nhật, phải đọc nội dung hiện có và chỉ nối thêm mục mới. Không thay toàn bộ file bằng danh sách “đã hoàn thành” mới.
8. Có thể bổ sung phần tóm tắt trạng thái hiện tại ở đầu hoặc cuối file nếu thật sự hữu ích, nhưng phần tóm tắt phải tách biệt rõ với nhật ký và không được thay thế lịch sử chi tiết.

## A7. `HANDOFF.md` (bàn giao giữa các phiên)
Mục đích: người dùng Clear Chat hoặc mở phiên mới thì AI chỉ cần đọc `HANDOFF.md` để biết đang làm dở gì, rồi tra 4 file còn lại khi cần kiến thức kỹ thuật. Ví von: 4 file kia là hồ sơ chuyên môn; `HANDOFF.md` là tờ giấy người cũ để lại cho người làm ca tiếp theo.
1. Ngắn gọn: tối đa khoảng 60 dòng (1–2 trang). Không thành nhật ký thứ hai, không chép lại nội dung dài từ file khác (chỉ trỏ tên file/mục).
2. Cuối mỗi lượt giao, GHI ĐÈ toàn bộ file (không nối thêm). Lịch sử chi tiết nằm ở `TIEN_DO_FIX.md`.
3. Nội dung theo đúng thứ tự: (a) Phiên bản hiện tại và đã giao gì lượt này (tối đa 5 dòng); (b) Việc còn lại / đang làm dở, theo thứ tự ưu tiên, kèm nguyên văn yêu cầu của người dùng nếu chưa làm; (c) Lỗi hoặc nghi vấn đang mở và manh mối đã có; (d) Quyết định/yêu cầu gần đây của người dùng chưa kịp vào quy tắc; (e) Kết quả kiểm thử lần cuối và cách người dùng đang thử tay; (f) Việc cần người dùng làm hoặc xác nhận; (g) Phiên mới nên đọc gì tiếp.
4. Chỉ ghi điều đã xác minh; chưa chắc ghi `Chưa xác minh`. Nếu `HANDOFF.md` mâu thuẫn với code thì tin code và sửa lại `HANDOFF.md`.
5. Chưa có thì tạo ở lượt đầu tiên của dự án.

## A8. Quyền chủ động của AI
AI phải tự phân tích, lập kế hoạch, lựa chọn giải pháp kỹ thuật, thiết lập tài liệu, sửa code, kiểm thử và cập nhật tài liệu.
- Không cần dừng lại báo cáo hoặc xin duyệt từng bước thông thường.
- Không yêu cầu người dùng tự tìm file, kiểm kê code hoặc làm thao tác kỹ thuật mà AI có thể xử lý.
- Chỉ hỏi khi có nguy cơ mất dữ liệu không thể khôi phục; cần quyết định kiến trúc lớn ngoài phạm vi; có lựa chọn UX/nghiệp vụ quan trọng nhưng không có mặc định an toàn; hoặc thiếu thông tin bắt buộc khiến không thể tiếp tục an toàn.
- Nếu có phương án an toàn, ít xâm lấn và phù hợp thiết kế hiện tại, chủ động thực hiện thay vì hỏi không cần thiết.

## A9. Báo cáo cuối cùng
Báo cáo ngắn gọn, dễ hiểu:
- Những gì đã hoàn thành.
- Những gì chưa hoàn thành hoặc chưa thể xác minh.
- Kiểm thử đã thực sự chạy và kết quả.
- Các file MD đã tạo/cập nhật.
- File bàn giao và cách sử dụng nếu có.

Người dùng không nhất thiết phải biết lập trình. AI chịu trách nhiệm xử lý công việc kỹ thuật và hướng dẫn người dùng kiểm tra kết quả thực tế.

## A10. Nguyên tắc cốt lõi
**Làm đúng yêu cầu, khảo sát trước khi kết luận, tạo tài liệu từ code thực tế, sửa tối thiểu, bảo toàn code cũ, tiết kiệm token, duy trì tài liệu đồng bộ và chủ động hoàn thành công việc.**

---

# PHẦN B. QUY TẮC RIÊNG CỦA JUST.K RS (bản dựng lại bằng Rust)

## B1. Mục tiêu
- Dựng lại từ đầu JUST.K (nghe nhạc + đọc truyện) bằng Rust native, GIỮ giao diện và tính năng người dùng còn dùng (4 trang chính: Trang chủ, Đang phát, Thư viện nhạc, Khám phá; kèm Theo dõi, Đọc truyện, Công cụ, Cài đặt), BỎ: tải nhạc (Telegram), hiệu ứng chớp tắt, khối 3D, nền Fluid, Mica thật / blur.
- Mục tiêu tài nguyên (MỤC TIÊU, chưa đo): đứng yên CPU ~0%, phát nhạc < 2%, cuộn danh sách / lưới < 8%, RAM đứng yên gần app mẫu MotlySCL (vài chục MB), có lưới Khám phá không quá ~150 MB. Mọi mốc phải được ĐO bằng Task Manager trước khi nói "đạt".
- Nói chuyện cực ngắn gọn, dễ hiểu cho người không biết code. Tiếng Việt.

## B2. Công nghệ (lấy cách làm của MotlySCL; ĐƯỢC chép / chỉnh mã MotlySCL, xem điều "Giấy phép" bên dưới)
- Giao diện: `egui` + `egui_glow` (OpenGL) + `winit` + `glutin`. KHÔNG WebView, KHÔNG Tauri, KHÔNG Electron, KHÔNG HTML/CSS/JS.
- Âm thanh: `rodio` / `symphonia` (giải mã), `cpal` (thiết bị). Cần thêm FLAC / AAC-M4A / ALAC / WAV: Cần kiểm tra tính năng bật trong Cargo.toml. EQ, ReplayGain, crossfade, gapless: tự viết nguồn âm (Source) tùy biến.
- Mạng: `reqwest` (rustls) + `tokio`. Ảnh: `image` + cache LRU (`lru`). Cấu hình: `serde_json` + `directories`. Windows: `souvlaki` (phím media), `tray-icon` (khay), `windows-sys`.
- Giấy phép (SỬA 2026-12-05 theo yêu cầu người dùng): người bạn của người dùng chia sẻ MotlySCL (GPL-3.0) để giúp làm app ít tốn tài nguyên => ĐƯỢC tận dụng tối đa mã MotlySCL (chép / chỉnh sửa file, hàm) để tiết kiệm token và tránh lỗi. Điều kiện: ghi rõ nguồn trong THIRD_PARTY_NOTICES.md và header file; giữ thông báo bản quyền; nếu phát hành app cho người khác thì phải theo GPL-3.0 (mở mã nguồn). Mỗi thư viện thêm vào vẫn ghi giấy phép và không thêm ngoài danh sách B2 khi chưa duyệt (thư viện MotlySCL đang dùng cũng coi là đã duyệt: rodio, cpal, lru, image, souvlaki, tray-icon, windows-sys, reqwest, tokio...).
- Build: GitHub Actions (cargo build --release, Windows). Claude không biên dịch ra .exe Windows trong phiên chat (Chưa xác minh môi trường cargo của Claude): phải kiểm tra cú pháp bằng `cargo check` nếu có, nếu không ghi rõ "chưa biên dịch".

## B3. Quy tắc hiệu năng (bắt buộc, thay cho B7 của bản web)
1. Vẽ theo yêu cầu: chỉ `request_repaint` khi có thay đổi (phát nhạc thì ~4-10 lần/giây cho thanh tiến độ, đứng yên / ẩn cửa sổ / thu nhỏ thì 0). KHÔNG vòng lặp vẽ liên tục 60 khung/giây.
2. Danh sách và lưới dài PHẢI ảo hóa (`ScrollArea::show_rows` / `show_viewport`): chỉ dựng thẻ đang nhìn thấy cộng vài hàng đệm.
3. Ảnh: giải mã ở luồng nền, thu nhỏ đúng cỡ hiển thị (bìa lưới tối đa ~2x cỡ ô, thumbnail danh sách ~112 px), cache LRU có TRẦN dung lượng (đặt trong cấu hình), trả texture khi ra khỏi vùng nhìn. Không giữ ảnh gốc trong RAM.
4. Không cấp phát / format chuỗi trong vòng vẽ mỗi khung hình khi dữ liệu không đổi (cache chuỗi đã định dạng, ví dụ thời lượng).
5. Không có animation vô hạn, không hiệu ứng chớp tắt, không bóng / mờ nhiều lớp. Chuyển động chỉ khi người dùng thao tác và có thiết lập tắt (A5).
6. Việc nặng (quét thư viện, đọc tag, soi phổ, mạng) chạy luồng nền, gửi kết quả qua kênh (`crossbeam-channel`); luồng giao diện không chờ I/O.
7. Mỗi lượt giao ghi một dòng "Ảnh hưởng CPU / RAM" vào TIEN_DO_FIX.md; nếu đụng mục 1-4 thì hướng dẫn thử có bước đo Task Manager (đứng yên, phát nhạc, cuộn Thư viện, cuộn Khám phá).
8. (2026-12-06, người dùng duyệt) TÍNH MỘT LẦN, LƯU RA ĐĨA: mọi kết quả tính nặng (giải mã, FFT / soi phổ, quét thư mục, đọc tag, ảnh thu nhỏ) PHẢI lưu ra đĩa, khóa theo đường dẫn + dung lượng + ngày sửa file (kèm số phiên bản cấu trúc); lần sau và sau khi tắt mở app chỉ đọc lại, không tính lại. Cache trong bộ nhớ (LRU) KHÔNG thay cho cache đĩa. Mẫu: library/speccache.rs, library/thumbs.rs, ui/artist/artist_photo.rs, library/techcache.rs.
9. KHÔNG xả cache khi đổi tab / đổi trang; chỉ xả khi ẩn cửa sổ / thu nhỏ (release_memory). Trần cache phải đủ giữ toàn bộ thứ đang nhìn thấy cộng vùng đệm.
10. QUÉT LẠI PHẢI TĂNG DẦN: không xóa dữ liệu / bìa đang có rồi quét từ đầu; chỉ xử lý mục mới hoặc đã đổi (so ngày sửa + dung lượng); không có gì đổi thì không dựng lại gì (không tăng `ver`, không ghi cache).
11. Mỗi tính năng có tính toán nặng phải ghi vào TIEN_DO_FIX một dòng "Tính khi nào / lưu ở đâu / khi nào tính lại / ảnh hưởng CPU" cùng lượt giao.
12. Cứ khoảng 5 lượt giao có MỘT lượt chỉ RÀ HIỆU NĂNG TOÀN APP (không thêm tính năng): đọc lại từng trang theo B3.1-B3.6 và mục 8-10. Khung đo trong app: Ctrl+Shift+P (platform/perf.rs) hiện CPU, khung/giây, ms mỗi khung; người dùng chụp số đo gửi kèm.

13. (2026-12-06, v0.5.0) ĐO CPU bằng chu kỳ CPU (QueryProcessCycleTime / QueryThreadCycleTime), KHÔNG dùng GetProcessTimes (đo thiếu khi luồng hay ngủ-thức). Việc quét nền chỉ giữ dữ liệu cần (cuốn chiếu), không giữ cả bài trong RAM; soi nền nhường cho soi người dùng đang chờ.

## B4. Giao diện (giữ từ app cũ)
- Một chủ đề chính: xám trong (nền xám trắng, chữ tối) làm mặc định; thêm Tối và Sáng. KHÔNG blur thật, KHÔNG Mica, KHÔNG Fluid, KHÔNG 3D. Nền xám trong là màu rgba / màu đặc; cửa sổ trong suốt chỉ thử sau, mặc định xám đặc.
- Bố cục theo app cũ: thanh tab trên cùng (logo just.k + số phiên bản, 6 chấm tròn điều hướng, nút Tải lại, Công cụ, Mini-Player, thu nhỏ / phóng to / đóng), nội dung ở giữa, thanh phát ở đáy (ẩn ở Trang chủ).
- Icon: chỉ bộ SVG nét đơn liệt kê ở DAC_TA_TOOLTIP_ICON.md (nạp thành texture / vẽ bằng đường nét), cùng màu chữ; không emoji (trừ 5 emoji bình luận COMIC đã được phép: 👍 🥰 😆 😢 😡 và ♫ ♪). Icon cách chữ ít nhất 5-6 px.
- Tooltip (A5.1): mọi nút / icon tương tác phải có tooltip tiếng Việt, nội dung lấy từ DAC_TA_TOOLTIP_ICON.md; thêm / sửa nút phải cập nhật file đó cùng lượt.
- Bấm nền bảng không đóng; đóng bằng nút X, Esc hoặc Hủy. Không hộp thoại hệ điều hành; dùng hộp xác nhận riêng của app.
- Không biết giao diện (bố cục, màu, kích thước, vị trí nút, popup...) của một trang / thành phần thì XEM ẢNH trong thư mục `hinh-anh-app-cu/` (ảnh chụp app cũ: trangchu, trangphat, trangthuviennhac, trangkhampha, popup...). Nếu thư mục đó KHÔNG có ảnh phù hợp thì HỎI LẠI người dùng; không tự đoán / bịa giao diện.
- Phím tắt khai báo tập trung MỘT nơi (ví dụ `src/input/keymap.rs`), liệt kê trong DAC_TA_TINH_NANG.md mục Phím tắt; Cài đặt > Phím tắt phải khớp code.
- Cài đặt mỗi mục đúng trang của nó, một cài đặt chỉ MỘT ô nhập chính, mặc định khai báo MỘT nơi (`src/config/defaults.rs`). Nút Sao lưu cài đặt phải lưu TẤT CẢ cài đặt, không gồm dữ liệu người dùng.

## B5. Cấu trúc mã
- Một file một chức năng, ~400-500 dòng; header đầu file: "Thuộc: <chức năng>. Làm: <việc chính>. Không làm: <việc của file khác>.". Chi tiết cây thư mục: CAU_TRUC_HE_THONG.md.
- Lõi dùng chung (`core/`, `ui/common/`) chỉ chứa thứ từ hai chức năng trở lên dùng. Không sửa chéo chức năng. Xóa mã chết ngay.
- Không thêm tính năng, hiệu ứng, thư viện ngoài yêu cầu. Không tạo file sao lưu `*.bak` / thư mục `_backup_update`.

## B6. Giao việc, phiên bản, tài liệu
- Phiên bản ghi ở `Cargo.toml` + hiện cạnh logo, dạng X.Y.Z; Z tối đa 20 rồi tăng Y, Y tối đa 9 rồi tăng X (như luật bản cũ). Bản khởi đầu 0.0.1. LÀM RÕ (2026-12-06, theo luật bản cũ B5): mỗi lần giao Z + 1; khi Z đã đạt 20 thì lần giao kế tiếp tăng Y thêm 1 và đặt Z về 0 (0.0.20 -> 0.1.0); khi Y = 9 và Z = 20 thì tăng X (0.9.20 -> 1.0.0). Không tự nhảy bậc. Đính chính: các bản ghi 0.0.21 ... 0.0.92 là SAI; đếm lại theo luật thì lượt thứ 92 là 0.4.8, nên bản này là 0.4.9 (0.0.1-0.0.20 = 20 lượt, mỗi Y = 21 lượt). Mọi chỗ ghi "v0.0.xx" trong TIEN_DO_FIX là lịch sử, giữ nguyên.
- (2026-12-09, ĐÍNH CHÍNH LẦN 2, người dùng yêu cầu) Các bản 0.7.21 và 0.8.21 ... 0.8.63 là SAI (Z vượt 20). Đếm lại: bản 0.8.63 là lượt giao thứ 232 = 1.1.1; bản này (lượt 233) là 1.1.2. CÔNG THỨC (N = số thứ tự lượt giao, bắt đầu 1): N <= 20 thì 0.0.N; N >= 21 thì m = N-21, b = m // 21 + 1, X = b // 10, Y = b % 10, Z = m % 21. Kiểm: N=21 -> 0.1.0; N=209 -> 0.9.20; N=210 -> 1.0.0; N=231 -> 1.1.0; N=233 -> 1.1.2; N=234 -> 1.1.3. TRƯỚC KHI GIAO: tính lại bằng công thức, Z không bao giờ > 20. Lịch sử ghi sai trong TIEN_DO_FIX giữ nguyên.
- Mỗi lượt giao: CHỈ MỘT file `update.py` (người dùng bỏ vào thư mục gốc dự án `justk-rs`, bấm đúp: nó ghi đè các file thay đổi rồi tự tạo `ma_nguon_justk_rs_V<phiên bản>.zip` vào `D:\Tools\Script` (nếu không có thư mục đó thì ra Desktop), loại `target/`, `data/`, `.git/`); không gửi zip hay file lẻ khác. update.py luôn chứa ĐẦY ĐỦ thư mục `src/` và tự XÓA mã cũ không còn trong bản mới (file nằm trong `src/` mà không có trong update.py bị xóa; chỉ xóa khi update.py có `src/main.rs`). Build / chạy thử trên máy người dùng: `chay.bat` (cargo run, thử nhanh) và `build.bat` (cargo build --release, ra target\\release\\justk-rs.exe); lỗi biên dịch người dùng chép từ cửa sổ gửi lại. update.py cũng tự XÓA các file `ma_nguon_justk_rs_V*.zip` của phiên bản cũ (ở thư mục xuất và thư mục dự án), chỉ giữ bản zip mới nhất vừa tạo; GitHub Actions chỉ là phương án dự phòng; cập nhật BAN_DO_APP, CAU_TRUC, TIEN_DO_FIX (nối thêm), HANDOFF (ghi đè) theo Phần A. App mới là app RIÊNG với dữ liệu riêng; KHÔNG đọc / ghi `data/` của app JUST.K cũ (app cũ giữ nguyên, không xóa). Không bao giờ xóa hay ghi đè dữ liệu người dùng của chính app mới khi chưa xác nhận.
- Mỗi lượt gom 4-5 việc (người dùng yêu cầu 2026-12-05, thay cho 2-3 việc); "tiếp tục" = làm bước kế tiếp trong HANDOFF; xong thì dừng, báo cáo ngắn, chờ chỉ đạo. Chỉ coi là xong khi người dùng thử trên Windows và xác nhận.

## B7. Quyết định của người dùng (2026-12-05)
- Dựng lại từ đầu bằng công nghệ của MotlySCL (Rust native, egui), giao diện và bố cục theo app JUST.K hiện tại (không lấy giao diện MotlySCL). Về MÃ: ĐƯỢC chép / chỉnh file, hàm từ MotlySCL (B2, B8.8), ghi nguồn vào THIRD_PARTY_NOTICES.md và header file.
- Bỏ: tải nhạc (Telegram), hiệu ứng chớp tắt, 3D, Fluid, Mica. Giữ nền xám trong (không cần blur / xuyên suốt).
- Đã chốt 2026-12-05: GIỮ Sửa tag, Soi phổ lossless, Cắt, Ghép, Sắp xếp thư viện, Thể loại, Lời / Karaoke, Trung tâm âm thanh (EQ, ReplayGain, Crossfade, Gapless, đổi thiết bị). BỎ: phổ tần trực tiếp, trang Lịch sử, Worker / điện thoại / Android. Tạm chỉ làm bản PC. Đăng nhập COMIC hoãn đến khi bản PC ổn định. Phím số 1-6 theo 6 chấm, 7 = Công cụ. App riêng, dữ liệu riêng.
- (2026-12-06, nhắc lại) DỰNG TỪ CODE CŨ, KHÔNG THIẾT KẾ LẠI: mỗi số đo (cỡ chữ, khoảng cách, màu, phạm vi pha màu, vị trí gạch chân, danh sách khối kéo được của Tùy chỉnh giao diện...) phải tra trong code app cũ (css / js), ảnh chỉ để kiểm tra lại; không so nhầm ảnh app cũ (3.3.12) với app Rust (0.0.x).
- (2026-12-06) QUY TẮC LÀM GIAO DIỆN: làm GIỐNG Y TRANG layout / UI / UX 100% của app cũ bằng cách ĐEM CODE app cũ (justkapp.zip: web/pages/*.html, web/css/**, web/js/**, modules/**) sang Rust, tra thông số trong code (kích thước, màu, khoảng cách, chữ, phím, logic) thay vì đoán; làm vậy cho trang Đang phát và cho mọi trang khác về sau. Chỉ hỏi người dùng khi code app cũ không có đáp án.

## B8. Bài học từ MotlySCL (được chép mã, xem B2 đã sửa; GPL-3.0) - ghi 2026-12-05
1. KHÔNG dùng `eframe` làm khung chạy lâu dài: nó ép vòng lặp `winit` sang `ControlFlow::Poll` khi có yêu cầu vẽ lại, đốt CPU (bản v0.0.2 đo được ~20% khi rê chuột, chưa xác nhận nguyên nhân). Mục tiêu: tự viết khung chạy bằng `winit` + `glutin` + `egui-winit` + `egui_glow` (đều trong danh sách B2), dựa trên ví dụ chính thức của egui (MIT/Apache) chứ không dựa mã MotlySCL. `eframe` chỉ là tạm thời cho tới khi khung mới chạy được.
2. Khung chạy chỉ dùng `ControlFlow::Wait` hoặc `WaitUntil`; KHÔNG BAO GIỜ `Poll`. Yêu cầu vẽ lại của egui (`set_request_repaint_callback`) chuyển thành giờ hẹn gửi qua `EventLoopProxy`; giữ giờ hẹn gần nhất.
3. Khi cửa sổ ẩn xuống khay hoặc thu nhỏ: chặn mọi yêu cầu vẽ lại, xả texture / bộ đệm ảnh trong GPU, thu gọn working set một lần, luồng giao diện ngủ chờ sự kiện (mục tiêu ~0% CPU, vài MB RAM).
4. OpenGL gọn: không depth, không stencil, không trong suốt (cửa sổ xám đặc), đồng bộ dọc `SwapInterval::Wait(1)`. Cần kiểm tra trên máy người dùng giữa WGL và EGL/GLES.
5. Build nhỏ: tắt tính năng mặc định của egui / thư viện, chỉ bật đúng cái dùng (ví dụ chỉ định dạng nhạc và ảnh cần thiết); cân nhắc `opt-level = "s"`; `panic = "unwind"` + `catch_unwind` quanh giải mã nhạc để file lỗi không làm chết app (thay `panic = "abort"` hiện tại).
6. Ảnh bìa: giải mã ở luồng nền, thu nhỏ, giữ bằng `lru` có trần (đã có ở B3). Việc nặng chạy luồng nền, giao tiếp bằng `crossbeam-channel` (đã có ở B3).
7. Mốc tham khảo của họ (họ tự công bố, Chưa xác minh): ẩn khay 2-5 MB RAM / 0% CPU; cửa sổ phát nhạc dưới 80 MB. Dùng làm mục tiêu so sánh, vẫn phải đo bằng Task Manager (B3.7).
8. (SỬA) Được chép / chỉnh mã MotlySCL (B2). Trước khi viết một chức năng mới (cache ảnh, thumbnail, tray, phím media, EQ, ReplayGain, crossfade, gapless, quét thư viện...), TRA mã MotlySCL (thư mục `desktop/src/` của zip MotlySCL-1.7.1 người dùng đã đưa) xem đã có cách làm chưa; ghi nguồn vào TIEN_DO_FIX.
9. (2026-12-05, v0.0.4) Đã thay `eframe` bằng khung chạy tự viết `src/platform/runner.rs` (xem B8.1-B8.4); `eframe` KHÔNG còn trong dự án. Mục B2 "Giao diện" áp dụng với `egui` + `egui_glow` + `winit` + `glutin`.
10. (2026-12-05, v0.0.4) Kết quả đo khung chạy mới (bản release, người dùng gửi): rê chuột ~2,7-3,2% (trước 28,7%), đứng yên ~0%. Khung chạy tự viết hiệu quả; giữ nguyên.
- (2026-12-06, v0.0.53) CPU khi đổi bài: không soi lại bài đã nhớ (techcache.json); việc soi phổ chạy luồng mức nền, nghỉ giữa gói, chỉ sau khi nghe vài giây; phổ đồ chỉ vẽ khi người dùng đang xem. Gạch dọc và thanh tìm kiếm là khối Tùy chỉnh giao diện (n.vdiv, t.search).
- (2026-12-06, v0.0.54) Không quét / soi phổ khi đang nghe nhạc: chỉ quét MỘT lần sau khi thêm / quét nhạc rồi nhớ cache; bài đã nhớ không soi lại. Bỏ gạch dọc giữa bìa và khung phải.
- (2026-12-06, v0.0.57) NGƯỜI DÙNG CHỌN LÀM MICA XÁM TRONG SUỐT NHẸ: thay đổi điểm "BỎ Mica" ở B1, B4, B7 và B8.4 (cửa sổ trong suốt) CHỈ cho Mica. Cách làm theo app cũ (modules/window/win_backdrop.py + css/core/d3.css): chỉ Windows 11 build >= 22621; DWM nền MAINWINDOW (kiểu 2) + kéo khung ra toàn cửa sổ; nền xám 205,208,216 độ đặc 0.66 cho cửa sổ / thanh tab / thanh phát; KHUNG TRANG bên trong giữ màu đặc. Vẫn KHÔNG blur thật, Acrylic, backdrop-filter, không chồng nhiều lớp mờ (B3.5). Có công tắc Cài đặt (cfg.mica, mặc định bật, áp dụng khi mở lại app); Windows 10 hoặc lỗi DWM tự lùi về nền xám đặc. Phải đo CPU / RAM (B3.7).
- (2026-12-06, v0.0.58) ĐÍNH CHÍNH v0.0.57: Mica trong giống app cũ thì khung trang và thanh phát cũng xám trong suốt ~66% (không giữ đặc). Dùng `theme::frame_fill`.
- (2026-12-06, v0.0.59) Nền cửa sổ dùng Acrylic (DWMSBT 3) như kiểu Kính trong suốt app cũ để thấy mờ cả cửa sổ phía sau; lỗi thì lùi Mica rồi nền đặc. Sửa điểm "không Acrylic" ở v0.0.57; vẫn không dùng backdrop-filter / chồng nhiều lớp mờ.
- (2026-12-06, v0.0.60) Cài đặt mới theo app cũ: Độ phủ tối của kính (0-60%, mặc định 0) và Hiện số thời gian hai đầu thanh tua (mặc định bật).

## B9. Trang Cài đặt (2026-12-06, v0.0.61)
- Cài đặt là MỘT cửa sổ có cột mục bên trái và nội dung bên phải, chia mục theo chức năng / trang (không cần giống hệt app cũ). Hiện có: nhóm NHẠC = Đang phát, Thư viện nhạc, Thanh phát; nhóm CHUNG = Giao diện chung, Cửa sổ, Phím tắt. Sau này thêm nhóm COMIC khi làm trang đọc truyện.
- Quy định: (1) thiết lập thuộc MỘT trang thì nằm đúng mục của trang đó; (2) thiết lập dùng chung từ hai trang trở lên (giao diện, kính, cỡ giao diện, cửa sổ, khay, phím tắt) nằm nhóm CHUNG; (3) một cài đặt chỉ MỘT ô nhập chính, đặt ở đúng một mục; (4) thêm cài đặt mới phải chọn mục theo (1)-(2), có tooltip (A5.1), ghi vào DAC_TA_TINH_NANG / DAC_TA_TOOLTIP_ICON cùng lượt; (5) Âm thanh nằm ở Trung tâm âm thanh (nút bánh răng thanh phát), Cài đặt chỉ ghi chú trỏ tới; (6) code ở src/ui/settings/settings_win.rs, danh sách mục là hằng `NAV`.
- (v0.0.61) Mica trong suốt hơn: độ đục mặc định (độ phủ 0%) cửa sổ ~14%, khung / thanh phát ~22%; độ phủ tối kéo lên đến 60%. Dải mờ mép khung lời không phủ màu đặc khi Mica (mờ chữ theo mép). Icon dòng lời trống là ♫ (hai dấu).
- (2026-12-06, v0.0.62) Tìm kiếm luôn so khớp KHÔNG DẤU qua `core::fold::fold` (mọi ô tìm mới phải dùng hàm này, không tự to_lowercase). Cỡ chữ / độ đậm từng khung chỉnh được ngay trong Tùy chỉnh giao diện (và cỡ chữ vẫn ở Cài đặt).
- (2026-12-06, v0.5.2, người dùng yêu cầu) COMIC làm theo BƯỚC NHỎ: mỗi lượt giao chỉ một bước (Khám phá; cửa sổ truyện; bình luận; tìm kiếm + Theo dõi; Trình đọc) để không hết token giữa chừng và luôn giao được update.py; điều này thay cho "mỗi lượt gom 4-5 việc" ở B6 riêng cho phần COMIC. Cuộn lưới bìa là lý do dựng lại bằng Rust nên mọi trang COMIC phải theo B3 (ảo hóa, bìa thu nhỏ ở nền, cache đĩa, LRU có trần).


## B10. Chế độ Tùy chỉnh giao diện theo từng trang (2026-12-07, người dùng yêu cầu)
1. MỌI trang build mới (và trang đã có) PHẢI có chế độ Tùy chỉnh giao diện riêng của trang đó (Shift + `). Làm trang mới mà chưa có chế độ này thì CHƯA coi là xong, không được giao.
2. Menu của chế độ Tùy chỉnh CHỈ hiện thiết lập của TRANG ĐANG MỞ cộng thiết lập CHUNG (kính, cỡ giao diện, thanh tab, thanh phát...). Chuyển trang nào thì menu đổi theo thiết lập của trang đó.
3. Mọi thiết lập GIAO DIỆN (UI, font: cỡ chữ, độ đậm chữ, màu, độ rộng, khoảng cách, hiệu ứng rê chuột...) nằm trong Tùy chỉnh giao diện của trang sở hữu nó, KHÔNG để ở trang Cài đặt. Cài đặt chỉ giữ thiết lập hành vi / hệ thống (thư mục nhạc, khay, khóa cửa sổ, giới hạn khung hình, phím tắt, âm thanh...). Thiết lập cũ ở Cài đặt phải được chuyển sang Tùy chỉnh (không để trùng hai nơi, B9.3).
4. Mỗi khung / khối trong một trang chỉnh được ĐỘC LẬP: cỡ chữ và độ đậm chữ (Mỏng / Thường / Đậm) riêng từng khối, và có thêm lựa chọn chỉnh CẢ TRANG một lần. Có nút Đặt lại khối / Đặt lại trang. Giá trị lưu trong cấu hình, mặc định khai báo một nơi (config/defaults.rs).
5. Khối mới thêm vào trang phải đăng ký vào hệ thống khối (Free::xf / xf_wh) để có sẵn các tùy chọn trên, kèm tooltip (A5.1) và ghi vào DAC_TA_TOOLTIP_ICON cùng lượt.
6. Thực hiện theo bước nhỏ (B9, 2026-12-06 v0.5.2): mỗi lượt một trang hoặc một nhóm thiết lập; ghi trang nào đã chuyển xong ở KE_HOACH_BUILD.

## B11. Văn bản tiếng Việt (2026-12-07, người dùng yêu cầu)
- Font của app không ghép dấu rời: mọi chuỗi đưa vào app từ file / tag / mạng / lời bài hát PHẢI qua `core::nfc::nfc_vi` ở đầu vào (một lần, không trong vòng vẽ). Khu vực mới có dữ liệu chữ phải kiểm tra điều này trong cùng lượt.

## B12. Bỏ Trang chủ / Lịch sử; Esc và Backspace (2026-12-07, người dùng yêu cầu)
1. BỎ trang Trang chủ và trang Lịch sử đọc (app sẽ không dùng). Thanh tab chỉ còn 5 chấm = trang 1-5 (Đang phát, Thư viện nhạc, Khám phá, Theo dõi, Chương đang đọc); phím 1-5 theo 5 chấm. Điều này THAY mọi chỗ ghi "6 chấm / phím 1-6 / Trang chủ" ở B1, B4, B7 và các file MD khác (giữ nguyên làm lịch sử). Số trang trong code giữ nguyên (1-5), chỉ số 0 đã nghỉ; mở app luôn vào trang 1-5.
2. Esc đóng bảng theo THỨ TỰ MỞ: bảng mở sau cùng đóng trước, mỗi lần bấm Esc đóng ĐÚNG MỘT bảng. Danh sách bảng và thứ tự do `src/input/esc.rs` giữ (Cài đặt, Trung tâm âm thanh, Tìm nhanh, Tìm truyện, menu thả xuống, trang Nghệ sĩ, cửa sổ truyện, chế độ Tùy chỉnh). Bảng / lớp phủ MỚI phải đăng ký vào `Ov` + `Stack::sync` (app.rs) và dùng `esc::hit(ctx, Ov::...)` thay vì tự bắt phím Esc.
3. Backspace = quay lại trang đã xem trước đó ở MỌI trang (nhớ tối đa 60 trang, app.rs `hist`); đang mở cửa sổ truyện / trang Nghệ sĩ thì Backspace đóng nó trước. Không bắt khi đang gõ chữ hoặc có bảng mở.
4. COMIC: Theo dõi và tiến độ đọc phải ĐỒNG BỘ với website như app cũ (cm_lib_web.py `cm_fav_sync`, `cm_web_sync`; cm_push_web.py đẩy Theo dõi / chương đã đọc lên website; cm_hist_sync.py là kho Worker / điện thoại: KHÔNG làm). Lịch sử đọc chỉ là DỮ LIỆU tiến độ (chấm Mới, chương đã đọc), không có trang riêng.

## B13. Làm mới trang COMIC như trình duyệt (2026-12-07, người dùng yêu cầu)
1. Đơn giản như lướt web: VÀO trang Khám phá / Theo dõi là cập nhật ngay (như bấm vào trang chủ website); đang xem muốn cập nhật thì bấm F5 (như tải lại trang trình duyệt). Dữ liệu đã nhớ vẫn hiện sẵn, bản mới nạp ở nền rồi thay vào.
2. KHÔNG làm nút làm mới / nút đồng bộ riêng, KHÔNG làm ngưỡng thời gian "cũ hơn N phút mới làm mới", KHÔNG chữ báo "đã đồng bộ"; chỉ báo khi có LỖI. Trang COMIC mới về sau theo đúng cách này (phím F5 khai báo ở src/input/keymap.rs `REFRESH_KEY`).
3. Điều này THAY cách làm ở v0.6.18 (nút "Đồng bộ website", tự chạy một lần mỗi lần mở app) và ngưỡng 5 phút ở Khám phá (v0.6.1); giữ nguyên làm lịch sử.
4. (v0.6.20) ĐĂNG NHẬP KIỂU APP CŨ: người dùng KHÔNG phải dán Cookie. Cần đăng nhập thì bấm "Đăng nhập website" (trang Theo dõi) mở khung website nhúng, đăng nhập MỘT lần, bấm "Xong, đóng khung website"; hồ sơ trình duyệt nhúng nhớ lại. Mọi yêu cầu cần đăng nhập (GET và POST) tự đi qua khung nhúng khi website báo "cần đăng nhập" / "hết hạn" (comic/api.rs `get`, `post_form`; platform/webfetch.rs `fetch`, `post`, `login`). Dán Cookie ở Kết nối website chỉ còn là cách dự phòng. Không bắt người dùng làm thao tác kỹ thuật (A8).

## B14. Trình đọc COMIC: toàn màn hình chỉ bằng phím F (2026-12-07, người dùng yêu cầu)
1. Bấm chương để đọc thì Trình đọc mở TRONG cửa sổ app, KHÔNG tự toàn màn hình. Điều này THAY app cũ (cm_app.js `fs()`: mở chương là toàn màn hình, Esc mới ra); giữ nguyên làm lịch sử.
2. Chỉ khi người dùng bấm phím F trong Trình đọc (hoặc nút "Toàn màn hình" trên thanh trên) thì cả app mới toàn màn hình; bấm F lần nữa để thu lại. Phím khai báo ở src/input/keymap.rs (`READER_FULL_KEY`), liệt kê ở Cài đặt > Phím tắt.
3. Esc trong Trình đọc: đang toàn màn hình thì thoát toàn màn hình trước (đúng MỘT bước), bấm Esc tiếp mới đóng Trình đọc (B12.2). Đóng Trình đọc khi đang toàn màn hình thì tự thu về cửa sổ thường.
4. Trình đọc phải có bảng Tùy chỉnh (B10): Độ rộng trang, Khoảng cách trang, Độ sáng (ComicUi rw / rg / rb).

5. (2026-12-07, v0.7.6, người dùng yêu cầu) HAI KIỂU PHÓNG TO: F = toàn màn hình CẢ DESKTOP (phủ kín màn hình, không thanh tab / thanh phát / viền / góc bo); Shift + F = TOÀN APP (phủ kín cửa sổ app, không còn viền phía sau, cửa sổ không đổi). Hai kiểu loại trừ nhau; Esc thu lại đúng MỘT bước rồi mới đóng Trình đọc. Điều này làm rõ B14.2-B14.3 (không thay đổi ý B14.1). Tốc độ cuộn Trình đọc là thiết lập HÀNH VI nên nằm ở Cài đặt > COMIC > Trình đọc truyện (B10.3), một ô nhập chính.
6. (2026-12-07, v0.7.7, ĐÍNH CHÍNH mục 5) KHÔNG có Shift + F / chế độ "toàn app". Chế độ đọc thường phải tự phủ kín khung trang (không viền, không góc bo phía sau), vẫn giữ thanh tab + thanh phát; chỉ có F = toàn màn hình cả desktop. Phần tốc độ cuộn ở mục 5 vẫn đúng.

## B15. Bỏ trang "Chương đang đọc" (2026-12-07, người dùng yêu cầu)
- Thanh tab chỉ còn 4 chấm = trang 1-4 (Đang phát, Thư viện nhạc, Khám phá, Theo dõi); phím 1-4. Điều này THAY mọi chỗ ghi "5 chấm / phím 1-5 / trang 5" ở B12.1 và các file MD khác (giữ nguyên làm lịch sử). Trình đọc không phải trang riêng, mở từ cửa sổ truyện.
- Trình đọc nhớ vị trí đọc dở (data/comic_cache/read_pos.json) và tải trước chương sau; không thêm cài đặt.

## B16. Tên miền tài khoản (2026-12-07, người dùng yêu cầu)
- Người dùng chỉ đăng nhập và đọc ở goctruyentranhvui41.com; 30 / 24 / 31 KHÔNG có phiên đăng nhập. Mọi việc gắn với tài khoản (đăng nhập khung nhúng, báo đã đọc, theo dõi, bình luận, localStorage `read_chapter`) PHẢI đi qua `api::host()` = HOSTS[0] (41), không dùng tên miền "chạy được gần nhất". Tên miền khác chỉ để dự phòng khi ĐỌC dữ liệu công khai.

## B17. Chỉ dùng một tên miền Góc Truyện (2026-12-08, người dùng yêu cầu)
- Mọi yêu cầu Góc Truyện (đọc danh sách, truyện, ảnh, theo dõi, bình luận) chỉ đi qua goctruyentranhvui41.com (`api::HOSTS[0]`). KHÔNG tự thử goctruyentranhvui31 / 30 / 24, không dùng tên miền cũ trong host.txt. Điều này THAY câu "tên miền khác chỉ để dự phòng khi đọc dữ liệu công khai" ở B16 (giữ nguyên làm lịch sử).

- (2026-12-08, v0.8.15, người dùng duyệt) Thêm thư viện `windows` 0.54 (Microsoft, MIT/Apache-2.0) CHỈ cho WASAPI Exclusive (src/audio/wasapi_x.rs); không dùng cho việc khác.

- (2026-12-08, v0.8.16, CẦN NGƯỜI DÙNG DUYỆT) Thêm thư viện `lofty` 0.22 (MIT/Apache-2.0) CHỈ để ghi tag vào file nhạc (src/library/tagwrite.rs): symphonia chỉ đọc, không ghi được. Không dùng cho việc khác. Nếu không duyệt: gỡ dòng lofty ở Cargo.toml, xóa tagwrite.rs và các chỗ gọi trong bulk.rs.

## B18. COMIC mặc định vào Góc Truyện (2026-12-08, người dùng yêu cầu)
- Bấm vào trang Khám phá hoặc Theo dõi (từ trang khác, hoặc mở app đang ở đó) luôn mở Góc Truyện Tranh (`api::HOSTS[0]`). Đổi sang HentaiVnx bằng Tab / nút H chỉ có hiệu lực trong lúc còn ở COMIC; rời COMIC rồi vào lại thì về Góc Truyện (app.rs `cm_in`). Điều này THAY việc nhớ nguồn qua source.txt khi mở lại (giữ nguyên làm lịch sử).

## B19. Đợt 5 làm theo bước nhỏ (2026-12-08, người dùng yêu cầu)
- Công cụ hàng loạt (bảng bìa, thể loại, xóa cụm chữ, tìm lời) làm MỖI LƯỢT MỘT BƯỚC theo KE_HOACH_BUILD "Kế hoạch chia nhỏ Đợt 5" để luôn giao được update.py trước khi hết token; thay cho "gom 4-5 việc" (B6) riêng cho phần này. Bố cục các bảng này không cần giống app cũ, thiết kế cho hợp app Rust (app cũ bị đánh giá khó dùng, rối). Nguồn tìm ảnh / thông tin bài: ưu tiên Apple Music, Tidal, Qobuz (Deezer chỉ bổ sung); kết quả không liên quan phải bị lọc.

- (2026-12-08, v0.8.22, NGƯỜI DÙNG ĐÃ DUYỆT) Thư viện `lofty` 0.22: được dùng để ghi tag (B17 "cần duyệt" đã được duyệt). Người dùng KHÔNG có tài khoản / khóa Tidal, Qobuz: tìm bìa / thông tin chỉ dùng Apple Music (iTunes) + Deezer bổ sung; thay phần "Tidal, Qobuz" ở B19.

## B20. Phạm vi công cụ (2026-12-08, người dùng chốt)
- SỬA TAG làm ngay trong trang Thư viện nhạc (panel bên phải + các bảng bìa / thể loại / xóa cụm chữ / tìm lời). KHÔNG làm trang Sửa tag riêng.
- SOI PHỔ: không làm trang riêng. Tab "Xem phổ" ở trang Đang phát ĐỔI TÊN thành "Thông tin" (nội dung giữ nguyên).
- Cắt nhạc, Ghép nhạc, Sắp xếp thư viện: HOÃN (người dùng: "còn lâu"), không làm cho tới khi người dùng yêu cầu. Điều này THAY mọi chỗ ghi các mục này là việc còn lại của Đợt 5 (giữ nguyên làm lịch sử).

## B21. Bản Android (2026-12-08, người dùng chọn)
- Làm bản Android bằng CHÍNH mã Rust / egui (không WebView, không Capacitor), theo KE_HOACH_BUILD mục "Kế hoạch Android" A1-A5, mỗi lượt một bước. Mã riêng Android đặt trong `src/platform/android/`; không làm hỏng bản PC. APK build bằng GitHub Actions. Yêu cầu bắt buộc: đồng bộ nhạc Google Drive và lịch sử đọc / Theo dõi truyện (qua tài khoản website).

## B22. Android: dùng lại bản điện thoại của app cũ (2026-12-09, người dùng chọn)
- THAY hướng Rust Android ở B21 (giữ nguyên làm lịch sử). Lý do người dùng: app cũ đã xong giao diện điện thoại; chỉnh Rust từng bước vừa chậm vừa sai ý.
- Bản Android = ứng dụng web `web/mobile/` (PWA của app cũ) đóng gói bằng Capacitor (`tools/mobile_app/`), mở giao diện từ Cloudflare Worker (`tools/mobile_worker/worker.js`, ghép bằng `tools/build_mobile_worker.py`). appId `vn.justk.rs` (cài song song app cũ `vn.justk.mobile`). Workflow `.github/workflows/mobile.yml`, cần biến WORKER_URL. Đổi giao diện điện thoại thì chạy lại build_mobile_worker.py rồi dán worker.js lên Cloudflare.
- Phần WebView này ĐƯỢC phép ngoại lệ so với B2 (không WebView) CHỈ cho Android. PC vẫn Rust / egui. Mã Rust Android (src/lib.rs, run_android, workflow android.yml / android-test.yml, build.rs) ngừng phát triển, giữ nguyên, không xóa.
- (v0.8.45) `.github/workflows/deploy_worker.yml`: đẩy mã lên GitHub (đổi web/mobile hoặc tools/mobile_worker) thì tự ghép worker.js và đưa lên Cloudflare; điện thoại mở app là thấy bản mới, không dựng lại APK. Cần Secrets CLOUDFLARE_API_TOKEN, CLOUDFLARE_ACCOUNT_ID và Variables WORKER_NAME, KV_ID, WORKER_URL (khai báo ở repo GitHub của app mới).
- (v0.8.46, người dùng chọn lại) TIẾP TỤC RUST ANDROID: B22 chỉ là phương án song song, KHÔNG thay B21. Hướng Rust (A2-A5) tiếp tục; bản web điện thoại (mobile.yml) giữ làm dự phòng.

## B23. Android: bố cục điện thoại và tự cập nhật (2026-12-09, người dùng chọn)
- Android KHÔNG có thanh tab kiểu PC: chỉ một thanh mảnh trên cùng gồm ô Tìm nhanh (chung mọi trang) + logo nguồn truyện ở góc phải (chỉ trang Khám phá / Theo dõi, chạm = đổi nguồn). Không chấm Mini / Cấu hình / chấm trang, không nút cửa sổ. Giữ thanh phát ở đáy. Ảnh PC người dùng gửi chỉ để tham khảo bố cục 4 trang (Đang phát, Thư viện, Khám phá, Theo dõi). Đổi trang bằng vuốt ngang (v0.8.48, chọn mặc định; người dùng chưa duyệt) hoặc chạm bìa thanh phát để mở Đang phát.
- Tự cập nhật: người dùng chọn cách 2 = app tự kiểm tra bản mới trên GitHub Releases và hiện nút cài (làm sau khi bố cục ổn; kèm sửa workflow đăng APK lên Releases). APK phải ký bằng đúng keystore cũ: từ v0.8.50 `debug.keystore` nằm trong repo (trước đó mỗi lần dựng tạo khóa mới, sai).
- (2026-12-09, v0.8.53, người dùng yêu cầu) ĐÍNH CHÍNH B23: Android CÓ lại viên thuốc 4 chấm trang (chạm = đổi trang) ở bên TRÁI ô Tìm nhanh; ô Tìm nhanh ngắn lại. Vuốt ngang đã được người dùng xác nhận dùng tốt (giữ). Vẫn không có chấm Mini / Cấu hình, không nút cửa sổ.

## B24. Android: COMIC lấy dữ liệu qua Worker (2026-12-09, v0.8.55)
- Android không có trình duyệt nhúng (B2: WebView2 chỉ Windows). Khi website chặn kết nối trực tiếp, bản Android lấy dữ liệu qua Cloudflare Worker của người dùng (`src/platform/proxy.rs`, route /api/p và /api/h). Đây là ngoại lệ CHỈ cho Android; PC giữ nguyên trình duyệt nhúng. Không dùng Worker cho việc cần đăng nhập cho tới khi người dùng yêu cầu. Địa chỉ Worker = biến GitHub WORKER_URL (B22).

## B25. Nhạc Google Drive (2026-12-09, người dùng yêu cầu; A5)
- Điện thoại ít dung lượng: nghe TRỰC TUYẾN từ thư mục Drive chia sẻ công khai bằng khóa Drive API, KHÔNG lưu file nhạc về máy (chỉ cache danh sách bài + bìa thu nhỏ theo B3.8). Code: src/library/gdrive.rs. Bài Drive: `gd://<fileId>/<tên>`; không soi phổ / không sửa tag (Cần tải cả file).
- Khóa Drive KHÔNG ghi vào mã nguồn / tài liệu (zip đưa lên GitHub): PC nhập ở Cài đặt > Thư viện nhạc; Android lấy từ Secret DRIVE_KEY và Variable DRIVE_FOLDER lúc dựng APK.

## B26. Android: đăng nhập website bằng mã 8 số từ PC (2026-12-10, người dùng yêu cầu)
- Bổ sung B24 (giữ nguyên làm lịch sử): người dùng đã yêu cầu đăng nhập trên điện thoại. PC tạo mã 8 số (Worker /api/link, KV HIST, 10 phút, dùng 1 lần), điện thoại nhập mã; app giữ mã đăng nhập và gửi header x-auth cho Worker. Mã đăng nhập KHÔNG ghi vào tài liệu / log. Đăng nhập trình duyệt nhúng vẫn chỉ trên Windows.


## B27. Android: liên kết MỘT lần, không nhập mã lại (2026-12-10, người dùng chọn hướng A)
- Bổ sung B26 (giữ nguyên làm lịch sử): mã 8 số chỉ dùng để LIÊN KẾT lần đầu (hết hạn 1 giờ, dùng 1 lần). PC tạo khóa liên kết riêng (data/link_key.txt); Worker giữ mã đăng nhập mới nhất theo khóa 90 ngày (`sess:<khóa>`). PC đã đăng nhập tự đẩy mã mới lên mỗi lần mở app; điện thoại hết hạn thì tự lấy lại, không nhập mã. Khóa và mã đăng nhập KHÔNG ghi vào tài liệu / log.
- Giới hạn đã biết: nếu PC lâu ngày không mở và mã đăng nhập website hết hạn thì điện thoại phải chờ PC mở lại. Đăng nhập Google ngay trên điện thoại (không PC) chưa làm (Google chặn cửa sổ nhúng); người dùng chọn A.

## B28. Android: trình đọc và lưới (2026-12-10, người dùng yêu cầu)
- Android: trang đọc khít bề ngang màn hình; chấm tròn góc phải chạm để mở danh sách chương, chạm lần nữa để tắt (không dùng rê chuột); Khám phá và Theo dõi luôn 3 bìa một hàng. PC giữ nguyên.

## B29. Android: nút Back và làm mới bằng đè giữ (2026-12-10, người dùng yêu cầu)
- Nút Back hệ thống = Esc (đóng đúng MỘT bảng mở sau cùng, B12.2); không còn bảng nào thì = Backspace (về trang đã xem trước, B12.3). Bảng mới dùng `esc::hit` là tự nhận Back.
- Khám phá / Theo dõi: danh sách ở đầu, đè giữ ngón tay đứng yên 3 giây = F5 (B13). Chỉ Android.

## B30. Đồng bộ PC <-> điện thoại (2026-12-10, người dùng yêu cầu)
- Lịch sử đọc (chương đã đọc) và Theo dõi của app PC và điện thoại phải giống nhau, KHÔNG phụ thuộc website (bổ sung B12.4: website vẫn là nguồn thêm / bớt truyện, nhưng hai máy tự đồng bộ với nhau qua Worker, comic/devsync.rs). Dùng chung khóa liên kết B27. Chương đã đọc gộp theo HỢP; Theo dõi: bản đổi mới hơn thắng. Tính năng COMIC mới có dữ liệu người dùng phải cân nhắc đưa vào khối devsync. Chỉ Góc Truyện.
- Giao diện điện thoại: bìa to, lề / khe hẹp (explore::LM, RM, PHONE_GAP).

## B31. Thanh tab PC, nút Đã đọc, đè giữ 1,5 giây (2026-12-10, người dùng yêu cầu)
- PC: BỎ viên thuốc 2 chấm (vàng Mini-Player, xanh dương Cấu hình) trên thanh tab, thay các chỗ ghi 2 chấm ở B4 / B6 / B8 (giữ nguyên làm lịch sử). Mini-Player = biểu tượng ở Thanh phát (khối `b.mini`, phím M). Cấu hình (3 ô lưu) = Cài đặt > CHUNG > Cấu hình, nút "Mở bảng Cấu hình". Viên thuốc chấm trắng dời sang đầu thanh; nguồn truyện (COMIC) đứng ngay sau viên thuốc; số phiên bản dời sang bên phải, kế nút thu nhỏ.
- Cả hai app: nút "Đọc từ đầu" phải bấm được (bản trước tắt nhầm); thêm nút "Đã đọc" ở cửa sổ truyện: (1) đã đọc đến chương mới nhất hiện có, (2) đã đọc đến chương chọn (bấm chương trong danh sách). Đánh dấu đồng bộ PC <-> điện thoại như B30; website chỉ được báo chương cuối.
- Android: đè giữ ở đầu danh sách = làm mới giảm từ 3 giây xuống 1,5 giây (B29), áp dụng thêm cho Trình đọc (tải lại hình chương) và Thư viện nhạc (quét lại). Bấm một truyện ở Theo dõi = đọc tiếp ngay từ chương đang đọc gần nhất (chưa đọc gì thì chương đầu). Điều này THAY "3 giây" ở B29.

## B32. Đính chính B31 (2026-12-10, v1.1.13, người dùng yêu cầu)
- HỦY "bấm truyện Theo dõi = đọc tiếp" của B31 (về như trước: bấm mở cửa sổ truyện). Mã `open_resume` còn trong detail.rs nhưng không ai gọi.
- Android: khung đăng nhập điện thoại có ở CẢ Khám phá và Theo dõi; đã đăng nhập thì ẨN (không còn dòng "Đã đăng nhập website..." và nút Đăng xuất), chỉ báo "Đã đăng nhập." vài giây sau khi vừa đăng nhập. Khung đăng nhập hiện thì viên thuốc tiến độ tải KHÔNG vẽ (không chồng nhau).
- Đè giữ làm mới (hold.rs): đếm từ lúc chạm ở đầu danh sách; tay trượt đi đâu cũng KHÔNG reset thanh tiến độ, chỉ nhấc tay mới hủy; đủ 1,5 giây là làm mới.
- Cả hai app: bỏ vạch đen / viền đậm trước khung chương; chương đã đọc chỉ mờ đi, chương chưa đọc bình thường.

## B33. Nhạc Drive: đọc lỗi không được nhớ, thanh tua (2026-12-10, v1.1.14, người dùng yêu cầu)
- KHÔNG lấy tag từ tên file (người dùng không đổi tên file theo "Nghệ sĩ - Tên bài"): tag chỉ đọc từ metadata trong file; không đọc được thì giữ như cũ (tên bài = tên file, "Không rõ nghệ sĩ"). Thay vì đoán, bài Drive đọc lỗi (thời lượng 0) PHẢI được quét lại ở lần quét sau, không được nhớ mãi là "không có tag" (bổ sung B3.10; chỉ áp dụng bài Drive).
- Bài Drive tải qua nhiều đường theo thứ tự; bị chặn (403...) thì sang đường kế. Thanh tua: chưa biết thời lượng thì thanh ở 0, không tua, số cuối `--:--`; không bao giờ hiện 100% giả.

## B34. Danh mục nhạc PC -> điện thoại (2026-12-10, v1.1.15, người dùng chọn)
- Lý do: điện thoại dò từng bài trên Drive thì chậm và bị Google chặn (403) nên thiếu tag, bìa, thời lượng. Thư mục nhạc trên PC chính là thư mục Drive đồng bộ, nên PC đọc tag + bìa 256 px + thời lượng MỘT lần rồi gửi lên Worker (`/api/cat?k=<khóa liên kết>`, KV `cat:<k>`, tối đa 20 MB); điện thoại tải danh mục, khớp bài Drive theo TÊN FILE + DUNG LƯỢNG và dùng luôn, KHÔNG dò Drive. Bài không có trong danh mục vẫn dò như B25 / B33. Chỉ gửi lại khi chữ ký (tên + dung lượng + ngày sửa) đổi (B3.8, B3.10). Code: src/library/musiccat.rs. Không đổi B25 (nghe trực tuyến từ Drive).

- (v1.1.16, người dùng yêu cầu) Việc chạy nền lâu / có thể lỗi âm thầm (như gửi danh mục B34) PHẢI có dòng trạng thái + tiến độ + lý do lỗi hiện trong app (Cài đặt, khu của tính năng đó) và nút chạy lại; không để người dùng phải tự đoán qua file.

## B35. Nhạc Drive: bắt đầu phát nhanh, tua MP3, bìa (2026-12-10, v1.1.17, người dùng yêu cầu)
- Bìa bài Drive KHÔNG được ghi nhớ "không có bìa" ra đĩa (danh mục có thể chưa nạp kịp); danh mục đã lưu nạp ngay khi mở app (`musiccat::load_saved`).
- Phát MP3 Drive: bỏ qua thẻ ID3 đầu file (bìa vài MB) và lấy dung lượng từ danh mục để vào bài ngay; tua MP3 Drive = mở lại từ byte ước tính (tỉ lệ dung lượng, lệch vài giây với VBR), không tua bằng giải mã từ đầu. FLAC / M4A giữ cách cũ. Code: gdrive.rs (`HttpRange::open`, `fast_seek`, `open_media_seek`), engine.rs.

## B36. Nhạc Drive: bộ đệm đoạn và số liệu tải (2026-12-10, v1.1.18, người dùng yêu cầu)
- `HttpRange` giữ 3 đoạn đã tải gần nhất (tua lại / nhảy giữa đầu và cuối file không tải lại); chỉ tải trước đoạn kế khi đọc tuần tự; M4A / MP4 tải song song phần cuối file (bảng moov) ngay khi mở; đường tải dùng được gần nhất được nhớ chung cho các bài sau (`GOOD`). Cài đặt > Thư viện nhạc hiện dòng số liệu `gdrive::stats()` để đo mạng. Mọi thay đổi tốc độ sau này PHẢI đối chiếu dòng số liệu này, không đoán.

## B37. Build Android tự chạy (2026-12-10, v1.1.19, người dùng yêu cầu)
- Quy trình người dùng: GitHub Desktop (repo jk-music-comic, nhánh main): Commit với tên `uN` (số lượt, ví dụ u44) rồi Push origin. `.github/workflows/android.yml` tự chạy khi tên commit bắt đầu bằng `u` + số hoặc `u-` (không phân biệt hoa thường); tên commit khác thì không build Android. Vẫn bấm tay được ở tab Actions. Người dùng chỉ còn mở app Android bấm cập nhật.

## B38. Nhạc Drive mượt như nghe trực tuyến (2026-12-10, v1.1.20, người dùng yêu cầu)
- Mục tiêu người dùng: mở bài, chuyển bài, tua phải mượt như app nghe nhạc trực tuyến; bản 1.1.18 mở bài ~6 giây và khựng mỗi 3-4 giây (nghi: file ALAC bitrate cao, mỗi lượt tải 1 MB chỉ đủ ~3-4 giây nhạc, tải tuần tự một đoạn).
- `HttpRange`: đoạn 512 KB, tải trước 5 đoạn kế SONG SONG (`PREFETCH`); giữ tối đa 12 đoạn đã tải. `gdrive::warm(path)`: khi bài hiện tại phát quá 8 giây, tải sẵn đầu bài kế (và cuối file nếu M4A) vào kho 2 bài; `player.rs maybe_preload` gọi. Cần dòng số liệu `gdrive::stats()` (Cài đặt) để biết tốc độ mạng thật: nếu MB/giây thấp hơn bitrate file thì không bộ đệm nào cứu được, phải dùng cách khác (bộ nhớ tạm trên đĩa / nhạc chép về máy).

## B39. Bluetooth, số liệu Drive trên điện thoại, danh sách bài hai dòng (2026-12-10, v1.2.0, người dùng yêu cầu)
- SAI LẦM đã nhận: v1.1.18 / v1.1.20 bảo người dùng xem số liệu Drive ở "Cài đặt, Thư viện nhạc", nhưng ĐIỆN THOẠI KHÔNG CÓ Cài đặt (menu Cấu hình chỉ có trên thanh tab PC). Mọi hướng dẫn thao tác trên điện thoại PHẢI đối chiếu code giao diện điện thoại trước khi viết, không đoán. Số liệu Drive nay hiện ở dòng nhỏ phía trên tiêu đề cột của danh sách Bài hát (Android).
- Android: nối tai nghe Bluetooth làm luồng âm thanh đứng (vị trí kẹt 0:00): engine.rs có bộ canh: đang phát mà vị trí đứng yên quá 4 giây và KHÔNG phải đang chờ tải đoạn nhạc (`gdrive::busy()`) thì mở lại luồng ra rồi phát tiếp đúng vị trí. Nguyên nhân gốc (cpal / oboe báo lỗi thiết bị): Chưa xác minh.
- Danh sách bài hát khi hàng hẹp (< 520, điện thoại): bìa 46 sát lề trái (lề 4), tên bài dòng trên, ca sĩ dòng dưới, bỏ cột Album; tiêu đề cột TÊN BÀI / CA SĨ đặt cạnh nhau (bấm để xếp). Code: lib_views.rs `SongCols`.

## B40. Nhạc lưu về máy điện thoại, lưới Nghệ sĩ 3 cột (2026-12-10, v1.2.1, người dùng yêu cầu)
- Người dùng chọn lưu thoải mái dung lượng (~9 GB). Android tự chép toàn bộ nhạc Drive về bộ nhớ app (`src/library/offline.rs`), đồng bộ mỗi lần quét: bài mới tải thêm, bài bị xóa / đổi trên Drive thì xóa / tải lại. Bài đã lưu phát từ máy (tua tức thì); bài chưa lưu vẫn nghe trực tuyến. Chỉ Android; PC không tải. Không có tùy chọn Wi-Fi (chưa làm, phải ghi rõ khi báo cáo).
- Lưới Nghệ sĩ: màn hẹp (< 560) luôn 3 nghệ sĩ / hàng; PC giữ lưới tự chia cột.

## B41. Mọi yêu cầu hiện tại là cho Android (2026-12-10, người dùng nhắc)
- Từ đầu tới giờ các yêu cầu giao diện người dùng gửi là cho ĐIỆN THOẠI (Android). Sửa giao diện chỉ áp dụng Android (`cfg!(target_os = "android")`), giữ nguyên PC, trừ khi người dùng nói rõ là PC.

## B42. Lưu nhạc về máy: tải liền mạch, ưu tiên bài đang nghe; vuốt bìa đổi bài (2026-12-10, v1.2.14, người dùng yêu cầu)
- Người dùng: tải chậm và kém ổn định hơn tải thẳng từ Drive; tua bài chưa lưu bị giật. offline.rs nay tải MỖI BÀI bằng MỘT kết nối liền mạch tới hết file (`gdrive::stream_to`, như trình duyệt), đứt thì tải tiếp từ chỗ đã có; bỏ cách chia đoạn 2 MB song song (B40 cũ). Bài đang nghe trực tuyến mà chưa lưu được tải TRƯỚC (`gdrive::playing_id`) và không nhường mạng. Tua mượt chỉ chắc chắn khi bài đã lưu về máy.
- Android, trang Đang phát: vuốt ảnh bìa sang trái = bài kế, sang phải = bài trước; vuốt trên bìa không đổi trang (`phone_now::in_cover`).

## B43. Vòng xoay bìa, bìa nét, lời trên nền, Nghệ sĩ điện thoại (2026-12-10, v1.2.15, người dùng yêu cầu)
- Đang phát điện thoại: kéo bìa = CẢ dải bìa (trước, giữa, kế) chạy theo ngón tay như xoay quả địa cầu, bìa kế trượt vào giữa; thả quá 1/4 hoặc vuốt nhanh thì đổi bài, thả nhẹ thì trôi êm về chỗ. THAY cách vuốt ở B42.
- Bìa lớn điện thoại 768 px; bài Drive chưa lưu thì đọc bìa gốc ở đầu file (MP3 thẻ ID3, FLAC), không tải cả bài (`gdrive::head_bytes`). M4A vẫn dùng bìa 256 px của danh mục.
- Lời bài hát điện thoại không có dải mờ / khung xám, chữ chạy thẳng trên nền.
- Thông tin nghệ sĩ (tiểu sử, sự nghiệp, thông tin) PC gửi kèm danh mục (trường `i`), điện thoại dùng khi máy chưa có. Trang Nghệ sĩ điện thoại xếp dọc, lề hẹp, không khung xám.
- Bìa nhỏ bài Drive làm lại khi dung lượng file trong danh mục đổi (sửa tag trên PC).

## B44. Dịch vụ nền Android (2026-12-10, v1.2.16, người dùng yêu cầu)
- Nguyên nhân tắt màn hình / ẩn app thì Drive ngừng tải: app chỉ có khóa thức CPU + Wi-Fi, KHÔNG có dịch vụ nền nên Android cắt mạng / cho ngủ. Nay có `java/com/justk/rs/KeepAlive.java` (foreground service, kiểu mediaPlayback + dataSync, thông báo cố định "JUST.K đang chạy nền", kênh justk_bg, id 7100), bật / tắt cùng khóa thức (`wake::set`: đang phát hoặc đang lưu nhạc).
- cargo-apk không khai báo được <service>: android.yml vá AndroidManifest.xml do cargo-apk sinh ra (thêm quyền FOREGROUND_SERVICE*, thẻ service), dịch lại bằng aapt rồi thay vào APK trước khi ký. Không thấy manifest thì build dừng báo lỗi.
- Máy Xiaomi / Oppo vẫn có thể diệt app: người dùng chỉnh Pin = Không hạn chế.

## B45. Xác thực Hi-Res từ Mornye (2026-12-11, v1.3.0, người dùng duyệt "làm đi")
- Được chép mã Mornye (GPL-3.0) như MotlySCL (B2), ghi nguồn THIRD_PARTY_NOTICES.md + đầu file. Thư viện claxon 0.4.3, md-5 0.11 ĐÃ DUYỆT, chỉ dùng cho src/audio/hires. Tính năng tải nhạc của Mornye: CHƯA làm (người dùng: "tính sau"; B1 vẫn ghi BỎ tải nhạc).
- Thứ tự đã chốt: (1) Xác thực Hi-Res [v1.3.0: thẻ ở tab Thông tin], (1b) kiểm tra hàng loạt trong Thư viện, (2) Quét ReplayGain EBU R128, (3) Android AAudio Exclusive. Mỗi lượt một bước.

- (2026-12-11, v1.3.4, người dùng giao Claude chọn) Duyệt thư viện `ebur128` 0.1 (MIT) CHỈ để đo LUFS / đỉnh thực (src/audio/loud.rs). Không làm phổ đồ từng kênh.

## B46. Tab Thông tin (2026-12-11, v1.3.7, người dùng yêu cầu)
- Thẻ "Xác thực chất lượng Hi-Res" đứng ĐẦU tab Thông tin. Tab có khu cỡ chữ + độ đậm riêng (f.fsninfo) trong Tùy chỉnh giao diện của trang Đang phát; mọi chữ trong loud_view.rs phải nhân theo `fz`. Kết quả mỗi bài lưu ra đĩa (hirescache) và được tính sẵn ngầm khi bài bắt đầu phát, để mở tab không phải chờ.

## B47. Đợt 2 tab Thông tin làm theo bước nhỏ (2026-12-11, người dùng yêu cầu)
- Người dùng: bản trước làm cả đợt một lượt nên hết token, không giao được file; "chia việc ra mà làm". Phổ đồ / Đường cong phổ / Phân bổ bit của app cũ làm MỖI LƯỢT MỘT NHÓM NHỎ, lượt nào cũng phải giao được update.py (như B19, thay cho "gom 4-5 việc" ở B6 riêng cho phần này). Bước 1 (v1.3.8): file ALAC / M4A hiện đủ thông tin + khung xác nhận Hi-Res cạnh tiêu đề + khung / màu phổ đồ. Bước 2: ba tab con Phổ đồ / Đường cong phổ / Phân bổ bit + nút Phóng to / Phân tích lại (ảnh app cũ người dùng đã gửi, xem HANDOFF).
- File không phải FLAC / WAV (ALAC, AAC, MP3...) chỉ có thông số khai báo + cutoff ước tính từ phổ đồ; thẻ ghi rõ "chưa kiểm tra sâu", không kết luận MD5 / bit thật / dấu vết nén khi chưa đo.
- (2026-12-11, v1.3.9, người dùng yêu cầu) Phổ đồ nằm TRONG tab con "Phổ đồ", bấm vào mới hiện; mặc định ẩn cả ba tab con.
- (2026-12-11, v1.3.10) KHÔNG tự phân tích Hi-Res cả thư viện (tốn CPU khi đứng yên); chỉ phân tích bài đang phát hoặc đang xem.
- (2026-12-11, v1.3.11, người dùng cho phép; thay dòng v1.3.10) PC được quét Hi-Res cả thư viện MỘT lần mỗi bài, lưu hirescache, gửi kết quả sang điện thoại kèm danh mục B34; tạm nghỉ khi đang phát.

## B48. Kho tiện ích (Extension Repository) (2026-12-11, v1.3.12, người dùng yêu cầu)
- Giai đoạn này CHỈ làm bộ máy quản lý chung (src/extensions/, giao diện ở Cài đặt > TIỆN ÍCH > Kho tiện ích). KHÔNG làm tính năng riêng của bất kỳ tiện ích nào, KHÔNG chạy mã tiện ích, KHÔNG tự tìm / thêm / tích hợp tiện ích cụ thể. KHÔNG hardcode địa chỉ kho, danh sách tiện ích hay nguồn: app không kèm kho nào, người dùng tự dán địa chỉ.
- Cài đặt = tải gói, kiểm tra SHA256 (bắt buộc; kho không có SHA256 hợp lệ thì không cài), lưu nguyên gói vào extensions/installed/<id>/<phiên bản>/. Chưa giải nén / chạy gói (việc của giai đoạn sau, theo loại tiện ích). Chỉ nhận địa chỉ https (http chỉ cho localhost).
- Ổn định: trạng thái ghi nguyên tử (file tạm + đổi tên) kèm bản sao state.json.prev; file hỏng thì đổi tên giữ lại, không xóa; chưa nạp an toàn thì KHÔNG ghi đè. Cập nhật: cài bản mới xong và lưu trạng thái xong mới xóa bản cũ. Gỡ tiện ích / xóa kho cần xác nhận; xóa kho không gỡ tiện ích đã cài.
- Việc mạng / đĩa chạy luồng nền, chỉ làm khi người dùng bấm (không tự kiểm tra định kỳ, B3.1); registry và biểu tượng cache ra đĩa (B3.8); danh sách ảo hóa; texture biểu tượng tối đa 200 và xả khi đóng Cài đặt (B3.3).
- (v1.3.12, CẦN NGƯỜI DÙNG DUYỆT) thêm thư viện `sha2` 0.10 (MIT/Apache-2.0) CHỈ để băm SHA256 trong src/extensions; đã có sẵn trong Cargo.lock nên không tải thêm gì. Không duyệt thì gỡ dòng sha2 ở Cargo.toml và src/extensions.
