# ICON VÀ TOOLTIP CỦA JUST.K (trích từ app cũ, làm chuẩn cho bản Rust)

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
