//! Thuộc: cấu hình. Làm: giá trị mặc định MỘT nơi (B4). Không làm: đọc/ghi file.
pub const THEME: &str = "xam_trong"; // xam_trong | toi | sang
pub const UI_SCALE: f32 = 1.0;
pub const PAGE: usize = 1;
pub const MUSIC_DIR: &str = "";
pub const VOLUME: f32 = 0.8;
pub const THUMB_CAP: usize = 160; // số ảnh bìa nhỏ giữ trong RAM (trần LRU)
pub const SHUFFLE: bool = false;
pub const COVER_PX: u16 = 150; // cỡ bìa lưới Album (px, 110-260; app cũ: --alb-sz 150)
pub const DEVICE: &str = ""; // thiết bị phát: rỗng = mặc định của hệ thống
pub const REPLAYGAIN: bool = false; // cân bằng âm lượng theo tag ReplayGain (chỉ giảm)
pub const RG_MODE: u8 = 0; // ReplayGain: 0 Track / 1 Album / 2 Auto
pub const RG_TARGET: i32 = -18; // LUFS (app cũ: -23 / -18 / -16 / -14)
pub const RG_CLIP: bool = true; // chống vỡ tiếng
pub const GAPLESS: bool = false; // phát liền mạch giữa các bài (tắt mặc định tới khi người dùng thử)
pub const CROSSFADE: u8 = 0; // giây chồng hai bài khi chuyển bài (0 = tắt)
pub const CF_LEN: u8 = 4; // số giây chồng bài khi bật Crossfade từ Trung tâm âm thanh
pub const TRAY_CLOSE: bool = false; // đóng cửa sổ thì ẩn xuống khay thay vì thoát
pub const SHOW_YEAR: bool = false; // hiện năm ở góc bìa Album
pub const WIN_W: f64 = 1866.0; // cỡ cửa sổ mặc định (pixel), theo cửa sổ app cũ người dùng báo
pub const WIN_H: f64 = 983.0;
pub const WIN_X: i32 = 33; // vị trí cửa sổ mặc định (pixel), theo app cũ người dùng báo: (33, 20)
pub const WIN_Y: i32 = 20;
pub const WIN_LOCK: bool = false; // khóa cửa sổ: không kéo di chuyển, không đổi cỡ, không phóng to / Mini-Player
pub const REPEAT: u8 = 0; // 0 tắt, 1 lặp cả danh sách, 2 lặp một bài
pub const NOW_GUIDES: bool = true; // trang Đang phát > Tùy chỉnh giao diện: vạch căn chỉnh
pub const NOW_GRID: u8 = 0; // lưới bắt dính khi kéo (0 tắt, 8, 16 px)
pub const COVER_TINT: bool = true; // màu nền ngả theo ảnh bìa bài đang phát (như app cũ)
pub const SEEK_COLOR: bool = true; // thanh tua ở thanh phát lấy màu theo bìa bài (đổi màu mượt khi sang bài khác)
pub const FS_ZONE: u16 = 100; // cỡ chữ vùng mặc định (%)
pub const LY_RULES: &str = "dek = đéo\nđek = đéo\nko = không\nk = không\nhok = không\nhông = không\nkg = không\nkhong = không\ndc = được\nđc = được\nj = gì\nntn = như thế nào\nvs = với\nbik = biết\nwa = quá\nwá = quá\nmik = mình\nmk = mình\niu = yêu\nny = người yêu\nzui = vui\ndzui = vui\nzậy = vậy\ndzậy = vậy\nzô = vô\ntrc = trước\nnhìu = nhiều\nnhiu = nhiều\nthik = thích\nthix = thích\nck = chồng\nvk = vợ\nbùn = buồn\nròi = rồi\nrùi = rồi\nzồi = rồi\nbt = bình thường\nđg = đang\nđag = đang"; // Sửa lời > Quy tắc: thay từ viết tắt (từ app cũ lyrics_core.py)
pub const LY_DEL: &str = "ver 1\nver 2\nver 3\nverse 1\nverse 2\nverse 3\nverse\nhook\nchorus\npre-chorus\nmel\nmelody\nintro\noutro\nbridge\ninterlude\ninstrumental\nsolo\nrap\npart 1\npart 2"; // Sửa lời > Quy tắc: từ khóa / dòng bị xóa khi Chuẩn hóa lời
pub const GLASS_VEIL: u8 = 0; // độ phủ tối của kính (%), 0 = trong suốt tối đa
pub const DENS: u8 = 100; // độ đậm khung (%), 100 = như mặc định
pub const SHOW_TIMES: bool = true; // hiện hai số thời gian hai đầu thanh tua
pub const FPS_CAP: bool = true; // tự giới hạn 60 khung/giây bằng cách nghỉ giữa khung, thay cho chờ đồng bộ dọc của card đồ họa (v0.5.1, giảm CPU khi cuộn nhanh)
pub const MICA: bool = true; // nền Mica xám trong suốt nhẹ (Windows 11 build >= 22621; Windows 10 tự dùng nền đặc). Độ đặc: Palette.mica (theme.rs, theo app cũ d3.css .66)
// COMIC > Khám phá (v0.5.2-0.5.3). Giá trị theo app cũ (cm_app.css .cma-grid) và ảnh app cũ 3.3.12 người dùng gửi: cột tối thiểu 140; khe 8 và chiều cao bìa 170% là số người dùng đang chỉnh trong app cũ (mặc định code cũ: 14 và 150, đo từ ảnh: thẻ rộng ~154, cao ~252, khe ~8).
pub const COMIC_CW: f32 = 140.0; // độ rộng cột tối thiểu (px); các cột dàn đều hết hàng
pub const COMIC_GAP: f32 = 8.0; // khe giữa các thẻ (px)
pub const COMIC_AR: f32 = 170.0; // chiều cao bìa theo độ rộng (%)
pub const COMIC_HV: u8 = 100; // v0.6.15: hiệu ứng rê chuột bìa (%), app cũ cm_tune.js G.list.hv
pub const COMIC_FS: u16 = 100; // cỡ chữ trên bìa (%)
pub const COMIC_DW: f32 = 900.0; // độ rộng cửa sổ truyện (px)
pub const COMIC_DH: u8 = 100; // chiều cao tối đa cửa sổ truyện (%)
pub const COMIC_DCV: f32 = 260.0; // độ rộng bìa lớn trong cửa sổ truyện (px; app cũ 170, đo ảnh 3.3.12 ~260)
pub const COMIC_RW: u8 = 70; // v0.7.2: độ rộng trang truyện khi đọc (% bề ngang), app cũ cm_tune.js read.width
pub const COMIC_RWF: u8 = 70; // v0.7.10: độ rộng trang khi toàn màn hình (F), riêng với COMIC_RW (đọc thường)
pub const COMIC_DFS: u16 = 100; // v0.7.11: cỡ chữ cửa sổ truyện (%)
pub const COMIC_RG: u8 = 0; // khoảng cách giữa các trang (px)
pub const COMIC_RB: u8 = 100; // độ sáng trang (%)
pub const COMIC_RBG: u8 = 0; // nền trang đọc: 0 Mica, 1 Sáng, 2 Tối
pub const COMIC_RC: bool = true; // đọc liên tục (tự nối chương sau)
pub const COMIC_CHW: f32 = 200.0; // độ rộng bảng chọn chương (px)
pub const COMIC_CFS: u16 = 100; // cỡ chữ bảng chọn chương (%)
pub const COMIC_RFS: u16 = 100; // v0.8.30: cỡ chữ bình luận trong Trình đọc (%), Tùy chỉnh: Trình đọc
pub const COMIC_RS: u16 = 100; // v0.7.6: tốc độ cuộn Trình đọc (%), Cài đặt > COMIC > Trình đọc
pub const COMIC_PAGE_CAP: usize = 10; // số ảnh trang giữ trong RAM (trần LRU)
pub const COMIC_PAGE_W: u32 = 1100; // ảnh trang thu nhỏ rộng tối đa (px) trước khi lên GPU
pub const COMIC_COVER_CAP: usize = 120; // số bìa giữ trong RAM (trần LRU); phải >= số ô nhìn thấy + vùng đệm (~12 cột x 4 hàng + 2 hàng)
pub const COMIC_LIST_KEEP: usize = 240; // v0.6.1: số truyện đầu danh sách Khám phá nhớ trên đĩa (mở app hiện đủ hàng ngay, không chờ mạng)
pub const COMIC_PAR: u32 = 3; // v0.6.1: số trang danh sách tải CÙNG LÚC mỗi lần (app cũ 2.7.7 cũng 3)
pub const COMIC_BIG_W: u32 = 560; // v0.7.11: bìa lớn của cửa sổ truyện lưu riêng, rộng tối đa 560 px (bìa lưới 220 px bị phóng to nên mờ)
pub const COMIC_COVER_W: u32 = 220; // bìa lưu đĩa / texture rộng tối đa (px) ~ 1,4 lần ô lưới (B3.3); v0.5.14: 260 -> 220 (giải mã + RAM giảm ~28%); bìa cũ 260 trên đĩa vẫn dùng được
pub const COMIC_DISK_MAX: u64 = 2 * 1024 * 1024 * 1024; // trần cache bìa trên đĩa (2 GB, người dùng quyết định ở app cũ)
