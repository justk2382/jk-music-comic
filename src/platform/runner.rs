//! Thuộc: khung chạy cửa sổ (thay eframe, QUY_TAC B8). Làm: winit + glutin (OpenGL) + egui_glow; vòng lặp chỉ Wait / WaitUntil, vẽ theo giờ hẹn của egui, ngừng vẽ khi thu nhỏ. Không làm: nội dung giao diện (app.rs, ui/).
//! Cách làm theo ví dụ chính thức pure_glow của egui (MIT/Apache) và ý tưởng "không Poll"; không chép mã MotlySCL.
use crate::app::{App, WinReq};
use egui_glow::EguiGlow;
use glow::HasContext as _;
use glutin::context::{ContextApi, ContextAttributesBuilder, PossiblyCurrentContext};
use glutin::config::GetGlConfig;
use glutin::display::GetGlDisplay;
use glutin::prelude::*;
use glutin::surface::{Surface, SurfaceAttributesBuilder, SwapInterval, WindowSurface};
use glutin::config::ConfigTemplateBuilder;
use std::num::NonZeroU32;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalPosition, PhysicalSize};
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::raw_window_handle::HasWindowHandle;
use winit::window::{CursorIcon, ResizeDirection, Window, WindowAttributes, WindowId};

enum UserEvent { Redraw(Duration), Media, Web }

struct Gl { hwnd: usize, window: Window, surface: Option<Surface<WindowSurface>>, ctx: PossiblyCurrentContext, gl: Arc<glow::Context> }

/// Tự giới hạn khung hình (cfg.fps_cap): bật thì tắt đồng bộ dọc (card đồ họa Intel chờ bằng vòng lặp, tốn CPU) và tự nghỉ giữa các khung.
static FPS_CAP: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn set_fps_cap(on: bool) { FPS_CAP.store(on, std::sync::atomic::Ordering::Relaxed); }
const FRAME: Duration = Duration::from_micros(16_667);

struct Runner {
    cap_on: bool,               // đang dùng chế độ giới hạn khung (đã đặt vào bề mặt vẽ)
    last_frame: Instant,        // lúc bắt đầu khung trước (để nghỉ cho đủ 16,7 ms)
    proxy: EventLoopProxy<UserEvent>,
    gl: Option<Gl>,
    egui_glow: Option<EguiGlow>,
    app: Option<App>,
    repaint_at: Option<Instant>,
    cur: PhysicalPosition<f64>, // vị trí chuột (để nhận viền kéo giãn)
    edge: bool,                 // đang hiện con trỏ kéo giãn
    hid_since: Option<Instant>, // từ lúc nào cửa sổ ẩn / thu nhỏ (để giải phóng bộ nhớ sau một lúc)
    released: bool,             // đã giải phóng bộ nhớ cho lần ẩn này
}

pub fn run() { run_with(EventLoop::<UserEvent>::with_user_event().build()); }

/// Android (A1): cùng khung chạy, vòng lặp tạo từ AndroidApp do NativeActivity đưa vào.
#[cfg(target_os = "android")]
pub static ANDROID_APP: std::sync::OnceLock<android_activity::AndroidApp> = std::sync::OnceLock::new(); // A2: để app.rs đọc vùng nội dung (chừa thanh trạng thái / điều hướng)

#[cfg(target_os = "android")]
pub fn run_android(app: android_activity::AndroidApp) {
    // v1.2.18: dịch vụ nền giữ tiến trình sống; mở lại app thì winit không tạo được vòng lặp lần hai (màn trắng). Thoát hẳn để Android mở tiến trình mới.
    static RAN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if RAN.swap(true, std::sync::atomic::Ordering::SeqCst) { std::process::exit(0); }
    let _ = ANDROID_APP.set(app.clone());
    super::wake::watch_close(&app); // v1.2.19
    use winit::platform::android::EventLoopBuilderExtAndroid;
    let mut b = EventLoop::<UserEvent>::with_user_event();
    b.with_android_app(app);
    run_with(b.build());
}

fn run_with(el: Result<EventLoop<UserEvent>, winit::error::EventLoopError>) {
    let el = match el {
        Ok(e) => e,
        Err(e) => { eprintln!("Không tạo được vòng lặp cửa sổ: {e}"); return; }
    };
    el.set_control_flow(ControlFlow::Wait);
    let proxy = el.create_proxy();
    { let wp = Mutex::new(proxy.clone()); super::webfetch::set_wake(Arc::new(move || { if let Ok(p) = wp.lock() { let _ = p.send_event(UserEvent::Web); } })); }
    let mut r = Runner { cap_on: false, last_frame: Instant::now(), proxy, gl: None, egui_glow: None, app: None, repaint_at: None, cur: PhysicalPosition::new(0.0, 0.0), edge: false, hid_since: None, released: false };
    let _ = el.run_app(&mut r);
}

fn nz(v: u32) -> NonZeroU32 { NonZeroU32::new(v.max(1)).unwrap_or(NonZeroU32::MIN) }

fn create_gl(el: &ActiveEventLoop) -> Result<Gl, String> {
    // Mica (Cài đặt, mặc định bật) chỉ khi Windows 11 đủ bản; lỗi thì thử lại không Mica (nền đặc) để app vẫn mở được.
    let want = crate::core::config::Config::load().mica && super::shell::mica_supported();
    if want { if let Ok(g) = create_gl_with(el, true) { return Ok(g); } }
    create_gl_with(el, false)
}

fn create_gl_with(el: &ActiveEventLoop, mica: bool) -> Result<Gl, String> {
    // Cỡ + vị trí mở lên: đã lưu (Cài đặt > Lưu kích thước & vị trí cửa sổ) hoặc mặc định như app cũ.
    let c = crate::core::config::Config::load();
    let g = if (1..=3).contains(&c.cur_slot) { crate::core::slots::load(c.cur_slot).filter(|s| s.win_saved) } else { None }; // mở lên theo ô Cấu hình đang chọn
    let c = g.unwrap_or(c);
    let (w, h, x, y) = if c.win_saved && c.win_w >= 900 && c.win_h >= 560 { (c.win_w as f64, c.win_h as f64, c.win_x, c.win_y) } else { (crate::core::defaults::WIN_W, crate::core::defaults::WIN_H, crate::core::defaults::WIN_X, crate::core::defaults::WIN_Y) };
    let (w, h) = match el.primary_monitor() { Some(m) => (w.min(m.size().width.saturating_sub(24) as f64), h.min(m.size().height as f64)), None => (w, h) }; // cỡ đã lưu không vượt màn hình
    let attrs = WindowAttributes::default()
        .with_title("just.k")
        .with_decorations(false)
        .with_transparent(mica)
        .with_inner_size(PhysicalSize::new(w, h))
        .with_position(PhysicalPosition::new(x, y))
        .with_min_inner_size(LogicalSize::new(900.0, 560.0));
    // Không depth / stencil; trong suốt CHỈ khi bật Mica (B8.4 + quyết định 2026-12-06).
    let tmpl = ConfigTemplateBuilder::new().with_depth_size(0).with_stencil_size(0).with_transparency(mica);
    let (window, config) = glutin_winit::DisplayBuilder::new()
        .with_window_attributes(Some(attrs.clone()))
        .build(el, tmpl, |mut it| it.next().expect("Không có cấu hình OpenGL"))
        .map_err(|e| e.to_string())?;
    let window = match window {
        Some(w) => w,
        None => glutin_winit::finalize_window(el, attrs, &config).map_err(|e| e.to_string())?,
    };
    let raw = window.window_handle().map_err(|e| e.to_string())?.as_raw();
    let display = config.display();
    let ca = ContextAttributesBuilder::new().build(Some(raw));
    let fb = ContextAttributesBuilder::new().with_context_api(ContextApi::Gles(None)).build(Some(raw));
    let not_current = unsafe { display.create_context(&config, &ca).or_else(|_| display.create_context(&config, &fb)) }
        .map_err(|e| e.to_string())?;
    let size = window.inner_size();
    let sa = SurfaceAttributesBuilder::<WindowSurface>::new().build(raw, nz(size.width), nz(size.height));
    let surface = unsafe { display.create_window_surface(&config, &sa) }.map_err(|e| e.to_string())?;
    let ctx = not_current.make_current(&surface).map_err(|e| e.to_string())?;
    let _ = surface.set_swap_interval(&ctx, SwapInterval::Wait(NonZeroU32::MIN));
    let gl = unsafe { glow::Context::from_loader_function_cstr(|s| display.get_proc_address(s)) };
    let hwnd = match raw { winit::raw_window_handle::RawWindowHandle::Win32(h) => h.hwnd.get() as usize, _ => 0 };
    super::shell::round_corners(hwnd);
    let mica_ok = mica && super::shell::enable_mica(hwnd);
    if mica_ok { super::shell::hide_sys_buttons(hwnd); }
    crate::ui::common::theme::set_mica(mica_ok);
    Ok(Gl { hwnd, window, surface: Some(surface), ctx, gl: Arc::new(gl) })
}

impl Runner {
    fn redraw(&mut self, _el: &ActiveEventLoop) {
        let (Some(g), Some(eg), Some(app)) = (self.gl.as_ref(), self.egui_glow.as_mut(), self.app.as_mut()) else { return };
        if g.window.is_minimized() == Some(true) || g.surface.is_none() { return; } // v0.8.49: Android tắt màn hình: bề mặt vẽ đã bị hủy, chờ resumed tạo lại
        let cap = FPS_CAP.load(std::sync::atomic::Ordering::Relaxed);
        if cap != self.cap_on {
            let si = if cap { SwapInterval::DontWait } else { SwapInterval::Wait(NonZeroU32::MIN) };
            if let Some(sf) = &g.surface { let _ = sf.set_swap_interval(&g.ctx, si); }
            self.cap_on = cap;
        }
        if cap { let gap = self.last_frame.elapsed(); if gap < FRAME { std::thread::sleep(FRAME - gap); } } // nghỉ (không chạy vòng lặp chờ) cho đủ 60 khung/giây
        self.last_frame = Instant::now();
        let t0 = Instant::now();
        eg.run(&g.window, |ctx| app.update(ctx));
        let t1 = Instant::now();
        unsafe {
            if crate::ui::common::theme::mica() { g.gl.clear_color(0.0, 0.0, 0.0, 0.0); } else { g.gl.clear_color(0.88, 0.89, 0.91, 1.0); }
            g.gl.clear(glow::COLOR_BUFFER_BIT);
        }
        eg.paint(&g.window);
        if let Some(sf) = &g.surface { let _ = sf.swap_buffers(&g.ctx); }
        crate::platform::perf::frame(t1 - t0, t1.elapsed());
        if !g.window.is_maximized() && g.window.is_minimized() != Some(true) { if let Ok(p) = g.window.outer_position() { let s = g.window.inner_size(); app.geom = Some((p.x, p.y, s.width, s.height)); } } // để ô Cấu hình lưu đúng vị trí + cỡ
    }

    /// Thực hiện yêu cầu ẩn / hiện cửa sổ và thoát của App.
    fn apply_win(&mut self, el: &ActiveEventLoop) {
        let (Some(g), Some(app)) = (self.gl.as_ref(), self.app.as_mut()) else { return };
        match app.win_req.take() {
            Some(WinReq::Hide) => { g.window.set_visible(false); app.hidden = true; }
            Some(WinReq::Show) => { g.window.set_visible(true); g.window.set_minimized(false); g.window.focus_window(); app.hidden = false; g.window.request_redraw(); }
            Some(WinReq::SaveGeom) => {
                if !g.window.is_maximized() && g.window.is_minimized() != Some(true) {
                    if let Ok(p) = g.window.outer_position() { let s = g.window.inner_size(); app.cfg.win_saved = true; app.cfg.win_x = p.x; app.cfg.win_y = p.y; app.cfg.win_w = s.width; app.cfg.win_h = s.height; }
                }
                g.window.request_redraw();
            }
            Some(WinReq::Fullscreen(on)) => { g.window.set_fullscreen(if on { Some(winit::window::Fullscreen::Borderless(None)) } else { None }); g.window.request_redraw(); } // v0.7.2: phím F trong Trình đọc
            Some(WinReq::ToggleMax) => { if !super::shell::toggle_max(g.hwnd) { g.window.set_maximized(!g.window.is_maximized()); } g.window.request_redraw(); }
            Some(WinReq::Size(w, h)) => {
                g.window.set_maximized(false);
                let (mut w, mut h) = (w.max(900), h.max(560));
                // Cỡ lớn hơn màn hình (ô lưu lúc phóng to / máy khác) => co lại vừa màn hình (chừa thanh tác vụ + khung), rồi dời cửa sổ vào trong màn hình để không kẹt ngoài mép.
                if let Some(m) = g.window.current_monitor() {
                    let (ms, mp) = (m.size(), m.position());
                    let (aw, ah) = (ms.width.saturating_sub(24).max(900), ms.height.saturating_sub(96).max(560));
                    w = w.min(aw); h = h.min(ah);
                    let _ = g.window.request_inner_size(PhysicalSize::new(w, h));
                    let (o, i) = (g.window.outer_size(), g.window.inner_size());
                    let (ow, oh) = (w as i32 + o.width.saturating_sub(i.width) as i32, h as i32 + o.height.saturating_sub(i.height) as i32);
                    let cur = g.window.outer_position().unwrap_or(mp);
                    let x = cur.x.min(mp.x + ms.width as i32 - ow).max(mp.x);
                    let y = cur.y.min(mp.y + ms.height as i32 - oh - 48).max(mp.y);
                    g.window.set_outer_position(PhysicalPosition::new(x, y));
                } else { let _ = g.window.request_inner_size(PhysicalSize::new(w, h)); }
                g.window.request_redraw();
            }
            Some(WinReq::Geom(x, y, w, h)) => {
                g.window.set_maximized(false);
                let (mut w, mut h) = (w.max(900), h.max(560));
                if let Some(m) = g.window.current_monitor() {
                    let (ms, mp) = (m.size(), m.position());
                    w = w.min(ms.width.max(900)); h = h.min(ms.height.max(560));
                    let _ = g.window.request_inner_size(PhysicalSize::new(w, h));
                    let (o, i) = (g.window.outer_size(), g.window.inner_size());
                    let (ow, oh) = (w as i32 + o.width.saturating_sub(i.width) as i32, h as i32 + o.height.saturating_sub(i.height) as i32);
                    let (nx, ny) = (x.min(mp.x + ms.width as i32 - ow).max(mp.x), y.min(mp.y + ms.height as i32 - oh).max(mp.y)); // kẹp trong màn hình hiện tại
                    g.window.set_outer_position(PhysicalPosition::new(nx, ny));
                } else { let _ = g.window.request_inner_size(PhysicalSize::new(w, h)); g.window.set_outer_position(PhysicalPosition::new(x, y)); }
                g.window.request_redraw();
            }
            Some(WinReq::ClearGeom) => { app.cfg.win_saved = false; g.window.request_redraw(); }
            None => {}
        }
        if app.quit { el.exit(); }
    }
}

impl ApplicationHandler<UserEvent> for Runner {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if let Some(g) = self.gl.as_mut() {
            // v0.8.49 (lỗi đen màn hình sau khi tắt / mở máy): Android hủy cửa sổ gốc khi tắt màn hình; tạo lại bề mặt vẽ từ cửa sổ mới, giữ nguyên ngữ cảnh GL, egui và App
            if g.surface.is_none() {
                if let Ok(h) = g.window.window_handle() {
                    let size = g.window.inner_size();
                    let cfg = g.ctx.config();
                    let sa = SurfaceAttributesBuilder::<WindowSurface>::new().build(h.as_raw(), nz(size.width), nz(size.height));
                    if let Ok(sf) = unsafe { cfg.display().create_window_surface(&cfg, &sa) } {
                        let _ = g.ctx.make_current(&sf);
                        let _ = sf.set_swap_interval(&g.ctx, SwapInterval::Wait(NonZeroU32::MIN));
                        g.surface = Some(sf);
                        self.cap_on = false;
                    }
                }
            }
            g.window.request_redraw();
            return;
        }
        el.set_control_flow(ControlFlow::Wait);
        let g = match create_gl(el) {
            Ok(g) => g,
            Err(e) => { eprintln!("Không tạo được cửa sổ OpenGL: {e}"); el.exit(); return; }
        };
        let eg = EguiGlow::new(el, g.gl.clone(), None, None, true);
        let proxy = Mutex::new(self.proxy.clone());
        eg.egui_ctx.set_request_repaint_callback(move |info| {
            if let Ok(p) = proxy.lock() { let _ = p.send_event(UserEvent::Redraw(info.delay)); }
        });
        let wake_p = Mutex::new(self.proxy.clone());
        let wake: Arc<dyn Fn() + Send + Sync> = Arc::new(move || { if let Ok(p) = wake_p.lock() { let _ = p.send_event(UserEvent::Media); } });
        self.app = Some(App::new(&eg.egui_ctx, g.hwnd, wake));
        g.window.request_redraw();
        self.egui_glow = Some(eg);
        self.gl = Some(g);
    }

    fn suspended(&mut self, _el: &ActiveEventLoop) {
        // Android: trước khi hệ thống thu hồi cửa sổ, bỏ bề mặt vẽ và nhả ngữ cảnh GL
        if let Some(g) = self.gl.as_mut() { let _ = g.ctx.make_not_current_in_place(); g.surface = None; }
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match &event {
            WindowEvent::CloseRequested => {
                let tray = self.app.as_mut().map_or(false, |a| if a.close_to_tray() { a.win_req = Some(WinReq::Hide); true } else { false });
                if tray { self.apply_win(el); } else { el.exit(); }
                return;
            }
            WindowEvent::RedrawRequested => { self.redraw(el); self.apply_win(el); return; }
            _ => {}
        }
        let locked = self.app.as_ref().map_or(false, |a| a.cfg.win_lock); // cửa sổ bị khóa: không kéo mép đổi cỡ
        let (Some(g), Some(eg)) = (self.gl.as_ref(), self.egui_glow.as_mut()) else { return };
        // Viền kéo giãn cửa sổ (cửa sổ không khung nên tự làm): rê vào mép 6 px hiện con trỏ, bấm trái để kéo.
        if let WindowEvent::CursorMoved { position, .. } = &event { self.cur = *position; }
        if matches!(event, WindowEvent::CursorMoved { .. } | WindowEvent::MouseInput { .. }) && !g.window.is_maximized() && !locked {
            let sz = g.window.inner_size();
            let (x, y, w, h, m) = (self.cur.x, self.cur.y, sz.width as f64, sz.height as f64, 6.0);
            let (l, r, t, b) = (x < m, x > w - m, y < m, y > h - m);
            let dir = match (l, r, t, b) {
                (true, _, true, _) => Some((ResizeDirection::NorthWest, CursorIcon::NwResize)),
                (_, true, true, _) => Some((ResizeDirection::NorthEast, CursorIcon::NeResize)),
                (true, _, _, true) => Some((ResizeDirection::SouthWest, CursorIcon::SwResize)),
                (_, true, _, true) => Some((ResizeDirection::SouthEast, CursorIcon::SeResize)),
                (true, ..) => Some((ResizeDirection::West, CursorIcon::WResize)),
                (_, true, ..) => Some((ResizeDirection::East, CursorIcon::EResize)),
                (_, _, true, _) => Some((ResizeDirection::North, CursorIcon::NResize)),
                (_, _, _, true) => Some((ResizeDirection::South, CursorIcon::SResize)),
                _ => None,
            };
            match dir {
                Some((d, c)) => {
                    g.window.set_cursor(c); self.edge = true;
                    if matches!(event, WindowEvent::MouseInput { state: ElementState::Pressed, button: MouseButton::Left, .. }) { let _ = g.window.drag_resize_window(d); return; }
                }
                None => { if self.edge { g.window.set_cursor(CursorIcon::Default); self.edge = false; } }
            }
        }
        if let WindowEvent::Resized(s) = &event {
            if s.width > 0 && s.height > 0 { if let Some(sf) = &g.surface { sf.resize(&g.ctx, nz(s.width), nz(s.height)); } }
            if crate::ui::common::theme::mica() { super::shell::hide_sys_buttons(g.hwnd); } // phóng to / khôi phục: gỡ lại nút hệ thống DWM vẽ đè
        }
        let resp = eg.on_window_event(&g.window, &event);
        if resp.repaint && g.window.is_minimized() != Some(true) { g.window.request_redraw(); }
    }

    fn user_event(&mut self, el: &ActiveEventLoop, ev: UserEvent) {
        if self.gl.is_none() { return; }
        if matches!(ev, UserEvent::Web) { if let Some(g) = self.gl.as_ref() { super::webfetch::pump(&g.window); } return; } // trình duyệt nhúng (webfetch.rs)
        let minimized = self.gl.as_ref().map_or(true, |g| g.window.is_minimized() == Some(true)) || self.app.as_ref().map_or(false, |a| a.hidden);
        // Thu nhỏ / ẩn khay: không vẽ (B8.3) nhưng vẫn nhận phím media, khay và sự kiện phát nhạc (hết bài thì chuyển bài kế).
        if minimized || matches!(ev, UserEvent::Media) {
            if let Some(a) = self.app.as_mut() { a.background(); }
            self.apply_win(el);
            if !minimized { if let Some(g) = self.gl.as_ref() { g.window.request_redraw(); } }
            return;
        }
        let UserEvent::Redraw(delay) = ev else { return };
        let Some(g) = self.gl.as_ref() else { return };
        if delay.is_zero() {
            g.window.request_redraw();
        } else {
            let t = Instant::now() + delay;
            self.repaint_at = Some(match self.repaint_at { Some(p) if p < t => p, _ => t });
        }
    }

    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        // Ẩn xuống khay / thu nhỏ quá 5 giây: xả ảnh bìa, bỏ dữ liệu trang đang xem và thu gọn bộ nhớ (B8.3). Mở lại thì tự nạp lại nhanh.
        let hidden = match (self.gl.as_ref(), self.app.as_ref()) { (Some(g), Some(a)) => a.hidden || g.window.is_minimized() == Some(true), _ => false };
        let mut wake: Option<Instant> = None;
        if hidden {
            let t0 = *self.hid_since.get_or_insert_with(Instant::now);
            if !self.released {
                let due = t0 + Duration::from_secs(5);
                if Instant::now() >= due { if let Some(a) = self.app.as_mut() { a.release_memory(); } super::shell::trim_memory(); self.released = true; } else { wake = Some(due); }
            }
        } else { self.hid_since = None; self.released = false; }
        let mut at = if hidden { None } else { self.repaint_at };
        if at.map_or(false, |t| t <= Instant::now()) {
            self.repaint_at = None;
            if let Some(g) = self.gl.as_ref() { g.window.request_redraw(); }
            at = None;
        }
        if let Some(w) = wake { at = Some(at.map_or(w, |t| t.min(w))); }
        el.set_control_flow(match at { Some(t) => ControlFlow::WaitUntil(t), None => ControlFlow::Wait }); // KHÔNG BAO GIỜ Poll
    }

    fn exiting(&mut self, _el: &ActiveEventLoop) {
        if let Some(mut eg) = self.egui_glow.take() { eg.destroy(); }
    }
}
