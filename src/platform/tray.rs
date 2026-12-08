//! Thuộc: khay hệ thống (Windows). Làm: biểu tượng ở khay + menu (Mở / Phát-Tạm dừng / Bài kế / Bài trước / Thoát), bấm trái = ẩn / hiện cửa sổ; gửi hành động qua kênh. Không làm: ẩn / hiện cửa sổ thật (runner.rs), phát nhạc (app.rs).
//! Nguồn: chỉnh từ MotlySCL desktop/src/platform/tray.rs (GPL-3.0, v1.7.1): rút gọn, biểu tượng vẽ bằng mã (hình tròn), menu tiếng Việt.
use super::media::MediaAction;
use crossbeam_channel::Sender;
use std::sync::Arc;

pub struct Tray { #[cfg(windows)] _tray: tray_icon::TrayIcon }

impl Tray {
    #[cfg(windows)]
    pub fn start(tx: Sender<MediaAction>, wake: Arc<dyn Fn() + Send + Sync>) -> Option<Self> {
        use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
        use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
        let mut rgba = Vec::with_capacity(32 * 32 * 4);
        for y in 0..32 {
            for x in 0..32 {
                let (dx, dy) = (x as f32 - 15.5, y as f32 - 15.5);
                if (dx * dx + dy * dy).sqrt() <= 14.0 { rgba.extend_from_slice(&[0x3a, 0x7b, 0xd5, 255]); } else { rgba.extend_from_slice(&[0, 0, 0, 0]); }
            }
        }
        let icon = Icon::from_rgba(rgba, 32, 32).ok()?;
        let (open, play, next, prev, quit) = (MenuItem::new("Mở just.k", true, None), MenuItem::new("Phát / Tạm dừng", true, None), MenuItem::new("Bài kế", true, None), MenuItem::new("Bài trước", true, None), MenuItem::new("Thoát", true, None));
        let (id_open, id_play, id_next, id_prev, id_quit) = (open.id().clone(), play.id().clone(), next.id().clone(), prev.id().clone(), quit.id().clone());
        let menu = Menu::new();
        let _ = menu.append(&open);
        let _ = menu.append(&PredefinedMenuItem::separator());
        let _ = menu.append(&play);
        let _ = menu.append(&next);
        let _ = menu.append(&prev);
        let _ = menu.append(&PredefinedMenuItem::separator());
        let _ = menu.append(&quit);
        let tray = TrayIconBuilder::new().with_menu(Box::new(menu)).with_tooltip("just.k").with_icon(icon).with_menu_on_left_click(false).build().ok()?;
        let (t1, w1) = (tx.clone(), wake.clone());
        TrayIconEvent::set_event_handler(Some(move |e: TrayIconEvent| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e { let _ = t1.send(MediaAction::ToggleWindow); w1(); }
        }));
        MenuEvent::set_event_handler(Some(move |e: MenuEvent| {
            let a = if e.id == id_open { MediaAction::Show } else if e.id == id_play { MediaAction::Toggle } else if e.id == id_next { MediaAction::Next } else if e.id == id_prev { MediaAction::Prev } else if e.id == id_quit { MediaAction::Quit } else { return };
            let _ = tx.send(a);
            wake();
        }));
        Some(Self { _tray: tray })
    }
    #[cfg(not(windows))]
    pub fn start(_tx: Sender<MediaAction>, _wake: Arc<dyn Fn() + Send + Sync>) -> Option<Self> { None }
}
