//! Thuộc: Cài đặt. Làm: cửa sổ Cài đặt chia mục theo chức năng / trang (nhóm NHẠC: Đang phát, Thư viện nhạc, Thanh phát; nhóm CHUNG: Giao diện chung, Cửa sổ, Phím tắt). Âm thanh (thiết bị, EQ, ReplayGain, Gapless, Crossfade) ở ui/audio/audio_center.rs. Không làm: quét nhạc (app.rs), phát nhạc (player.rs), lưu file (core/config.rs).
use crate::core::config::Config;
use crate::ui::common::tooltip::tip;
use egui::{self, vec2, Align, Layout, RichText};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

static SEL: AtomicU8 = AtomicU8::new(0);
static SLOTS: AtomicBool = AtomicBool::new(false); // v1.1.12: bấm "Mở bảng Cấu hình" -> app mở bảng 3 ô lưu
/// True đúng một lần sau khi người dùng bấm "Mở bảng Cấu hình" trong Cài đặt.
pub fn take_slots() -> bool { SLOTS.swap(false, Ordering::Relaxed) }
/// (nhóm, [(mục, tên)]) theo QUY_TAC B9: thiết lập của trang nào nằm đúng mục trang đó; dùng chung từ hai trang trở lên nằm nhóm CHUNG.
const NAV: [(&str, &[(u8, &str)]); 4] = [("NHẠC", &[(0, "Đang phát"), (1, "Thư viện nhạc"), (6, "Nghệ sĩ"), (2, "Thanh phát")]), ("COMIC", &[(7, "Trình đọc truyện")]), ("TIỆN ÍCH", &[(9, "Kho tiện ích")]), ("CHUNG", &[(3, "Giao diện chung"), (4, "Cửa sổ"), (5, "Phím tắt"), (8, "Cấu hình")])];

/// Vẽ cửa sổ Cài đặt. Trả về true nếu người dùng bấm Quét; `open` = false khi đóng cửa sổ.
pub fn show(ctx: &egui::Context, cfg: &mut Config, open: &mut bool, win_req: &mut Option<crate::app::WinReq>, edit_req: &mut bool) -> bool {
    let mut is_open = true;
    let mut scan_now = false;
    egui::Window::new("Cài đặt").open(&mut is_open).collapsible(false).resizable(false).fixed_size(vec2(720.0, 440.0)).show(ctx, |ui| {
        let mut sel = SEL.load(Ordering::Relaxed);
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(vec2(150.0, 430.0), Layout::top_down(Align::Min), |ui| {
                for (grp, items) in NAV {
                    ui.label(RichText::new(grp).size(11.5).weak());
                    for (id, name) in items {
                        if ui.selectable_label(sel == *id, *name).clicked() { sel = *id; }
                    }
                    ui.add_space(10.0);
                }
            });
            ui.separator();
            ui.allocate_ui_with_layout(vec2(520.0, 430.0), Layout::top_down(Align::Min), |ui| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    match sel {
                        0 => {
                            ui.heading("Đang phát");
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                if tip(ui.button("Tùy chỉnh giao diện"), "Kéo thả tự do, đổi cỡ bìa / thông số / nút / khung lời của trang Đang phát (phím Shift + `)").clicked() { cfg.page = 1; *edit_req = true; }
                                if tip(ui.button("Đặt lại bố cục"), "Đưa mọi khối của trang Đang phát về vị trí và cỡ mặc định").clicked() { cfg.now_ui.layout.clear(); }
                            });
                            ui.add_space(6.0);
                            ui.label(RichText::new("Cỡ chữ, độ đậm chữ từng khu, nền ngả theo bìa: mở Tùy chỉnh giao diện (Shift + `) ở trang Đang phát.").size(12.0).weak());
                        }
                        1 => {
                            ui.heading("Thư viện nhạc");
                            ui.label("Thư mục nhạc");
                            ui.horizontal(|ui| {
                                let r = ui.add(egui::TextEdit::singleline(&mut cfg.music_dir).hint_text(r"Ví dụ D:\Music").desired_width(300.0));
                                tip(r, "Đường dẫn thư mục chứa nhạc (quét cả thư mục con)");
                                if tip(ui.button("Quét"), "Quét thư mục nhạc vừa nhập và nạp vào Thư viện nhạc").clicked() { scan_now = true; }
                            });
                            ui.add_space(6.0);
                            ui.label("Nhạc trực tuyến Google Drive (không tải về máy)");
                            let r = ui.add(egui::TextEdit::singleline(&mut cfg.drive_folder).hint_text("Dán liên kết thư mục Drive (chia sẻ công khai)").desired_width(300.0));
                            tip(r, "Liên kết thư mục Google Drive chứa nhạc (đặt chia sẻ 'Bất kỳ ai có liên kết'). Có khóa Drive bên dưới thì Thư viện nghe thẳng từ Drive, không lưu file về máy. Để trống = dùng nhạc trên máy");
                            let r = ui.add(egui::TextEdit::singleline(&mut cfg.drive_key).password(true).hint_text("Khóa Drive API").desired_width(300.0));
                            tip(r, "Khóa Google Drive API dùng để đọc danh sách và phát nhạc từ thư mục Drive; bấm Quét để nạp lại");
                            let e = crate::library::gdrive::last_err();
                            if !e.is_empty() { ui.label(RichText::new(e).size(12.0).weak()); }
                            { let g = crate::library::gdrive::stats(); if !g.is_empty() { ui.add_space(4.0); ui.label(RichText::new(g).size(12.0).weak()); } }
                            if !cfg!(target_os = "android") {
                                ui.add_space(6.0);
                                ui.label("Danh mục nhạc cho điện thoại");
                                ui.horizontal(|ui| {
                                    if tip(ui.button("Gửi danh mục ngay"), "Gửi tên bài, nghệ sĩ, bìa, thời lượng của nhạc trên máy lên Worker để điện thoại hiện đủ thông tin (tự gửi khi thư viện đổi)").clicked() { crate::library::musiccat::force(); }
                                    let s = crate::library::musiccat::status();
                                    if s.starts_with("Đang") { ui.ctx().request_repaint_after(std::time::Duration::from_millis(700)); } // cập nhật tiến độ khi đang gửi
                                    if tip(ui.button("Quét chất lượng"), "Phân tích Hi-Res các bài chưa có kết quả; bài đã quét được bỏ qua").clicked() { crate::ui::now::hires_view::scan_again(); }
                                    let q = crate::ui::now::hires_view::scan_status();
                                    if q.starts_with("Đang") { ui.ctx().request_repaint_after(std::time::Duration::from_millis(700)); }
                                    ui.label(RichText::new(q).size(12.0).weak());
                                    ui.label(RichText::new(if s.is_empty() { "Chưa chạy lần nào (đợi quét xong hoặc bấm nút)".to_string() } else { s }).size(12.0).weak());
                                });
                            }
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                if tip(ui.button("Tùy chỉnh giao diện"), "Kéo, đổi to / nhỏ, đổi dài / hẹp cây thư mục và các nút trang album của Thư viện (phím Shift + `)").clicked() { cfg.page = 2; *edit_req = true; }
                                if tip(ui.button("Đặt lại bố cục"), "Đưa cây thư mục và các khối trang album về vị trí, cỡ mặc định").clicked() { for k in ["n.libtree", "f.libtree", "n.libdiv", "f.libdiv", "n.libdiv2", "f.libdiv2", "n.libinfo", "f.libinfo", "l.back", "l.cov", "l.play", "l.shuf"] { cfg.now_ui.layout.remove(k); } }
                            });
                            ui.add_space(6.0);
                        }
                        6 => {
                            ui.heading("Nghệ sĩ");
                            ui.add_space(6.0);
                            ui.label(RichText::new("Cỡ chữ và độ đậm chữ từng khu của trang Nghệ sĩ: mở Tùy chỉnh giao diện (Shift + `).").size(12.0).weak());
                            ui.label(RichText::new("Kéo thả khối và đổi độ rộng cột: mở một nghệ sĩ rồi bấm Shift + ` (Tùy chỉnh giao diện), chọn Chỉnh độ rộng cột.").size(12.0).weak());
                        }
                        2 => {
                            ui.heading("Thanh phát");
                            ui.label(RichText::new("Thanh tua theo màu bìa, số thời gian, cỡ chữ, độ đậm chữ: mở Tùy chỉnh giao diện (Shift + `).").size(12.0).weak());
                            ui.add_space(6.0);
                            ui.label(RichText::new("Thiết bị, Equalizer, Crossfade, ReplayGain, Gapless: bấm biểu tượng bánh răng trên thanh phát (Trung tâm âm thanh).").size(12.0).weak());
                        }
                        3 => {
                            ui.heading("Giao diện chung");
                            ui.label(RichText::new("Kiểu giao diện, nền kính trong suốt, độ phủ tối, cỡ giao diện, cỡ chữ thanh tab: mở Tùy chỉnh giao diện (Shift + `), mục Chung.").size(12.0).weak());
                        }
                        4 => {
                            ui.heading("Cửa sổ");
                            tip(ui.checkbox(&mut cfg.tray_close, "Đóng cửa sổ thì thu xuống khay hệ thống"), "Bấm X thì app ẩn xuống khay (vẫn phát nhạc). Bấm biểu tượng ở khay để mở lại; chuột phải > Thoát để tắt hẳn (chỉ Windows)");
                            tip(ui.checkbox(&mut cfg.fps_cap, "Tiết kiệm CPU khi cuộn (giới hạn 60 khung/giây)"), "Bật: app tự nghỉ giữa các khung hình thay vì chờ card đồ họa, CPU thấp hơn khi cuộn nhanh. Tắt nếu thấy cuộn bị giật. Áp dụng ngay");
                            crate::platform::runner::set_fps_cap(cfg.fps_cap);
                            tip(ui.checkbox(&mut cfg.win_lock, "Khóa cửa sổ (không kéo, không đổi cỡ)"), "Cửa sổ đứng yên: không kéo để di chuyển, không kéo mép đổi cỡ, không phóng to bằng nút hay bấm đúp thanh tab, không vào Mini-Player. Vẫn thu nhỏ và đóng được. Tắt để dùng lại bình thường");
                            ui.add_space(6.0);
                            ui.label(RichText::new("Cỡ và vị trí cửa sổ lưu theo ô Cấu hình (mục Cấu hình ở cột bên trái). Mini-Player: biểu tượng trên Thanh phát (phím M).").size(12.0).weak());
                        }
                        7 => {
                            ui.heading("Trình đọc truyện");
                            ui.add_space(6.0);
                            ui.label("Tốc độ cuộn");
                            tip(ui.add(egui::Slider::new(&mut cfg.cm_ui.rs, 20..=400).step_by(10.0).suffix("%")), "Tốc độ cuộn trang truyện khi lăn chuột hoặc bấm ↑ ↓ (100% = bình thường, cao hơn = cuộn nhanh hơn)");
                            ui.add_space(6.0);
                            if tip(ui.button("Đặt lại tốc độ"), "Đưa tốc độ cuộn về 100%").clicked() { cfg.cm_ui.rs = crate::core::defaults::COMIC_RS; }
                            ui.add_space(6.0);
                            ui.label(RichText::new("Độ rộng trang, khoảng cách, độ sáng, nền, ngăn chương: mở một chương rồi bấm Shift + ` (Tùy chỉnh giao diện).").size(12.0).weak());
                        }
                        9 => crate::ui::settings::ext_view::show(ui, ctx),
                        8 => {
                            ui.heading("Cấu hình");
                            ui.add_space(6.0);
                            ui.label(RichText::new("3 ô lưu trọn bộ cài đặt và giao diện tùy chỉnh (kèm cỡ và vị trí cửa sổ); PageUp / PageDown đổi ô.").size(12.0).weak());
                            ui.add_space(6.0);
                            if tip(ui.button("Mở bảng Cấu hình"), "Mở bảng 3 ô: Lưu / Dùng / bật tắt từng ô").clicked() { SLOTS.store(true, Ordering::Relaxed); }
                        }
                        _ => {
                            ui.heading("Phím tắt");
                            for l in ["1-4: chuyển trang theo 4 chấm", "Backspace: quay lại trang đã xem (đang mở cửa sổ truyện: đóng nó)", "F5: làm mới Khám phá / Theo dõi (như trình duyệt)", "Tab (Khám phá / Theo dõi): đổi qua lại nguồn Góc Truyện <-> HentaiVnx", "F (trong Trình đọc truyện): bật / tắt toàn màn hình cả desktop; Esc thu lại, bấm tiếp mới đóng Trình đọc", "← → (trong Trình đọc truyện): chương trước / sau", "Ctrl+K: Tìm nhanh", "Space: phát / tạm dừng", "` (phím bên trái số 1): mở / đóng Cài đặt", "Shift + `: bật / tắt Tùy chỉnh giao diện (trang Đang phát)", "Ctrl+Z / Ctrl+Y: hoàn tác / làm lại khi đang Tùy chỉnh giao diện", "Esc: đóng bảng mở sau cùng (mỗi lần một bảng)", "← / →: lùi / tới 5 giây", "M: bật / tắt Mini-Player", "Phím media trên bàn phím (Windows): phát / tạm dừng, bài kế, bài trước"] { ui.label(l); }
                        }
                    }
                });
            });
        });
        SEL.store(sel, Ordering::Relaxed);
    });
    if !is_open { *open = false; crate::ui::settings::ext_view::release(); }
    scan_now
}
