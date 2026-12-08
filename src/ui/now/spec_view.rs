//! Thuộc: trang Đang phát > tab Xem phổ. Làm: vẽ kết luận, 10 ô thông số (có tooltip, chữ dài cắt bằng …), 3 dòng chi tiết, nút chọn biểu đồ (biểu đồ ẩn tới khi bấm) và 3 biểu đồ (Phổ đồ, Đường cong phổ, Phân bổ bit). Không làm: tính toán (audio/analyze.rs), nạp / lưu báo cáo (now_page.rs).
use crate::audio::analyze::{spg_color, Report, Verdict, DB_MIN};
use crate::library::scan::fmt_time;
use crate::ui::common::{text::ellipsize, theme::{bold, semi, Palette}, tooltip::tip};
use egui::{self, pos2, vec2, Align2, Color32, FontId, Painter, Pos2, Rect, RichText, ScrollArea, Sense, Shape, Stroke, TextureHandle, Ui};

const GREEN: Color32 = Color32::from_rgb(74, 222, 128);
const AMBER: Color32 = Color32::from_rgb(245, 180, 60);
const RED: Color32 = Color32::from_rgb(240, 100, 100);
const BLUE: Color32 = Color32::from_rgb(23, 160, 225);
const CHART_BG: Color32 = Color32::from_rgb(18, 19, 23);
const CH_TXT: Color32 = Color32::from_rgb(210, 212, 220);
const CH_DIM: Color32 = Color32::from_rgb(130, 134, 144);

fn vcol(v: Verdict, pal: &Palette) -> Color32 {
    match v { Verdict::Ok => GREEN, Verdict::Warn => AMBER, Verdict::Fake | Verdict::Lossy => RED, Verdict::Err => pal.dim }
}

fn dotted(p: &Painter, a: Pos2, b: Pos2, col: Color32) { p.extend(Shape::dashed_line(&[a, b], Stroke::new(1.0_f32, col), 3.0, 3.0)); }

fn fmt_k(hz: f32) -> String { if hz <= 0.0 { "0 Hz".into() } else { format!("{}k", (hz / 1000.0).round() as i32) } }

/// Vẽ cả tab. `chart`: 0 Phổ đồ, 1 Đường cong phổ, 2 Phân bổ bit, 3 = ẩn (mặc định; bấm nút để hiện, bấm lại để ẩn). `rerun` = true khi bấm Phân tích lại.
pub fn show(ui: &mut Ui, pal: &Palette, rep: Option<&Report>, tex: Option<&TextureHandle>, chart: &mut u8, file: &str, rerun: &mut bool, busy: bool) {
    ScrollArea::vertical().id_salt("spec_scroll").auto_shrink([false, false]).show(ui, |ui| {
        let w = ui.available_width();
        ui.add_space(8.0);
        let Some(r) = rep else {
            ui.label(RichText::new(if busy { "Đang phân tích phổ bài này… (vài giây)" } else { "Chưa có dữ liệu phổ." }).size(16.0).color(pal.dim));
            return;
        };
        let card = if pal.dark { Color32::from_white_alpha(14) } else { Color32::from_black_alpha(14) };
        let col0 = vcol(r.verdict, pal);
        // Nền sáng: chữ / viền xanh đậm lại (0.62) để không chìm; nền tối giữ nguyên
        let col = if pal.dark { col0 } else { Color32::from_rgb((col0.r() as f32 * 0.62) as u8, (col0.g() as f32 * 0.62) as u8, (col0.b() as f32 * 0.62) as u8) };
        // --- Kết luận ---
        let (br, _) = ui.allocate_exact_size(vec2(w, 62.0), Sense::hover());
        ui.painter().rect_filled(br, 14.0, Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 34));
        let g = ui.painter().layout_no_wrap(r.label.clone(), bold(16.0), col);
        let badge = Rect::from_min_size(pos2(br.left() + 18.0, br.center().y - 18.0), vec2(g.size().x + 32.0, 36.0));
        ui.painter().rect_filled(badge, 10.0, Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 60));
        ui.painter().rect_stroke(badge, 10.0, Stroke::new(1.2_f32, col), egui::StrokeKind::Inside);
        ui.painter().galley(pos2(badge.left() + 16.0, badge.center().y - g.size().y * 0.5), g, col);
        ui.painter_at(br).text(pos2(badge.right() + 16.0, br.center().y), Align2::LEFT_CENTER, &r.reason, crate::ui::common::theme::plain(15.0), pal.text);
        ui.add_space(12.0);
        if r.verdict == Verdict::Err { if tip(ui.button("↻ Phân tích lại"), "Phân tích lại bài này từ đầu").clicked() { *rerun = true; } return; }
        // --- 10 ô thông số ---
        let (ar, _) = ui.allocate_exact_size(vec2(w, 66.0 * 2.0 + 8.0), Sense::hover());
        let cw = (w - 4.0 * 8.0) / 5.0;
        let dash = |o: Option<f32>, f: &dyn Fn(f32) -> String| o.map(|v| f(v)).unwrap_or_else(|| "—".to_string());
        let vals: [(&str, String); 10] = [
            ("ĐỊNH DẠNG", format!("{}/{:.1}kHz/{}bit/{}ch", r.codec, r.sr as f32 / 1000.0, r.bits, r.ch)),
            ("DUNG LƯỢNG", format!("{:.1} MB", r.size as f64 / 1_048_576.0)),
            ("THỜI LƯỢNG", fmt_time(r.dur)),
            ("CUTOFF", r.cutoff_text()),
            ("SUY HAO HF", dash(r.hf, &|v: f32| format!("{:.1} dB", v))),
            ("ENTROPY PHỔ", format!("{:.2}", r.entropy)),
            ("DẢI ĐỘNG DR", dash(r.dr, &|v: f32| format!("{:.1} dB", v))),
            ("CLIPPING", format!("{:.2}%", r.clip)),
            ("NỀN NHIỄU", dash(r.floor, &|v: f32| format!("{:.1} dBFS", v))),
            ("NGUỒN DỮ LIỆU", "Symphonia".to_string()),
        ];
        const CARD_TIPS: [&str; 10] = [
            "Codec / tần số lấy mẫu / độ sâu bit / số kênh",
            "Kích thước tệp",
            "Thời lượng bài",
            "Tần số cao nhất còn năng lượng. Thấp hơn nhiều so với Nyquist (một nửa sample rate) thường là nhạc đã bị nén MP3/AAC",
            "Độ suy giảm dải cao: mức trung bình 11–15 kHz trừ mức trung bình 16–19.5 kHz. Rất lớn (hàng chục dB) = dải cao bị cắt",
            "Độ \"dàn trải\" năng lượng của phổ trung bình (bit, tối đa 12). Cao = phổ phẳng / nhiều nhiễu, thấp = năng lượng dồn vào ít tần số",
            "Dynamic Range theo khối 3 giây (20% khối to nhất so với đỉnh lớn thứ 2). Càng cao càng ít bị nén",
            "Tỉ lệ mẫu chạm trần 0 dBFS (méo do bị cắt đỉnh)",
            "Mức nhiễu nền phía trên Cutoff, quy đổi toàn dải (dBFS). Không đo được nếu phổ kéo tới Nyquist",
            "Bộ giải mã dùng để phân tích",
        ];
        for (i, (lb, val)) in vals.iter().enumerate() {
            let (row, c) = (i / 5, i % 5);
            let cr = Rect::from_min_size(pos2(ar.left() + c as f32 * (cw + 8.0), ar.top() + row as f32 * 74.0), vec2(cw, 66.0));
            ui.painter().rect_filled(cr, 12.0, card);
            ui.painter().rect_stroke(cr, 12.0, Stroke::new(1.0_f32, pal.line), egui::StrokeKind::Inside);
            let shown = ellipsize(ui.painter(), val, &bold(17.0), cw - 24.0);
            let cut = shown != *val;
            let pt = ui.painter_at(cr);
            pt.text(pos2(cr.left() + 14.0, cr.top() + 12.0), Align2::LEFT_TOP, lb, semi(12.0), pal.dim);
            pt.text(pos2(cr.left() + 14.0, cr.top() + 34.0), Align2::LEFT_TOP, &shown, bold(17.0), pal.text);
            let hr = ui.interact(cr, ui.id().with(("sp_card", i)), Sense::hover());
            tip(hr, &if cut { format!("{}: {}\n{}", lb, val, CARD_TIPS[i]) } else { CARD_TIPS[i].to_string() });
        }
        ui.add_space(10.0);
        // --- 3 dòng chi tiết ---
        let (dr, _) = ui.allocate_exact_size(vec2(w, 108.0), Sense::hover());
        ui.painter().rect_filled(dr, 14.0, card);
        let pt = ui.painter_at(dr);
        for (k, (lb, val, tp)) in [("PHỔ NỘI DUNG", &r.content, "Phổ có khớp với kiểu phổ của nhạc lossless thật không"), ("CƠ SỞ", &r.basis, "Căn cứ đưa ra kết luận"), ("PHÂN TÍCH NÂNG CAO", &r.adv, "Các kiểm tra bổ sung: giả stereo, clipping, bit thật…")].iter().enumerate() {
            let y = dr.top() + 20.0 + k as f32 * 31.0;
            pt.text(pos2(dr.left() + 18.0, y), Align2::LEFT_TOP, lb, semi(13.0), pal.dim);
            let fnt = crate::ui::common::theme::plain(15.0);
            let shown = ellipsize(ui.painter(), val, &fnt, dr.width() - 220.0);
            let cut = shown != **val;
            pt.text(pos2(dr.left() + 200.0, y - 1.0), Align2::LEFT_TOP, &shown, fnt, pal.text);
            let hr = ui.interact(Rect::from_min_size(pos2(dr.left(), y - 6.0), vec2(dr.width(), 28.0)), ui.id().with(("sp_row", k)), Sense::hover());
            tip(hr, &if cut { format!("{}\n{}", tp, val) } else { tp.to_string() });
        }
        ui.add_space(10.0);
        // --- Nút chọn biểu đồ ---
        ui.horizontal(|ui| {
            for (k, (lb, tp)) in [("Phổ đồ", "Phổ đồ: tần số theo thời gian, màu = độ mạnh (dB)"), ("Đường cong phổ", "Đường cong phổ: độ mạnh trung bình theo tần số"), ("Phân bổ bit", "Phân bổ bit: tỉ lệ bit 1 ở từng vị trí bit, cho biết độ sâu bit thật")].iter().enumerate() {
                let sel = *chart == k as u8; // chart = 3: đang ẩn biểu đồ (mặc định)
                let fill = if sel { pal.accent.gamma_multiply(0.18) } else { card };
                if tip(ui.add(egui::Button::new(RichText::new(*lb).font(semi(15.0)).color(pal.text)).fill(fill).corner_radius(16.0).min_size(vec2(0.0, 32.0))), tp).clicked() { *chart = if sel { 3 } else { k as u8 }; }
            }
            if tip(ui.add(egui::Button::new(RichText::new("↻ Phân tích lại").font(semi(15.0)).color(pal.text)).fill(card).corner_radius(16.0).min_size(vec2(0.0, 32.0))), "Xóa kết quả cũ và phân tích lại bài này từ đầu").clicked() { *rerun = true; }
        });
        ui.add_space(8.0);
        if *chart > 2 { ui.add_space(14.0); return; }
        // --- Biểu đồ ---
        let (cr, _) = ui.allocate_exact_size(vec2(w, 400.0), Sense::hover());
        let p = ui.painter_at(cr);
        p.rect_filled(cr, 18.0, CHART_BG);
        let right_pad = if *chart == 0 { 96.0 } else { 26.0 };
        let plot = Rect::from_min_max(pos2(cr.left() + 62.0, cr.top() + 16.0), pos2(cr.right() - right_pad, cr.bottom() - 34.0));
        let info = format!("{}/{:.1}kHz/{}bit/{}ch |Cutoff: {:.1}kHz |{}", r.codec, r.sr as f32 / 1000.0, r.bits, r.ch, r.cutoff / 1000.0, r.label);
        match *chart {
            0 => chart_spg(&p, plot, r, tex),
            1 => chart_curve(&p, plot, r),
            _ => chart_bits(&p, plot, r),
        }
        p.rect_stroke(plot, 0.0, Stroke::new(1.0_f32, CH_DIM), egui::StrokeKind::Inside);
        p.text(pos2(plot.left() + 8.0, plot.top() + 6.0), Align2::LEFT_TOP, file, FontId::monospace(13.0), CH_DIM);
        p.text(pos2(plot.left() + 8.0, plot.top() + 24.0), Align2::LEFT_TOP, info, FontId::monospace(13.0), CH_TXT);
        ui.add_space(14.0);
    });
}

fn chart_spg(p: &Painter, plot: Rect, r: &Report, tex: Option<&TextureHandle>) {
    let axis_max = ((r.nyq * 1.2 / 5000.0).ceil() * 5000.0).max(5000.0);
    let fy = |f: f32| plot.bottom() - f / axis_max * plot.height();
    let img = Rect::from_min_max(pos2(plot.left(), fy(r.nyq)), plot.right_bottom());
    match tex {
        Some(t) => { p.image(t.id(), img, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE); }
        None => { p.text(img.center(), Align2::CENTER_CENTER, "Đang vẽ phổ đồ…", crate::ui::common::theme::plain(14.0), CH_DIM); }
    }
    let mut f = 0.0;
    while f <= axis_max + 1.0 { p.text(pos2(plot.left() - 8.0, fy(f)), Align2::RIGHT_CENTER, fmt_k(f), crate::ui::common::theme::plain(13.0), CH_TXT); f += 5000.0; }
    for k in 0..=5 {
        let t = r.spg_dur * k as f32 / 5.0;
        p.text(pos2(plot.left() + plot.width() * k as f32 / 5.0, plot.bottom() + 6.0), Align2::CENTER_TOP, fmt_time(t), crate::ui::common::theme::plain(13.0), CH_TXT);
    }
    let cy = fy(r.cutoff.min(r.nyq));
    p.line_segment([pos2(plot.left(), cy), pos2(plot.right(), cy)], Stroke::new(1.5_f32, GREEN));
    p.text(pos2(plot.right() - 6.0, cy - 4.0), Align2::RIGHT_BOTTOM, format!("Cutoff {}", r.cutoff_text()), crate::ui::common::theme::plain(13.0), GREEN);
    let ny = fy(r.nyq);
    dotted(p, pos2(plot.left(), ny), pos2(plot.right(), ny), AMBER);
    p.text(pos2(plot.right() - 6.0, ny + 3.0), Align2::RIGHT_TOP, format!("Nyquist {:.2}k", r.nyq / 1000.0), crate::ui::common::theme::plain(13.0), AMBER);
    for (hz, x0) in [(20000.0_f32, 0.55_f32), (16000.0, 0.72)] {
        if hz < r.nyq {
            let y = fy(hz);
            dotted(p, pos2(plot.left() + plot.width() * x0, y), pos2(plot.right(), y), Color32::from_white_alpha(170));
            p.text(pos2(plot.right() - 6.0, y + 3.0), Align2::RIGHT_TOP, fmt_k(hz), crate::ui::common::theme::plain(13.0), Color32::WHITE);
        }
    }
    // thanh màu dB bên phải
    let bar = Rect::from_min_max(pos2(plot.right() + 18.0, plot.top()), pos2(plot.right() + 34.0, plot.bottom()));
    let steps = 60;
    for i in 0..steps {
        let t0 = i as f32 / steps as f32;
        let db = -t0 * (-DB_MIN);
        let c = spg_color(db);
        let rr = Rect::from_min_max(pos2(bar.left(), bar.top() + bar.height() * t0), pos2(bar.right(), bar.top() + bar.height() * (i + 1) as f32 / steps as f32 + 0.5));
        p.rect_filled(rr, 0.0, Color32::from_rgb(c[0], c[1], c[2]));
    }
    for k in 0..=5 {
        let db = -(k as f32) * 24.0;
        p.text(pos2(bar.right() + 6.0, bar.top() + bar.height() * k as f32 / 5.0), Align2::LEFT_CENTER, if k == 0 { "0 dB".to_string() } else { format!("{}", db as i32) }, crate::ui::common::theme::plain(13.0), CH_TXT);
    }
}

fn chart_curve(p: &Painter, plot: Rect, r: &Report) {
    for k in 0..=5 {
        let y = plot.top() + plot.height() * k as f32 / 5.0;
        let db = -(k as i32) * 20;
        if k > 0 && k < 5 { p.line_segment([pos2(plot.left(), y), pos2(plot.right(), y)], Stroke::new(1.0_f32, Color32::from_white_alpha(14))); }
        p.text(pos2(plot.left() - 8.0, y), Align2::RIGHT_CENTER, format!("{} dB", db), crate::ui::common::theme::plain(13.0), CH_TXT);
    }
    let fx = |f: f32| plot.left() + f / r.nyq.max(1.0) * plot.width();
    let mut f = 0.0;
    while f <= r.nyq { p.text(pos2(fx(f), plot.bottom() + 6.0), Align2::CENTER_TOP, fmt_k(f), crate::ui::common::theme::plain(13.0), CH_TXT); f += 2000.0; }
    for hz in [16000.0_f32, 20000.0] {
        if hz < r.nyq {
            let x = fx(hz);
            dotted(p, pos2(x, plot.top() + plot.height() * 0.78), pos2(x, plot.bottom()), Color32::from_white_alpha(150));
            p.text(pos2(x, plot.top() + plot.height() * 0.78 - 4.0), Align2::CENTER_BOTTOM, fmt_k(hz), crate::ui::common::theme::plain(13.0), Color32::WHITE);
        }
    }
    let n = r.curve.len();
    if n > 8 {
        let cols = (plot.width() as usize).clamp(50, 1200);
        let mut pts: Vec<Pos2> = Vec::with_capacity(cols);
        for c in 0..cols {
            let (a, b) = (c * n / cols, (((c + 1) * n / cols).max(c * n / cols + 1)).min(n));
            let v = r.curve[a..b].iter().sum::<f32>() / (b - a) as f32;
            pts.push(pos2(plot.left() + plot.width() * c as f32 / (cols - 1) as f32, plot.top() + (-v).clamp(0.0, 100.0) / 100.0 * plot.height()));
        }
        p.add(Shape::line(pts, Stroke::new(1.4_f32, BLUE)));
    }
    p.line_segment([pos2(plot.right(), plot.top()), pos2(plot.right(), plot.bottom())], Stroke::new(1.5_f32, AMBER));
    p.text(pos2(plot.right() - 6.0, plot.top() + 6.0), Align2::RIGHT_TOP, format!("Nyquist {:.2}k", r.nyq / 1000.0), crate::ui::common::theme::plain(13.0), AMBER);
}

fn chart_bits(p: &Painter, plot: Rect, r: &Report) {
    for k in 0..=4 {
        let y = plot.bottom() - plot.height() * k as f32 / 4.0;
        if k > 0 { p.line_segment([pos2(plot.left(), y), pos2(plot.right(), y)], Stroke::new(1.0_f32, Color32::from_white_alpha(14))); }
        p.text(pos2(plot.left() - 8.0, y), Align2::RIGHT_CENTER, format!("{}%", k * 25), crate::ui::common::theme::plain(13.0), CH_TXT);
    }
    let bw = plot.width() / 24.0;
    let Some(bd) = &r.bitdist else {
        p.text(plot.center(), Align2::CENTER_CENTER, "Không có dữ liệu phân bổ bit (định dạng lossy hoặc bài quá ngắn).", crate::ui::common::theme::plain(14.0), CH_DIM);
        return;
    };
    for i in 0..24usize {
        let bit = 24 - i; // trái = bit 24, phải = bit 1
        let inside = bit as u32 <= r.bit_decl;
        let v = bd.get(bit - 1).copied().unwrap_or(0.0).clamp(0.0, 1.0);
        let x0 = plot.left() + bw * i as f32 + 1.5;
        let col = if !inside { CH_DIM } else if v < 0.02 { RED } else { BLUE };
        if v > 0.0 { p.rect_filled(Rect::from_min_max(pos2(x0, plot.bottom() - v * plot.height()), pos2(x0 + bw - 3.0, plot.bottom())), 1.0, col); }
        p.text(pos2(x0 + (bw - 3.0) * 0.5, plot.bottom() + 6.0), Align2::CENTER_TOP, bit.to_string(), crate::ui::common::theme::plain(13.0), if inside { CH_TXT } else { CH_DIM });
    }
    let (msg, col) = match r.eff_bits {
        Some(e) if e < r.bit_decl => (format!("Chỉ dùng {}/{} bit thật (bit thấp bị đệm 0)", e, r.bit_decl), RED),
        _ => (format!("Dùng đủ {}/{} bit (bit 1 → {} đều có dữ liệu)", r.bit_decl, r.bit_decl, r.bit_decl), GREEN),
    };
    p.text(pos2(plot.left() + 8.0, plot.top() + 44.0), Align2::LEFT_TOP, msg, crate::ui::common::theme::plain(13.0), col);
    p.text(pos2(plot.right() - 8.0, plot.bottom() - 8.0), Align2::RIGHT_BOTTOM, "Đỏ = bit trống trong dải khai báo · xám = ngoài độ sâu khai báo", crate::ui::common::theme::plain(12.0), CH_DIM);
}
