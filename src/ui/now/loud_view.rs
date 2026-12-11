//! Thuộc: trang Đang phát > tab Thông tin. Làm: thẻ độ lớn âm lượng, thông số từng kênh và phổ đồ màu. Không làm: đo (audio/loud.rs).
use crate::library::hirescache::{self, Sum};
use crate::ui::common::theme::{semi, Palette};
use egui::{pos2, Color32, ColorImage, RichText, TextureHandle, Ui};
use std::{path::Path, sync::Mutex};

static TEX: Mutex<Option<(String, TextureHandle)>> = Mutex::new(None);

fn heat(v: u8) -> Color32 {
    let s = [(0.0, 0.0, 20.0), (60.0, 0.0, 130.0), (190.0, 0.0, 90.0), (255.0, 90.0, 0.0), (255.0, 240.0, 120.0)];
    let t = v as f32 / 255.0 * 4.0;
    let i = (t as usize).min(3);
    let (a, b, f) = (s[i], s[i + 1], t - i as f32);
    let m = |x: f32, y: f32| (x + (y - x) * f) as u8;
    Color32::from_rgb(m(a.0, b.0), m(a.1, b.1), m(a.2, b.2))
}

pub fn show(ui: &mut Ui, pal: &Palette, f: &Path, r: &Sum) {
    if r.ch.is_empty() { return; }
    let text = |ui: &mut Ui, s: String| { ui.label(RichText::new(s).size(12.5).color(pal.text)); };
    egui::Frame::new().stroke(egui::Stroke::new(1.0, pal.line)).corner_radius(10.0).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
        ui.label(RichText::new("Độ lớn âm lượng").font(semi(14.0)).color(pal.text));
        text(ui, format!("LUFS: {:.1}   |   Đỉnh thực: {:.2} dBTP   |   Thời lượng: {}:{:02}", r.lufs, r.tp, r.dur as u32 / 60, r.dur as u32 % 60));
        for (i, c) in r.ch.iter().enumerate() { text(ui, format!("Kênh {}: đỉnh {:.1} dB · RMS {:.1} dB · dải động {:.1} dB · mẫu chạm đỉnh {}", i + 1, c[0], c[1], c[2], c[3] as u64)); }
        if ui.button("Sao chép báo cáo").on_hover_text("Chép toàn bộ thông số thành chữ").clicked() {
            let mut t = format!("{}\n{} Hz · {}-bit · bit thật {}\nKết luận: {} {}\nToàn vẹn: {} · Lossy: {}\nLUFS {:.1} · Đỉnh thực {:.2} dBTP\n", f.display(), r.rate, r.bits, r.used_bits, r.grade, r.reason, r.integrity, r.lossy, r.lufs, r.tp);
            for (i, c) in r.ch.iter().enumerate() { t += &format!("Kênh {}: đỉnh {:.2} · RMS {:.2} · DR {:.2} · chạm đỉnh {}\n", i + 1, c[0], c[1], c[2], c[3] as u64); }
            if !crate::platform::clip::write_text(&t) { ui.ctx().copy_text(t); }
        }
    });
    ui.add_space(8.0);
    let key = format!("{}:{}", f.display(), r.mt);
    let mut g = TEX.lock().unwrap_or_else(|e| e.into_inner());
    if g.as_ref().map_or(true, |t| t.0 != key) {
        let Some(d) = hirescache::gram(f) else { return };
        let (w, h) = (crate::audio::loud::W, crate::audio::loud::H);
        if d.len() != w * h { return; }
        let mut rgb = Vec::with_capacity(w * h * 3);
        for y in (0..h).rev() { for x in 0..w { let c = heat(d[x * h + y]); rgb.extend([c.r(), c.g(), c.b()]); } }
        *g = Some((key, ui.ctx().load_texture("gram", ColorImage::from_rgb([w, h], &rgb), Default::default())));
    }
    let Some((_, t)) = g.as_ref() else { return };
    ui.label(RichText::new(format!("Phổ đồ (dưới 0 Hz, trên {:.1} kHz)", r.gram_rate as f32 / 2000.0)).size(12.5).color(pal.text));
    let (rc, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 170.0), egui::Sense::hover());
    ui.painter().image(t.id(), rc, egui::Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
    ui.add_space(8.0);
}
