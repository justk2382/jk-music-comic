//! Thuộc: thanh tab. Làm: menu thả xuống Cấu hình (3 ô lưu / dùng trọn bộ cài đặt + giao diện tùy chỉnh, mở Cài đặt). Không làm: vẽ nút trên thanh (tabbar.rs), đọc / ghi file ô (core/slots.rs), áp ô lên app (app.rs).
use super::{theme::Palette, tooltip::tip};
use crate::core::slots;
use egui::{self, pos2, vec2, Align, Button, Context, Frame, Layout, Pos2, Rect, RichText, Ui};

/// Việc người dùng vừa chọn trong menu.
pub enum Act { None, Settings, Save(u8), Load(u8) }

#[derive(Default)]
pub struct TopMenus {
    open: u8,    // 0 đóng, 2 Cấu hình
    anchor: Pos2, // góc dưới nút vừa bấm
    arm: u8,     // ô đang chờ bấm Lưu lần hai (ghi đè)
    pub cur: u8, // ô vừa dùng / lưu trong lần chạy này (chỉ để hiện "đang dùng")
    fresh: bool, // vừa mở trong khung hình này: chưa xét "bấm ra ngoài"
}

const W: f32 = 320.0;

fn head(ui: &mut Ui, pal: &Palette, s: &str) { ui.label(RichText::new(s).size(11.0).color(pal.dim)); ui.add_space(2.0); }

impl TopMenus {
    pub fn new(cur: u8) -> Self { Self { cur, ..Default::default() } } // mở app lên nhớ ô đang dùng

    /// Bấm nút `which` (2 Cấu hình) ở ô `r`: mở, hoặc đóng nếu đang mở đúng menu đó.
    pub fn cur_open(&self) -> bool { self.open != 0 }
    pub fn toggle(&mut self, which: u8, r: Rect) {
        if self.open == which { self.open = 0; } else { self.open = which; self.anchor = r.right_bottom() + vec2(0.0, 4.0); self.arm = 0; self.fresh = true; }
    }

    pub fn show(&mut self, ctx: &Context, pal: &Palette, on: &mut [bool; 3]) -> Act {
        if self.open == 0 { return Act::None; }
        if crate::input::esc::hit(ctx, crate::input::esc::Ov::Menu) { self.open = 0; return Act::None; }
        let mut act = Act::None;
        let pos = pos2((self.anchor.x - W - 16.0).max(8.0), self.anchor.y);
        let ar = egui::Area::new(egui::Id::new("top_menu")).order(egui::Order::Foreground).fixed_pos(pos).show(ctx, |ui| {
            Frame::popup(ui.style()).show(ui, |ui| {
                ui.set_width(W);
                {
                    head(ui, pal, "CẤU HÌNH (PageUp / PageDown: đổi ô)");
                    for n in 1..=3u8 {
                        let has = slots::exists(n);
                        let en = on[n as usize - 1];
                        ui.horizontal(|ui| {
                            tip(ui.checkbox(&mut on[n as usize - 1], ""), "Bật / tắt ô này: ô tắt không dùng được và bị bỏ qua khi chuyển bằng PageUp / PageDown");
                            let tag = if !en { "  (tắt)" } else if self.cur == n { "  (đang dùng)" } else if has { "" } else { "  (trống)" };
                            ui.label(format!("Ô {}{}", n, tag));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if tip(ui.add_enabled(has && en, Button::new("Dùng")), "Áp dụng ngay toàn bộ cài đặt và giao diện tùy chỉnh đã lưu trong ô này (kiểu nền kính áp dụng khi mở lại app)").clicked() { act = Act::Load(n); self.cur = n; self.open = 0; }
                                let txt = if self.arm == n { "Bấm lại để ghi đè" } else { "Lưu" };
                                if tip(ui.button(txt), "Lưu toàn bộ cài đặt và giao diện tùy chỉnh hiện tại vào ô này (ô đã có thì hỏi lại trước khi ghi đè)").clicked() {
                                    if has && self.arm != n { self.arm = n; } else { act = Act::Save(n); self.cur = n; self.arm = 0; }
                                }
                            });
                        });
                    }
                    ui.separator();
                    if ui.add(Button::new("Mở Cài đặt  (`)").frame(false).min_size(vec2(W - 8.0, 28.0))).clicked() { act = Act::Settings; self.open = 0; }
                }
            });
        });
        if !self.fresh && ar.response.clicked_elsewhere() { self.open = 0; }
        self.fresh = false;
        act
    }
}
