# ICON VÀ TOOLTIP CỦA JUST.K (trích từ app cũ, làm chuẩn cho bản Rust)

- (v1.3.6) Nút "So sánh với file khác": "Canh khớp một bản khác của bài này rồi trừ nhau để xem khác ở đâu".

- (v1.3.2) Điện thoại, nút "Thông tin" (kế Lời bài hát): "Thông tin bài và xác thực Hi-Res". Nút "Kiểm tra lại": "Đọc lại toàn bộ file (FLAC / WAV)".

Nguồn: `web/src/index_shell.html`, `web/index.html`, `web/js/**` của bản web 3.3.11, trích tự động bằng cách quét SVG `id="i-..."` và thuộc tính `title=`. Cần kiểm tra: tooltip tạo động bằng mã (ghép chuỗi) không quét được; khi dựng từng trang phải đối chiếu lại với app cũ.

## 1. Bộ icon SVG nét đơn (56 icon, cùng màu chữ, không emoji)

| ID cũ | Ý nghĩa | Trạng thái |
|---|---|---|
| `i-alert` | Cảnh báo | Giữ |
| `i-b-next` | Bài kế (thanh phát) | Giữ |
| `i-b-prev` | Bài trước (thanh phát) | Giữ |
| `i-b-rep` | Lặp lại (thanh phát) | Giữ |
| `i-b-rep1` | Lặp một bài (thanh phát) | Giữ |
| `i-b-shuf` | Ngẫu nhiên (thanh phát) | Giữ |
| `i-b-vol` | Âm lượng (thanh phát) | Giữ |
| `i-back` | Quay lại | Giữ |
| `i-check` | Dấu chọn / xong | Giữ |
| `i-chev-l` | Mũi tên trái | Giữ |
| `i-chev-r` | Mũi tên phải | Giữ |
| `i-clock` | Đồng hồ / thời gian | Giữ |
| `i-cut` | Cắt nhạc | Giữ |
| `i-dl` | Tải xuống | BỎ |
| `i-dot` | Chấm điều hướng | Giữ |
| `i-edit` | Sửa | Giữ |
| `i-fullscreen` | Toàn màn hình | Giữ |
| `i-gear` | Cài đặt | Giữ |
| `i-globe` | Website / nguồn | Giữ |
| `i-heart` | Đã thích | Giữ |
| `i-history` | Lịch sử | BỎ |
| `i-home` | Trang chủ | Giữ |
| `i-lib` | Thư viện | Giữ |
| `i-link` | Liên kết | Giữ |
| `i-list` | Danh sách | Giữ |
| `i-mixer` | Trung tâm âm thanh / Equalizer | Giữ |
| `i-next` | Kế tiếp | Giữ |
| `i-note` | Đang phát (nốt nhạc) | Giữ |
| `i-org` | Sắp xếp thư viện | Giữ |
| `i-paste` | Dán | Giữ |
| `i-pause` | Tạm dừng | Giữ |
| `i-play` | Phát | Giữ |
| `i-plist` | Danh sách phát | Giữ |
| `i-plus` | Thêm | Giữ |
| `i-prev` | Trước | Giữ |
| `i-reload` | Tải lại | Giữ |
| `i-repeat` | Lặp lại | Giữ |
| `i-repeat1` | Lặp một bài | Giữ |
| `i-reset` | Đặt lại mặc định | Giữ |
| `i-reveal` | Mở thư mục chứa file | Giữ |
| `i-save` | Lưu | Giữ |
| `i-search` | Tìm kiếm | Giữ |
| `i-send` | Gửi | Giữ |
| `i-shelf` | Thư viện nhạc (kệ) | Giữ |
| `i-shuffle` | Trộn / ngẫu nhiên | Giữ |
| `i-side` | Thanh bên | BỎ |
| `i-speaker` | Loa / thiết bị | Giữ |
| `i-stop` | Dừng | Giữ |
| `i-tag` | Sửa tag | Giữ |
| `i-toc` | Mục lục / danh sách chương | Giữ |
| `i-trash` | Xóa | Giữ |
| `i-undo` | Hoàn tác | Giữ |
| `i-user` | Nghệ sĩ / người dùng | Giữ |
| `i-vol` | Âm lượng | Giữ |
| `i-wrench` | Công cụ | Giữ |
| `i-x` | Đóng | Giữ |

## 2. Tooltip (306 chuỗi); cột "Trạng thái": BỎ = thuộc tính năng đã quyết định bỏ, (đã chốt 2026-12-05: các mục từng XÁC NHẬN nay là Giữ, trừ phổ tần trực tiếp, trang Lịch sử, Worker / điện thoại = BỎ)


### Khung app / thanh tab / thanh phát / hộp thoại (index.html)

| Tooltip | Trạng thái |
|---|---|
| Bấm để chuyển MUSIC / COMIC (Tab, F1, F2) | Giữ |
| Đang phát: bài đang phát, lời bài hát, bài tiếp theo và phổ tần | BỎ |
| Lịch sử: thống kê nghe nhạc (bên trái) và truyện đã đọc (bên phải) | BỎ |
| Hiện các icon trên thanh tab (rê chuột vào để xem nhanh, bấm để giữ hiện) | Giữ |
| Thư viện nhạc: duyệt, tìm kiếm và phát toàn bộ bài hát | Giữ |
| Nghệ sĩ: xem tất cả nghệ sĩ dạng ảnh tròn, bấm để mở trang nghệ sĩ | Giữ |
| Danh sách phát: xem tất cả danh sách phát dạng ảnh bìa, bấm vào để mở | Giữ |
| Cài đặt: thư mục nhạc và đường dẫn ffmpeg | Giữ |
| Cài đặt Reader và nguồn truyện | Giữ |
| Tìm nhanh bài hát, nghệ sĩ, album | Giữ |
| Theo dõi: truyện đang theo dõi, chương mới và tiến độ đọc (mở COMIC) | Giữ |
| Khám phá: tìm truyện theo tên hoặc xem truyện nổi bật của nguồn (mở COMIC) | Giữ |
| Mini-Player luôn nổi trên cùng (Ctrl+Alt+M) | Giữ |
| Thu nhỏ | Giữ |
| Phóng to | Giữ |
| Đóng | Giữ |
| Đồng hồ giờ hiện tại | Giữ |
| Cuộn sang trái | Giữ |
| Cuộn sang phải | Giữ |
| Thêm bài này vào mục Đã thích | Giữ |
| Thêm bài này vào một danh sách phát | Giữ |
| Mở thư mục chứa tệp nhạc này trong File Explorer | Giữ |
| Lời bài hát: lời chạy theo nhạc, bấm vào một dòng để tua tới đó | Giữ |
| Tiếp theo: 5 bài sắp phát, bấm vào một bài để phát ngay | Giữ |
| Xem phổ: báo cáo lossless và biểu đồ phổ tần của bài đang phát | BỎ |
| Sửa &amp; tìm lời bài hát (.lrc) | Giữ |
| Giảm độ trễ: lời hiện sớm hơn 0,1 giây (giữ Shift: 0,5 giây; giữ chuột để lặp) | Giữ |
| Độ trễ lời của bài này (được nhớ riêng cho từng bài) | Giữ |
| Tăng độ trễ: lời hiện muộn hơn 0,1 giây (giữ Shift: 0,5 giây; giữ chuột để lặp) | Giữ |
| Reset lời: đặt độ trễ về 0.0 giây và đồng bộ lại lời với vị trí đang phát | Giữ |
| Chế độ Karaoke Toàn màn hình (Esc để thoát) | Giữ |
| Quay lại các danh sách phát | Giữ |
| Xem thư viện theo album: lưới ảnh bìa, mỗi ô là một album | Giữ |
| Xem thư viện theo bài hát: danh sách từng bài | Giữ |
| Chọn cách sắp xếp danh sách bài hát | Giữ |
| Chế độ chọn nhiều: bấm từng bài để chọn / bỏ chọn (hoặc giữ Ctrl / Shift) | Giữ |
| Phát toàn bộ danh sách đang hiển thị, từ bài đầu tiên | Giữ |
| Phát ngẫu nhiên toàn bộ danh sách đang hiển thị | Giữ |
| Thu gọn / mở rộng sơ đồ thư mục | Giữ |
| Thu gọn / mở rộng cây danh sách phát | Giữ |
| Thêm tất cả bài đã chọn vào một danh sách phát | Giữ |
| Chọn tất cả bài đang hiển thị (Ctrl+A) | Giữ |
| Bỏ chọn tất cả bài và thoát chế độ chọn nhiều | Giữ |
| Sắp xếp theo tên bài (bấm lần nữa: giảm dần, lần nữa: về mặc định) | Giữ |
| Sắp xếp theo ca sĩ (bấm lần nữa: giảm dần, lần nữa: về mặc định) | Giữ |
| Sắp xếp theo album (bấm lần nữa: giảm dần, lần nữa: về mặc định) | Giữ |
| Sắp xếp theo định dạng (bấm lần nữa: giảm dần, lần nữa: về mặc định) | Giữ |
| Sắp xếp theo thời gian (bấm lần nữa: giảm dần, lần nữa: về mặc định) | Giữ |
| Cách sắp xếp album | Giữ |
| Chỉ hiện album của một thập niên | Giữ |
| Lọc album theo chất lượng: lossless (FLAC, ALAC, WAV...) hoặc lossy (MP3, M4A, AAC...) | Giữ |
| Ẩn / hiện số năm phát hành trên bìa album | Giữ |
| Kéo để đổi kích thước ô bìa album | Giữ |
| Chỉ mục A–Z: bấm một chữ để nhảy tới album bắt đầu bằng chữ đó | Giữ |
| Gõ để lọc danh sách nghệ sĩ theo tên | Giữ |
| Chọn cách sắp xếp nghệ sĩ | Giữ |
| Tạo danh sách phát mới | Giữ |
| Quay lại trang trước đó | Giữ |
| Ảnh nghệ sĩ | Giữ |
| Phát toàn bộ bài của nghệ sĩ này, từ bài đầu tiên | Giữ |
| Phát ngẫu nhiên toàn bộ bài của nghệ sĩ này | Giữ |
| Mở thư mục nhạc bên ngoài | Giữ |
| Nạp và chọn bài đang phát | Giữ |
| Tải lại toàn bộ thư viện | Giữ |
| Lọc theo kết quả Lossless, Không lời hoặc Không bìa | Giữ |
| Chọn tất cả / Bỏ chọn tất cả | Giữ |
| Quét Lossless hàng loạt | Giữ |
| Tạm dừng / tiếp tục quét | Giữ |
| Mở / đóng các công cụ xử lý hàng loạt cho các bài đang chọn | Giữ |
| Tải lời .lrc có mốc thời gian tự động cho các bài chọn | Giữ |
| Tải ảnh bìa từ 1200 trở lên cho các bài chọn (bỏ qua bài đã đủ kích thước) | Giữ |
| Điền thể loại cho cả thư viện từ iTunes / Deezer | Giữ |
| Quét & ghi thẻ ReplayGain | Giữ |
| So sánh phổ tần A/B giữa 2 bài chọn | BỎ |
| Nhập cụm chữ cần xóa khỏi tên bài đang chọn và ghi đè lên file nhạc | Giữ |
| Xóa kết quả Lossless của các bài đang chọn | Giữ |
| Quét lại và ghi đè kết quả Lossless đã lưu | Giữ |
| Thu gọn / mở rộng cây thư mục để lọc bài theo thư mục | Giữ |
| Xuất danh sách đang hiển thị ra CSV (mở bằng Excel) | Giữ |
| Xuất danh sách đang hiển thị ra trang HTML có sắp xếp cột | Giữ |
| Bấm để phóng to ảnh bìa | Giữ |
| Đổi ảnh bìa mới | Giữ |
| Xuất ảnh bìa ra file | Giữ |
| Tìm ảnh bìa Online (lấy ảnh lớn nhất, từ 1200 trở lên) | Giữ |
| Lưu thay đổi tag & ảnh bìa (Ctrl+S) | Giữ |
| Tách Nghệ sĩ & Tên bài từ tên file | Giữ |
| Xóa tag rác, (Official MV), [FLAC]... và ghi chú rác | Giữ |
| Đổi tên file các bài đang chọn thành “Nghệ sĩ - Tên bài” theo tag (có hỏi xác nhận) | Giữ |
| Nhập cụm chữ cần xóa khỏi tên bài | Giữ |
| Xóa cụm này khỏi tên bài đang chọn và ghi đè lên file nhạc | Giữ |
| Mở trình biên tập lời (.lrc) & gắn timestamp Karaoke | Giữ |
| Gửi sang tab Cắt nhạc | Giữ |
| Gửi các bài đang chọn sang trang Ghép nhạc | Giữ |
| Quét ReplayGain cho các bài đang chọn | Giữ |
| Kiểm tra Lossless chỉ cho các bài đang chọn | Giữ |
| Đo lại và ghi đè thông số ReplayGain hiện có | Giữ |
| Bấm để phóng to phổ tần | BỎ |
| Cắt một đoạn của bài hát thành tệp mới | Giữ |
| Ghép nhiều bài thành một file | Giữ |
| Chọn file nhạc để cắt | Giữ |
| Nạp bài đang phát vào trình cắt | Giữ |
| GIỮ chỉ đoạn đang chọn (bỏ phần ngoài) | Giữ |
| XÓA đoạn đang chọn (nối phần đầu và phần đuôi lại) | Giữ |
| Hoàn tác bước cắt gần nhất | Giữ |
| Về nguyên bài, xóa fade/tốc độ/âm lượng | Giữ |
| Nghe thử 5 giây ĐẦU của đoạn đang chọn (không đổi mốc cắt) | Giữ |
| Nghe thử 5 giây CUỐI của đoạn đang chọn (không đổi mốc cắt) | Giữ |
| Âm lượng nhỏ dần trong đoạn đang chọn (giữa hai tay nắm xanh và đỏ) | Giữ |
| Âm lượng lớn dần lại lên 100% trong đoạn đang chọn | Giữ |
| Chỉ có tác dụng khi còn từ 2 đoạn trở lên | Giữ |
| Lưu trực tiếp đè lên file nhạc đang cắt (giữ đúng định dạng gốc) thay vì tạo file mới | Giữ |
| Chọn một hoặc nhiều file nhạc để ghép | Giữ |
| Thêm bài đang phát vào danh sách ghép | Giữ |
| Thêm tất cả file nhạc trong một thư mục (sắp theo tên) | Giữ |
| Xóa toàn bộ danh sách | Giữ |
| Tải từ link YouTube / SoundCloud / Bandcamp bằng yt-dlp | Giữ |
| Tìm và tải FLAC lossless qua Bot Telegram | BỎ |
| Dán link từ Clipboard | Giữ |
| Chất lượng tải về (yt-dlp) | Giữ |
| Tải bằng yt-dlp và tự kiểm tra Lossless (Enter) | Giữ |
| Nhập API ID, API Hash và số điện thoại Telegram để kết nối tài khoản | BỎ |
| API ID của ứng dụng Telegram (chỉ gồm số) | BỎ |
| API Hash của ứng dụng Telegram | BỎ |
| Số điện thoại tài khoản Telegram, có mã quốc gia, ví dụ +84901234567 | BỎ |
| Lưu thông tin và đăng nhập Telegram; app sẽ hỏi mã OTP gửi về ứng dụng Telegram của bạn | BỎ |
| Chọn Bot Telegram tải nhạc | BỎ |
| Gửi yêu cầu cho Bot Telegram và tải FLAC (Enter) | BỎ |
| Thư mục lưu nhạc tải về | Giữ |
| Chọn thư mục tải về | Giữ |
| Mở thư mục tải về | Giữ |
| Nhật ký chi tiết của các tác vụ tải | Giữ |
| Hủy hàng đợi &amp; dừng tác vụ đang tải | Giữ |
| Thử lại tất cả các mục bị lỗi | Giữ |
| Dọn các mục đã xong / lỗi / hủy khỏi hàng đợi (không xóa file) | Giữ |
| Xóa lịch sử tải (không xóa file nhạc) | Giữ |
| Chọn thư mục nguồn | Giữ |
| Chọn thư mục đích | Giữ |
| Chọn mẫu sắp xếp nhanh | Giữ |
| Các biến: {artist} {title} {album} {year} {track} {main_artist} | Giữ |
| Di chuyển hay Sao chép file | Giữ |
| Xem trước đường dẫn mới (chưa sửa file) | Giữ |
| Thực hiện sắp xếp các file đã xem trước | Giữ |
| Khôi phục lại vị trí cũ của lần sắp xếp gần nhất | Giữ |
| Chọn thư mục cuối cho các bài đã tích | Giữ |
| Bỏ chọn tất cả | Giữ |
| Chọn tất cả | Giữ |
| Xem và đổi địa chỉ website truyện | Giữ |
| Thêm bài đang phát vào mục Đã thích | Giữ |
| Thêm bài đang phát vào một danh sách phát | Giữ |
| Phát ngẫu nhiên | Giữ |
| Bài trước (nếu đã phát quá 3 giây thì quay về đầu bài) | Giữ |
| Phát / Tạm dừng (phím Space) | Giữ |
| Bài kế tiếp | Giữ |
| Lặp lại | Giữ |
| Tắt / bật tiếng (bấm lần nữa để trả lại âm lượng cũ) | Giữ |

### Danh sách phát

| Tooltip | Trạng thái |
|---|---|
| Xóa danh sách phát này (không xóa tệp nhạc) | Giữ |

### Lời bài hát

| Tooltip | Trạng thái |
|---|---|
| Phóng to / thu nhỏ toàn màn hình thật | Giữ |
| Đóng Karaoke (Esc) | Giữ |
| Chạy thử từ dòng con trỏ | Giữ |

### COMIC (Khám phá, Theo dõi, Đọc truyện, bình luận, mini)

| Tooltip | Trạng thái |
|---|---|
| Lượt xem | Giữ |
| Nền Mica trong suốt theo theme của app | BỎ |
| Nền trắng khi đọc | Giữ |
| Tự nối chương sau khi cuộn tới cuối chương | Giữ |
| Địa chỉ Worker Cloudflare của bạn: lịch sử đọc dùng chung giữa app máy tính và điện thoại | BỎ |
| Xóa toàn bộ lịch sử đọc (không xóa danh sách theo dõi) | Giữ |
| Đóng cửa sổ (phím Esc) | Giữ |
| Đọc từ chương đầu tiên | Giữ |
| Mở hoặc đóng khung bình luận bên phải (Esc cũng đóng) | Giữ |
| Tải lại danh sách chương | Giữ |
| Chương trước (phím ←) | Giữ |
| Chương sau (phím →) | Giữ |
| Rê chuột vào để hiện miniplayer nhạc, bấm để ẩn hoặc hiện | Giữ |
| Quay lại trang truyện (phím Backspace) | Giữ |
| Về đầu trang | Giữ |
| Bìa bài đang phát | Giữ |
| Rê chuột vào đây để ẩn miniplayer (rê vào chấm bên cạnh để hiện lại) | Giữ |
| Bấm vào thanh để tua bài đang phát | Giữ |
| Phát / Tạm dừng | Giữ |
| Rê chuột vào để mở danh sách chương của truyện đang đọc (rê ra ngoài thì tự ẩn) | Giữ |
| Chọn nguồn phát: Music Library hoặc một danh sách phát | Giữ |
| Thoát chương, về trang truyện và về cửa sổ app (phím Esc hoặc Backspace) | Giữ |
| Bình luận tiết lộ nội dung truyện, bấm để xem | Giữ |
| Hiện các trả lời cũ hơn | Giữ |
| Thử tải lại bình luận | Giữ |
| Tải thêm bình luận | Giữ |
| Nhập bình luận (5–500 ký tự); cần đăng nhập goctruyentranh ở Cài đặt | Giữ |
| Gửi bình luận lên goctruyentranh | Giữ |
| Nhập nội dung trả lời (5–500 ký tự) | Giữ |
| Gửi trả lời | Giữ |
| Nền Mica trong suốt như giao diện app | BỎ |
| Nền trắng, khớp với nền ảnh truyện | Giữ |
| Kéo hết bình luận thì chương sau tự nối vào bên dưới, không cần bấm chuyển chương | Giữ |
| Dừng ở cuối chương; bấm mũi tên phải hoặc phím → để sang chương sau | Giữ |
| Đưa các thiết lập của khu vực này về mặc định | Giữ |
| Đóng bảng (Esc hoặc Shift + `) | Giữ |
| Giờ đọc gần nhất | Giữ |
| Hiện thêm lịch sử cũ hơn | Giữ |
| Quay về địa chỉ mặc định | Giữ |

### Thư viện nhạc

| Tooltip | Trạng thái |
|---|---|
| Chọn ngẫu nhiên 4 ảnh bìa khác cho danh sách này | Giữ |
| Thêm / bỏ khỏi mục Đã thích | Giữ |
| Bỏ lọc và quay lại trang Album | Giữ |
| Phát toàn bộ album, từ bài đầu tiên | Giữ |
| Phát ngẫu nhiên toàn bộ album | Giữ |
| Phát album này | Giữ |
| Xóa bộ lọc và quay lại danh sách đầy đủ | Giữ |

### Tải nhạc

| Tooltip | Trạng thái |
|---|---|
| Phát thử bài này | BỎ |
| Cắt nhạc: mở đúng file này trong tab Cắt nhạc | BỎ |
| Gửi sang Tab Sửa tag | BỎ |
| Mở thư mục chứa file | BỎ |
| Xóa khỏi lịch sử | BỎ |
| Hủy mục này | BỎ |
| Thử tải lại mục này | BỎ |
| Bỏ khỏi danh sách | BỎ |
| Hủy yêu cầu này (cũng bấm nút Cancel của bot nếu có) | BỎ |

### Thể loại

| Tooltip | Trạng thái |
|---|---|
| Đóng (Esc) | Giữ |

### Cài đặt

| Tooltip | Trạng thái |
|---|---|
| Cứ sau bao nhiêu bài trong playlist thì chèn một bài gợi ý (từ 2 đến 10) | Giữ |
| Lưu cố định kích thước và vị trí cửa sổ hiện tại | Giữ |
| Bỏ cố định kích thước và vị trí | Giữ |
| Thoát chế độ chỉnh bố cục (độ rộng đã lưu sẵn) | Giữ |
| Chỉnh bộ khung hẹp | Giữ |
| Chỉnh bộ phóng to | Giữ |
| Đóng Cài đặt và hiện các thanh kéo để đổi độ rộng các khối | Giữ |
| Đưa mọi nút kéo thả tự do của bộ đang chỉnh về vị trí và cỡ mặc định | Giữ |
| Lưu toàn bộ cài đặt hiện tại ra một file .json để giữ lại hoặc đem sang máy khác | Giữ |
| Chọn file cài đặt đã sao lưu và áp lại (hỏi xác nhận trước khi thay) | Giữ |
| Độ phủ tối của sidebar và thanh phát ở kiểu Kính trong suốt | BỎ |
| Độ mờ phía sau các khung ở kiểu Kính Fluid; 0 là tắt mờ | BỎ |
| Độ đậm của nền Fluid ở kiểu Kính Fluid | BỎ |
| Chuyển sang kéo chỉnh độ rộng cột và khung (Đang phát, Trang chủ, nghệ sĩ, Sửa tag...) | Giữ |
| Đưa nút đang chọn về vị trí và cỡ mặc định (phím Delete) | Giữ |
| Đưa mọi nút của bộ hiện tại về vị trí và cỡ mặc định | Giữ |
| Thoát chế độ kéo thả tự do (vị trí đã lưu sẵn) | Giữ |
| App tự dùng đúng bộ theo cỡ cửa sổ | Giữ |
| Đưa cỡ chữ mọi vùng của bộ này về 100% | Giữ |
| Đưa cỡ chữ vùng này về 100% | Giữ |
| Bật hoặc tắt nền Fluid chuyển màu phía sau giao diện | BỎ |
| Lấy bảng màu từ ảnh bìa bài đang phát lưu làm màu cố định | Giữ |

### Âm thanh / thanh phát / hiệu ứng

| Tooltip | Trạng thái |
|---|---|
| Ảnh bìa nhỏ lần lượt đổi giữa ảnh bài hát và ảnh của ca sĩ đầu tiên | Giữ |
| Số giây giữa hai lần đổi ảnh bài và ảnh nghệ sĩ | Giữ |
| Kéo xuống để ảnh bìa nhỏ ở thanh phát mờ dần (100% là rõ hoàn toàn) | Giữ |
| Kéo để phóng to hoặc thu nhỏ ảnh bìa nhỏ ở thanh phát (100% là cỡ hiện tại) | Giữ |
| Chọn màu viền ảnh bìa nhỏ ở thanh phát | Giữ |
| Chọn màu tùy chọn | Giữ |
| Bài trước | Giữ |
| Phát / Dừng | Giữ |
| Bài sau | Giữ |
| Đóng (Esc hoặc F) | Giữ |
| Phổ có khớp với kiểu phổ của nhạc lossless thật không | Giữ |
| Căn cứ đưa ra kết luận | Giữ |
| Các kiểm tra bổ sung: giả stereo, clipping, bit thật… | Giữ |
| Phổ đồ: tần số theo thời gian, màu càng sáng năng lượng càng mạnh | Giữ |
| Đường cong phổ: mức năng lượng trung bình theo tần số | Giữ |
| Phóng to biểu đồ (Esc để thu nhỏ) | Giữ |
| Phân tích lại bài này (bỏ qua bộ nhớ đệm) | Giữ |
| Làm mới danh sách thiết bị (đang phát có thể ngắt tiếng chốc lát) | Giữ |
| Trộn nhẹ hai kênh để tạo cảm giác không gian loa khi nghe tai nghe | Giữ |
| Chồng đuôi bài đang phát với đầu bài kế tiếp. Tắt = chuyển bài như bình thường | Giữ |
| Thời lượng chồng tiếng giữa hai bài | Giữ |
| Lên | Giữ |
| Xuống | Giữ |
| Chọn màu hiệu ứng dòng lời đang hát | BỎ |
| Kéo xuống để các dòng lời không phải dòng đang hát mờ hơn (100% là như bản cũ) | Giữ |
| Ảnh bìa bài đang phát | Giữ |
| Bấm hoặc kéo để tua | Giữ |
| Bỏ fade này | Giữ |
| Giới hạn số khung hình mỗi giây của khối 3D ảnh bìa lớn; áp ngay | BỎ |
| Kéo xuống để ảnh bìa lớn mờ dần (100% là rõ hoàn toàn) | Giữ |
| Bật/Tắt Toàn màn hình | Giữ |

### Sắp xếp thư viện

| Tooltip | Trạng thái |
|---|---|
| Bấm để chọn thư mục cuối | Giữ |
| Mở hộp chọn thư mục của Windows để chọn thư mục ở nơi khác | Giữ |
| Bỏ lựa chọn tay, dùng lại đường dẫn theo mẫu sắp xếp | Giữ |
| Mở thư mục này | Giữ |

### Trang chủ

| Tooltip | Trạng thái |
|---|---|
| Khung nổi bật tự chuyển sang bìa kế tiếp sau vài giây (đứng yên khi rê chuột vào khung) | Giữ |
| Số giây giữa hai lần tự đổi bìa (từ 1 đến 30) | Giữ |
| Độ đậm hiệu ứng khung nổi bật (0 đến 150 phần trăm) | BỎ |
| Ảnh sáng lên nhẹ khi rê chuột hoặc chọn bằng bàn phím trên Trang chủ | Giữ |
| Độ đậm hiệu ứng sáng khi rê chuột | BỎ |
| Trang mờ dần và trượt nhẹ khi chuyển giữa các trang | Giữ |
| Độ đậm hiệu ứng chuyển trang (0 đến 150 phần trăm) | BỎ |
| Hiện hoặc ẩn đồng hồ giờ:phút:giây nằm sau lời chào và dòng thứ ngày tháng ở đầu Trang chủ | Giữ |
| Phát bài này | Giữ |
| Phát hoặc tạm dừng bài đang phát | Giữ |
| Âm lượng | Giữ |
| Chọn danh sách phát để phát | Giữ |
| Mở trang Đang phát | Giữ |

### Sửa tag

| Tooltip | Trạng thái |
|---|---|
| Mở / thu thư mục con | Giữ |
| Hiện bài của mọi thư mục | Giữ |
| Bấm để chọn ảnh bìa này | Giữ |
| Chọn bài này để áp dụng | Giữ |
| Bấm để đổi ảnh bìa của bài này | Giữ |
| Chọn / bỏ chọn tất cả | Giữ |
| Chọn ảnh này cho bài | Giữ |
| Kéo để dời khung | Giữ |
| Đóng, không cắt | Giữ |
| Cắt ảnh theo khung đã chọn (sau đó bấm Lưu tag để ghi vào file) | Giữ |

### Đang phát

| Tooltip | Trạng thái |
|---|---|
| Quay về playlist bài hát | Giữ |
| Bấm để phát bài này ngay | Giữ |
| Bài gợi ý: không thuộc playlist đang trộn, được chèn từ Thư viện | Giữ |
| Phổ tần theo thời gian: trục dọc là tần số, màu càng sáng năng lượng càng mạnh | Giữ |

### js/core/app.js

| Tooltip | Trạng thái |
|---|---|
| ReplayGain: mức tăng/giảm âm lượng đang áp dụng cho bài này | Giữ |

### js/core/keymap.js

| Tooltip | Trạng thái |
|---|---|
| Khôi phục phím mặc định | Giữ |

## Bổ sung v0.0.6 (tooltip thực tế trong mã)
| Nút | Tooltip trong app |
|---|---|
| Trộn (thanh phát) | Ngẫu nhiên: đang bật (bấm để tắt) / đang tắt (bấm để bật phát ngẫu nhiên) |
| Lặp (thanh phát) | Lặp lại: đang tắt (bấm để lặp cả danh sách) / cả danh sách (bấm để lặp một bài) / một bài (bấm để tắt lặp) |
| Hiện trong thư mục (trang Đang phát) | Mở thư mục chứa tệp nhạc này trong File Explorer |
Icon vẽ nét: Trộn (hai mũi tên chéo), Lặp (khung có mũi tên), Lặp một bài (thêm số 1).

## Bổ sung v0.0.8 (tooltip thực tế, Thư viện)
| Thành phần | Tooltip trong app |
|---|---|
| Nút Album | Xem thư viện theo album |
| Nút Bài hát | Xem toàn bộ bài hát dạng danh sách |
| Hàng thư mục (cây bên trái) | Chỉ hiện các bài trong thư mục này |
| Ô album (lưới) | Mở album này để xem và phát các bài |
| Nút ‹ Album | Quay lại lưới album |

## Bổ sung v0.0.10 (tooltip thực tế, Thư viện)
| Thành phần | Tooltip trong app |
|---|---|
| Nút Phát (Thư viện) | Phát toàn bộ danh sách đang xem từ đầu |
| Nút Trộn (Thư viện) | Phát danh sách đang xem theo thứ tự ngẫu nhiên |

## Bổ sung v0.0.12 (tooltip thực tế)
| Thành phần | Tooltip trong app |
|---|---|
| Hàng trong "Tiếp theo" (Đang phát) | Phát ngay bài này |
| Chuột phải bài > Phát tiếp theo | Phát bài này ngay sau bài đang phát |
| Chuột phải bài > Thêm vào hàng chờ | Thêm bài này vào cuối danh sách sắp phát |
| Chuột phải bài > Hiện trong thư mục | Mở thư mục chứa tệp nhạc này trong File Explorer |

## Bổ sung v0.0.13 (tooltip thực tế, Thư viện)
| Thành phần | Tooltip trong app |
|---|---|
| Ô sắp xếp | Chọn cách sắp xếp danh sách đang xem |
| Chữ cái trong cột A-Z | Nhảy tới các mục bắt đầu bằng chữ X (chữ '#': không bắt đầu bằng chữ cái) |
| Chuột phải album > Phát album | Phát các bài của album này từ đầu |
| Chuột phải album > Trộn album | Phát các bài của album này theo thứ tự ngẫu nhiên |

## Bổ sung v0.0.14 (tooltip thực tế)
| Thành phần | Tooltip trong app |
|---|---|
| Tim (thanh phát, Đang phát, hàng bài) | Thích bài này (lưu vào Đã thích) / Bỏ Thích bài này |
Icon vẽ nét thêm: Tim (viền khi chưa Thích, tô hồng khi đã Thích).

## Bổ sung v0.0.15 (tooltip thực tế)
| Thành phần | Tooltip trong app |
|---|---|
| Ô Thập niên (Thư viện) | Chỉ hiện nhạc phát hành trong một thập niên (theo tag năm) |
| Ô Chất lượng (Thư viện) | Lọc theo chất lượng: lossless (FLAC, ALAC, WAV) hoặc lossy (MP3, AAC...) |

## Bổ sung v0.0.16 (tooltip thực tế)
| Thành phần | Tooltip trong app |
|---|---|
| Nút Bài trùng (Thư viện) | Chỉ hiện các bài trùng (cùng tên bài và nghệ sĩ), xếp cạnh nhau (bấm lại để hiện tất cả) |
| Nút Năm trên bìa | Hiện năm phát hành ở góc bìa album (theo tag năm) |
| Ô Cỡ bìa | Đổi cỡ bìa trong lưới Album (v0.0.17: bỏ câu "hơi mờ") |
| Tab Lời bài hát (Đang phát) | Xem lời bài hát chạy theo nhạc |
| Tab Tiếp theo (Đang phát) | Xem các bài sắp phát |
| Dòng lời | Tua tới dòng này |

## Bổ sung v0.0.18 (tooltip thực tế)
| Thành phần | Tooltip trong app |
|---|---|
| + Danh sách mới | Tạo một danh sách phát trống (rồi đặt tên) |
| Phát / Trộn (hàng danh sách) | Phát danh sách này từ đầu / Phát danh sách này theo thứ tự ngẫu nhiên |
| Đổi tên / Lưu / Hủy | Đổi tên danh sách phát này / Lưu tên mới (Enter) / Bỏ đổi tên |
| Xóa / Xóa thật / Hủy | Xóa danh sách phát này (hỏi lại, không xóa file nhạc) / Xóa danh sách này (các file nhạc vẫn còn nguyên) / Không xóa |
| Hàng danh sách | Mở danh sách phát này |
| ‹ Danh sách phát | Quay lại các danh sách phát |
| Thêm vào danh sách phát (chuột phải bài) | Thêm bài này vào một danh sách phát (hoặc tạo danh sách mới) |
| Nút + (thanh phát, Đang phát) | Thêm bài đang phát vào một danh sách phát (hoặc tạo danh sách mới) |
| Ô Tìm nhanh (Ctrl+K) | Gõ tên bài, nghệ sĩ hoặc album (Enter phát bài đầu, Esc đóng) |
| Kết quả Tìm nhanh | Phát bài này ngay |
| Thiết bị âm thanh (Cài đặt) | Chọn thiết bị phát nhạc (đổi ngay khi đang nghe, giữ đúng bài và vị trí) |
| Phát liền mạch Gapless (Cài đặt) | Chuyển bài không có khoảng lặng: nối sẵn bài kế khi bài này còn 10 giây (đổi hàng chờ sau thời điểm đó có thể không áp dụng cho bài kế) |
| Chồng bài Crossfade (thanh trượt, Cài đặt) | Bài cũ nhỏ dần, bài mới to dần trong khoảng này khi chuyển bài tự động. 0 = tắt. Nếu bật thì dùng thay Gapless; bài ngắn hơn 2 lần số giây này thì không chồng |
| Đóng cửa sổ thì thu xuống khay (Cài đặt) | Bấm X thì app ẩn xuống khay (vẫn phát nhạc). Bấm biểu tượng ở khay để mở lại; chuột phải > Thoát để tắt hẳn (chỉ Windows) |
| Mini-Player (icon cửa sổ nhỏ, thanh tab) | Mini-Player: thu cửa sổ thành thanh nhỏ luôn nằm trên cùng (M) |
| Mở rộng (icon, trong Mini-Player) | Mở rộng: quay lại cửa sổ đầy đủ (M) |
| Đóng (icon, trong Mini-Player) | Đóng (hoặc thu xuống khay nếu đã bật trong Cài đặt) |
| Sửa lời (nút, tab Lời bài hát) | Sửa hoặc thêm lời cho bài này (lưu thành file .lrc cùng tên cạnh file nhạc, không đụng file nhạc) |
| Karaoke (nút, tab Lời bài hát; chỉ khi lời có mốc thời gian) | Hiện lời chữ lớn toàn trang, dòng đang hát sáng (Esc để thoát) |
| Thoát Karaoke | Quay lại trang Đang phát (Esc) |
| Lưu (cửa sổ Sửa lời) | Lưu lời thành file .lrc cùng tên cạnh file nhạc (để trống rồi Lưu = xóa file .lrc) |
| Hủy (cửa sổ Sửa lời) | Đóng, không lưu |
| Cân bằng âm lượng ReplayGain (Cài đặt) | Cân bằng âm lượng theo thẻ ReplayGain của file: chọn Track / Album / Auto, mức mục tiêu LUFS, Pre-amp, Chống vỡ tiếng (áp dụng từ bài kế tiếp) |
| Bật Equalizer (Cài đặt) | Bật / tắt bộ chỉnh âm 10 băng (áp dụng ngay) |
| Nút mẫu Equalizer (Phẳng, Bass, Treble, Giọng hát, Rock) | Đặt các băng theo mẫu này |
| Thanh trượt từng băng Equalizer | N Hz: X dB (kéo lên / xuống) |
| Tiền khuếch đại Equalizer | Tăng / giảm âm lượng chung trước khi qua Equalizer (giảm nếu bị rè khi tăng băng) |
| Chuyển lên trong danh sách (chuột phải bài, trong danh sách phát) | Dời bài này lên một vị trí trong danh sách phát (chỉ thấy đúng khi sắp xếp Mặc định) |
| Chuyển xuống trong danh sách (chuột phải bài, trong danh sách phát) | Dời bài này xuống một vị trí trong danh sách phát (chỉ thấy đúng khi sắp xếp Mặc định) |
| Bỏ khỏi danh sách phát | Bỏ bài này khỏi danh sách đang xem (không xóa file) |
| + Danh sách phát (Đang phát) | Thêm bài đang phát vào một danh sách phát (hoặc tạo danh sách mới) |

## Bổ sung v0.0.28
- Trang Đang phát: icon + (Thêm danh sách), thư mục (Hiện trong thư mục), Reset lời, Toàn màn hình (Karaoke) vẽ bằng nét trong now_page.rs; tooltip như trong mã.

## Bổ sung v0.0.29
- Icon vẽ từ SVG app cũ qua `ui/common/svg.rs` (nét 1,7/24): thêm Reload (Tải lại), Search, Plus, Folder, Reset, Full, mixer (Cài đặt / Trung tâm âm thanh). Tooltip: ô Tìm nhanh, Tải lại, Cài đặt, mixer ở thanh phát, thanh tua, âm lượng.

## Bổ sung v0.0.30
| Thành phần | Tooltip |
|---|---|
| Nút mixer ở thanh phát | Trung tâm âm thanh: thiết bị, Equalizer, Crossfade, ReplayGain (chuột phải: lối tắt nhanh) |
| Tên ca sĩ (Đang phát) | Xem tất cả bài hát của <tên> |
| Tên album (Đang phát) | Xem tất cả bài hát trong album <tên> |
| Năm (Đang phát, cả nhãn năm) | Xem tất cả bài hát phát hành năm <năm> |
| Dòng lời (có mốc thời gian) | Tua tới dòng này |
| Nút X của Trung tâm âm thanh | Đóng Trung tâm âm thanh (Esc) |
| Quét lại thiết bị (Trung tâm âm thanh) | Quét lại danh sách thiết bị phát (cắm tai nghe / loa mới) |
| Bật Crossfade / Bật Gapless / Bật Equalizer / Bật ReplayGain | Mô tả ngắn từng hiệu ứng (xem audio_center.rs) |
| Nút ‹ Bài hát (chip lọc Thư viện) | Bỏ bộ lọc, xem lại toàn bộ bài hát |

## Bổ sung v0.0.32 (tooltip thực tế)
| Thành phần | Tooltip trong app |
|---|---|
| Thanh EQ từng băng (Trung tâm âm thanh) | <băng>: kéo lên / xuống để chỉnh, bấm đúp để về 0 dB (có tác dụng khi Equalizer đang bật) |
| Nút Lưu kích thước & vị trí cửa sổ (Cài đặt) | Lần sau mở app sẽ có đúng cỡ và vị trí cửa sổ hiện tại (không áp dụng khi đang phóng to hoặc thu nhỏ) |
| Ô Khóa cửa sổ (Cài đặt > Cửa sổ) | Cửa sổ đứng yên: không kéo để di chuyển, không kéo mép đổi cỡ, không phóng to bằng nút hay bấm đúp thanh tab, không vào Mini-Player. Vẫn thu nhỏ và đóng được. Tắt để dùng lại bình thường |
| Nút Phóng to khi cửa sổ bị khóa (thanh tab) | Cửa sổ đang khóa (tắt ở Cài đặt > Cửa sổ) |
| Nút Bỏ lưu (Cài đặt > Cửa sổ) | Quay về cỡ và vị trí mặc định khi mở app |

## Bổ sung v0.0.33 (tooltip thực tế)
| Nơi | Tooltip |
|---|---|
| Ca sĩ ở thanh phát | Xem tất cả bài hát của <ca sĩ> |
| Album ở thanh phát | Xem tất cả bài hát trong album <album> |
| Năm ở thanh phát | Xem tất cả bài hát phát hành năm <năm> |
| Tab Thông tin (trang Đang phát; trước là "Xem phổ") | Thông tin chất lượng bài: Lossless thật hay giả, cutoff, dải động, phổ đồ, đường cong phổ, phân bổ bit |
| Nút Phổ đồ | Phổ đồ: tần số theo thời gian, màu = độ mạnh (dB) |
| Nút Đường cong phổ | Đường cong phổ: độ mạnh trung bình theo tần số |
| Nút Phân bổ bit | Phân bổ bit: tỉ lệ bit 1 ở từng vị trí bit, cho biết độ sâu bit thật |
| Nút Phân tích lại | Xóa kết quả cũ và phân tích lại bài này từ đầu |
| Ô Thanh tua theo màu bìa bài hát (Cài đặt) | Phần đã nghe của thanh tua ở thanh phát lấy màu từ ảnh bìa và đổi màu mượt khi sang bài khác. Tắt thì dùng màu chữ như thường |


### Bổ sung v0.0.35 (Tùy chỉnh giao diện trang Đang phát, Cài đặt)

| Thành phần | Tooltip |
|---|---|
| Từng khối đang chỉnh | `<tên khối>` - kéo để dời; kéo chấm góc hoặc lăn chuột để đổi cỡ; Ctrl + bấm để chọn nhiều |
| Chấm đổi cỡ | Kéo để đổi to / nhỏ (khung lời: Kéo để đổi độ rộng và độ cao khung lời) |
| Nút Hoàn tác | Quay lại thao tác chỉnh trước (Ctrl + Z) |
| Nút Làm lại | Làm lại thao tác vừa hoàn tác (Ctrl + Y) |
| Nút Lưới | Bắt dính lưới: khi kéo dời, khối nhảy theo bước 8 hoặc 16 px (khi bật lưới thì vạch căn chỉnh tạm tắt) |
| Nút Vạch căn chỉnh | Bật / tắt vạch hồng giúp căn thẳng hàng khi kéo (giữ Alt để tạm tắt hút) |
| Nút Đặt lại khối này | Đưa khối đang chọn về vị trí và cỡ mặc định (phím Delete) |
| Nút Đặt lại tất cả | Đưa mọi khối của trang Đang phát về bố cục mặc định |
| Nút Xong | Thoát chế độ tùy chỉnh (Esc hoặc Shift + `) |
| Cài đặt: Tùy chỉnh giao diện | Kéo thả tự do, đổi cỡ bìa / thông số / nút / khung lời của trang Đang phát (phím Shift + `) |
| Cài đặt: Đặt lại bố cục | Đưa mọi khối của trang Đang phát về vị trí và cỡ mặc định |
| Cài đặt: Nền Mica xám trong suốt nhẹ (Windows 11) | Nền cửa sổ xám trong suốt nhẹ, thấy mờ hình nền máy. Áp dụng khi mở lại app. Windows 10 tự dùng nền xám đặc |
| Cài đặt: Tiết kiệm CPU khi cuộn (giới hạn 60 khung/giây) | Bật: app tự nghỉ giữa các khung hình thay vì chờ card đồ họa, CPU thấp hơn khi cuộn nhanh. Tắt nếu thấy cuộn bị giật. Áp dụng ngay |
| Cài đặt: Nền ngả theo màu bìa bài hát | Màu nền và khung trang pha nhẹ màu ảnh bìa bài đang phát, đổi màu mượt khi sang bài. Tắt thì dùng màu cố định của kiểu giao diện |


## Bổ sung v0.0.36
| Thành phần | Tooltip |
|---|---|
| Bật Crossfeed (Trung tâm âm thanh) | Trộn nhẹ hai kênh để tạo cảm giác không gian loa khi nghe tai nghe (chỉ nhạc stereo) |
| Ô định dạng dưới bìa | Định dạng (codec) của tệp nhạc |
| Ô "N bit · M kHz" dưới bìa | Độ sâu bit · tần số lấy mẫu |
| Ô kbps dưới bìa | Bitrate trung bình của tệp |
| Ô Cutoff (dưới bìa, Xem phổ) | Tần số cao nhất còn năng lượng; thấp hơn nhiều so với một nửa tần số lấy mẫu thường là nhạc đã bị nén MP3/AAC |
| Ô DR dưới bìa | Dynamic Range: độ rộng động của bản thu, càng cao càng ít bị nén |
| Dòng RG dưới bìa | ReplayGain: mức tăng/giảm âm lượng ghi trong tag của bài này |
| 10 ô thông số Xem phổ | Giải thích từng ô (xem spec_view.rs `CARD_TIPS`, lấy từ app cũ lc.js) |
| Chữ bị cắt bằng "…" | Hiện đủ chữ kèm giải thích |
| Nút Phổ đồ / Đường cong phổ / Phân bổ bit | Bấm để hiện biểu đồ, bấm lại để ẩn (biểu đồ ẩn mặc định) |

## Cập nhật v0.0.39
| Nút "Chỉnh khung: Bật / Tắt" (thanh Tùy chỉnh) | Bật / tắt tay kéo ở mép phải ảnh bìa lớn và cụm thông số để đổi độ rộng khung (khung lời đã có chấm góc riêng) |
| Tay kéo mép phải ảnh bìa / cụm thông số | Tên khung - kéo ngang để đổi độ rộng; bấm đúp để về mặc định |

## Cập nhật v0.0.40
| Tay kéo ranh giới cột | Độ rộng cột trái / phải - kéo ngang để đổi; bấm đúp để về mặc định |
| Tay kéo mép trên Thanh phát | Khung Thanh phát - kéo lên / xuống để đổi độ cao; bấm đúp để về mặc định |

## Cập nhật v0.0.41
| Thanh trượt Cỡ chữ Thanh phát | Cỡ chữ ở Thanh phát phía dưới (tên bài, ca sĩ, thời gian) |
| Thanh trượt Cỡ chữ Đang phát | Cỡ chữ ở trang Đang phát (tên bài, tab, thông số; lời bài hát giữ cỡ riêng) |
| Nút Mặc định (cỡ chữ vùng) | Đưa cỡ chữ hai vùng về 100% |

## Cập nhật v0.0.42
| Nút Chuẩn hóa lời | Xóa rác ([Verse], (x2)...), sửa dấu câu, thay từ viết tắt theo bảng Quy tắc, thêm nốt nhạc đầu / cuối (giữ mốc thời gian) |
| Nút Quy tắc & Từ thay đổi | Sửa bảng thay từ và danh sách từ khóa / dòng xóa khi Chuẩn hóa lời |
| Nút Xóa timestamp | Bỏ mọi mốc [mm:ss.xx] đầu dòng, giữ phần chữ |
| Nút Lùi 5s / Tiến 5s | Tua lùi / tới 5 giây |
| Nút Phát / Tạm dừng (Sửa lời) | Phát / tạm dừng bài đang phát |
| Nút Chạy thử | Phát từ mốc thời gian của dòng đang đặt con trỏ |
| Thanh tua (Sửa lời) | Kéo để tua tới vị trí khác trong bài |
| Nút Lưu lời | Lưu thành file .lrc cùng tên cạnh file nhạc (để trống rồi Lưu = xóa .lrc) |
| Nút Mặc định / Lưu quy tắc | Khôi phục bảng mặc định / lưu hai bảng để dùng cho Chuẩn hóa lời |

## Cập nhật v0.0.43
| Nút Tìm lời LRCLIB | Tìm lời bài này trên LRCLIB và trong tag của file; xem trước rồi bấm Áp dụng lời này |
| Nút Tìm (bảng Tìm lời) | Tìm lời theo Tên bài / Nghệ sĩ / Album (trên LRCLIB và trong tag của file) |
| Nút Ẩn (bảng Tìm lời) | Ẩn bảng tìm lời |
| Một dòng kết quả (bảng Tìm lời) | Bấm để xem trước lời này |
| Nút Áp dụng lời này | Thay lời đang sửa bằng lời đang xem trước (chưa lưu cho tới khi bấm Lưu lời) |
| Nút Chế độ Timestamp | Bật để đóng dấu thời gian từng dòng khi nghe: Space phát / dừng, Enter gắn mốc rồi xuống dòng, ↑/↓ đổi dòng, Esc thoát |
| Nút Chạy thử (SỬA) | Phát từ mốc thời gian gần nhất phía trên dòng đặt con trỏ, dòng đang hát sáng lên (bấm một dòng để tua tới mốc của nó); bấm lại để quay về soạn thảo |


## Bổ sung v0.0.48
| Nút "Chỉnh độ rộng cột" (thanh Tùy chỉnh) | Chuyển sang chế độ kéo thanh sáng để đổi độ rộng hai cột |
| Thanh sáng ranh giới hai cột (chế độ cột) | Độ rộng cột trái / phải - kéo ngang để đổi; bấm đúp để về mặc định |
| Nút "Đặt lại bộ này" (chế độ cột) | Đưa độ rộng hai cột về mặc định |
| Nút "Xong" (chế độ cột) | Quay lại chế độ tùy chỉnh giao diện |

## Bổ sung v0.0.52
| Khối Thanh phát trong chế độ Tùy chỉnh (ảnh bìa nhỏ, cụm tên bài, Ngẫu nhiên, Bài trước, Phát, Bài kế, Lặp, thanh tua, số thời gian đầu / cuối, thanh âm lượng, biểu tượng âm lượng, Trung tâm âm thanh, Thích) | "<tên khối> - kéo để dời; kéo chấm góc hoặc lăn chuột để đổi cỡ; Ctrl + bấm để chọn nhiều" |
| Chấm góc thanh tua / thanh âm lượng (chế độ Tùy chỉnh) | Kéo ngang để đổi độ dài (dài / ngắn) |
| Tay kéo mép phải Khung Thanh phát (Chỉnh khung) | Khung Thanh phát - kéo ngang vào trong để thu hẹp bề ngang; bấm đúp để về mặc định |
| Bong bóng thời gian khi rê thanh tua | (không tooltip riêng: chính nó là bong bóng hiện thời điểm sẽ tua tới; thanh tua vẫn có tooltip "Kéo hoặc bấm để tua tới vị trí khác trong bài") |

| Khối Gạch mờ dọc (Tùy chỉnh giao diện) | Gạch mờ dọc giữa ảnh bìa và khung bên phải - kéo để dời; chấm góc: kéo ngang đổi rộng, kéo dọc đổi dài ngắn; lăn chuột để to / nhỏ |
| Khối Thanh tìm kiếm (Tùy chỉnh giao diện) | Thanh tìm kiếm - kéo để dời; chấm góc: kéo ngang đổi dài ngắn, kéo dọc đổi rộng hẹp; lăn chuột để to / nhỏ |
| Chữ "Quét thông số x/y" (thanh tab) | Đang quét một lần Cutoff / DR / ReplayGain của các bài chưa có; xong sẽ tự ẩn, các lần sau không quét lại |
| Biểu tượng loa (Thanh phát) | Tắt tiếng (bấm lại để bật) / Bật tiếng (về lại mức âm lượng trước khi tắt) |
| Menu chuột phải Trung tâm âm thanh: Crossfeed | (mục menu có chữ rõ ràng, không tooltip riêng) |

## Bổ sung v0.0.60 (Cài đặt)
- Thanh trượt "Độ phủ tối của kính": Kéo lên để thanh phát và khung tối hơn, dễ đọc hơn trên hình nền sáng; kéo về 0 để trong suốt tối đa.
- Ô "Hiện số thời gian hai đầu thanh tua": Bật / tắt hai số thời gian (đã nghe và tổng thời lượng) ở hai đầu thanh tua của thanh phát.

## Bổ sung v0.0.62 (Tùy chỉnh giao diện)
- Thanh trượt "Độ đậm khung" (Thanh tab / Trang / Thanh phát): Độ đậm nền của khung: kéo xuống để nhạt / trong hơn, kéo lên để đậm hơn (100 = mặc định). Chỉ có tác dụng khi bật nền kính trong suốt.
- Thanh trượt "Cỡ chữ khung" Trang / Thanh phát; nút "Mặc định khung": Đưa độ đậm ba khung về 100% và cỡ chữ về 100%.

## Thanh tab (v0.0.66)
| Thành phần | Tooltip |
|---|---|
| Nút Công cụ (icon hộp công cụ, thanh tab) | Công cụ: Sửa tag & Soi phổ, Cắt & Ghép nhạc, Sắp xếp thư viện (các trang công cụ chưa làm) |
| Mục công cụ trong menu (đang tắt) | Trang công cụ này chưa làm |
| Nút Cấu hình (icon lớp xếp, thanh tab) | Cấu hình: lưu / đổi nhanh 3 bộ cài đặt và giao diện tùy chỉnh, mở Cài đặt (`) |
| Ô gõ Tìm truyện (Ctrl+K khi ở trang COMIC) | Gõ tên truyện (Enter mở truyện đầu tiên, Esc đóng) |
| Hàng kết quả Tìm truyện | Mở truyện <tên> |
| Ô tích bên trái mỗi ô (menu Cấu hình) | Bật / tắt ô này: ô tắt không dùng được và bị bỏ qua khi chuyển bằng PageUp / PageDown |
| Nút Dùng (menu Cấu hình) | Áp dụng ngay toàn bộ cài đặt và giao diện tùy chỉnh đã lưu trong ô này (kiểu nền kính áp dụng khi mở lại app) |
| Nút Lưu (menu Cấu hình) | Lưu toàn bộ cài đặt và giao diện tùy chỉnh hiện tại vào ô này (ô đã có thì hỏi lại trước khi ghi đè) |
- Đã BỎ: nút Tải lại (thanh tab), nút Cài đặt dạng mixer (nay mở Cài đặt từ menu Cấu hình hoặc phím `), ô Ảnh bìa làm nền + Độ rõ ảnh nền (Cài đặt > Giao diện). Icon mới: Tool, Slots (ui/common/icon.rs).

| Chế độ ReplayGain (Trung tâm âm thanh) | Track: cân từng bài · Album: giữ chênh lệch giữa các bài cùng album · Auto: có thẻ Album thì dùng Album, không thì Track |
| Mức mục tiêu ReplayGain | Độ to chuẩn muốn đạt: -23 êm nhất, -14 to nhất (bài vốn nhỏ hơn mức này sẽ được tăng khi bật Chống vỡ tiếng) |
| Pre-amp ReplayGain | Cộng thêm / bớt âm lượng sau khi cân bằng, từ -6 đến +6 dB |
| Chống vỡ tiếng (Anti-Clipping) | Không để mức tăng làm đỉnh âm thanh vượt 0 dBFS (dựa vào thẻ Peak của bài) |
| Chấm vàng (thanh tab, cụm 2 chấm, nằm trước chấm trang) | Mini-Player: thu cửa sổ thành thanh nhỏ luôn nằm trên cùng (M) |
| Chấm xanh dương (thanh tab) | Cấu hình: lưu / đổi nhanh 3 bộ cài đặt và giao diện tùy chỉnh, mở Cài đặt (`) |
| Chấm xanh lá (thanh tab) | Công cụ: Sửa tag & Soi phổ, Cắt & Ghép nhạc, Sắp xếp thư viện (các trang công cụ chưa làm) | (ĐÃ BỎ chấm này từ v0.8.30)
| Nút Tìm (bảng Tìm lời) | Tìm lời theo Tên bài / Nghệ sĩ / Album (trên LRCLIB, NetEase và trong tag của file) |

## Trang Nghệ sĩ (v0.0.75)
- Quay lại: "Quay lại trang trước đó". Phát / Trộn: "Phát toàn bộ bài của nghệ sĩ này, từ bài đầu tiên" / "Phát ngẫu nhiên toàn bộ bài của nghệ sĩ này".
- Ảnh nghệ sĩ: "Ảnh nghệ sĩ: rê chuột vào đây rồi bấm Ctrl+V để dán ảnh; bấm chuột phải để chọn thao tác khác". Menu: Sao chép ảnh, Dán ảnh, Chọn ảnh từ máy…, Xóa ảnh (mỗi mục có tooltip trong artist_view.rs).
- Khung thông tin chuột phải: "Sao chép prompt tìm Google". Hàng album: "Mở trang album: <tên>". Nghệ sĩ liên quan: "Mở trang nghệ sĩ: <tên>". Hàng bài: "Phát bài này, các bài còn lại của nghệ sĩ phát tiếp sau".
- Icon mới: Back (mũi tên trái, `M15 5l-7 7 7 7`).


## Trang Nghệ sĩ: hộp Cắt ảnh / Xem cách hiển thị (v0.0.76)
- Menu ảnh: Cắt ảnh… \"Mở hộp cắt: kéo khung, chọn tỉ lệ rồi Áp dụng\"; Xem cách hiển thị… \"Xem ảnh này hiển thị ra sao ở trang nghệ sĩ, lưới và danh sách\".
- Hộp: nút X \"Đóng (Esc)\"; Tự do \"Kéo khung theo ý muốn\"; 1:1 \"Khung vuông (khớp cách app hiển thị ảnh nghệ sĩ)\"; 4:3 \"Khung ngang 4:3\"; 3:4 \"Khung dọc 3:4\"; 16:9 \"Khung ngang 16:9\"; Hủy \"Đóng, không cắt\"; Áp dụng \"Cắt ảnh theo khung đã chọn và lưu làm ảnh nghệ sĩ\"; Đóng \"Đóng hộp này\".

## Lưới Nghệ sĩ, Tìm nhanh, prompt (v0.0.77)
- Tab "Nghệ sĩ": "Xem các nghệ sĩ trong thư viện, bấm để mở trang nghệ sĩ". Ô tìm: "Gõ để lọc danh sách nghệ sĩ theo tên (không cần gõ dấu)". Sắp xếp: "Chọn cách sắp xếp nghệ sĩ". Thẻ / hàng nghệ sĩ: "Mở trang nghệ sĩ <tên>".
- Nút "Sao chép prompt tìm Google": "Chép câu lệnh mẫu để dán vào Google / AI tìm thông tin nghệ sĩ này, rồi rê chuột vào khung thông tin và bấm Ctrl+V để dán kết quả".

## v0.0.78
- Bìa nhỏ thanh phát: "Mở trang Đang phát".

## v0.0.79
- Bìa nhỏ thanh phát: chỉ khi KHÔNG ở trang Đang phát mới có rê chuột (viền sáng + ảnh phóng nhẹ, trỏ tay) và tooltip "Mở trang Đang phát". Ở trang Đang phát: không tương tác, không tooltip. Đang chỉnh Tùy chỉnh giao diện: cũng không tương tác.
- Trang Nghệ sĩ (khối Tùy chỉnh giao diện, tên khối hiện ở lớp chỉnh): "Nghệ sĩ: Quay lại" (a.back), "Nghệ sĩ: Phát tất cả" (a.play), "Nghệ sĩ: Phát ngẫu nhiên" (a.shuf). Tooltip nút giữ nguyên như v0.0.75.
- Nút "Đặt lại bộ này" (Tùy chỉnh giao diện): "Đưa mọi khối đã chỉnh (thanh tab, Thanh phát, trang Đang phát, trang Nghệ sĩ) về bố cục mặc định".

## v0.0.80
- Tùy chỉnh giao diện ở trang Nghệ sĩ: ẩn "Chỉnh khung", "Độ đậm khung", cỡ chữ Thanh phát / Trang. Có: "Chỉnh độ rộng cột" ("Kéo thanh sáng để đổi độ rộng cột thông tin (trái) và cột Album / Nghệ sĩ liên quan (phải) của trang Nghệ sĩ"), thanh "Cỡ chữ trang Nghệ sĩ (%)" ("Cỡ chữ cả trang Nghệ sĩ (tên, thông tin, danh sách bài); 100 = mặc định"), nút "Mặc định" ("Đưa cỡ chữ trang Nghệ sĩ về 100%").

## v0.0.81 (Thư viện, đợt 1)
- Nhóm chuyển Album / Bài hát / Nghệ sĩ: "Xem thư viện theo album: lưới ảnh bìa, mỗi ô là một album" / "Xem thư viện theo bài hát: danh sách từng bài" / "Xem các nghệ sĩ trong thư viện, bấm để mở trang nghệ sĩ". Nút "Danh sách phát", "Đã thích" giữ tooltip cũ.
- Nút "Làm mới" (thay "Quét lại"): "Quét lại thư mục nhạc để cập nhật danh sách bài". "Bài trùng" chuyển lên thanh trên (mọi chế độ trừ Nghệ sĩ / Danh sách phát). "Phát", "Trộn" có icon, nằm bên phải.
- Thanh "Cỡ bìa": "Kéo để đổi cỡ bìa trong lưới Album (nhỏ / vừa / lớn)".

## Bổ sung v0.0.82 (tooltip thực tế, Thư viện đợt 2)
| Thành phần | Tooltip |
|---|---|
| Tiêu đề cột Tên bài | Sắp xếp theo tên bài (bấm lần nữa: giảm dần, lần nữa: về mặc định) |
| Tiêu đề cột Ca sĩ | Sắp xếp theo ca sĩ (bấm lần nữa: giảm dần, lần nữa: về mặc định) |
| Tiêu đề cột Album | Sắp xếp theo album (bấm lần nữa: giảm dần, lần nữa: về mặc định) |
| Tiêu đề cột Định dạng | Sắp xếp theo định dạng (bấm lần nữa: giảm dần, lần nữa: về mặc định) |
| Tiêu đề cột Thời gian | Sắp xếp theo thời gian (bấm lần nữa: giảm dần, lần nữa: về mặc định) |

## Bổ sung v0.0.86 (tooltip thực tế, mũi tên mép + Thư viện đợt 3-4)
| Thành phần | Tooltip |
|---|---|
| Mũi tên trái ở mép cửa sổ | Trang trước: <tên trang> |
| Mũi tên phải ở mép cửa sổ | Trang kế tiếp: <tên trang> |
| Nút phát tròn trên bìa album | Phát album này |
| Ô album trong lưới | Mở album này để xem và phát các bài |
| Ô Cỡ bìa | Kéo để đổi cỡ bìa trong lưới Album (nhỏ đến lớn) (đính chính v0.0.81) |
| Nút "Album" đầu trang album | Bỏ lọc và quay lại trang Album |
| Tên nghệ sĩ đầu trang album | Mở trang nghệ sĩ <tên> |
| Nút Phát đầu trang album | Phát toàn bộ album, từ bài đầu tiên |
| Nút Trộn đầu trang album | Phát ngẫu nhiên toàn bộ album |

## Thêm v0.0.89 (Thư viện)
- Nhãn năm trên bìa album: "(đã bỏ v0.0.90) Chỉ hiện album phát hành năm <năm>". Chip lọc năm: "Đang chỉ hiện album năm này. Bấm để bỏ lọc năm". Tên từng nghệ sĩ trong danh sách bài: "Mở trang nghệ sĩ <tên>".

- (v0.0.91) Cài đặt > Thư viện nhạc: nút "Tùy chỉnh giao diện" = Kéo, đổi to / nhỏ, đổi dài / hẹp cây thư mục và các nút trang album của Thư viện (phím Shift + `); "Đặt lại bố cục" = Đưa cây thư mục và các khối trang album về vị trí, cỡ mặc định; ô cỡ chữ Thư viện / Nghệ sĩ: Cỡ chữ cả trang ...; "Mặc định" = Đưa cỡ chữ trang này về 100%. Chế độ chỉnh: cây thư mục "Kéo ngang để đổi rộng / dài, kéo dọc để đổi cao / ngắn".

- (v0.0.92) Trung tâm âm thanh > 02: ba thẻ chế độ đầu ra, tooltip: Bit-Perfect = Khóa EQ, Crossfeed, Crossfade, ReplayGain và âm lượng phần mềm để giữ tín hiệu gốc; Exclusive + DSP = Cho phép EQ, Crossfeed, ReplayGain và các hiệu ứng của ứng dụng; Shared = Phát qua bộ trộn chung của Windows, cho phép mọi hiệu ứng (mặc định).

- (v0.4.15) Đã bỏ khỏi Thư viện: tab / nút Danh sách phát, nút Đã thích, ô tổng bài (3 dòng tooltip tương ứng đã xóa). Album / Bài hát / Nghệ sĩ gộp một khung chung.

## Bổ sung v0.5.2 (COMIC > Khám phá)
- Thẻ truyện (rê chuột): tooltip = tên truyện đầy đủ (tên trên bìa có thể bị cắt "…"). Khi làm bước 2 sẽ đổi thành "Mở truyện: <tên>" (đúng app cũ cm_app.js).
- Nút tròn "Về đầu trang" (góc phải dưới, hiện khi đã cuộn xa): Về đầu trang. Icon vẽ tay nét mảnh (mũi tên lên), cùng màu chữ.
- Nút "Thử lại" (khi chưa tải được danh sách): Tải lại danh sách truyện. Dải báo lỗi dưới lưới: tooltip = nội dung lỗi đầy đủ; bấm = thử tải lại.

## Bổ sung v0.5.3 (COMIC > cửa sổ truyện, hộp Kết nối website)
| Thành phần | Tooltip |
|---|---|
| Nút Đóng (cửa sổ truyện) | Đóng cửa sổ (phím Esc) |
| Nút Theo dõi / Đang theo dõi | Thêm vào thư viện theo dõi (lưu trên máy này) / Bỏ khỏi thư viện theo dõi |
| Nút Đọc từ đầu | Đọc từ chương đầu tiên (chưa dùng được: trình đọc làm ở bước 5) |
| Nút Bình luận | Mở khung bình luận của truyện ở bên phải (đang mở: Đóng khung bình luận, phím Esc) |
| Ô chương | Đọc <tên chương> (chưa dùng được: trình đọc làm ở bước 5) |
| Nút Thử lại (cửa sổ truyện) | Tải lại thông tin truyện |
| Thẻ truyện (Khám phá) | Tên truyện đầy đủ; bấm để mở cửa sổ truyện |
| Nút Mở website | Mở website truyện bằng trình duyệt của máy |
| Nút Lưu và thử lại | Lưu thông tin vừa dán (chỉ nằm trên máy này) rồi tải lại danh sách |
| Nút Xóa thông tin đã lưu | Xóa Cookie đã lưu của website |
| Nút Kết nối (góc dưới trái Khám phá, v0.5.13) | Kết nối website: cho biết còn bao lâu hết hạn đăng nhập; bấm để dán lại thông tin từ trình duyệt |
- COMIC > Khám phá > nút "Đóng khung website" (chỉ hiện khi khung trình duyệt nhúng đang mở): "Đóng khung website rồi thử tải lại truyện" (v0.5.18).

## Bổ sung v0.6.3 (COMIC > cửa sổ truyện > khung Bình luận)
| Phần tử | Tooltip |
|---|---|
| Nút Thử lại (khung bình luận) | Tải lại bình luận |
| Nút Tải thêm bình luận | Tải trang bình luận kế tiếp |
| Nút Hiển thị N bình luận cũ | Hiện các trả lời cũ hơn |
| Nút bình luận tiết lộ nội dung | Bình luận tiết lộ nội dung truyện, bấm để xem |
| Chip cảm xúc (Thích 3...) | N người: <tên cảm xúc> |

- (v0.6.13) Ô chọn "Độ đậm chữ" (Cả trang / từng khu) trong Tùy chỉnh giao diện: "Độ đậm chữ của khu này: Mặc định (theo thiết kế), Thường, Đậm hoặc Mỏng. Khu không chọn riêng thì theo cả trang".

- (v0.6.14) Tùy chỉnh giao diện: thanh cỡ chữ từng khu ("Cỡ chữ của khu này (100 = mặc định), nhân thêm lên cỡ cả trang"); ô "Nền ngả theo màu bìa bài hát", "Thanh tua theo màu bìa", "Hiện số thời gian hai đầu thanh tua", kiểu giao diện, nền kính, độ phủ tối, cỡ giao diện (tooltip giữ nguyên như khi ở Cài đặt).

- (v0.6.15) Bảng Tùy chỉnh COMIC (Khám phá): "Độ rộng mỗi bìa truyện; các bìa luôn dàn đều hết hàng"; "Chiều cao bìa theo độ rộng (150% = bìa dọc 2:3)"; "Khe hở giữa các thẻ truyện"; "Rê chuột vào truyện nào thì bìa đó sáng lên; 0% là tắt"; "Cỡ chữ tên truyện và số chương trên bìa (80-150%)"; "Độ rộng cửa sổ giới thiệu truyện và danh sách chương"; "Chiều cao tối đa của cửa sổ truyện"; "Độ rộng ảnh bìa lớn trong cửa sổ truyện"; nút Đặt lại: "Đưa mọi thiết lập của trang này về mặc định"; nút Xong: "Đóng bảng (Esc hoặc Shift + `)".

- (v0.6.16) Trang Theo dõi: thẻ truyện "Mở truyện: <tên truyện>"; bảng Tùy chỉnh "Theo dõi" dùng lại tooltip của bảng Khám phá (v0.6.15).

- (v0.6.17) 5 chấm tròn thanh tab: tooltip "Đang phát: bài đang phát và lời bài hát (1)", "Thư viện nhạc: duyệt, tìm kiếm và phát toàn bộ bài hát (2)", "Khám phá: tìm truyện theo tên hoặc xem truyện nổi bật (3)", "Theo dõi: truyện đang theo dõi, chương mới và tiến độ đọc (4)", "Chương đang đọc (5)". Chấm Trang chủ đã bỏ (mục Trang chủ phía trên là lịch sử).
- (v0.6.18) Trang Theo dõi, nút "Đồng bộ website": "Kéo danh sách Theo dõi từ tài khoản website về app".
- (v0.6.19) Nút "Đồng bộ website" ở Theo dõi (v0.6.18) đã BỎ, thay bằng phím F5 (B13); không còn tooltip này.
- (v0.6.20) Trang Theo dõi: nút "Đăng nhập website": "Mở khung website để đăng nhập một lần, app tự nhớ"; nút "Xong, đóng khung website": "Đăng nhập xong thì bấm để đóng khung website và đồng bộ lại Theo dõi".

## Bổ sung v0.7.0 (COMIC > Theo dõi: thẻ như app cũ; bảng Tùy chỉnh)
- Thẻ truyện Theo dõi (cả bìa và 2 hàng chương): "Mở truyện: <tên truyện>" (như v0.6.16; chưa có Trình đọc nên bấm hàng chương cũng mở trang truyện).
- Bảng Tùy chỉnh: "Độ rộng mỗi bìa truyện; các bìa luôn dàn đều hết hàng"; "Chiều cao bìa theo độ rộng (150% = bìa dọc 2:3)"; "Khe hở giữa các thẻ truyện"; "Rê chuột vào truyện nào thì bìa đó sáng lên; 0% là tắt"; "Cỡ chữ của khung này (80-150%)" (thay "Cỡ chữ tên truyện và số chương trên bìa"); nút Đặt lại: "Đưa các thiết lập của trang này về mặc định"; nhóm Trang truyện (hiện khi đang mở cửa sổ truyện): giữ tooltip Độ rộng / Chiều cao / Độ rộng bìa lớn của v0.6.15.

## Bổ sung v0.7.2 (COMIC > Trình đọc)
- Nút "Đóng": "Đóng Trình đọc, quay lại cửa sổ truyện (Esc)". "Chương trước": "Đọc chương trước (phím ←)". "Chương sau": "Đọc chương sau (phím →)" / cuối chương "Đọc chương kế tiếp (phím →)". "Toàn màn hình" / "Thu nhỏ": "Bật / tắt toàn màn hình cả app (phím F; Esc để thoát)".
- Chương trong cửa sổ truyện: "Đọc Chương N". Nút "Đọc từ đầu": "Đọc từ chương đầu tiên (trong Trình đọc bấm F để toàn màn hình)".
- Bảng Tùy chỉnh Trình đọc: "Độ rộng các trang truyện so với bề ngang cửa sổ"; "Khe hở giữa các trang truyện (0 = liền nhau)"; "Làm tối trang truyện cho đỡ chói (100% = gốc)".

## Bổ sung v0.7.4 (Trình đọc)
- Thanh trên Trình đọc đã bỏ. Nút tròn mép trái / phải: "Chương trước (phím ←)" / "Chương sau (phím →)". Chấm tròn góc phải: "Danh sách chương: rê chuột vào để chọn chương". Bảng chọn: "Thoát chương, về cửa sổ truyện (Esc)", "Đọc chương này". Tùy chỉnh: "Màu nền phía sau trang truyện", "Bật: kéo gần cuối chương thì tự nối chương sau", "Độ rộng bảng chọn chương (rê vào chấm tròn góc phải)", "Cỡ chữ trong bảng chọn chương".

## Bổ sung v0.7.5
- Trình đọc, dưới mỗi chương: "Xem thêm bình luận" -> "Tải trang bình luận kế tiếp của chương này"; "Thử lại" -> "Tải lại bình luận của chương này".

## Bổ sung v0.7.6
- Cài đặt > COMIC > Trình đọc truyện: thanh trượt "Tốc độ cuộn" -> "Tốc độ cuộn trang truyện khi lăn chuột hoặc bấm ↑ ↓ (100% = bình thường, cao hơn = cuộn nhanh hơn)"; nút "Đặt lại tốc độ" -> "Đưa tốc độ cuộn về 100%".
- Trình đọc không có nút mới (F và Shift + F là phím, liệt kê ở Cài đặt > Phím tắt).

## Bổ sung v0.7.7
- Không có nút / tooltip mới (đã bỏ Shift + F).

## Bổ sung v0.7.8
- Thanh tab chỉ còn 4 chấm; đã bỏ tooltip "Chương đang đọc (5)". Không có nút / tooltip mới.

## Bổ sung v0.7.9
- Ô nhập bình luận: "Nhập bình luận (5-500 ký tự); cần đăng nhập website, chưa đăng nhập thì app sẽ mở khung đăng nhập". Nút "Gửi": "Gửi bình luận lên website".

## Bổ sung v0.7.10 (Trình đọc)
- Tùy chỉnh Trình đọc: thanh "Độ rộng (đọc thường)" -> "Độ rộng trang truyện khi đọc trong app (không bấm F)" (thay cho "Độ rộng trang"); thanh MỚI "Độ rộng (toàn màn hình)" -> "Độ rộng trang truyện khi bấm F để toàn màn hình; riêng, không ảnh hưởng chế độ đọc thường".

## Bổ sung v0.7.11 (cửa sổ truyện)
- Nút X góc phải khung Bình luận: "Đóng khung bình luận (phím Esc)". Tùy chỉnh > Trang truyện: thanh "Cỡ chữ" -> "Cỡ chữ trong cửa sổ truyện: tên, giới thiệu, thể loại, danh sách chương (80-150%)".

- (v0.8.3) Thanh tab, nút nguồn truyện (trang Khám phá / Theo dõi): "Nguồn truyện: Góc Truyện Tranh" (chữ G xanh), "Nguồn truyện: HentaiVnx" (chữ H cam). Nút đang chọn có viền sáng.
- (v0.8.5) Tooltip nút nguồn truyện (thanh tab) thêm gợi ý phím: "Nguồn truyện: Góc Truyện Tranh (Tab: đổi nguồn)", "Nguồn truyện: HentaiVnx (Tab: đổi nguồn)". Viên thuốc dưới giữa Khám phá / Theo dõi và chữ giới thiệu trong cửa sổ truyện hiện "Đang tải… N%" (không có nút mới).

- (v0.8.13) Bình luận (khung bình luận + Trình đọc), dưới mỗi bình luận: "Cảm xúc" = "Chọn cảm xúc cho bình luận này (bấm lại cùng cảm xúc để gỡ)"; 5 nút Thích / Thương / Haha / Buồn / Giận = "Chọn cảm xúc: <tên>"; "Xóa" (chỉ bình luận của mình) = "Xóa bình luận của bạn khỏi website", xác nhận "Xóa" = "Xóa hẳn bình luận của bạn khỏi website"; "Báo cáo" = "Báo cáo bình luận không lành mạnh cho website", xác nhận "Báo cáo" = "Gửi báo cáo bình luận không lành mạnh cho website"; "Hủy" = "Không làm gì".

- (v0.8.14) Bình luận: 5 nút cảm xúc nay là icon (👍 Thích, 🥰 Thương, 😆 Haha, 😢 Buồn, 😡 Giận), tooltip giữ nguyên "Chọn cảm xúc: <tên>"; chip đếm bên dưới bình luận là icon + số, tooltip "<n> người: <tên>".

- (v0.8.15) Trung tâm âm thanh > Chế độ đầu ra: tooltip hai thẻ Exclusive giữ nguyên; dòng ghi chú dưới thẻ hiện trạng thái thật ("Đang phát WASAPI Exclusive: <Hz, bit>" hoặc "Không mở được Exclusive (...), đang phát Shared.").

## Bổ sung v0.8.16 (Thư viện > Công cụ hàng loạt)
| Thành phần | Tooltip |
|---|---|
| Nút "Hàng loạt" (hàng nút Thư viện) | Công cụ hàng loạt cho các bài đang xem: Tải bìa, Điền thể loại, Xóa cụm chữ |
| Tab "Tải bìa hàng loạt" | Tìm ảnh bìa từ 1200 px trở lên cho các bài đang xem (bỏ qua bài đã đủ cỡ), rồi mới ghi vào file khi bạn bấm Áp dụng |
| Tab "Điền thể loại" | Tra thể loại trên iTunes / Deezer cho các bài đang xem rồi ghi vào tag khi bạn bấm Áp dụng |
| Tab "Xóa cụm chữ" | Xóa một cụm chữ khỏi tên các bài đang xem và ghi đè lên file nhạc |
| Ô "Tra lại cả bài đã có thể loại" | Bỏ chọn: chỉ điền cho bài chưa có thể loại |
| Ô nhập cụm chữ | Nhập cụm chữ cần xóa (không phân biệt hoa thường), ví dụ: (Official MV) |
| Nút "Bắt đầu tìm" / "Xem trước" | Chưa ghi gì vào file: chỉ tìm và hiện danh sách để bạn kiểm tra |
| Nút "Dừng" | Dừng việc đang chạy (kết quả đã có vẫn giữ) |
| "Chọn hết" / "Bỏ chọn hết" | Chọn tất cả bài có kết quả / Bỏ chọn tất cả |
| Ô tick từng dòng | Chọn / bỏ chọn bài này để ghi |
| Nút "Áp dụng (N bài)" | Ghi kết quả đã chọn vào file nhạc (sẽ hỏi xác nhận) |
| "Ghi" / "Hủy" (xác nhận) | Xác nhận: bắt đầu ghi vào file nhạc / Không ghi gì cả |

## Bổ sung v0.8.17 (Thư viện > Panel thông tin bài hát)
| Thành phần | Tooltip |
|---|---|
| Ô Tên bài | Sửa tên bài (bấm Lưu tag để ghi vào file) |
| Ô Nghệ sĩ | Sửa nghệ sĩ; nhiều người cách nhau bằng dấu phẩy |
| Ô Album | Sửa tên album |
| Ô Năm | Sửa năm phát hành (chỉ số) |
| Ô Thể loại | Sửa thể loại |
| Ô Ghi chú | Sửa ghi chú của bài |
| Ô ReplayGain Gain | Độ chỉnh âm lượng của bài, ví dụ -8.20 dB |
| Ô ReplayGain Peak | Đỉnh tín hiệu của bài, ví dụ 1.000000 |
| Nút Xóa thông số ReplayGain | Xóa trắng hai ô ReplayGain (bấm Lưu tag để ghi vào file) |
| Nút Lưu tag | Ghi các ô trên vào file nhạc |
| Nút Xóa bài | Xóa file nhạc này (vào Thùng rác, hỏi lại trước); bài đang phát: Bài đang phát, hãy chuyển sang bài khác rồi xóa |
| Nút Xóa thật / Hủy | Chuyển file này vào Thùng rác (khôi phục được) / Không xóa |
| Menu chuột phải bài: Thích / Bỏ Thích | Thích bài này (lưu vào Đã thích) / Bỏ bài này khỏi Đã thích (thay nút tim đã bỏ khỏi hàng bài) |
| Khối "Thư viện: Panel thông tin bài" | Kéo dời / đổi dài-hẹp trong Tùy chỉnh giao diện (Shift + `) |

## Bổ sung v0.8.18
| Thành phần | Tooltip |
|---|---|
| Nút Đổi ảnh (panel bài) | Chọn ảnh từ máy làm bìa và ghi vào file nhạc |
| Nút Xuất file (panel bài) | Lưu bìa này thành file ảnh cạnh bài nhạc rồi mở thư mục |
| Nút Tìm Online (panel bài) | Mở bảng Tìm ảnh bìa Online (ảnh bìa từ Apple Music, Deezer) cho bài đang chọn |

## Bổ sung v0.8.19
| Thành phần | Tooltip |
|---|---|
| Lưu rồi chuyển | Ghi tag đang sửa vào file rồi chuyển sang bài mới |
| Bỏ thay đổi | Bỏ phần đang sửa và chuyển sang bài mới |
| Ở lại | Quay lại bài đang sửa |

## Bảng Tìm ảnh bìa Online (v0.8.20)
| Thành phần | Tooltip |
|---|---|
| Ô từ khóa | Sửa từ khóa rồi bấm Tìm kiếm hoặc Enter (ví dụ: Lăng LD 11) |
| Nút Tìm kiếm | Tìm ảnh bìa trên Apple Music và Deezer, đã lọc bỏ kết quả không liên quan |
| Ảnh bìa trong lưới | Tên · nghệ sĩ (nguồn). Bấm để chọn, bấm đúp để dùng ngay |
| Nút Dùng ảnh này | Tải ảnh lớn và ghi làm bìa vào file nhạc |

## Chọn nhiều bài + bảng Tải bìa hàng loạt (v0.8.21)
| Thành phần | Tooltip |
|---|---|
| Nút Tải bìa (panel nhiều bài) | Tìm ảnh bìa online cho các bài đã chọn, xem trước rồi mới ghi |
| Nút Điền thể loại (panel nhiều bài) | Tra thể loại cho các bài đã chọn rồi ghi vào tag |
| Nút Xóa cụm chữ (panel nhiều bài) | Xóa một cụm chữ khỏi tên các bài đã chọn |
| Nút Bỏ chọn (panel nhiều bài) | Bỏ chọn tất cả, quay về xem một bài |
| Ô tick từng dòng (Tải bìa) | Chọn / bỏ chọn bài này để ghi bìa |
| Tên bài (Tải bìa) | Bấm để chọn ảnh bìa khác cho bài này |
| Nút Chọn ảnh này (chọn ảnh cho một dòng) | Dùng ảnh này cho bài đó trong bảng (chưa ghi vào file, bấm Áp dụng ở bảng sau) |

## Bảng Điền thể loại (v0.8.22)
| Thành phần | Tooltip |
|---|---|
| Ô tick bài (Tìm thấy) | Chọn / bỏ chọn bài này để ghi thể loại |
| Nút thể loại (hàng chip) | Gán thể loại này cho các nghệ sĩ đã tick |
| Ô tick nghệ sĩ (Không tìm thấy) | Tick để gán thể loại cho nghệ sĩ này (và để Áp dụng ghi nhóm này) |
| Ô gõ thể loại của nhóm | Gõ thể loại cho cả nhóm nghệ sĩ này |

## Bảng Xóa cụm chữ (v0.8.23)
| Thành phần | Tooltip |
|---|---|
| Ô cụm chữ cần xóa | Gõ cụm chữ cần xóa (không phân biệt hoa thường), ví dụ: (Official MV). Danh sách bên dưới đổi theo khi bạn gõ |
| Ô tick từng dòng | Chọn / bỏ chọn bài này để đổi tên |

## Bổ sung v0.8.26 - Panel thông tin bài (Thư viện)
| Thành phần | Tooltip |
|---|---|
| Dòng "ĐỊNH DẠNG · bit · kHz · kbps" dưới bìa | Định dạng · độ sâu bit · tần số lấy mẫu · tốc độ bit |
| Dòng "dung lượng · BPM" | Dung lượng file · nhịp (BPM, đọc từ tag; — là chưa có) |
| Nút Tìm Online (đã đổi lời) | Tìm ảnh bìa trên Apple Music và Deezer rồi chọn ghi vào file |
| Nút Tìm lyric | Tìm lời bài này trên LRCLIB, NetEase và trong tag; Áp dụng sẽ lưu file .lrc cạnh bài nhạc |

## Bổ sung v0.8.27 - Lưới thông số + gạch dọc (Thư viện)
(Thay hai dòng "ĐỊNH DẠNG...", "dung lượng · BPM" của v0.8.26; BPM đã bỏ.)
| Thành phần | Tooltip |
|---|---|
| Ô Định dạng | Định dạng file nhạc |
| Ô Độ sâu | Độ sâu bit của âm thanh (nhạc nén MP3 / AAC không có) |
| Ô Tần số | Tần số lấy mẫu |
| Ô Tốc độ | Tốc độ bit trung bình của bài |
| Ô Dung lượng | Dung lượng file nhạc |
| Ô Bìa | Kích thước bìa nhúng trong file (rộng × cao) và dung lượng bìa |
| Khối Tùy chỉnh "Thư viện: Gạch ngăn panel thông tin" (n.libdiv2) | Kéo để dời, chấm góc đổi độ dài của gạch ngăn danh sách và panel |

## Bổ sung v0.8.29 - Panel thông tin bài (thay lưới 6 ô của v0.8.27)
| Thành phần | Tooltip |
|---|---|
| Chip định dạng / bit / kHz / kbps / dung lượng | Định dạng file nhạc / Độ sâu bit của âm thanh / Tần số lấy mẫu / Tốc độ bit trung bình của bài / Dung lượng file nhạc |
| Nút Tìm bìa Online (trước là "Tìm Online") | Tìm ảnh bìa trên Apple Music và Deezer rồi chọn ghi vào file |
| Mục ReplayGain (thu gọn) | Bấm để mở / đóng hai ô Gain và Peak |
- (v0.8.30) Bình luận: nút cảm xúc đã chọn hiện ICON (tooltip "Bạn đã chọn: <tên> (bấm để đổi hoặc gỡ)"), không hiện chữ. Tùy chỉnh: Trình đọc > Bình luận > Cỡ chữ = "Cỡ chữ bình luận ở cuối mỗi chương trong Trình đọc (70-200%)".

- (v0.8.38) Cửa sổ truyện > khung Lượt xem dưới bìa: "Số lượt xem của truyện".


- (v0.8.48, Android) Ô Tìm nhanh: "Tìm nhanh bài hát, nghệ sĩ, album, truyện"; logo nguồn truyện: "Nguồn truyện: ... (chạm: đổi sang ...)". Chấm trang và nút cửa sổ không có trên Android.
- (v0.8.53, Android) 4 chấm trang bên trái ô Tìm nhanh dùng lại tooltip PAGE_TIPS của PC (Đang phát / Thư viện nhạc / Khám phá / Theo dõi). Thay câu "Chấm trang ... không có trên Android" ở v0.8.48.

- (v0.8.59, Cài đặt > Thư viện nhạc) Ô liên kết Drive: "Liên kết thư mục Google Drive chứa nhạc (đặt chia sẻ 'Bất kỳ ai có liên kết'). Có khóa Drive bên dưới thì Thư viện nghe thẳng từ Drive, không lưu file về máy. Để trống = dùng nhạc trên máy". Ô khóa: "Khóa Google Drive API dùng để đọc danh sách và phát nhạc từ thư mục Drive; bấm Quét để nạp lại".

- (v1.1.7, Khám phá > Kết nối website, PC) Nút "Tạo mã điện thoại": "Tạo mã 8 số để đăng nhập website trên điện thoại (cần đã đăng nhập website trên PC)". Nút "Lưu địa chỉ": "Lưu địa chỉ Worker của bạn trên máy này".
- (v1.1.7, Theo dõi, Android) Nút "Đăng nhập": "Đăng nhập website bằng mã 8 số tạo từ PC". Nút "Đăng xuất": "Xóa mã đăng nhập website trên điện thoại".


## v1.1.12 (cập nhật)
- Các dòng "Chấm vàng / chấm xanh dương thanh tab" ở trên ĐÃ BỎ (v1.1.12). "Mini-Player (icon cửa sổ nhỏ, thanh tab)" nay nằm ở Thanh phát.

| Thành phần | Tooltip |
|---|---|
| Mini-Player (icon, Thanh phát, trái nút Thích) | Mini-Player: thu cửa sổ thành thanh nhỏ luôn nằm trên cùng (M) |
| Cài đặt > Cấu hình > nút Mở bảng Cấu hình | Mở bảng 3 ô: Lưu / Dùng / bật tắt từng ô |
| Nút Đọc từ đầu (cửa sổ truyện) | Đọc từ chương đầu tiên (trong Trình đọc bấm F để toàn màn hình) |
| Nút Đã đọc (cửa sổ truyện) | Đánh dấu đã đọc: chọn đến chương mới nhất hoặc đến một chương tự chọn |
| Nút Chọn chương… (đang chờ chọn) | Bấm một chương trong danh sách: các chương từ đầu đến chương đó được đánh dấu đã đọc (bấm nút này để hủy) |
| Mục Đã đọc đến chương mới nhất | Đánh dấu đã đọc mọi chương, từ chương đầu đến chương mới nhất hiện có |
| Mục Đã đọc đến chương chọn... | Rồi bấm một chương trong danh sách: các chương từ đầu đến chương đó được đánh dấu đã đọc |
| Chương trong danh sách (đang chờ chọn) | Đánh dấu đã đọc đến Chương N |

| Cài đặt > Thư viện nhạc: nút "Gửi danh mục ngay" (v1.1.16) | Gửi tên bài, nghệ sĩ, bìa, thời lượng của nhạc trên máy lên Worker để điện thoại hiện đủ thông tin (tự gửi khi thư viện đổi) |
| Thanh phát (Android) `b.padd`: nút + (v1.2.6) | Thêm bài đang phát vào một danh sách phát (hoặc tạo danh sách mới) |
| Thanh phát (Android) `b.plist`: nút thư mục (v1.2.6) | Chọn danh sách phát: phát các bài trong danh sách đó (kể cả Ngẫu nhiên / Lặp lại) |
| Thanh phát (Android): Ngẫu nhiên, Lặp lại (v1.2.6) | Cùng nội dung như thanh phát PC (hàng nút thứ hai) |

- (v1.2.8) Thanh phát điện thoại xếp lại 3 nhóm (tooltip giữ nguyên). Thư viện điện thoại bỏ nút Thư mục và các ô Sắp xếp / Thập niên / Chất lượng / Cỡ bìa (tooltip giữ cho PC).

## Đang phát - điện thoại (v1.2.12, phone_now.rs)
- Bìa hé hai bên: "Phát bài trước" / "Phát bài kế". Thanh tua: "Kéo hoặc chạm để tua".
- Lặp lại / Trước / Phát-Tạm dừng / Kế / Ngẫu nhiên: như Thanh phát (chữ "chạm").
- Nút Lời bài hát: "Hiện lời bài hát thay cho ảnh bìa" / "Ẩn lời, hiện lại ảnh bìa".

- (v1.2.20) Điện thoại, trang Đang phát: nút bánh răng góc phải dưới "Trung tâm âm thanh: ReplayGain, Crossfade, Crossfeed, Gapless". Bảng gọn: "Đóng"; ReplayGain "Cân bằng âm lượng giữa các bài theo tag ReplayGain; áp dụng từ bài kế tiếp"; Crossfade "Bài cũ nhỏ dần, bài mới to dần khi chuyển bài tự động"; Crossfeed "Trộn nhẹ hai kênh cho đỡ mỏi tai khi nghe tai nghe (nhạc stereo)"; Gapless "Nối liền hai bài kế tiếp, không khoảng lặng; Crossfade bật thì Crossfade được ưu tiên".

- (v1.3.0) Tab Thông tin, thẻ Xác thực Hi-Res: nút "Kiểm tra" / "Kiểm tra lại": "Đọc toàn bộ file (FLAC / WAV) để xem có phải Hi-Res / lossless thật: mã MD5, bit thật, điểm cắt tần, dấu vết MP3 / AAC". Dòng kết luận: tooltip là lý do chi tiết của bộ kiểm tra.

## Đính chính v1.3.1
Tab Xem phổ cũ (analyze.rs, spec_view.rs, speccache.rs, techcache.rs, techscan.rs, nút / tooltip của phổ, ô Cutoff / DR / RG, tiến độ Quét thông số) ĐÃ GỠ; các mục mô tả chúng ở trên không còn hiệu lực. Tab Thông tin chỉ còn thẻ Xác thực Hi-Res (ui/now/hires_view.rs + audio/hires).
- (v1.3.4) Nút "Sao chép báo cáo": "Chép toàn bộ thông số thành chữ".

- (v1.3.7) Ô "Tab Thông tin" trong Tùy chỉnh giao diện trang Đang phát: dùng cùng tooltip của các ô cỡ chữ khu khác (hàm fsel / wsel).
- (v1.3.8) Khung xác nhận Hi-Res cạnh chữ "Thông tin âm thanh" (tab Thông tin): "Kết quả xác thực chất lượng Hi-Res của bài này. Chi tiết ở thẻ \"Xác thực chất lượng Hi-Res\" bên dưới."
- (v1.3.8) Phổ đồ (tab Thông tin): rê chuột hiện tooltip theo con trỏ "m:ss · tần số kHz · mức dB" của điểm đang trỏ.
- (v1.3.9) Tab Thông tin: "Phổ đồ" / "Đường cong phổ" / "Phân bổ bit" (mô tả biểu đồ, bấm lại để ẩn); "⤢ Phóng to": "Mở biểu đồ lớn toàn cửa sổ"; "↻ Phân tích lại": "Đọc lại cả file và vẽ lại"; "✕ Thu nhỏ": "Đóng biểu đồ lớn (Esc)"; rê trên biểu đồ hiện số tại điểm trỏ.
- (v1.3.11) Cài đặt > Thư viện nhạc, nút "Quét chất lượng": "Phân tích Hi-Res các bài chưa có kết quả; bài đã quét được bỏ qua".
- (v1.3.12) Cài đặt > Kho tiện ích: tab "Tiện ích": "Danh sách tiện ích trong các kho đang bật"; "Đã cài": "Tiện ích đã cài trên máy, bản mới và tình trạng gói"; "Kho": "Thêm, bật / tắt, làm mới, xóa địa chỉ kho"; "Làm mới tất cả": "Tải lại danh sách của mọi kho đang bật và kiểm tra bản cập nhật"; "Kiểm tra toàn vẹn": "Băm lại mọi gói đã cài và so với SHA256 đã lưu để phát hiện gói hỏng / mất"; ô Tìm: "Tìm tiện ích theo tên, mô tả hoặc nhãn (không cần gõ dấu)"; "Chi tiết": "Xem thông tin đầy đủ của tiện ích"; "Cài": "Tải gói, kiểm tra SHA256 rồi cài"; "Cài lại": "Gói đã cài bị hỏng hoặc mất: tải lại và kiểm tra SHA256"; "Cập nhật": "Tải bản mới, kiểm tra SHA256 rồi thay bản cũ (bản cũ chỉ xóa sau khi bản mới cài xong)"; "Gỡ cài đặt" / "Gỡ" / "Hủy": gỡ cần xác nhận; "Kiểm tra gói": "Băm lại gói đã cài và so với SHA256 đã lưu"; "< Quay lại": "Về danh sách"; ô địa chỉ kho: "Địa chỉ của file registry (JSON) do người cung cấp kho đưa. Chỉ nhận https://"; "Thêm kho": "Thêm kho này vào danh sách và tải dữ liệu ngay"; "Làm mới" (kho): "Tải lại danh sách tiện ích của kho này"; "Tắt" / "Bật": "Tắt kho: ẩn tiện ích của kho khỏi danh sách (tiện ích đã cài vẫn giữ). Bật lại để dùng tiếp"; "Xóa kho": "Xóa địa chỉ kho khỏi danh sách (cần xác nhận; tiện ích đã cài không bị gỡ)".
