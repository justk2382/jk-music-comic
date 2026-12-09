//! Thuộc: Mini-Player. Làm: giao diện thu gọn (bìa, tên bài, Trước / Phát / Kế, thanh tua, Mở rộng, Đóng); kéo nền để di chuyển cửa sổ. Không làm: đổi cỡ cửa sổ / luôn trên cùng (app.rs), phát nhạc (player.rs).
use crate::library::thumbs::Thumbs;
use crate::player::Player;
use crate::ui::common::{icon::{icon_button, icon_button_sized, Icon}, theme::Palette, tooltip::tip};
use egui::{self, pos2, vec2, Align, Color32, Label, Layout, Rect, RichText, Sense, Slider, Ui, ViewportCommand};

/// Trả về (bấm Mở rộng, bấm Đóng).
pub fn show(ui: &mut Ui, pal: &Palette, p: &mut Player, thumbs: &mut Thumbs) -> (bool, bool) {
    let (mut expand, mut close) = (false, false);
    let drag = ui.interact(ui.max_rect(), ui.id().with("mini_drag"), Sense::click_and_drag());
    if drag.drag_started() { ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag); }
    ui.horizontal(|ui| {
        let (cr, _) = ui.allocate_exact_size(vec2(56.0, 56.0), Sense::hover());
        match p.cur_track().and_then(|t| thumbs.get(&t.path)) {
            Some(tex) => { ui.painter().image(tex.id(), cr, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE); }
            None => { ui.painter().rect_filled(cr, 6.0, pal.line); }
        }
        ui.add_space(6.0);
        ui.vertical(|ui| {
            ui.set_max_width((ui.available_width() - 70.0).max(120.0));
            let (title, artist) = match p.cur_track() {
                Some(t) => (t.title.clone(), t.artist.clone()),
                None => ("Chưa phát bài nào".to_string(), String::new()),
            };
            ui.add(Label::new(RichText::new(title).strong()).truncate());
            ui.add(Label::new(RichText::new(artist).size(12.0).color(pal.dim)).truncate());
            ui.horizontal(|ui| {
                if tip(icon_button(ui, Icon::Prev, pal.text), "Bài trước (về đầu bài nếu đã nghe quá 3 giây)").clicked() { p.prev(); }
                let (ic, t) = if p.playing { (Icon::Pause, "Tạm dừng (Space)") } else { (Icon::Play, "Phát (Space)") };
                if tip(icon_button_sized(ui, ic, pal.text, vec2(38.0, 28.0), 16.0), t).clicked() { p.toggle(); }
                if tip(icon_button(ui, Icon::Next, pal.text), "Bài kế").clicked() { p.next(); }
            });
        });
        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
            if tip(icon_button(ui, Icon::Close, pal.text), "Đóng").clicked() { close = true; }
            if tip(icon_button(ui, Icon::Max, pal.text), "Mở rộng: quay lại cửa sổ đầy đủ (M)").clicked() { expand = true; }
        });
    });
    ui.horizontal(|ui| {
        ui.label(RichText::new(p.pos_text.as_str()).size(12.0).color(pal.dim));
        ui.spacing_mut().slider_width = (ui.available_width() - 56.0).max(80.0);
        let dur = p.dur().max(1.0);
        let mut v = if p.dur() > 1.0 { p.pos.min(dur) } else { 0.0 };
        let r = ui.add(Slider::new(&mut v, 0.0..=dur).show_value(false));
        if r.drag_stopped() || (r.changed() && !r.dragged()) { p.seek(v); }
        tip(r, "Kéo để tua tới vị trí khác trong bài");
        let dt = p.cur_track().map(|t| if t.dur > 1.0 { t.dur_text.clone() } else { "--:--".to_string() }).unwrap_or_default();
        ui.label(RichText::new(dt).size(12.0).color(pal.dim));
    });
    (expand, close)
}
