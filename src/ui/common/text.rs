//! Thuộc: giao diện dùng chung. Làm: cắt chữ quá dài thành "..." (thay vì cắt ngang) cho ô / nhãn vẽ tay. Không làm: tooltip (tooltip.rs), vẽ khung.
use egui::{FontId, Painter};

/// Trả về chữ vừa bề ngang `max_w`; quá dài thì cắt bớt và thêm "…". Dùng kèm tooltip để người dùng xem đủ chữ.
pub fn ellipsize(p: &Painter, s: &str, font: &FontId, max_w: f32) -> String {
    let w = |t: &str| p.layout_no_wrap(t.to_string(), font.clone(), egui::Color32::WHITE).size().x;
    if w(s) <= max_w { return s.to_string(); }
    let chars: Vec<char> = s.chars().collect();
    let (mut lo, mut hi) = (0usize, chars.len());
    while lo < hi {
        let mid = (lo + hi + 1) / 2;
        let t: String = chars[..mid].iter().collect::<String>() + "…";
        if w(&t) <= max_w { lo = mid; } else { hi = mid - 1; }
    }
    chars[..lo].iter().collect::<String>() + "…"
}
