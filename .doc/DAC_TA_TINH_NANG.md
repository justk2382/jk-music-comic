# ĐẶC TẢ TÍNH NĂNG JUST.K (bản chuẩn để dựng lại bằng Rust)

Nguồn: QUY_TAC_THIET_KE_CODE.md mục B4 (quyết định của người dùng), mã bản web 3.3.11, ảnh chụp màn hình người dùng gửi 2026-12-05. Ký hiệu: **Giữ** = dựng lại; **BỎ** = người dùng đã quyết định bỏ; **Giữ (đã chốt)** (cũ) = đã chốt 2026-12-05, xem KE_HOACH_BUILD.md mục 6: tất cả nay là **Giữ** trừ các mục ghi BỎ. Chi tiết chưa kiểm tra ghi "Cần kiểm tra".

## 1. Khung cửa sổ và điều hướng (Giữ)
- Thanh tab trên cùng: logo `just.k` + số phiên bản (bấm = chuyển MUSIC / COMIC); icon Trang chủ; **6 chấm tròn** điều hướng (Trang chủ, Đang phát, Thư viện nhạc, Khám phá, Theo dõi, Chương đang đọc); hai mũi tên mép xoay vòng các chấm; ô **Tìm nhanh** (Ctrl+K: bài hát, nghệ sĩ, album); nút Tải lại; nút Công cụ (rê chuột mở bảng chọn); nút Mini-Player; nút Cài đặt / tinh chỉnh; thu nhỏ, phóng to, đóng.
- Thanh phát ở đáy (ẩn ở Trang chủ): bìa nhỏ + tên bài / nghệ sĩ (chạy chữ, không cắt), Trộn, Trước, Phát / Tạm dừng, Kế tiếp, Lặp, thanh tiến độ + thời gian, nút Thích, Thêm vào danh sách phát, Equalizer / Trung tâm âm thanh, âm lượng.
- Chế độ Mini-Player luôn nổi trên cùng (Ctrl+Alt+M). Khay hệ thống, phím media Windows. Cửa sổ nhớ cỡ và vị trí (có nút lưu / bỏ cố định).
- Trang con (Nghệ sĩ, Danh sách phát, Lịch sử, Album) mở từ các trang chính; Backspace / Esc lùi một cấp.

## 2. Trang chủ (Giữ; bỏ hiệu ứng)
- Dòng lời chào theo buổi + thứ ngày tháng + đồng hồ (có công tắc).
- **Hero** (khung nổi bật cao ~282 px, bo góc): tự đổi mỗi `hero_sec` giây, dừng khi rê chuột; nhạc (album / Daily Mix) và truyện xoay xen kẽ, không trộn trong một khung; mẫu 1, 2 hoặc 3 ô theo số mục; tiêu đề tối đa 2 dòng, phụ đề 1 dòng; nút chính Nghe ngay / Đọc tiếp (nút đặc tối, chữ trắng) và Chi tiết; pill ‹ 01 / 13 › + thanh tiến trình; phím ← → khi hero được focus. Bìa đúng tỉ lệ (album 1:1, truyện 2:3, cắt mép, không méo). BỎ: parallax, nghiêng bìa, nền ambient blur, chữ chuyển động.
- Hai hàng bìa dưới hero: **Chương mới** của truyện theo dõi (bìa 2:3, tên trên bìa, nhãn +N = chương mới nhất trừ đã đọc) và **Album nên nghe**; mỗi hàng hiện ô nguyên, phần còn lại cuộn ngang bằng bánh xe; có vạch mỏng ngăn.
- Cột bên phải: **Đang phát** (bìa, tên bài, Bài trước / Bài sau, âm lượng, chọn danh sách phát), **Nghệ sĩ đang khám phá** (ảnh + tên nghệ sĩ bài đang phát), **Đang đọc** (truyện gần nhất, bấm = đọc tiếp), **Mix cho hôm nay** (lưới 2x2, mỗi ô bìa ghép 4 ảnh, không chữ), **Nghệ sĩ bạn có thể thích** (khung xám, 3 ô nguyên + cuộn ngang). Hai vạch dọc mỏng ở khe giữa.
- Trang chủ vừa một trang, không cuộn dọc; cửa sổ nhỏ hơn 820 x 1180 thì thu nhỏ theo bậc.
- Cài đặt Trang chủ: công tắc ẩn / hiện từng khối, số Mix (1-4), số nghệ sĩ (5-20), `hero_sec`, đồng hồ.

## 3. Đang phát (Giữ; lời / phổ: Giữ (đã chốt))
- Khung ảnh bìa lớn + tên bài, nghệ sĩ - album - năm; nhãn kỹ thuật (FLAC, 16 bit · 44.1 kHz, kbps, Cutoff, DR, ReplayGain) [soi phổ: Giữ (đã chốt)]; nút Thích, Thêm vào danh sách phát, Mở thư mục chứa file.
- Hàng điều khiển: Trộn, Trước, Phát / Tạm dừng, Kế, Lặp, thanh tua có thời gian, âm lượng, chọn danh sách phát. Vạch ngăn kéo thả được (Cần kiểm tra: có giữ không).
- Lời bài hát chạy theo nhạc (.lrc, bấm dòng để tua; chế độ Karaoke toàn màn hình; trình sửa lời): Giữ (đã chốt). Bài tiếp theo / hàng đợi. Phổ tần trực tiếp: **BỎ** (đã chốt). BỎ: khối 3D, hiệu ứng bìa, chữ nhấp nháy.

## 4. Thư viện nhạc (Giữ)
- Chuyển **Album | Bài hát**, đếm số bài; nút **Phát** và **Trộn**; ô lọc / tìm trong thư viện; chọn sắp xếp (nhấn tiêu đề cột: tăng, giảm, mặc định).
- Cây **Thư mục** bên trái (Tất cả thư mục, thư mục con, số bài mỗi thư mục, thu gọn / mở).
- Danh sách bài (ảo hóa): thumbnail 56 px/hàng, Tên bài, Ca sĩ, Album, nhãn định dạng (FLAC, M4A...), Thời gian, tim Thích; hàng đang phát và hàng chọn nổi bật; chọn nhiều (Shift); chuột phải: Phát danh sách phát..., thêm vào hàng chờ, mở thư mục, xóa file (có xác nhận); bấm tên ca sĩ / album = lọc theo đó.
- Lưới Album: bìa, bấm = trang album (Phát toàn bộ, Trộn, bỏ lọc). Kéo thả file nhạc vào app để thêm. Thanh cuộn nhớ vị trí riêng từng danh sách.
- Quét thư viện (luồng nền), theo dõi thư mục thay đổi, Đã thích, Danh sách phát (tạo, đổi tên, xóa không xóa file, đổi bìa ngẫu nhiên), trang Nghệ sĩ (ảnh, thông tin, đổi ảnh).

## 5. Khám phá (Giữ)
- Lưới bìa truyện (nguồn goctruyentranh), mỗi thẻ: bìa 2:3, tên truyện trên bìa, "Chương N" dưới bìa; tìm theo tên, cuộn vô hạn (tải thêm trước ~8 hàng, nối vào cuối, hàng cuối luôn đủ cột); nút Về đầu trang; ảnh bìa cache trên đĩa (tối đa 2 GB), thông tin truyện / chương cache (hiện cache trước, hỏi lại ở nền; làm mới khi quá 5 phút).
- Bấm thẻ: cửa sổ truyện (bìa lớn, giới thiệu, nút Đọc từ chương đầu, Theo dõi, danh sách chương, Tải lại chương, bình luận).

## 6. Theo dõi, lịch sử, đọc truyện (Giữ)
- **Truyện theo dõi**: lưới như Khám phá, nhãn chương mới, bấm = đọc tiếp; đồng bộ theo danh sách theo dõi trên website (cần đăng nhập, tối đa 5 phút / lần, nút Tải lại ép đồng bộ), thứ tự theo website, truyện chỉ có ở app xếp cuối; đẩy Theo dõi + lịch sử đọc ngược lên website. Worker Cloudflare / bản điện thoại / Android: **BỎ** (tạm chỉ làm bản PC); lịch sử đọc lưu cục bộ.
- **Trình đọc**: cuộn dọc, 3 nấc (bấm chương = toàn màn hình, Esc = full app, Esc nữa = về cửa sổ truyện, Backspace thoát thẳng); chương trước (←) / sau (→); tự nối chương sau (đọc liên tục, có công tắc); tự tải bình luận cuối chương; ↑ / ↓ cuộn; bảng chỉnh trình đọc (Shift + `: độ rộng, khoảng cách, độ sáng, nền trắng / theo theme); mini-player nhạc mỏng + chấm + danh sách chương rê chuột hiện.
- **Bình luận**: xem, tải thêm, trả lời, gửi (5-500 ký tự, cần đăng nhập), cảm xúc 5 emoji 👍 🥰 😆 😢 😡, báo cáo, xóa, ẩn spoiler.
- **Trang Lịch sử: BỎ** (đã chốt 2026-12-05). Vẫn lưu "đang đọc / đã đọc" để hero và thẻ Đang đọc dùng; không có trang thống kê.
- API website đang dùng (Cần kiểm tra khi dựng): `/api/v2/search`, `/api/v2/home/filter`, `/api/comic/{id}/chapter`, `/api/chapter/loadAll`, `/api/comic/follow`, `/api/user/tracking`, `/api/comic/comments`, `/api/user/addComment`, `addReactComment`, `deleteComment`, `reportComment`.
- Đăng nhập / bình luận / đẩy Theo dõi lên website: **HOÃN** đến khi bản PC ổn định (đã chốt). Trước đó chỉ đọc truyện, tìm, theo dõi cục bộ. RỦI RO: bản cũ đăng nhập qua WebView; bản native sẽ cần dán mã / token, chưa xác minh.

## 7. Công cụ (Giữ (đã chốt) từng mục)
- Sửa tag & Soi phổ (đọc / ghi tag, bìa, soi lossless: phổ, Cutoff, DR, clipping; ghi tag phải hỏi xác nhận) · Cắt & Ghép nhạc (cần ffmpeg) · Sắp xếp thư viện (đổi tên / chuyển file) · Thể loại · **Tải nhạc (BỎ)**.

## 8. Cài đặt
- Giữ: thư mục nhạc, đường dẫn ffmpeg (nếu còn Công cụ), Kiểu giao diện (Tối / Sáng / Xám trong), cỡ chữ vùng, Trang chủ, Phím tắt (MUSIC / COMIC riêng + nhóm Chung), COMIC (Giao diện app; Trình đọc; Nguồn & tài khoản: địa chỉ website, đăng nhập, xóa lịch sử), Trung tâm Âm thanh (thiết bị, chế độ phát, Equalizer, ReplayGain, Crossfade, Gapless; Ctrl + cuộn đổi thiết bị), Sao lưu / khôi phục cài đặt, Dữ liệu.
- BỎ: Kính / Fluid / độ mờ / Mica, trang Hiệu ứng (vfx, tilt, 3D, nhịp bìa, chữ nhấp nháy), chế độ kéo thả bố cục tự do (`ui_free`, Chỉnh bố cục), chuyển trang có hiệu ứng.

## 9. Phím tắt (khai báo một nơi)
`F1` MUSIC · `F2` COMIC · `Tab` chuyển trang · `Ctrl+K` tìm nhanh · `1-6` theo đúng thứ tự 6 chấm tròn (Trang chủ, Đang phát, Thư viện nhạc, Khám phá, Theo dõi, Chương đang đọc), `7` Công cụ (đã chốt 2026-12-05) · `` ` `` mở / đóng Cài đặt · `Esc` đóng lớp đang mở / lùi một cấp · `Shift+`` ` chỉnh giao diện / bảng trình đọc · `Space` phát / tạm dừng · `Ctrl+Alt+M` Mini-Player · `Backspace` lùi · `← →` chương trước / sau · `↑ ↓` cuộn khi đọc. Phím không gán được: F5, Ctrl+A/C/V/X/Z/Y/S/R/W/T/Q/P, Alt+F4.

## 10. Dữ liệu
App mới là app RIÊNG, dữ liệu riêng (`justk_rs`), KHÔNG đọc / ghi `data/` của app cũ (đã chốt 2026-12-05). Có thể làm công cụ nhập từ app cũ sau, khi người dùng yêu cầu. Cấu trúc cũ để tham chiếu khi làm nhập:
`data/justk_music.json` (cấu hình, thư mục nhạc, danh sách phát), `data/comic_lib.json` (theo dõi, lịch sử đọc), `data/comic_cache/` (bìa, meta), `data/taste.json` (số lần nghe), `data/justk_artist` (cache nghệ sĩ). Cần kiểm tra cấu trúc thật trước khi viết bộ đọc.
