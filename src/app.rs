//! Thuộc: ứng dụng. Làm: trạng thái chung, điều hướng trang, phím tắt, cửa sổ Cài đặt tối thiểu. Không làm: nội dung trang (ui/<trang>/), cấu hình (core/).
use crate::core::config::Config;
use crate::input::keymap;
use crate::ui::common::{tabbar, theme, tooltip::tip};
use eframe::egui::{self, Frame, Margin, RichText};

pub struct App { cfg: Config, saved: Config, settings_open: bool }

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let cfg = Config::load();
        theme::load_fonts(&cc.egui_ctx);
        theme::apply(&cc.egui_ctx, &theme::palette(&cfg.theme));
        cc.egui_ctx.set_zoom_factor(cfg.ui_scale);
        Self { saved: cfg.clone(), cfg, settings_open: false }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _f: &mut eframe::Frame) {
        let pal = theme::palette(&self.cfg.theme);
        // Phím tắt (khai báo ở input/keymap.rs). Không bắt phím khi đang gõ chữ.
        if !ctx.wants_keyboard_input() {
            for (i, k) in keymap::PAGE_KEYS.iter().enumerate() {
                if ctx.input(|s| s.key_pressed(*k)) { self.cfg.page = i; }
            }
            if ctx.input(|s| s.key_pressed(keymap::SETTINGS_KEY)) { self.settings_open = !self.settings_open; }
        }
        if self.settings_open && ctx.input(|s| s.key_pressed(keymap::CLOSE_KEY)) { self.settings_open = false; }

        egui::TopBottomPanel::top("tab").exact_height(40.0)
            .frame(Frame::new().fill(pal.bg).inner_margin(Margin::symmetric(8, 0)))
            .show(ctx, |ui| { if tabbar::show(ui, ctx, &pal, &mut self.cfg.page) { self.settings_open = !self.settings_open; } });

        egui::CentralPanel::default().frame(Frame::new().fill(pal.bg).inner_margin(Margin::same(12))).show(ctx, |ui| {
            Frame::new().fill(pal.panel).corner_radius(14.0).show(ui, |ui| {
                ui.set_min_size(ui.available_size());
                ui.centered_and_justified(|ui| ui.label(RichText::new(tabbar::PAGE_NAMES[self.cfg.page]).size(22.0).color(pal.dim)));
            });
        });

        if self.settings_open {
            let mut open = true;
            egui::Window::new("Cài đặt").open(&mut open).collapsible(false).resizable(false).show(ctx, |ui| {
                ui.label("Kiểu giao diện");
                ui.horizontal(|ui| {
                    for (id, name) in theme::THEMES {
                        if ui.selectable_label(self.cfg.theme == id, name).clicked() {
                            self.cfg.theme = id.into();
                            theme::apply(ctx, &theme::palette(id));
                        }
                    }
                });
                ui.add_space(6.0);
                ui.label("Cỡ giao diện");
                let r = ui.add(egui::Slider::new(&mut self.cfg.ui_scale, 0.8..=1.5).step_by(0.05));
                if tip(r.clone(), "Phóng to / thu nhỏ toàn bộ chữ và nút").drag_stopped() || r.lost_focus() { ctx.set_zoom_factor(self.cfg.ui_scale); }
            });
            if !open { self.settings_open = false; }
        }
        if self.cfg != self.saved { self.cfg.save(); self.saved = self.cfg.clone(); }
    }
}
