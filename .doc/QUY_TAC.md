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

## B2. Công nghệ (lấy cách làm của MotlySCL, KHÔNG chép mã)
- Giao diện: `egui` + `egui_glow` (OpenGL) + `winit` + `glutin`. KHÔNG WebView, KHÔNG Tauri, KHÔNG Electron, KHÔNG HTML/CSS/JS.
- Âm thanh: `rodio` / `symphonia` (giải mã), `cpal` (thiết bị). Cần thêm FLAC / AAC-M4A / ALAC / WAV: Cần kiểm tra tính năng bật trong Cargo.toml. EQ, ReplayGain, crossfade, gapless: tự viết nguồn âm (Source) tùy biến.
- Mạng: `reqwest` (rustls) + `tokio`. Ảnh: `image` + cache LRU (`lru`). Cấu hình: `serde_json` + `directories`. Windows: `souvlaki` (phím media), `tray-icon` (khay), `windows-sys`.
- Giấy phép: MotlySCL là GPL-3.0. Người dùng quyết định KHÔNG dùng mã MotlySCL, chỉ lấy cùng công nghệ => không chép file / hàm từ MotlySCL. Mỗi thư viện thêm vào phải ghi giấy phép (THIRD_PARTY_NOTICES.md) và không được thêm ngoài danh sách B2 khi chưa duyệt.
- Build: GitHub Actions (cargo build --release, Windows). Claude không biên dịch ra .exe Windows trong phiên chat (Chưa xác minh môi trường cargo của Claude): phải kiểm tra cú pháp bằng `cargo check` nếu có, nếu không ghi rõ "chưa biên dịch".

## B3. Quy tắc hiệu năng (bắt buộc, thay cho B7 của bản web)
1. Vẽ theo yêu cầu: chỉ `request_repaint` khi có thay đổi (phát nhạc thì ~4-10 lần/giây cho thanh tiến độ, đứng yên / ẩn cửa sổ / thu nhỏ thì 0). KHÔNG vòng lặp vẽ liên tục 60 khung/giây.
2. Danh sách và lưới dài PHẢI ảo hóa (`ScrollArea::show_rows` / `show_viewport`): chỉ dựng thẻ đang nhìn thấy cộng vài hàng đệm.
3. Ảnh: giải mã ở luồng nền, thu nhỏ đúng cỡ hiển thị (bìa lưới tối đa ~2x cỡ ô, thumbnail danh sách ~112 px), cache LRU có TRẦN dung lượng (đặt trong cấu hình), trả texture khi ra khỏi vùng nhìn. Không giữ ảnh gốc trong RAM.
4. Không cấp phát / format chuỗi trong vòng vẽ mỗi khung hình khi dữ liệu không đổi (cache chuỗi đã định dạng, ví dụ thời lượng).
5. Không có animation vô hạn, không hiệu ứng chớp tắt, không bóng / mờ nhiều lớp. Chuyển động chỉ khi người dùng thao tác và có thiết lập tắt (A5).
6. Việc nặng (quét thư viện, đọc tag, soi phổ, mạng) chạy luồng nền, gửi kết quả qua kênh (`crossbeam-channel`); luồng giao diện không chờ I/O.
7. Mỗi lượt giao ghi một dòng "Ảnh hưởng CPU / RAM" vào TIEN_DO_FIX.md; nếu đụng mục 1-4 thì hướng dẫn thử có bước đo Task Manager (đứng yên, phát nhạc, cuộn Thư viện, cuộn Khám phá).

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
- Phiên bản ghi ở `Cargo.toml` + hiện cạnh logo, dạng X.Y.Z; Z tối đa 20 rồi tăng Y, Y tối đa 9 rồi tăng X (như luật bản cũ). Bản khởi đầu 0.0.1.
- Mỗi lượt giao: CHỈ MỘT file `update.py` (người dùng bỏ vào thư mục gốc dự án `justk-rs`, bấm đúp: nó ghi đè các file thay đổi rồi tự tạo `ma_nguon_justk_rs_V<phiên bản>.zip` vào `D:\Tools\Script` (nếu không có thư mục đó thì ra Desktop), loại `target/`, `data/`, `.git/`); không gửi zip hay file lẻ khác. Người dùng không rành GitHub: hướng dẫn từng bước bằng GitHub Desktop khi cần build; cập nhật BAN_DO_APP, CAU_TRUC, TIEN_DO_FIX (nối thêm), HANDOFF (ghi đè) theo Phần A. App mới là app RIÊNG với dữ liệu riêng; KHÔNG đọc / ghi `data/` của app JUST.K cũ (app cũ giữ nguyên, không xóa). Không bao giờ xóa hay ghi đè dữ liệu người dùng của chính app mới khi chưa xác nhận.
- Mỗi lượt gom 2-3 việc vừa đủ; "tiếp tục" = làm bước kế tiếp trong HANDOFF; xong thì dừng, báo cáo ngắn, chờ chỉ đạo. Chỉ coi là xong khi người dùng thử trên Windows và xác nhận.

## B7. Quyết định của người dùng (2026-12-05)
- Dựng lại từ đầu bằng công nghệ của MotlySCL (Rust native, egui), không dùng app MotlySCL làm sườn, giao diện theo app JUST.K hiện tại.
- Bỏ: tải nhạc (Telegram), hiệu ứng chớp tắt, 3D, Fluid, Mica. Giữ nền xám trong (không cần blur / xuyên suốt).
- Đã chốt 2026-12-05: GIỮ Sửa tag, Soi phổ lossless, Cắt, Ghép, Sắp xếp thư viện, Thể loại, Lời / Karaoke, Trung tâm âm thanh (EQ, ReplayGain, Crossfade, Gapless, đổi thiết bị). BỎ: phổ tần trực tiếp, trang Lịch sử, Worker / điện thoại / Android. Tạm chỉ làm bản PC. Đăng nhập COMIC hoãn đến khi bản PC ổn định. Phím số 1-6 theo 6 chấm, 7 = Công cụ. App riêng, dữ liệu riêng.
