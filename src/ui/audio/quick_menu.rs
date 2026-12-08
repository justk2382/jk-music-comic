//! Thuộc: âm thanh. Làm: menu chuột phải ở nút Trung tâm âm thanh (thiết bị phát, chế độ đầu ra, Crossfade / Gapless, ReplayGain) giống app cũ. Không làm: cửa sổ Trung tâm (audio_center.rs), việc đổi cài đặt (actions.rs).
use super::actions;
use crate::audio::engine;
use crate::core::config::Config;
use crate::player::Player;
use crate::ui::common::theme::Palette;
use egui::{self, Button, RichText, Ui};

fn head(ui: &mut Ui, pal: &Palette, s: &str) { ui.add_space(4.0); ui.label(RichText::new(s.to_uppercase()).size(11.0).color(pal.dim)); }
fn item(ui: &mut Ui, text: &str) -> bool { ui.add(Button::new(text).frame(false).min_size(egui::vec2(300.0, 28.0))).clicked() }
fn on(b: bool) -> &'static str { if b { "Bật" } else { "Tắt" } }

/// Gắn menu chuột phải vào nút `resp` (nút Trung tâm âm thanh ở thanh phát). Danh sách thiết bị nạp lại mỗi lần mở.
pub fn attach(resp: &egui::Response, pal: &Palette, cfg: &mut Config, p: &mut Player, devs: &mut Vec<String>) {
    if resp.secondary_clicked() { *devs = engine::output_devices(); }
    resp.context_menu(|ui| {
        ui.set_min_width(300.0);
        head(ui, pal, "Thiết bị phát");
        let cur = cfg.device.clone();
        if item(ui, &format!("Mặc định Windows{}", if cur.is_empty() { "  (đang dùng)" } else { "" })) { actions::set_device(cfg, p, ""); ui.close(); }
        for d in devs.clone() {
            if item(ui, &format!("{}{}", d, if cur == d { "  (đang dùng)" } else { "" })) { actions::set_device(cfg, p, &d); ui.close(); }
        }
        ui.separator();
        head(ui, pal, "Chế độ đầu ra");
        ui.add_enabled(false, Button::new("Windows Shared (đang dùng)").frame(false).min_size(egui::vec2(300.0, 28.0)))
            .on_disabled_hover_text("Bản Rust hiện chỉ phát qua bộ trộn chung của Windows; WASAPI Exclusive / Bit-Perfect chưa hỗ trợ");
        ui.separator();
        head(ui, pal, "Hiệu ứng");
        let cf = cfg.crossfade > 0;
        if item(ui, &format!("Crossfade: {}", on(cf))) { actions::set_crossfade(cfg, p, !cf); ui.close(); }
        let cfd = cfg.crossfeed;
        if item(ui, &format!("Crossfeed: {}", on(cfd))) { actions::set_crossfeed(cfg, p, !cfd); ui.close(); }
        let gl = cfg.gapless;
        if item(ui, &format!("Gapless: {}", on(gl))) { actions::set_gapless(cfg, p, !gl); ui.close(); }
        ui.separator();
        head(ui, pal, "ReplayGain");
        let rg = cfg.replaygain;
        if item(ui, &format!("Tắt{}", if !rg { "  (đang dùng)" } else { "" })) { actions::set_replaygain(cfg, p, false); ui.close(); }
        for (i, n) in ["Track", "Album", "Auto"].iter().enumerate() {
            if item(ui, &format!("{}{}", n, if rg && cfg.rg_mode as usize == i { "  (đang dùng)" } else { "" })) { cfg.rg_mode = i as u8; actions::set_replaygain(cfg, p, true); ui.close(); }
        }
    });
}
