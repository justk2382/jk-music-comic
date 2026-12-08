//! Thuộc: COMIC > Tùy chỉnh giao diện (Shift + `). Làm: bảng nổi chỉ hiện thiết lập của TRANG ĐANG MỞ (Khám phá / Theo dõi: lưới bìa; đang mở cửa sổ truyện: Trang truyện), mỗi thanh trượt có nhãn bên trái, số bên phải, thanh trượt đầy chiều ngang bên dưới; nút Đặt lại / Xong.
//! Dựng lại từ web/js/comic/cm_tune.js (G.list, G.lib, G.detail, PG; fill) + web/css/comic/cm_tune.css (#cm-tune: rộng 264, .cmt-h, .cmt-s có vạch trên, .cmt-r nhãn + số, .cmt-f nút bên phải). Không làm: vẽ lưới / cửa sổ truyện (explore.rs, follow.rs, detail.rs), lưu cấu hình (app.rs).
use crate::core::config::ComicUi;
use crate::ui::common::{theme::{bold, plain, Palette}, tooltip::tip};
use egui::{Align, Align2, Context, Layout, RichText, Slider, Ui};

/// Một thanh trượt kiểu app cũ: hàng nhãn (trái) + số kèm đơn vị (phải), thanh trượt đầy ngang ở dưới.
fn row<N: egui::emath::Numeric>(ui: &mut Ui, pal: &Palette, label: &str, v: &mut N, lo: N, hi: N, step: f64, unit: &str, hint: &str) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).font(plain(12.5)).color(pal.text));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| { ui.label(RichText::new(format!("{}{}", v.to_f64().round() as i64, unit)).font(plain(12.5)).color(pal.dim)); });
    });
    ui.spacing_mut().slider_width = (ui.available_width() - 6.0).max(60.0);
    tip(ui.add(Slider::new(v, lo..=hi).step_by(step).show_value(false)), hint);
}

/// Tên nhóm khung: vạch ngăn phía trên + chữ đậm mờ (.cmt-s).
fn group(ui: &mut Ui, pal: &Palette, name: &str) {
    ui.add_space(2.0);
    ui.separator();
    ui.label(RichText::new(name).font(bold(12.0)).color(pal.dim));
}

fn grid_rows(ui: &mut Ui, pal: &Palette, c: &mut ComicUi) {
    row(ui, pal, "Độ rộng bìa", &mut c.cw, 100.0, 300.0, 10.0, "px", "Độ rộng mỗi bìa truyện; các bìa luôn dàn đều hết hàng");
    row(ui, pal, "Chiều cao bìa", &mut c.ar, 120.0, 200.0, 5.0, "%", "Chiều cao bìa theo độ rộng (150% = bìa dọc 2:3)");
    row(ui, pal, "Khoảng cách thẻ", &mut c.gap, 4.0, 30.0, 2.0, "px", "Khe hở giữa các thẻ truyện");
    row(ui, pal, "Hiệu ứng rê chuột", &mut c.hv, 0u8, 150u8, 10.0, "%", "Rê chuột vào truyện nào thì bìa đó sáng lên; 0% là tắt");
    row(ui, pal, "Cỡ chữ", &mut c.fs, 80u16, 150u16, 5.0, "%", "Cỡ chữ của khung này (80-150%)");
}

/// Vẽ bảng. `fol` = đang ở trang Theo dõi (chỉnh lưới `fl`), ngược lại chỉnh Khám phá `c`; `det` = đang mở cửa sổ truyện (chỉ hiện nhóm Trang truyện, như app cũ PG.detail). Trả true khi bấm Xong hoặc Esc (app.rs tắt chế độ Tùy chỉnh).
pub fn show(ctx: &Context, pal: &Palette, c: &mut ComicUi, fl: &mut ComicUi, fol: bool, det: bool, rd: bool) -> bool {
    let mut done = crate::input::esc::hit(ctx, crate::input::esc::Ov::Edit);
    egui::Window::new("cm_tune").title_bar(false).resizable(false).collapsible(false).order(egui::Order::Tooltip).anchor(Align2::RIGHT_TOP, [-16.0, 56.0]).default_width(264.0).show(ctx, |ui| {
        ui.set_width(240.0);
        ui.label(RichText::new(if rd { "Tùy chỉnh: Trình đọc" } else if det { "Tùy chỉnh: Trang truyện" } else if fol { "Tùy chỉnh: Theo dõi" } else { "Tùy chỉnh: Khám phá" }).font(bold(14.0)).color(pal.text));
        if rd {
            group(ui, pal, "Trang truyện khi đọc");
            row(ui, pal, "Độ rộng (đọc thường)", &mut c.rw, 30u8, 100u8, 5.0, "%", "Độ rộng trang truyện khi đọc trong app (không bấm F)");
            row(ui, pal, "Độ rộng (toàn màn hình)", &mut c.rwf, 30u8, 100u8, 5.0, "%", "Độ rộng trang truyện khi bấm F để toàn màn hình; riêng, không ảnh hưởng chế độ đọc thường");
            row(ui, pal, "Khoảng cách trang", &mut c.rg, 0u8, 40u8, 2.0, "px", "Khe hở giữa các trang truyện (0 = liền nhau)");
            row(ui, pal, "Độ sáng", &mut c.rb, 40u8, 100u8, 5.0, "%", "Làm tối trang truyện cho đỡ chói (100% = gốc)");
            ui.horizontal(|ui| { ui.label(RichText::new("Nền trang đọc").font(plain(12.5)).color(pal.text)); for (v, t) in [(0u8, "Mica"), (1, "Sáng"), (2, "Tối")] { if tip(ui.selectable_label(c.rbg == v, t), "Màu nền phía sau trang truyện").clicked() { c.rbg = v; } } });
            ui.horizontal(|ui| { ui.label(RichText::new("Đọc liên tục").font(plain(12.5)).color(pal.text)); for (v, t) in [(true, "Bật"), (false, "Tắt")] { if tip(ui.selectable_label(c.rc == v, t), "Bật: kéo gần cuối chương thì tự nối chương sau").clicked() { c.rc = v; } } });
            group(ui, pal, "Ngăn chương");
            row(ui, pal, "Độ rộng ngăn", &mut c.chw, 140.0, 360.0, 10.0, "px", "Độ rộng bảng chọn chương (rê vào chấm tròn góc phải)");
            row(ui, pal, "Cỡ chữ", &mut c.cfs, 80u16, 150u16, 5.0, "%", "Cỡ chữ trong bảng chọn chương");
            group(ui, pal, "Bình luận");
            row(ui, pal, "Cỡ chữ", &mut c.rfs, 70u16, 200u16, 5.0, "%", "Cỡ chữ bình luận ở cuối mỗi chương trong Trình đọc (70-200%)");
        } else if det {
            group(ui, pal, "Cửa sổ truyện");
            row(ui, pal, "Độ rộng", &mut c.dw, 500.0, 1400.0, 20.0, "px", "Độ rộng cửa sổ giới thiệu truyện và danh sách chương");
            row(ui, pal, "Chiều cao", &mut c.dh, 50u8, 100u8, 5.0, "%", "Chiều cao tối đa của cửa sổ truyện");
            row(ui, pal, "Độ rộng bìa", &mut c.dcv, 100.0, 260.0, 10.0, "px", "Độ rộng ảnh bìa lớn trong cửa sổ truyện");
            row(ui, pal, "Cỡ chữ", &mut c.dfs, 80u16, 150u16, 5.0, "%", "Cỡ chữ trong cửa sổ truyện: tên, giới thiệu, thể loại, danh sách chương (80-150%)");
        } else {
            group(ui, pal, if fol { "Danh sách Theo dõi" } else { "Danh sách truyện" });
            grid_rows(ui, pal, if fol { &mut *fl } else { &mut *c });
        }
        ui.add_space(8.0);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if tip(ui.button("Xong"), "Đóng bảng (Esc hoặc Shift + `)").clicked() { done = true; }
            if tip(ui.button("Đặt lại"), "Đưa các thiết lập của trang này về mặc định").clicked() {
                if rd { let d = ComicUi::default(); c.rw = d.rw; c.rwf = d.rwf; c.rg = d.rg; c.rb = d.rb; c.rbg = d.rbg; c.rc = d.rc; c.chw = d.chw; c.cfs = d.cfs; c.rfs = d.rfs; }
                else if det { let d = ComicUi::default(); c.dw = d.dw; c.dh = d.dh; c.dcv = d.dcv; c.dfs = d.dfs; }
                else if fol { *fl = ComicUi::lib(); } else { let d = ComicUi::default(); c.cw = d.cw; c.ar = d.ar; c.gap = d.gap; c.hv = d.hv; c.fs = d.fs; }
            }
        });
    });
    done
}
