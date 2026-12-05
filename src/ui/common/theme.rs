//! Thuộc: giao diện. Làm: 3 bảng màu (Xám trong mặc định / Tối / Sáng) và áp vào egui. Không làm: blur, Mica, hiệu ứng.
use eframe::egui::{self, Color32 as C, Stroke};

#[derive(Clone, Copy)]
pub struct Palette { pub bg: C, pub panel: C, pub text: C, pub dim: C, pub accent: C, pub line: C, pub dark: bool }

pub const THEMES: [(&str, &str); 3] = [("xam_trong", "Xám trong"), ("toi", "Tối"), ("sang", "Sáng")];

pub fn palette(name: &str) -> Palette {
    match name {
        "toi" => Palette { bg: C::from_rgb(24, 25, 28), panel: C::from_rgb(34, 36, 40), text: C::from_rgb(235, 236, 240), dim: C::from_rgb(140, 144, 152), accent: C::from_rgb(235, 236, 240), line: C::from_rgb(60, 63, 70), dark: true },
        "sang" => Palette { bg: C::from_rgb(245, 245, 247), panel: C::WHITE, text: C::from_rgb(28, 29, 33), dim: C::from_rgb(120, 124, 132), accent: C::from_rgb(28, 29, 33), line: C::from_rgb(220, 222, 228), dark: false },
        _ => Palette { bg: C::from_rgb(224, 226, 233), panel: C::from_rgb(234, 236, 241), text: C::from_rgb(32, 34, 40), dim: C::from_rgb(122, 126, 136), accent: C::from_rgb(24, 25, 30), line: C::from_rgb(206, 209, 218), dark: false },
    }
}

pub fn apply(ctx: &egui::Context, p: &Palette) {
    let mut v = if p.dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    v.panel_fill = p.bg;
    v.window_fill = p.panel;
    v.override_text_color = Some(p.text);
    v.window_stroke = Stroke::new(1.0, p.line);
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.line);
    ctx.set_visuals(v);
}

/// Nạp Segoe UI của Windows (nếu có) để chắc đủ dấu tiếng Việt; không có thì dùng font mặc định.
pub fn load_fonts(ctx: &egui::Context) {
    if let Ok(bytes) = std::fs::read(r"C:\Windows\Fonts\segoeui.ttf") {
        let mut f = egui::FontDefinitions::default();
        f.font_data.insert("segoe".into(), std::sync::Arc::new(egui::FontData::from_owned(bytes)));
        f.families.entry(egui::FontFamily::Proportional).or_default().insert(0, "segoe".into());
        ctx.set_fonts(f);
    }
}
