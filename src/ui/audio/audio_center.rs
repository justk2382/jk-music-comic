//! Thuộc: âm thanh. Làm: bảng Trung tâm âm thanh (bấm nút mixer ở thanh phát) theo app cũ: 01 Thiết bị & đường tín hiệu, 02 Chế độ đầu ra, 03 Equalizer / Crossfade / Gapless, 04 ReplayGain; đóng bằng X, Esc hoặc nút Đóng. Không làm: menu chuột phải (quick_menu.rs), việc đổi cài đặt (actions.rs), phát nhạc.
use super::actions;
use crate::audio::engine;
use crate::core::config::Config;
use crate::player::Player;
use crate::ui::common::{icon::{paint, Icon}, theme::{bold, semi, Palette}, tooltip::tip};
use egui::{self, pos2, vec2, Align2, Color32, FontId, Frame, Margin, Rect, Response, RichText, ScrollArea, Sense, Stroke, Ui};

const EQ_LABELS: [&str; 10] = ["31 Hz", "62 Hz", "125 Hz", "250 Hz", "500 Hz", "1k Hz", "2k Hz", "4k Hz", "8k Hz", "16k Hz"];
const EQ_PRESETS: [(&str, [i32; 10]); 5] = [
    ("Phẳng", [0; 10]),
    ("Bass", [6, 5, 4, 2, 0, 0, 0, 0, 0, 0]),
    ("Treble", [0, 0, 0, 0, 0, 1, 3, 4, 5, 6]),
    ("Giọng hát", [-2, -1, 0, 2, 4, 4, 3, 1, 0, -1]),
    ("Rock", [5, 4, 2, 0, -1, 0, 2, 3, 4, 4]),
];

/// Thanh EQ dọc dễ thấy: rãnh dày, vạch +12 / 0 / −12 dB, phần đã chỉnh tô đậm từ mức 0, núm tròn lớn có viền. Kéo hoặc bấm để chỉnh; bấm đúp về 0.
fn eq_slider(ui: &mut Ui, pal: &Palette, v: &mut i32) -> Response {
    let (r, mut resp) = ui.allocate_exact_size(vec2(44.0, 150.0), Sense::click_and_drag());
    let (top, bot) = (r.top() + 12.0, r.bottom() - 12.0);
    if resp.dragged() || resp.clicked() {
        if let Some(pt) = resp.interact_pointer_pos() {
            let nv = (12.0 - ((pt.y - top) / (bot - top)).clamp(0.0, 1.0) * 24.0).round() as i32;
            if nv != *v { *v = nv; resp.mark_changed(); }
        }
    }
    if resp.double_clicked() && *v != 0 { *v = 0; resp.mark_changed(); }
    let cx = r.center().x;
    let ypos = |val: f32| top + (12.0 - val) / 24.0 * (bot - top);
    let p = ui.painter();
    p.rect_filled(Rect::from_center_size(pos2(cx, (top + bot) * 0.5), vec2(6.0, bot - top)), 3.0, pal.text.gamma_multiply(0.22));
    for (val, w) in [(12.0_f32, 10.0_f32), (0.0, 18.0), (-12.0, 10.0)] {
        let y = ypos(val);
        p.line_segment([pos2(cx - w, y), pos2(cx + w, y)], Stroke::new(1.5_f32, pal.text.gamma_multiply(0.45)));
    }
    let (y0, y1) = (ypos(0.0), ypos(*v as f32));
    p.rect_filled(Rect::from_min_max(pos2(cx - 3.0, y0.min(y1)), pos2(cx + 3.0, y0.max(y1))), 3.0, pal.text);
    let c = pos2(cx, y1);
    p.circle_filled(c, 11.0, pal.panel);
    p.circle_filled(c, 9.0, if resp.hovered() || resp.dragged() { pal.text } else { pal.text.gamma_multiply(0.88) });
    resp
}

/// Thẻ có số thứ tự, tiêu đề, mô tả ngắn.
fn card(ui: &mut Ui, pal: &Palette, n: &str, title: &str, sub: &str, body: impl FnOnce(&mut Ui)) {
    Frame::new().fill(pal.bg.gamma_multiply(0.55)).stroke(Stroke::new(1.0_f32, pal.line)).corner_radius(12.0).inner_margin(Margin::same(14)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::hover());
            ui.painter().rect_filled(r, 8.0, pal.line);
            ui.painter().text(r.center(), Align2::CENTER_CENTER, n, FontId::monospace(11.0), pal.dim);
            ui.vertical(|ui| { ui.label(RichText::new(title).font(bold(15.0))); ui.label(RichText::new(sub).size(12.0).color(pal.dim)); });
        });
        ui.add_space(10.0);
        body(ui);
    });
    ui.add_space(12.0);
}

/// Ô nhỏ trong đường tín hiệu: nhãn xám + các dòng chữ.
fn node(ui: &mut Ui, pal: &Palette, w: f32, label: &str, lines: &[String]) {
    ui.allocate_ui_with_layout(vec2(w, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
        Frame::new().fill(pal.panel).stroke(Stroke::new(1.0_f32, pal.line)).corner_radius(10.0).inner_margin(Margin::same(10)).show(ui, |ui| {
            ui.set_width(w - 22.0); ui.set_min_height(64.0);
            ui.label(RichText::new(label).size(10.5).color(pal.dim));
            for (k, l) in lines.iter().enumerate() { ui.label(if k == 0 { RichText::new(l).font(semi(13.0)) } else { RichText::new(l).size(12.0).color(pal.dim) }); }
        });
    });
}

pub fn show(ctx: &egui::Context, pal: &Palette, cfg: &mut Config, p: &mut Player, devs: &mut Vec<String>, open: &mut bool) {
    if crate::input::esc::hit(ctx, crate::input::esc::Ov::Audio) { *open = false; return; }
    let sr = ctx.content_rect();
    if cfg!(target_os = "android") { phone(ctx, pal, cfg, p, open, sr); return; } // v1.2.20: điện thoại dùng bảng gọn
    // Nền tối: chặn bấm xuống trang dưới; bấm nền KHÔNG đóng (đúng quy tắc B4).
    egui::Area::new(egui::Id::new("ac_back")).order(egui::Order::Middle).fixed_pos(sr.min).show(ctx, |ui| {
        let (r, _) = ui.allocate_exact_size(sr.size(), Sense::click_and_drag());
        ui.painter().rect_filled(r, 0.0, Color32::from_black_alpha(110));
    });
    let (w, h) = ((sr.width() - 60.0).min(1100.0), (sr.height() - 60.0).min(800.0));
    egui::Area::new(egui::Id::new("ac_panel")).order(egui::Order::Foreground).anchor(Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
        Frame::new().fill(pal.panel).stroke(Stroke::new(1.0_f32, pal.line)).corner_radius(18.0).inner_margin(Margin::same(20)).show(ui, |ui| {
            ui.set_width(w - 40.0); ui.set_height(h - 40.0);
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new("Trung tâm Âm thanh").font(bold(22.0)));
                    ui.label(RichText::new("Thiết bị đầu ra · Đường tín hiệu · Chế độ · Equalizer · ReplayGain").size(12.0).color(pal.dim));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                    let (r, resp) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::click());
                    ui.painter().rect_filled(r, 10.0, pal.line.gamma_multiply(if resp.hovered() { 1.0 } else { 0.6 }));
                    paint(ui.painter(), Icon::Close, Rect::from_center_size(r.center(), vec2(12.0, 12.0)), pal.text);
                    if tip(resp, "Đóng Trung tâm âm thanh (Esc)").clicked() { *open = false; }
                });
            });
            ui.add_space(10.0);
            ScrollArea::vertical().id_salt("ac_scroll").max_height(h - 150.0).auto_shrink([false, false]).show(ui, |ui| {
                // ---- 01 Thiết bị & đường tín hiệu ----
                card(ui, pal, "01", "Thiết bị & Đường tín hiệu", "Thiết bị đang chọn và đường đi thực tế của tín hiệu", |ui| {
                    if devs.is_empty() { *devs = engine::output_devices(); }
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Thiết bị phát").font(semi(13.0)));
                        let curd = if cfg.device.is_empty() { "Mặc định Windows".to_string() } else { cfg.device.clone() };
                        let mut pick: Option<String> = None;
                        let cb = egui::ComboBox::from_id_salt("ac_dev").selected_text(curd).width((w - 220.0).max(200.0)).show_ui(ui, |ui| {
                            if ui.selectable_label(cfg.device.is_empty(), "Mặc định Windows").clicked() { pick = Some(String::new()); }
                            for d in devs.iter() { if ui.selectable_label(&cfg.device == d, d.as_str()).clicked() { pick = Some(d.clone()); } }
                        });
                        tip(cb.response, "Chọn thiết bị phát nhạc (áp dụng ngay cho bài đang phát)");
                        if let Some(n) = pick { actions::set_device(cfg, p, &n); }
                        let (r, resp) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::click());
                        if resp.hovered() { ui.painter().rect_filled(r, 7.0, pal.dim.gamma_multiply(0.15)); }
                        paint(ui.painter(), Icon::Reload, Rect::from_center_size(r.center(), vec2(14.0, 14.0)), pal.text);
                        if tip(resp, "Quét lại danh sách thiết bị phát (cắm tai nghe / loa mới)").clicked() { *devs = engine::output_devices(); }
                    });
                    ui.add_space(10.0);
                    let src = match p.cur_track() {
                        Some(t) => { let ps: Vec<&str> = t.info.split(" · ").collect(); let mut v = vec![t.fmt.clone()]; if ps.len() >= 2 { v.push(format!("{} · {}", ps[1], ps[0])); } if ps.len() >= 3 { v.push(ps[2].to_string()); } v }
                        None => vec!["Chưa phát".to_string()],
                    };
                    let dsp = format!("{}{}", if cfg.eq_on { "Equalizer đang bật" } else { "Equalizer tắt" }, if cfg.crossfeed { " · Crossfeed" } else { "" });
                    let cf = if cfg.crossfade > 0 { format!("Crossfade {} giây", cfg.crossfade) } else if cfg.gapless { "Gapless".to_string() } else { "Không chồng bài".to_string() };
                    let rg = if cfg.replaygain { "ReplayGain: Track".to_string() } else { "ReplayGain tắt".to_string() };
                    let out = vec![if cfg.device.is_empty() { "Mặc định Windows".to_string() } else { cfg.device.clone() }, "Windows Shared".to_string()];
                    let nw = ((ui.available_width() - 3.0 * 30.0) / 4.0).max(120.0);
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        node(ui, pal, nw, "NGUỒN", &src);
                        for (k, (lb, ls)) in [("GIẢI MÃ", vec!["Symphonia".to_string(), "Float32".to_string()]), ("XỬ LÝ", vec![dsp, cf, rg]), ("ĐẦU RA", out)].into_iter().enumerate() {
                            let _ = k; ui.add_sized([30.0, 20.0], egui::Label::new(RichText::new("→").color(pal.dim)));
                            node(ui, pal, nw, lb, &ls);
                        }
                    });
                });
                // ---- 02 Chế độ đầu ra ----
                card(ui, pal, "02", "Chế độ đầu ra", "Cách ứng dụng giao tiếp với thiết bị âm thanh", |ui| {
                    let bw = ((ui.available_width() - 20.0) / 3.0).max(150.0);
                    let mut pick: Option<u8> = None;
                    ui.horizontal(|ui| {
                        for (k, (name, sub, tp)) in [
                            ("WASAPI Exclusive (Bit-Perfect)", "Ưu tiên tín hiệu nguyên bản", "Khóa EQ, Crossfeed, Crossfade, ReplayGain và âm lượng phần mềm để giữ tín hiệu gốc"),
                            ("WASAPI Exclusive + DSP", "Exclusive với hiệu ứng DSP", "Cho phép EQ, Crossfeed, ReplayGain và các hiệu ứng của ứng dụng"),
                            ("WASAPI Shared (Windows Mixer)", "Tương thích nhiều ứng dụng", "Phát qua bộ trộn chung của Windows, cho phép mọi hiệu ứng (mặc định)"),
                        ].into_iter().enumerate() {
                            let real = cfg.audio_mode as usize == k;
                            let (r, resp) = ui.allocate_exact_size(vec2(bw, 62.0), Sense::click());
                            ui.painter().rect(r, 10.0, if real { pal.line.gamma_multiply(0.7) } else { pal.panel }, Stroke::new(if real { 1.5_f32 } else { 1.0_f32 }, if real { pal.accent } else { pal.line }), egui::StrokeKind::Inside);
                            ui.painter().text(pos2(r.left() + 12.0, r.top() + 14.0), Align2::LEFT_CENTER, name, semi(13.0), pal.text);
                            ui.painter().text(pos2(r.left() + 12.0, r.top() + 40.0), Align2::LEFT_CENTER, sub, FontId::proportional(12.0), pal.dim);
                            if tip(resp, tp).clicked() { pick = Some(k as u8); }
                        }
                    });
                    if let Some(m) = pick { actions::set_mode(cfg, p, m); }
                    ui.add_space(6.0);
                    ui.label(RichText::new(if p.out_note.is_empty() { "Exclusive và Bit-Perfect chiếm thiết bị phát MẶC ĐỊNH của Windows (app khác sẽ hết tiếng) và áp dụng từ bài kế tiếp. Bit-Perfect bỏ qua EQ, Crossfeed, Crossfade, ReplayGain và âm lượng phần mềm.".to_string() } else { p.out_note.clone() }).size(11.5).color(pal.dim));
                    if cfg.audio_mode == 0 { ui.label(RichText::new("Đang ở Bit-Perfect: EQ, Crossfeed, Crossfade, ReplayGain và âm lượng phần mềm đang bị bỏ qua (cài đặt vẫn được giữ).").size(12.0).color(pal.text)); }
                });
                // ---- 03 Equalizer, Crossfade, Gapless ----
                card(ui, pal, "03", "Equalizer, Crossfade & Gapless", "Mỗi hiệu ứng có công tắc riêng · EQ 10 băng tần từ −12 đến +12 dB", |ui| {
                    let mut eqc = false;
                    ui.horizontal(|ui| {
                        eqc |= tip(ui.checkbox(&mut cfg.eq_on, "Bật Equalizer"), "Bật / tắt bộ chỉnh âm 10 băng (áp dụng ngay)").changed();
                        let mut cfd = cfg.crossfeed;
                        if tip(ui.checkbox(&mut cfd, "Bật Crossfeed"), "Trộn nhẹ hai kênh để tạo cảm giác không gian loa khi nghe tai nghe (chỉ nhạc stereo)").changed() { actions::set_crossfeed(cfg, p, cfd); }
                        ui.add_enabled_ui(cfg.eq_on, |ui| { ui.horizontal(|ui| {
                        ui.label(RichText::new("Preset").size(12.0).color(pal.dim));
                        let curp = EQ_PRESETS.iter().find(|x| x.1 == cfg.eq_gains).map(|x| x.0).unwrap_or("Tùy chỉnh");
                        egui::ComboBox::from_id_salt("ac_preset").selected_text(curp).width(150.0).show_ui(ui, |ui| {
                            for (n, g) in EQ_PRESETS { if ui.selectable_label(cfg.eq_gains == g, n).clicked() { cfg.eq_gains = g; eqc = true; } }
                        });
                        if tip(ui.button("Đặt lại · Flat"), "Đưa tất cả các băng về 0 dB").clicked() { cfg.eq_gains = [0; 10]; eqc = true; }
                        }); });
                    });
                    ui.horizontal(|ui| {
                        let mut cf = cfg.crossfade > 0;
                        if tip(ui.checkbox(&mut cf, "Bật Crossfade"), "Bài cũ nhỏ dần, bài mới to dần khi chuyển bài tự động (khi bật sẽ dùng thay Gapless)").changed() { actions::set_crossfade(cfg, p, cf); }
                        let mut s = if cfg.crossfade > 0 { cfg.crossfade } else { cfg.cf_len } as i32;
                        ui.label(RichText::new("Thời lượng").size(12.0).color(pal.dim));
                        if tip(ui.add_enabled(cfg.crossfade > 0, egui::Slider::new(&mut s, 1..=12).suffix(" giây")), "Số giây hai bài chồng lên nhau (bài ngắn hơn 2 lần số này thì không chồng)").changed() { actions::set_crossfade_len(cfg, p, s as u8); }
                    });
                    ui.horizontal(|ui| {
                        let mut g = cfg.gapless;
                        if tip(ui.checkbox(&mut g, "Bật Gapless"), "Nối liền mạch hai bài kế tiếp, không có khoảng lặng; khi Crossfade đang bật thì Crossfade được ưu tiên").changed() { actions::set_gapless(cfg, p, g); }
                        ui.label(RichText::new("Nối liền mạch hai bài kế tiếp, không khoảng lặng · Crossfade bật thì Crossfade được ưu tiên").size(12.0).color(pal.dim));
                    });
                    ui.add_space(8.0);
                    ui.spacing_mut().slider_width = 110.0;
                    ui.add_enabled_ui(cfg.eq_on, |ui| {
                    ui.horizontal(|ui| {
                        for k in 0..10 {
                            ui.vertical(|ui| {
                                ui.set_width(72.0);
                                ui.label(RichText::new(format!("{:.1} dB", cfg.eq_gains[k] as f32)).size(12.0).color(pal.text));
                                let r = eq_slider(ui, pal, &mut cfg.eq_gains[k]);
                                eqc |= r.changed();
                                tip(r, &format!("{}: kéo lên / xuống để chỉnh, bấm đúp để về 0 dB (có tác dụng khi Equalizer đang bật)", EQ_LABELS[k]));
                                ui.label(RichText::new(EQ_LABELS[k]).size(11.0).color(pal.dim));
                            });
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.label("Tiền khuếch đại (dB)");
                        let r = ui.add(egui::Slider::new(&mut cfg.eq_pre, -12..=12));
                        eqc |= tip(r, "Tăng / giảm âm lượng chung trước khi qua Equalizer (giảm nếu bị rè khi tăng băng)").changed();
                    });
                    });
                    if eqc { actions::set_eq(cfg, p); }
                });
                // ---- 04 ReplayGain ----
                card(ui, pal, "04", "ReplayGain", "Cân bằng âm lượng giữa các bài hát", |ui| {
                    let mut rg = cfg.replaygain;
                    if tip(ui.checkbox(&mut rg, "Bật ReplayGain"), "Giảm âm lượng bài quá to theo tag ReplayGain (Track) của file; chỉ giảm, áp dụng từ bài kế tiếp").changed() { actions::set_replaygain(cfg, p, rg); }
                    ui.add_enabled_ui(cfg.replaygain, |ui| {
                        let mut ch = false;
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Chế độ").size(12.0).color(pal.dim));
                            let modes = ["Track", "Album", "Auto"];
                            let r = egui::ComboBox::from_id_salt("rg_mode").selected_text(modes[(cfg.rg_mode as usize).min(2)]).width(90.0).show_ui(ui, |ui| { for (i, n) in modes.iter().enumerate() { if ui.selectable_label(cfg.rg_mode as usize == i, *n).clicked() { cfg.rg_mode = i as u8; ch = true; } } });
                            tip(r.response, "Track: cân từng bài · Album: giữ chênh lệch giữa các bài cùng album · Auto: có thẻ Album thì dùng Album, không thì Track");
                            ui.add_space(10.0);
                            ui.label(RichText::new("Mức mục tiêu").size(12.0).color(pal.dim));
                            let r = egui::ComboBox::from_id_salt("rg_target").selected_text(format!("{} LUFS", cfg.rg_target)).width(100.0).show_ui(ui, |ui| { for v in [-23, -18, -16, -14] { if ui.selectable_label(cfg.rg_target == v, format!("{v} LUFS")).clicked() { cfg.rg_target = v; ch = true; } } });
                            tip(r.response, "Độ to chuẩn muốn đạt: -23 êm nhất, -14 to nhất (bài vốn nhỏ hơn mức này sẽ được tăng khi bật Chống vỡ tiếng)");
                        });
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Pre-amp").size(12.0).color(pal.dim));
                            let r = ui.add(egui::Slider::new(&mut cfg.rg_pre, -6.0..=6.0).step_by(0.5).suffix(" dB"));
                            ch |= tip(r, "Cộng thêm / bớt âm lượng sau khi cân bằng, từ -6 đến +6 dB").changed();
                            ui.add_space(10.0);
                            ch |= tip(ui.checkbox(&mut cfg.rg_clip, "Chống vỡ tiếng (Anti-Clipping)"), "Không để mức tăng làm đỉnh âm thanh vượt 0 dBFS (dựa vào thẻ Peak của bài)").changed();
                        });
                        if ch { actions::apply_rg(cfg, p); }
                    });
                    ui.label(RichText::new(if cfg.replaygain { "Bài chưa có thẻ ReplayGain được phát nguyên mức. Áp dụng từ bài kế tiếp." } else { "ReplayGain đang tắt." }).size(12.0).color(pal.dim));
                });
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Thay đổi được áp dụng và lưu ngay.").size(12.0).color(pal.dim));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let b = egui::Button::new(RichText::new("Đóng").font(bold(14.0)).color(Color32::WHITE)).fill(Color32::from_rgb(17, 18, 22)).corner_radius(10.0).min_size(vec2(90.0, 34.0));
                    if tip(ui.add(b), "Đóng Trung tâm âm thanh (Esc)").clicked() { *open = false; }
                });
            });
        });
    });
}

/// v1.2.20: bảng gọn cho điện thoại (mở từ nút âm thanh ở trang Đang phát): ReplayGain, Crossfade, Crossfeed, Gapless. Đóng bằng X hoặc nút Back.
fn phone(ctx: &egui::Context, pal: &Palette, cfg: &mut Config, p: &mut Player, open: &mut bool, sr: Rect) {
    egui::Area::new(egui::Id::new("acp_back")).order(egui::Order::Middle).fixed_pos(sr.min).show(ctx, |ui| {
        let (r, _) = ui.allocate_exact_size(sr.size(), Sense::click_and_drag());
        ui.painter().rect_filled(r, 0.0, Color32::from_black_alpha(110));
    });
    let w = (sr.width() - 24.0).min(460.0);
    egui::Area::new(egui::Id::new("acp_panel")).order(egui::Order::Foreground).anchor(Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
        Frame::new().fill(pal.panel).stroke(Stroke::new(1.0_f32, pal.line)).corner_radius(18.0).inner_margin(Margin::same(16)).show(ui, |ui| {
            ui.set_width(w - 32.0);
            ui.spacing_mut().item_spacing.y = 10.0;
            ui.horizontal(|ui| {
                ui.label(RichText::new("Âm thanh").font(bold(20.0)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let (r, resp) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::click());
                    paint(ui.painter(), Icon::Close, Rect::from_center_size(r.center(), vec2(14.0, 14.0)), pal.text);
                    if tip(resp, "Đóng").clicked() { *open = false; }
                });
            });
            let big = |t: &str| RichText::new(t).font(semi(15.0));
            let note = |ui: &mut Ui, t: &str| { ui.label(RichText::new(t).size(12.0).color(pal.dim)); };
            let mut rg = cfg.replaygain;
            if tip(ui.checkbox(&mut rg, big("ReplayGain")), "Cân bằng âm lượng giữa các bài theo tag ReplayGain; áp dụng từ bài kế tiếp").changed() { actions::set_replaygain(cfg, p, rg); }
            if cfg.replaygain {
                let mut ch = false;
                ui.horizontal(|ui| { for (i, n) in ["Track", "Album", "Auto"].iter().enumerate() { if tip(ui.selectable_label(cfg.rg_mode as usize == i, *n), "Track: cân từng bài · Album: giữ chênh lệch trong album · Auto: tự chọn").clicked() { cfg.rg_mode = i as u8; ch = true; } } });
                if ch { actions::apply_rg(cfg, p); }
            }
            note(ui, "Bài quá to được giảm cho đều tiếng.");
            ui.separator();
            let mut cf = cfg.crossfade > 0;
            if tip(ui.checkbox(&mut cf, big("Crossfade")), "Bài cũ nhỏ dần, bài mới to dần khi chuyển bài tự động").changed() { actions::set_crossfade(cfg, p, cf); }
            if cfg.crossfade > 0 {
                let mut s = cfg.crossfade as i32;
                ui.spacing_mut().slider_width = (w - 140.0).max(120.0);
                if tip(ui.add(egui::Slider::new(&mut s, 1..=12).suffix(" giây")), "Số giây hai bài chồng lên nhau").changed() { actions::set_crossfade_len(cfg, p, s as u8); }
            }
            ui.separator();
            let mut fd = cfg.crossfeed;
            if tip(ui.checkbox(&mut fd, big("Crossfeed")), "Trộn nhẹ hai kênh cho đỡ mỏi tai khi nghe tai nghe (nhạc stereo)").changed() { actions::set_crossfeed(cfg, p, fd); }
            note(ui, "Nghe tai nghe êm hơn, giống nghe loa.");
            ui.separator();
            let mut g = cfg.gapless;
            if tip(ui.checkbox(&mut g, big("Gapless")), "Nối liền hai bài kế tiếp, không khoảng lặng; Crossfade bật thì Crossfade được ưu tiên").changed() { actions::set_gapless(cfg, p, g); }
            note(ui, "Nối liền bài, không khoảng lặng (Crossfade bật thì dùng Crossfade).");
        });
    });
}
