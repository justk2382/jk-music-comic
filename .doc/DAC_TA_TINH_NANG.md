# ĐẶC TẢ TÍNH NĂNG JUST.K (bản chuẩn để dựng lại bằng Rust)

Nguồn: QUY_TAC_THIET_KE_CODE.md mục B4 (quyết định của người dùng), mã bản web 3.3.11, ảnh chụp màn hình người dùng gửi 2026-12-05. Ký hiệu: **Giữ** = dựng lại; **BỎ** = người dùng đã quyết định bỏ; **Giữ (đã chốt)** (cũ) = đã chốt 2026-12-05, xem KE_HOACH_BUILD.md mục 6: tất cả nay là **Giữ** trừ các mục ghi BỎ. Chi tiết chưa kiểm tra ghi "Cần kiểm tra".

## 1. Khung cửa sổ và điều hướng (Giữ)
- Thanh tab trên cùng: (từ v0.0.70 bỏ chữ logo just.k; số phiên bản nằm ngay sau viên thuốc 6 chấm); **6 chấm tròn** điều hướng (Trang chủ, Đang phát, Thư viện nhạc, Khám phá, Theo dõi, Chương đang đọc); hai mũi tên mép xoay vòng các chấm; ô **Tìm nhanh** (Ctrl+K: bài hát, nghệ sĩ, album); nút Tải lại; nút Công cụ (rê chuột mở bảng chọn); nút Mini-Player; nút Cài đặt / tinh chỉnh; thu nhỏ, phóng to, đóng.
- Thanh phát ở đáy (ẩn ở Trang chủ): bìa nhỏ + tên bài / nghệ sĩ (chạy chữ, không cắt), Trộn, Trước, Phát / Tạm dừng, Kế tiếp, Lặp, thanh tiến độ + thời gian, nút Thích, Thêm vào danh sách phát, Equalizer / Trung tâm âm thanh, âm lượng.
- (v0.0.66) Đã BỎ chế độ ảnh bìa làm nền cửa sổ và nút Tải lại ở thanh tab. Thanh tab có nút Công cụ (menu các trang công cụ, chưa làm) và nút Cấu hình (3 ô lưu / dùng toàn bộ cài đặt + giao diện tùy chỉnh, áp dụng ngay).
- Chế độ Mini-Player luôn nổi trên cùng (Ctrl+Alt+M). Khay hệ thống, phím media Windows. Cửa sổ nhớ cỡ và vị trí (có nút lưu / bỏ cố định); có ô Khóa cửa sổ (không kéo, không đổi cỡ, không phóng to, không Mini-Player).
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
- (v0.5.2) Đã làm: lưới Khám phá + cuộn vô hạn + cache bìa đĩa + nút Về đầu trang; số đo lưới: cột tối thiểu 140, khe 8, bìa cao 170% (theo ảnh app cũ; mặc định code cũ 14 và 150). Chưa làm: tìm theo tên, chương mới trên thẻ, bấm thẻ.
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
- (ĐỔI 2026-12-06, v0.0.57) Mica xám trong suốt nhẹ: LÀM lại theo yêu cầu người dùng (công tắc Cài đặt; xem QUY_TAC B7). Kính / Fluid / độ mờ vẫn BỎ.

## 9. Phím tắt (khai báo một nơi)
- Ctrl + Shift + P: bật / tắt khung đo CPU + thời gian khung hình (công cụ kiểm hiệu năng, khai báo ở input/keymap.rs `PERF_KEY`; không có trong Cài đặt).
`F1` MUSIC · `F2` COMIC · `Tab` chuyển trang · `Ctrl+K` tìm nhanh (trang 4-6 COMIC: tìm truyện) · `1-6` theo đúng thứ tự 6 chấm tròn (Trang chủ, Đang phát, Thư viện nhạc, Khám phá, Theo dõi, Chương đang đọc), `7` Công cụ (đã chốt 2026-12-05) · `` ` `` mở / đóng Cài đặt · `Esc` đóng lớp đang mở / lùi một cấp · `Shift+`` ` chỉnh giao diện / bảng trình đọc · Mở app theo ô Cấu hình đang chọn · `PageUp` / `PageDown` đổi ô Cấu hình đang bật (trước / sau, vòng tròn) · `Space` phát / tạm dừng · `Ctrl+Alt+M` Mini-Player · `Backspace` lùi (MUSIC: về trang đã xem trước, tối đa 60; COMIC: đóng cửa sổ truyện; không bắt khi đang gõ / có hộp thoại) · `← →` chương trước / sau · `↑ ↓` cuộn khi đọc. Phím không gán được: F5, Ctrl+A/C/V/X/Z/Y/S/R/W/T/Q/P, Alt+F4.

## 10. Dữ liệu
App mới là app RIÊNG, dữ liệu riêng (`justk_rs`), KHÔNG đọc / ghi `data/` của app cũ (đã chốt 2026-12-05). Có thể làm công cụ nhập từ app cũ sau, khi người dùng yêu cầu. Cấu trúc cũ để tham chiếu khi làm nhập:
`data/justk_music.json` (cấu hình, thư mục nhạc, danh sách phát), `data/comic_lib.json` (theo dõi, lịch sử đọc), `data/comic_cache/` (bìa, meta), `data/taste.json` (số lần nghe), `data/justk_artist` (cache nghệ sĩ). Cần kiểm tra cấu trúc thật trước khi viết bộ đọc.

## Bổ sung v0.0.25 - Phím media
- Phím Phát / Tạm dừng, Bài kế, Bài trước trên bàn phím (và ô media Windows) điều khiển app kể cả khi cửa sổ thu nhỏ. Chỉ Windows. Khớp Cài đặt > Phím tắt.

## Bổ sung v0.0.26
- Phím tắt: M = bật / tắt Mini-Player (khớp Cài đặt > Phím tắt).
- Mini-Player: cửa sổ thu thành thanh ~440x112, luôn nằm trên cùng, kéo nền để di chuyển; có Trước / Phát / Kế, thanh tua, Mở rộng, Đóng.
- Khay hệ thống (Windows): biểu tượng + menu Mở / Phát-Tạm dừng / Bài kế / Bài trước / Thoát; bấm trái = ẩn / hiện. Tùy chọn Cài đặt "Đóng cửa sổ thì thu xuống khay" (mặc định tắt).
- Lời: Sửa lời (lưu file .lrc cùng tên, .lrc ưu tiên hơn lời nhúng trong tag), Karaoke (chữ lớn toàn trang, dòng hiện tại sáng; mức từng dòng, chưa sáng từng chữ).
- Mở app: chọn sẵn bài nghe gần nhất (chưa phát; bấm Phát nghe từ đầu, chưa nhớ vị trí giây).

## Bổ sung v0.0.27
- Phím tắt: `←` / `→` (bản nhạc, không phải Trình đọc) lùi / tới 5 giây. Trình đọc COMIC dùng `← →` chuyển chương (làm ở Đợt 4, tách theo trang).
- Tua: bài nào tua trực tiếp không được thì app tự mở lại bài và nhảy tới vị trí (hơi chậm với bài dài).
- Mở app: chọn sẵn bài cuối + vị trí giây; bấm Phát nghe tiếp từ đó.

## Bổ sung v0.0.28 - Trang Đang phát
- Tab: Lời bài hát, Tiếp theo, Sửa lời (Xem phổ: chưa làm). Công cụ lời: − / + độ trễ, Reset, Karaoke. 3 nút icon dưới bìa: Thích, Thêm danh sách phát, Hiện trong thư mục.

## Bổ sung v0.0.33 - Thanh phát và Xem phổ
- Thanh phát: khung bo góc bao quanh; ca sĩ (từng người), album, năm bấm được để mở Thư viện đã lọc; thanh tua tô màu theo bìa bài, đổi màu mượt khi sang bài (tắt được ở Cài đặt).
- Trang Đang phát > tab Xem phổ: kết luận (Lossless / Nghi vấn / Giả / Lossy), 10 ô thông số, 3 dòng chi tiết, 3 biểu đồ (Phổ đồ, Đường cong phổ, Phân bổ bit), nút Phân tích lại. Chip Cutoff / DR và dòng RG / Peak hiện sau khi soi xong. Chưa có: nhận diện upsample thô, "không nhất quán giữa các đoạn", lưu ảnh biểu đồ.
- CHƯA làm: chế độ Tùy chỉnh giao diện kiểu app cũ (kéo thả tự do, đổi cỡ nút / khối / khung lời / bìa; app cũ: web/js/settings/ui_free.js) - làm cho trang Đang phát trước.


## Bổ sung v0.0.35 - Tùy chỉnh giao diện trang Đang phát
- Bật / tắt: `Shift + `` ` (chỉ ở trang Đang phát) hoặc Cài đặt > Trang Đang phát > Tùy chỉnh giao diện. Thoát: nút Xong, Esc hoặc Shift + ` lần nữa.
- Kéo khối để dời; kéo chấm hồng ở góc, lăn chuột hoặc phím + / - để đổi cỡ (khung lời: kéo chấm để đổi rộng / cao); Ctrl + bấm chọn nhiều khối rồi kéo cùng lúc; phím mũi tên dời 1 px (Shift: 10 px); Delete / 0 đặt lại khối chọn.
- Thanh công cụ: Hoàn tác (Ctrl + Z), Làm lại (Ctrl + Y), Lưới Tắt / 8 / 16 px, Vạch căn chỉnh Bật / Tắt (giữ Alt để tạm tắt hút), Đặt lại khối này, Đặt lại tất cả, Xong. Bố cục, vạch, lưới được lưu trong file cấu hình.
- Chưa làm so với app cũ: nút ‹ › hai bên trang, tùy chỉnh cho thanh phát và các trang khác (chỉ cần trang Đang phát).
- Giao diện: nền Xám trong theo số đo app cũ; nền và khung trang ngả nhẹ theo màu bìa bài đang phát (tắt được ở Cài đặt).

- (v0.0.36) Trung tâm âm thanh có Crossfeed (trộn nhẹ hai kênh cho tai nghe). Xem phổ: biểu đồ ẩn mặc định, bấm nút mới hiện. Cửa sổ bo góc (Windows 11).

## Trang Nghệ sĩ (v0.0.75)
- Bấm tên ca sĩ mở trang. Ctrl+V: rê chuột vào ảnh = dán ảnh / tệp ảnh / link ảnh; rê vào khung thông tin = dán chữ, tự tách 3 mục (Giới thiệu, Thông tin cơ bản, Hành trình sự nghiệp); chữ thường thành phần Giới thiệu. Esc / Backspace lùi.


## Trang Nghệ sĩ: Cắt ảnh, Xem cách hiển thị (v0.0.76)
- Chuột phải ảnh nghệ sĩ: Cắt ảnh… (5 tỉ lệ Tự do, 1:1, 4:3, 3:4, 16:9; kéo khung hoặc 4 góc; khung nhỏ nhất 5%; Hủy / Áp dụng; khung = toàn bộ ảnh thì báo "chưa có gì để cắt") và Xem cách hiển thị… (ảnh đầy đủ + Trang nghệ sĩ 200 px bo 18, Lưới nghệ sĩ tròn 80 px, Danh sách tròn 38 px). Esc hoặc nút X đóng hộp (không thoát trang); bấm nền không đóng.

## Lưới Nghệ sĩ, Tìm nhanh có nghệ sĩ, nút prompt (v0.0.77)
- Thư viện nhạc có tab "Nghệ sĩ": lưới ảnh tròn + số bài (cột tối thiểu 148, ảnh tối đa 124), ô "Tìm nghệ sĩ…" không dấu, sắp xếp Tên A–Z / Nhiều bài nhất; bấm mở trang Nghệ sĩ; Quay lại về đúng tab.
- Tìm nhanh (Ctrl+K): nghệ sĩ có tên khớp hiện đầu danh sách (tối đa 4, ảnh tròn + số bài); bấm mở trang Nghệ sĩ.
- Trang Nghệ sĩ: nút "Sao chép prompt tìm Google" luôn hiện ở đầu khung thông tin (menu chuột phải khung vẫn có).
- Bỏ nhánh lọc ca sĩ cũ ở Thư viện (bấm tên ca sĩ luôn mở trang Nghệ sĩ).

## v0.0.78
- Tìm nhanh: ảnh nghệ sĩ tròn cùng cỡ bìa bài hát (56 px). Thanh phát: bấm bìa nhỏ mở trang Đang phát.

## v0.0.86
- Hai mũi tên tròn ở hai mép cửa sổ (giữa chiều cao) chuyển sang trang trước / kế tiếp (xoay vòng 5 trang đầu); mờ 40%, rê vào thì rõ.
- Thư viện > Album: bìa đổi cỡ liên tục (Cỡ bìa 110-260), ô "?" khi chưa có bìa, nút phát tròn khi rê chuột, bấm album mở trang album có đầu trang bìa lớn, Phát / Trộn. Hàng lọc chỉ có ở lưới Album. Chữ đếm hiện "x / tổng bài" khi đang lọc.

## Bổ sung v0.5.3 (COMIC > cửa sổ truyện)
- Bấm thẻ truyện ở Khám phá: mở cửa sổ truyện (bìa lớn, tên, trạng thái, thể loại, giới thiệu cuộn, lưới chương mới nhất trước). Nút Theo dõi lưu danh sách theo dõi trên máy; Đọc từ đầu và Bình luận hiện mờ cho tới khi làm trình đọc / bình luận. Đóng: nút Đóng hoặc Esc (bấm nền không đóng).
- Website chặn app (403): trang Khám phá hiện hộp "Kết nối website" hướng dẫn dán lệnh Copy as cURL từ trình duyệt; app dùng Cookie + User-Agent đó (lưu trên máy).


## Bổ sung v0.6.3 (COMIC > Bình luận, xem)
- Nút Bình luận trong cửa sổ truyện mở khung bên phải (rộng tối đa 400, phủ mép phải cửa sổ): mỗi bình luận gốc + trả lời là một khung (tên, Chương N, huy hiệu cấp, Ghim, giờ, nội dung, chip cảm xúc bằng chữ); spoil bấm mới xem; hơn 3 trả lời thì ẩn bớt (giữ 2 mới nhất, nút "Hiển thị N bình luận cũ"); Tải thêm / Thử lại; Esc đóng khung trước rồi mới đóng cửa sổ truyện. CHƯA có: gửi, trả lời, Tag tên, cảm xúc, xóa, báo cáo (bước 3b), bình luận theo chương (bước 5).

## Cập nhật 2026-12-07 (v0.6.17): điều hướng
- BỎ Trang chủ và trang Lịch sử (QUY_TAC B12). Thanh tab 5 chấm; phím `1-5` = Đang phát, Thư viện nhạc, Khám phá, Theo dõi, Chương đang đọc. Mũi tên hai mép xoay vòng trang 1-4. Thanh phát luôn hiện ở mọi trang. Các dòng cũ nhắc "6 chấm / 1-6 / Trang chủ" ở trên là lịch sử.
- `Esc`: đóng MỘT bảng mở sau cùng (thứ tự mở ngược lại). `Backspace`: quay lại trang đã xem trước đó; đang mở cửa sổ truyện / trang Nghệ sĩ thì đóng nó trước.

## Cập nhật 2026-12-07 (v0.6.18): đồng bộ Theo dõi với website
- Trang Theo dõi: dòng trên cùng có nút "Đồng bộ website" và dòng trạng thái. Vào trang lần đầu mỗi lần mở app thì tự đồng bộ một lần (cần đã Kết nối website).
- Đồng bộ kéo: thêm truyện đang theo dõi trên website, cập nhật bìa + chương mới, bỏ truyện đã bỏ theo dõi trên website, xếp theo thứ tự website. Bật / tắt Theo dõi ở cửa sổ truyện tự gửi lên website (nền). Tiến độ đọc: chưa có (bước sau).

## Cập nhật 2026-12-07 (v0.6.19): làm mới như trình duyệt
- Vào Khám phá hoặc Theo dõi là tự cập nhật ngay; đang xem bấm F5 để làm mới. Không có nút riêng (QUY_TAC B13). Chỉ báo khi có lỗi (ví dụ cần đăng nhập lại / dán lại Cookie). Phím F5 khớp Cài đặt > Phím tắt.

## Cập nhật 2026-12-07 (v0.6.20): đăng nhập website kiểu app cũ
- Không cần dán Cookie. Khi Theo dõi báo cần đăng nhập: bấm "Đăng nhập website", đăng nhập trong khung hiện ra (một lần), bấm "Xong, đóng khung website". App nhớ phiên, các lần sau tự đồng bộ.

## Cập nhật 2026-12-07 (v0.7.2): Trình đọc COMIC
- Bấm chương mở Trình đọc trong cửa sổ app (KHÔNG tự toàn màn hình). Phím F = toàn màn hình cả app (bấm lại để thu); Esc: thoát toàn màn hình trước, bấm tiếp đóng Trình đọc; Backspace đóng; ← → chuyển chương; ↑ ↓ cuộn. Tùy chỉnh (Shift + `): độ rộng trang, khoảng cách, độ sáng.

## Cập nhật 2026-12-07 (v0.7.6): Trình đọc COMIC - hai kiểu phóng to + tốc độ cuộn
- F = toàn màn hình cả desktop (Trình đọc phủ kín màn hình, không còn thanh tab / thanh phát / viền); Shift + F = toàn app (phủ kín cửa sổ app, cửa sổ không đổi); bấm lại phím để thu. Esc thu lại từng bước, bấm tiếp mới đóng Trình đọc.
- Cài đặt > COMIC > Trình đọc truyện > Tốc độ cuộn (20-400%, mặc định 100%): áp dụng cho lăn chuột và phím ↑ ↓ trong Trình đọc.
- Phím tắt ở Cài đặt > Phím tắt đã thêm Shift + F.

## Đính chính 2026-12-07 (v0.7.7)
- Trình đọc COMIC: KHÔNG có Shift + F. Đọc thường đã phủ kín khung (hết viền phía sau); F = toàn màn hình cả desktop; Esc thu lại rồi đóng. Tốc độ cuộn ở Cài đặt > COMIC > Trình đọc truyện (giữ nguyên).

## Cập nhật 2026-12-07 (v0.7.8)
- Thanh tab 4 chấm, phím 1-4 (đã bỏ trang "Chương đang đọc").
- Trình đọc COMIC nhớ chỗ đọc dở: mở lại ĐÚNG chương đang đọc dở thì tự cuộn về chỗ cũ (lưu theo từng truyện). Chương sau tự tải trước vài trang đầu cho đỡ khựng.

## Cập nhật 2026-12-07 (v0.7.9)
- Gửi bình luận: ô "Viết bình luận (5-500 ký tự)" + nút Gửi ở khung Bình luận của truyện và ở dưới mỗi chương trong Trình đọc. Cần đăng nhập website (app tự mở khung đăng nhập nếu chưa). Website bắt đợi thì hiện lời báo.
- Khung trả lời bình luận xếp dọc: tên, nội dung, rồi chip cảm xúc ở dưới.

## Cập nhật 2026-12-07 (v0.7.10): Trình đọc COMIC
- Độ rộng trang có HAI thiết lập riêng (Tùy chỉnh Trình đọc): đọc thường và toàn màn hình (F). Phím `1-4` đổi trang ngay cả khi đang ở Trình đọc (Trình đọc tự đóng); bấm chấm tab cũng vậy. Ô gõ bình luận gõ được bình thường. Thẻ Theo dõi: nền thẻ / hàng chương là lớp trắng mờ cùng tông khung trang.

## Cập nhật 2026-12-07 (v0.7.11): cửa sổ truyện
- Khung Bình luận có nút X đóng. Tùy chỉnh > Trang truyện có Cỡ chữ riêng (80-150%). Bìa lớn tải riêng ở cỡ lớn (tối đa 560 px) và hiện đúng tỉ lệ ảnh thật, không còn mờ / bị cắt.

## Cập nhật 2026-12-07 (v0.7.12): tiến độ đọc thời gian thực
- Đọc chương nào là app nhớ NGAY (data/comic_cache/read_app.json): chấm đỏ ở thẻ Theo dõi đổi xám tức thì; cửa sổ truyện: chương đã đọc mờ, không viền; chương chưa đọc mới hơn chương đọc gần nhất đậm + vạch màu nhấn bên trái (như app cũ .cma-ch.rd / .nw). Vẫn báo website qua /api/user/tracking, kết quả ghi vào data/comic_cache/sync_debug.json (khóa "track").

- (v0.8.3) COMIC > Nguồn truyện: chọn Góc Truyện Tranh hoặc HentaiVnx bằng 2 icon sau số phiên bản; Khám phá / Theo dõi / đọc chạy y như nhau trên cả hai nguồn (HentaiVnx chưa có bình luận, chưa gửi Theo dõi lên website).
- (v0.8.5) COMIC > phím Tab (ở Khám phá / Theo dõi, không gõ chữ, không mở Trình đọc / Cài đặt): đổi qua lại Góc Truyện <-> HentaiVnx (như bấm 2 nút sau số phiên bản); khớp Cài đặt > Phím tắt. Mở truyện nhanh hơn: nhớ 100 truyện trong RAM, tải chung khi rê chuột rồi bấm, giới thiệu + thể loại hiện trước danh sách chương, sau 0,24 giây tải sẵn danh sách ảnh + 2 ảnh đầu chương sắp đọc. Chữ "Đang tải…" kèm phần trăm.

- (v0.8.16) Thư viện > nút "Hàng loạt" > cửa sổ "Công cụ hàng loạt" cho các bài đang xem: Tải bìa hàng loạt (bìa >= 1200 px từ iTunes / Deezer, bỏ qua bài đã đủ cỡ, bìa không vuông được cắt vuông, nhỏ hơn 1200 được phóng lên), Điền thể loại (iTunes rồi Deezer; tùy chọn tra lại cả bài đã có), Xóa cụm chữ (khỏi tên bài, không phân biệt hoa thường). Luôn tìm / xem trước trước, tick từng bài, bấm Áp dụng rồi xác nhận mới ghi vào file. COMIC: vào Khám phá / Theo dõi mặc định mở Góc Truyện.

- (v0.8.17) Thư viện > danh sách bài: chỉ còn Bìa / Tên bài / Ca sĩ / Album; bên phải là panel bài đang chọn (bìa, cỡ bìa, sửa tag, Lưu tag, Xóa bài vào Thùng rác). Bấm bài = chọn + phát. Thích bài: menu chuột phải (tim đã bỏ khỏi hàng).

- (v0.8.18) Danh sách bài Thư viện: bấm 1 lần chọn bài (panel hiện thông tin), bấm 2 lần phát. Panel có Đổi ảnh / Xuất file / Tìm Online.

- (v0.8.20) Panel bài > Tìm Online: mở bảng "Tìm ảnh bìa Online" (ô từ khóa gợi sẵn nghệ sĩ + album, lưới ảnh, bấm chọn / bấm đúp, Dùng ảnh này ghi vào file). Nguồn Apple Music + Deezer, đã lọc bỏ kết quả rác (không khớp từ khóa), tối đa 30 ảnh. Tidal / Qobuz chưa làm.

- (v0.8.21) Thư viện > Bài hát: Ctrl + bấm thêm / bớt bài, Shift + bấm chọn cả dải; từ 2 bài trở lên panel bên phải đổi thành "Đã chọn N bài" với Tải bìa / Điền thể loại / Xóa cụm chữ / Bỏ chọn (công cụ chỉ áp dụng cho bài đã chọn; nút Hàng loạt ở thanh trên vẫn áp dụng cả danh sách khi chưa chọn nhiều bài). Bảng Tải bìa hàng loạt: mỗi dòng có bìa Hiện tại, bìa Đề xuất, tên bài, cỡ Trước, Kết quả; bấm tên bài để mở lưới chọn ảnh khác; Áp dụng mới ghi.

- (v0.8.22) Điền thể loại: bảng chia 2 phần. "Tìm thấy": tick từng bài. "Không tìm thấy": gom theo nghệ sĩ chính, tick nghệ sĩ rồi bấm một thể loại có sẵn trong thư viện để gán cả nhóm, hoặc gõ riêng từng nhóm; Áp dụng ghi cả hai phần.

- (v0.8.23) Xóa cụm chữ: gõ cụm chữ là danh sách xem trước hiện NGAY (Tên cũ → Tên mới, tick từng bài), không còn nút Xem trước; bấm Áp dụng (xác nhận) mới ghi đè tên bài vào file. Chạy trên bài đã chọn (hoặc cả danh sách đang xem).

- (v1.1.12) Thanh tab PC: bỏ 2 chấm Mini / Cấu hình. Mini-Player = icon ở Thanh phát (phím M). Cấu hình (3 ô lưu) = Cài đặt > Cấu hình. Chấm trang đứng đầu thanh, nguồn truyện ngay sau, số phiên bản bên phải kế nút thu nhỏ.
- (v1.1.12) Cửa sổ truyện: "Đọc từ đầu" bấm được; nút "Đã đọc" mở 2 lựa chọn: đến chương mới nhất / đến chương chọn (bấm chương trong danh sách; bấm lại nút để hủy).
- (v1.1.12) Android: đè giữ 1,5 giây ở đầu danh sách (Khám phá, Theo dõi, Thư viện nhạc, Trình đọc) = làm mới; bấm truyện ở Theo dõi = đọc tiếp từ chương đang đọc gần nhất.
- (v1.1.13) Android: khung đăng nhập có ở Khám phá + Theo dõi, ẩn khi đã đăng nhập; đè giữ làm mới không reset khi tay trượt; bấm truyện Theo dõi mở cửa sổ truyện như cũ; chương chưa đọc không còn vạch đen.

## Đính chính v1.3.1
Tab Xem phổ cũ (analyze.rs, spec_view.rs, speccache.rs, techcache.rs, techscan.rs, nút / tooltip của phổ, ô Cutoff / DR / RG, tiến độ Quét thông số) ĐÃ GỠ; các mục mô tả chúng ở trên không còn hiệu lực. Tab Thông tin chỉ còn thẻ Xác thực Hi-Res (ui/now/hires_view.rs + audio/hires).

- v1.3.2 (lượt 275): tab Thông tin tự kiểm tra Hi-Res, thẻ Tệp nguồn, phổ trung bình, soi nền cả thư viện (ui/now/hires_view.rs, library/hirescache.rs v2); điện thoại có nút Thông tin (ui/now/phone_now.rs).

- v1.3.3 (lượt 276): thêm phổ đồ màu, LUFS, đỉnh, RMS, dải động, vỡ tiếng từng kênh (audio/loud.rs, ui/now/loud_view.rs; hirescache v3, phổ đồ ở thư mục gram/).

- v1.3.4 (lượt 277): LUFS + đỉnh thực bằng ebur128; dải động / chạm đỉnh theo công thức Mornye; nút Sao chép báo cáo; hirescache v4.

- v1.3.5 (lượt 278): dựng lại tab Thông tin theo mẫu Mornye (ui/now/loud_view.rs: nhóm thẻ, phổ đồ có trục và thang màu, phổ trung bình tô màu, MD5; hirescache v5).

- v1.3.6 (lượt 279): tab Thông tin thêm Độ lớn (tag ReplayGain), Đang xử lý và đầu ra, So sánh hai file (PC; audio/nulltest.rs, platform/filedlg.rs pick_audio).

- v1.3.7 (lượt 280): tab Thông tin: Xác thực Hi-Res lên đầu; ô cỡ chữ + độ đậm riêng (Tùy chỉnh giao diện > Đang phát > Tab Thông tin, mã f.fsninfo); tự phân tích sẵn bài đang phát (hires_view::prefetch) để mở tab là có kết quả.
- v1.3.8 (lượt 281): tab Thông tin: file m4a (ALAC) và mọi file không phải FLAC / WAV nay hiện đủ thông tin (codec, bit, tần số, cutoff ước tính, thẻ Hi-Res dạng thông số); thêm khung xác nhận Hi-Res cạnh chữ "Thông tin âm thanh"; phổ đồ làm lại theo app cũ (ui/now/loud_view.rs `badge`, `basic_card`, `gram`; ui/now/hires_view.rs `basic`, `est_cut`; library/hirescache.rs v6).
- v1.3.12 (lượt 285): Kho tiện ích (Cài đặt > TIỆN ÍCH > Kho tiện ích): thêm nhiều địa chỉ kho tự dán (https), đọc registry, danh sách tiện ích (tìm không dấu, biểu tượng, tên, phiên bản, mô tả, chi tiết), Cài / Cập nhật / Cài lại / Gỡ, kiểm tra bản mới ở Làm mới tất cả, kiểm tra SHA256 trước khi cài, Kiểm tra toàn vẹn gói đã cài. Chưa chạy mã tiện ích. Quy tắc: QUY_TAC B48.
