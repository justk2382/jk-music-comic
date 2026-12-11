//! Thuộc: ứng dụng. Làm: trạng thái chung, điều hướng trang, phím tắt, Cài đặt tối thiểu, nối quét/phát với giao diện. Không làm: nội dung trang (ui/<trang>/), cấu hình (core/).
use crate::audio::engine;
use crate::core::config::Config;
use crate::input::keymap;
use crate::library::{cache, scan::{self, ScanMsg}, thumbs::Thumbs};
use crate::player::{Player, Repeat};
use crate::platform::media::{MediaAction, MediaController};
use crate::ui::audio::{audio_center, quick_menu};
use crate::ui::common::{playbar, quick::Quick, tabbar, theme};
use crate::platform::tray::Tray;
use crate::ui::artist::artist_page::{ArtistPage, Out as ArtOut};
use crate::ui::comic::explore::ExplorePage;
use crate::ui::library::lib_page::LibPage;
use crate::ui::mini::mini_page;
use crate::ui::now::now_page::NowPage;
use crate::ui::settings::settings_win;
use crossbeam_channel::Receiver;
use egui::{self, Frame, Margin, RichText};
use std::{path::PathBuf, sync::Arc};

/// Yêu cầu ẩn / hiện cửa sổ (runner thực hiện).
pub enum WinReq { Hide, Show, SaveGeom, ClearGeom, ToggleMax, Size(u32, u32), Geom(i32, i32, u32, u32), Fullscreen(bool) }

pub struct App {
    pub cfg: Config,
    meter: crate::platform::perf::Meter, // khung đo CPU (Ctrl+Shift+P)
    saved: Config,
    settings_open: bool,
    audio_open: bool, // bảng Trung tâm âm thanh
    player: Player,
    scan_rx: Option<Receiver<ScanMsg>>,
    tech_rx: Option<Receiver<()>>, // luồng soi thông số cả thư viện (một lần, nhớ vào đĩa)
    tech_pg: Option<Arc<crate::library::techscan::Progress>>, // tiến độ soi (hiện ở thanh tab)
    lib: LibPage,
    artist: Option<ArtistPage>, // trang con Nghệ sĩ (phủ lên trang đang mở)
    now: NowPage,
    thumbs: Thumbs,
    follow: crate::ui::comic::follow::FollowPage, // trang Theo dõi
    page_rect: egui::Rect, // khung trang (trong thanh tab / thanh phát), cho Trình đọc
    reader: crate::ui::comic::reader::Reader, // Trình đọc COMIC (v0.7.2)
    csearch: crate::ui::comic::search::ComicSearch, // ô Tìm truyện (Ctrl+K khi ở trang COMIC)
    tab_fix: bool, // v0.8.5: vừa bấm Tab đổi nguồn truyện -> khung sau bỏ tiêu điểm egui vừa nhảy (tránh Space bấm nhầm nút)
    cm_in: bool, // v0.8.16: đang ở trang COMIC (3-4) khung trước; vào COMIC từ trang khác thì mặc định Góc Truyện
    last_src: crate::comic::src::Src, // nguồn truyện lần vẽ trước (đổi thì nạp lại Khám phá / Theo dõi)
    explore: ExplorePage, // trang Khám phá (COMIC)
    quick: Quick,
    esc: crate::input::esc::Stack, // thứ tự các bảng đang mở (Esc đóng bảng mở sau cùng)
    hist: Vec<usize>, // lịch sử trang đã xem (Backspace quay lại, như app cũ nav_back.js)
    hist_skip: bool,
    reader_page: usize, // v0.7.10: trang đang mở khi bấm đọc; khác trang này = đóng Trình đọc
    devs: Vec<String>, // tên thiết bị phát, nạp khi mở Cài đặt
    ctx: egui::Context,
    media: MediaController,
    media_rx: Receiver<MediaAction>,
    m_cur: Option<usize>, // bài đã báo cho ô media Windows
    m_play: bool,
    tray: Option<Tray>,
    #[cfg(target_os = "android")]
    upd: crate::platform::update::Upd, // tự cập nhật (v0.8.50)
    menus: crate::ui::common::top_menus::TopMenus, // menu thả xuống Cấu hình ở thanh tab
    tint_last: Option<egui::Color32>, // màu bìa gần nhất dùng để pha nền (giữ khi bài mới chưa nạp xong bìa)
    mini: bool, // đang ở chế độ Mini-Player
    normal: Option<egui::Vec2>, // cỡ cửa sổ trước khi vào Mini
    pub hidden: bool, // cửa sổ đang ẩn xuống khay
    pub win_req: Option<WinReq>,
    pre_mini: Option<(i32, i32, u32, u32)>, // cỡ + vị trí trước khi vào Mini-Player
    pub geom: Option<(i32, i32, u32, u32)>, // vị trí + cỡ cửa sổ thật (điểm ảnh) khi không phóng to / thu nhỏ; runner cập nhật mỗi khung
    pub quit: bool,
}

impl App {
    pub fn new(ctx: &egui::Context, hwnd: usize, wake: Arc<dyn Fn() + Send + Sync>) -> Self {
        let (mtx, media_rx) = crossbeam_channel::unbounded();
        let tray = Tray::start(mtx.clone(), wake.clone());
        let mut cfg = Config::load();
        if cfg.page < 1 || cfg.page > 4 { cfg.page = 1; } // Trang chủ (0) và trang 5 đã bỏ
        let cur_slot = cfg.cur_slot;
        crate::platform::runner::set_fps_cap(cfg.fps_cap);
        theme::load_fonts(ctx);
        theme::apply(ctx, &theme::palette(&cfg.theme));
        ctx.set_zoom_factor(cfg.ui_scale);
        let thumbs = Thumbs::new(ctx, cfg.thumb_cap);
        crate::library::musiccat::load_saved(); // v1.1.17: danh mục nhạc đã lưu có sẵn trước khi vẽ danh sách
        let (tx, rx) = engine::spawn(ctx.clone());
        let mut app = Self {
            player: Player::new(tx, rx, cfg.volume, cfg.shuffle, Repeat::from_u8(cfg.repeat)),
            tab_fix: false, cm_in: false, last_src: crate::comic::src::cur(), meter: Default::default(), saved: cfg.clone(), cfg, settings_open: false, audio_open: false, scan_rx: None, tech_rx: None, tech_pg: None, lib: LibPage::new(), artist: None, now: NowPage::new(ctx), thumbs, explore: ExplorePage::new(ctx), follow: crate::ui::comic::follow::FollowPage::new(ctx), page_rect: egui::Rect::NOTHING, reader: crate::ui::comic::reader::Reader::new(ctx), csearch: crate::ui::comic::search::ComicSearch::new(ctx), quick: Quick::new(), esc: Default::default(), hist: vec![], hist_skip: false, reader_page: 0, devs: vec![], ctx: ctx.clone(), media: MediaController::start(hwnd, mtx, wake), media_rx, m_cur: None, m_play: false, #[cfg(target_os = "android")] upd: crate::platform::update::Upd::new(), tray, menus: crate::ui::common::top_menus::TopMenus::new(cur_slot), tint_last: None, mini: false, normal: None, hidden: false, win_req: None, geom: None, pre_mini: None, quit: false,
        };
        app.lib.cover_px = app.cfg.cover_px.clamp(110, 260);
        app.lib.show_year = app.cfg.show_year;
        let dv = app.cfg.device.clone();
        app.player.set_device(&dv);
        app.player.set_eq(app.cfg.eq_on, app.cfg.eq_gains, app.cfg.eq_pre);
        app.player.set_crossfeed(app.cfg.crossfeed);
        app.player.set_replaygain(crate::ui::audio::actions::rg_cfg(&app.cfg));
        { let m = app.cfg.audio_mode; crate::ui::audio::actions::set_mode(&mut app.cfg, &mut app.player, m); } // áp chế độ đầu ra đã lưu (Bit-Perfect khóa DSP)
        app.player.gapless = app.cfg.gapless;
        app.player.crossfade = app.cfg.crossfade as f32;
        let dir = crate::library::gdrive::lib_dir(&app.cfg.drive_folder, &app.cfg.drive_key, &app.cfg.music_dir);
        if !dir.is_empty() {
            match cache::load(&dir).filter(|v| !v.is_empty() && !v.iter().any(|t| t.dur > 43200.0 || t.info.contains(" 0.0 kHz") || t.info.starts_with("0.0 kHz"))) { Some(v) => { if cfg!(target_os = "android") { std::thread::spawn(|| { crate::library::musiccat::refresh(); crate::library::artist_store::bump_photo_ver(); }); } if !cfg!(target_os = "android") { crate::library::offline::sync_tracks(&v); } app.player.set_tracks(v); app.restore_last(); app.start_tech(); if cfg!(target_os = "android") && app.lib_dir().starts_with("gd") { app.start_scan(); } } None => app.start_scan() } // v1.2.10: điện thoại mở app là quét lại Drive (bài bỏ vào thùng rác biến mất, không tải lại bài đã xóa)
        }
        app
    }

    /// Chọn sẵn bài nghe gần nhất (chưa phát).
    fn restore_last(&mut self) {
        if self.cfg.last_track.is_empty() || self.player.cur.is_some() { return; }
        if let Some(i) = self.player.tracks.iter().position(|t| t.path.to_string_lossy() == self.cfg.last_track.as_str()) { let t = self.cfg.last_pos; self.player.select_at(i, t); }
    }

    pub fn close_to_tray(&self) -> bool { self.cfg.tray_close && self.tray.is_some() }

    /// Vào / ra Mini-Player: đổi cỡ cửa sổ nhỏ lại, luôn nằm trên cùng; ra thì trả cỡ cũ.
    fn set_mini(&mut self, ctx: &egui::Context, on: bool) {
        use egui::{vec2, ViewportCommand, WindowLevel};
        if on == self.mini { return; }
        self.mini = on;
        if on {
            self.pre_mini = self.geom;
            self.normal = ctx.input(|i| i.viewport().inner_rect).map(|r| r.size());
            ctx.send_viewport_cmd(ViewportCommand::Maximized(false));
            ctx.send_viewport_cmd(ViewportCommand::MinInnerSize(vec2(300.0, 100.0)));
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(vec2(440.0, 112.0)));
            ctx.send_viewport_cmd(ViewportCommand::WindowLevel(WindowLevel::AlwaysOnTop));
        } else {
            ctx.send_viewport_cmd(ViewportCommand::WindowLevel(WindowLevel::Normal));
            ctx.send_viewport_cmd(ViewportCommand::MinInnerSize(vec2(900.0, 560.0)));
            let slot = if (1..=3).contains(&self.cfg.cur_slot) { crate::core::slots::load(self.cfg.cur_slot).filter(|s| s.win_saved).map(|s| (s.win_x, s.win_y, s.win_w, s.win_h)) } else { None };
            if let Some((x, y, w, h)) = slot.or(self.pre_mini) { self.win_req = Some(WinReq::Geom(x, y, w, h)); } // ra Mini: về đúng cỡ + vị trí của ô Cấu hình
            else { ctx.send_viewport_cmd(ViewportCommand::InnerSize(self.normal.unwrap_or(vec2(1200.0, 760.0)))); }
        }
    }

    /// Cửa sổ ẩn / thu nhỏ đã lâu: xả bộ nhớ đệm ảnh bìa và dữ liệu trang Đang phát (nạp lại khi mở lại).
    pub fn release_memory(&mut self) { self.lib.release(); self.explore.release(); if let Some(a) = self.artist.as_mut() { a.release(); } let cur = self.player.cur_track().map(|t| t.path.clone()); self.thumbs.clear_keep(cur.as_deref()); } // giữ bìa bài đang phát + trang Đang phát để mở lại không chớp

    /// Dùng một ô cấu hình: thay cài đặt hiện tại (giữ dữ liệu cá nhân, xem core/slots.rs) rồi áp dụng ngay lên giao diện và bộ phát. Kiểu nền kính (Mica) chỉ áp dụng khi mở lại app.
    fn load_slot(&mut self, ctx: &egui::Context, src: Config) {
        let size = if src.win_saved && !self.mini && !self.cfg.win_lock { Some((src.win_x, src.win_y, src.win_w.max(900), src.win_h.max(560))) } else { None };
        crate::core::slots::apply(&mut self.cfg, src);
        if let Some((x, y, w, h)) = size { self.win_req = Some(WinReq::Geom(x, y, w, h)); } // runner đặt cỡ + vị trí bằng điểm ảnh thật, kẹp trong màn hình
        theme::apply(ctx, &theme::palette(&self.cfg.theme));
        ctx.set_zoom_factor(self.cfg.ui_scale);
        let dv = self.cfg.device.clone();
        self.player.set_device(&dv);
        self.player.set_eq(self.cfg.eq_on, self.cfg.eq_gains, self.cfg.eq_pre);
        self.player.set_crossfeed(self.cfg.crossfeed);
        self.player.set_replaygain(crate::ui::audio::actions::rg_cfg(&self.cfg));
        self.player.gapless = self.cfg.gapless;
        self.player.crossfade = self.cfg.crossfade as f32;
        self.lib.cover_px = self.cfg.cover_px.clamp(110, 260);
        self.lib.show_year = self.cfg.show_year;
    }

    /// Ctrl+K / bấm ô Tìm nhanh: trang COMIC (3-5) tìm truyện, các trang còn lại tìm nhạc.
    fn toggle_search(&mut self) {
        if self.cfg.page >= 3 { self.quick.open = false; self.csearch.toggle(); } else { self.csearch.open = false; self.quick.toggle(); }
    }

    /// PageDown (d = 1) / PageUp (d = -1): chuyển sang ô Cấu hình kế tiếp / phía trước trong các ô đang BẬT và đã lưu (vòng tròn).
    fn cycle_slot(&mut self, ctx: &egui::Context, d: i32) {
        let ok: Vec<u8> = (1..=3u8).filter(|n| self.cfg.slot_on[*n as usize - 1] && crate::core::slots::exists(*n)).collect();
        if ok.is_empty() { return; }
        let cur = self.menus.cur;
        let n = match ok.iter().position(|x| *x == cur) {
            Some(i) => ok[(i as i32 + d).rem_euclid(ok.len() as i32) as usize],
            None => if d > 0 { ok[0] } else { ok[ok.len() - 1] },
        };
        if let Some(c) = crate::core::slots::load(n) { self.menus.cur = n; self.load_slot(ctx, c); }
    }

    /// Soi thông số (Cutoff / DR / RG) các bài chưa nhớ, một lần, ở nền.
    fn start_tech(&mut self) {
        let v: Vec<PathBuf> = self.player.tracks.iter().filter(|t| !crate::library::gdrive::is_gd(&t.path)).map(|t| t.path.clone()).collect(); // bài Drive không soi phổ (phải tải cả file)
        if let Some(o) = &self.tech_pg { o.stop.store(true, std::sync::atomic::Ordering::Relaxed); } // dừng luồng cũ
        let (rx, pg) = crate::library::techscan::spawn(v, self.ctx.clone());
        self.tech_rx = Some(rx); self.tech_pg = Some(pg);
    }

    /// Nguồn thư viện: `gd:<mã thư mục>` (Google Drive) hoặc thư mục nhạc trên máy.
    fn lib_dir(&self) -> String { crate::library::gdrive::lib_dir(&self.cfg.drive_folder, &self.cfg.drive_key, &self.cfg.music_dir) }

    fn start_scan(&mut self) {
        // v0.4.15: quét lại TĂNG DẦN: giữ danh sách + bìa đang có, chỉ đọc file mới / đã đổi; không đổi gì thì không dựng lại gì (hết ngốn CPU khi bấm Làm mới).
        self.scan_rx = Some(scan::spawn(PathBuf::from(self.lib_dir()), self.ctx.clone(), self.player.tracks.clone()));
    }
}

impl App {
    /// Việc không cần vẽ: nhận sự kiện phát nhạc, phím media, báo tên bài cho ô media. Gọi cả khi cửa sổ thu nhỏ.
    pub fn background(&mut self) {
        self.player.poll();
        #[cfg(target_os = "android")]
        crate::platform::notify::set_now(self.player.cur_track().map(|t| crate::platform::notify::NowInfo { path: t.path.to_string_lossy().into_owned(), title: t.title.clone(), artist: t.artist.clone(), playing: self.player.playing, pos_ms: (self.player.pos * 1000.0) as i64, dur_ms: (self.player.dur() * 1000.0) as i64 })); // v1.2.10: tắt màn hình vẫn cập nhật bài mới
        while let Ok(a) = self.media_rx.try_recv() {
            match a {
                MediaAction::Toggle => self.player.toggle(),
                MediaAction::Play => if !self.player.playing { self.player.toggle() },
                MediaAction::Pause => if self.player.playing { self.player.toggle() },
                MediaAction::Next => self.player.next(),
                MediaAction::Prev => self.player.prev(),
                MediaAction::SeekTo(s) => self.player.seek(s as f32),
                MediaAction::Show => self.win_req = Some(WinReq::Show),
                MediaAction::ToggleWindow => self.win_req = Some(if self.hidden { WinReq::Show } else { WinReq::Hide }),
                MediaAction::Quit => self.quit = true,
            }
        }
        if self.player.cur != self.m_cur {
            self.m_cur = self.player.cur;
            if let Some(t) = self.player.cur_track() { self.media.set_metadata(&t.title, &t.artist, t.dur as f64); }
            self.m_play = !self.player.playing; // ép gửi trạng thái bên dưới
            if let Some(t) = self.player.cur_track() { self.cfg.last_track = t.path.to_string_lossy().into_owned(); }
            self.cfg.last_pos = 0.0; // bài mới: vị trí nhớ về 0 (restore_last đã đọc xong giá trị cũ)
        }
        // Nhớ vị trí giây: đang phát thì lưu tròn 10 giây (ít ghi đĩa), tạm dừng / chọn sẵn thì lưu đúng giây.
        if self.player.cur.is_some() {
            let p = self.player.resume_pos();
            self.cfg.last_pos = if self.player.playing { (p / 10.0).floor() * 10.0 } else { p };
        }
        if self.player.playing != self.m_play { self.m_play = self.player.playing; self.media.set_playback(self.player.playing, self.player.pos as f64); }
        if self.cfg != self.saved { self.cfg.save(); self.saved = self.cfg.clone(); }
    }

    pub fn update(&mut self, ctx: &egui::Context) {
        #[cfg(target_os = "android")]
        crate::platform::wake::set(self.player.playing || crate::library::offline::active()); // v1.2.2: tắt màn hình vẫn phát / vẫn lưu nhạc
        #[cfg(target_os = "android")]
        crate::platform::notify::set_now(self.player.cur_track().map(|t| crate::platform::notify::NowInfo { path: t.path.to_string_lossy().into_owned(), title: t.title.clone(), artist: t.artist.clone(), playing: self.player.playing, pos_ms: (self.player.pos * 1000.0) as i64, dur_ms: (self.player.dur() * 1000.0) as i64 })); // v1.2.8: bảng nhạc màn hình khóa
        // Android (A2): chừa chỗ cho thanh trạng thái (trên) và thanh điều hướng (dưới); không đọc được thì dùng số cố định (dp).
        let mut and_t = 0.0_f32; // v0.8.49: Android: chiều cao thanh trạng thái, thanh tìm "ăn" luôn vùng này (nền liền một khối, không còn dải riêng)
        #[cfg(target_os = "android")]
        {
            let ppp = ctx.pixels_per_point().max(0.5);
            let (mut t, mut b) = (0.0_f32, 0.0_f32);
            if let Some(a) = crate::platform::runner::ANDROID_APP.get() {
                let r = a.content_rect();
                t = (r.top.max(0) as f32 / ppp).min(40.0); // v0.8.47: ảnh người dùng: dải trên thừa ~90 pt; thanh trạng thái chỉ ~40 pt
                if r.bottom > 0 { b = ((ctx.screen_rect().height() * ppp - r.bottom as f32).max(0.0) / ppp).min(160.0); }
            }
            if t < 1.0 { t = 34.0; }
            if b < 1.0 { b = 50.0; }
            and_t = t;
            self.upd.poll(ctx);
            if let Some((v, url)) = self.upd.new.clone() { if !self.upd.hide {
                egui::Area::new(egui::Id::new("upd_bar")).anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -(b + 120.0))).order(egui::Order::Foreground).show(ctx, |ui| {
                    egui::Frame::popup(ui.style()).show(ui, |ui| { ui.horizontal(|ui| {
                        ui.label(format!("Có bản mới v{v}"));
                        if crate::ui::common::tooltip::tip(ui.button("Cập nhật"), "Mở trang tải bản mới, rồi bấm Cài đặt").clicked() { let _ = crate::platform::update::open_url(&url); self.upd.hide = true; }
                        if crate::ui::common::tooltip::tip(ui.button("Để sau"), "Ẩn thông báo đến lần mở app sau").clicked() { self.upd.hide = true; }
                    }); });
                });
            } }
            egui::TopBottomPanel::bottom("and_ins_b").exact_height(b).frame(egui::Frame::none()).show(ctx, |_| {});
        }
        if self.tab_fix { self.tab_fix = false; ctx.memory_mut(|m| if let Some(id) = m.focused() { m.surrender_focus(id); }); }
        { let on = self.cfg.page >= 3; if on && !self.cm_in { crate::comic::src::set(crate::comic::src::Src::Goc); } self.cm_in = on; } // bấm vào Khám phá / Theo dõi (hoặc mở app ở đó) luôn vào Góc Truyện; Tab / nút G H đổi nguồn sau đó vẫn giữ trong lúc ở COMIC
        { let s = crate::comic::src::cur(); if s != self.last_src { self.last_src = s; self.explore.reset(); self.follow.reset(); self.csearch.open = false; } }
        ctx.input_mut(|i| { if !i.modifiers.any() { i.smooth_scroll_delta *= 2.5; } }); // lăn chuột nhanh hơn (mặc định egui chậm: 1 nấc ~ 40 px); chỉ khi không giữ Ctrl / Shift / Alt
        let mut pal = theme::palette(&self.cfg.theme);
        self.background();
        self.thumbs.poll(ctx);
        if let Some(np) = self.player.preloaded_path().map(|p| p.to_path_buf()) { let _ = self.thumbs.get(&np); } // Gapless / Crossfade: nạp sẵn ảnh bìa bài kế để đổi bài là hiện ngay
        // Nền ngả theo màu bìa bài đang phát (như app cũ), đổi màu mượt 0,7 giây; tắt được ở Cài đặt.
        let mut wash: Option<egui::Color32> = None;
        if self.cfg.cover_tint {
            let path = self.player.cur_track().map(|t| t.path.clone());
            if let Some(pth) = path { let _ = self.thumbs.get(&pth); if let Some(a) = self.thumbs.accent(&pth) { self.tint_last = Some(a); } }
            if let Some(a) = self.tint_last {
                let k = |n: &str, v: u8| ctx.animate_value_with_time(egui::Id::new(("tint", n.to_string())), v as f32, 0.7).round().clamp(0.0, 255.0) as u8;
                let ac = egui::Color32::from_rgb(k("r", a.r()), k("g", a.g()), k("b", a.b()));
                pal = theme::tinted(&pal, ac);
                wash = Some(ac);
            }
        }
        crate::audio::analyze::set_bg_factor(if self.player.playing { 10 } else { 2 }); // đang phát: soi nền chậm hơn nữa
        if let Some(rx) = &self.tech_rx { if rx.try_iter().count() > 0 { self.now.reload_techs(); } }
        if crate::library::musiccat::take_force() { crate::library::musiccat::kick(self.player.tracks.clone()); } // bấm "Gửi danh mục ngay" ở Cài đặt
        if self.scan_rx.is_some() {
            let msgs: Vec<ScanMsg> = self.scan_rx.as_ref().map(|rx| rx.try_iter().collect()).unwrap_or_default();
            let mut done = false;
            for m in msgs {
                match m {
                    ScanMsg::Batch(v) => self.player.add_tracks(v),
                    ScanMsg::Done => done = true,
                    ScanMsg::Full(v, changed) => { // quét lại tăng dần: chỉ khi có thay đổi mới thay danh sách + soi thông số bài mới
                        if changed { self.player.replace_tracks(v); self.restore_last(); self.start_tech(); cache::save_async(self.lib_dir(), self.player.tracks.clone()); }
                        self.scan_rx = None;
                        crate::library::musiccat::kick(self.player.tracks.clone()); // v1.1.15: PC gửi danh mục lên Worker cho điện thoại
                    }
                }
            }
            if done {
                self.player.finish_scan(); self.scan_rx = None; self.restore_last(); self.start_tech();
                crate::library::musiccat::kick(self.player.tracks.clone());
                cache::save_async(self.lib_dir(), self.player.tracks.clone());
            }
        }
        { use crate::input::esc::Ov; // thứ tự mở các bảng, phải chạy trước mọi xử lý Esc
            let o = [(Ov::Settings, self.settings_open), (Ov::Audio, self.audio_open), (Ov::Quick, self.quick.open), (Ov::CSearch, self.csearch.open), (Ov::Menu, self.menus.cur_open()),
                (Ov::Artist, self.artist.is_some()), (Ov::Detail, self.explore.detail_open() || self.follow.detail_open()), (Ov::Reader, self.reader.is_open()), (Ov::Edit, self.now.fr.edit), (Ov::Bulk, self.lib.bulk_open()), (Ov::Cover, self.lib.cover_open()), (Ov::Lyric, self.lib.lyric_open())];
            self.esc.sync(ctx, &o); }
        if ctx.input(|s| s.modifiers.command && s.key_pressed(keymap::QUICK_KEY)) { self.toggle_search(); }
        if ctx.input(|s| s.modifiers.command && s.modifiers.shift && s.key_pressed(keymap::PERF_KEY)) { self.meter.toggle(); }
        // Phím tắt (khai báo ở input/keymap.rs). Không bắt phím khi đang gõ chữ.
        if !ctx.wants_keyboard_input() {
            // Shift + ` : bật / tắt Tùy chỉnh giao diện (chỉ trang Đang phát); ` một mình: Cài đặt.
            let (bt, sh) = ctx.input(|s| (s.key_pressed(keymap::EDIT_UI_KEY), s.modifiers.shift));
            if bt && sh && !self.mini { self.now.fr.toggle(); } // Tùy chỉnh giao diện: mọi trang có Thanh phát (Đang phát, Thư viện, Nghệ sĩ...)
            if !self.mini { for (i, k) in keymap::PAGE_KEYS.iter().enumerate() { // v0.7.10: phím 1-4 đổi trang cả khi đang ở Trình đọc (đổi trang thì Trình đọc tự đóng)
                if ctx.input(|s| s.key_pressed(*k)) { self.cfg.page = i + 1; }
            } }
            // v0.8.48 Android: vuốt ngang để đổi trang 1-4 (thay cho chấm trang đã bỏ); không vuốt ở vùng thanh phát / thanh trên, khi mở bảng, Trình đọc hoặc trang Nghệ sĩ
            #[cfg(target_os = "android")]
            if !self.mini && !self.reader.is_open() && !self.settings_open && !self.audio_open && self.artist.is_none() && !self.csearch.open {
                let sr = ctx.screen_rect();
                // v0.8.53: egui xóa press_origin ngay lúc nhả tay (vuốt cũ không bao giờ chạy) => tự nhớ điểm chạm đầu và điểm cuối
                let (ido, ide) = (egui::Id::new("and_sw_o"), egui::Id::new("and_sw_e"));
                let (pr, dn, rl, lp) = ctx.input(|s| (s.pointer.any_pressed(), s.pointer.any_down(), s.pointer.any_released(), s.pointer.latest_pos()));
                if pr { if let Some(p) = lp { ctx.data_mut(|d| { d.insert_temp(ido, p); d.insert_temp(ide, p); }); } }
                else if dn { if let Some(p) = lp { ctx.data_mut(|d| d.insert_temp(ide, p)); } }
                let sw: Option<(egui::Pos2, egui::Pos2)> = if rl { ctx.data_mut(|d| { let o: Option<egui::Pos2> = d.get_temp(ido); let e: Option<egui::Pos2> = d.get_temp(ide); d.remove_temp::<egui::Pos2>(ido); d.remove_temp::<egui::Pos2>(ide); o.zip(e) }) } else { None };
                if let Some((o, e)) = sw {
                    let (dx, dy) = (e.x - o.x, e.y - o.y);
                    if !(self.cfg.page == 1 && crate::ui::now::phone_now::in_cover(o)) && o.y > sr.top() + 110.0 && o.y < sr.bottom() - 190.0 && dx.abs() > 90.0 && dy.abs() < dx.abs() * 0.5 {
                        if dx < 0.0 && self.cfg.page < 4 { self.cfg.page += 1; } else if dx > 0.0 && self.cfg.page > 1 { self.cfg.page -= 1; }
                    }
                }
            }
            // v0.8.5: Tab ở trang Khám phá / Theo dõi = đổi qua lại Góc Truyện <-> HentaiVnx (không khi đang mở Trình đọc / Cài đặt / Âm thanh / Mini)
            if self.cfg.page >= 3 && !self.mini && !self.reader.is_open() && !self.settings_open && !self.audio_open && ctx.input(|s| s.key_pressed(keymap::SRC_KEY) && !s.modifiers.any()) {
                use crate::comic::src::{cur, set, Src};
                set(if cur() == Src::Goc { Src::Hvn } else { Src::Goc });
                self.tab_fix = true;
            }
            if !self.cfg.win_lock && ctx.input(|s| s.key_pressed(keymap::MINI_KEY)) { let m = !self.mini; self.set_mini(ctx, m); }
            if bt && !sh { self.settings_open = !self.settings_open; }
            if !ctx.wants_keyboard_input() {
                let d = ctx.input(|s| if s.key_pressed(keymap::SLOT_NEXT_KEY) { 1 } else if s.key_pressed(keymap::SLOT_PREV_KEY) { -1 } else { 0 });
                if d != 0 { self.cycle_slot(ctx, d); }
            }
            if ctx.input(|s| s.key_pressed(keymap::PLAY_PAUSE_KEY)) { self.player.toggle(); }
            if !self.now.fr.edit && !self.reader.is_open() { // ← → trong Trình đọc là chuyển chương
                if ctx.input(|s| s.key_pressed(keymap::SEEK_BACK_KEY)) { self.player.seek_by(-keymap::SEEK_STEP); }
                if ctx.input(|s| s.key_pressed(keymap::SEEK_FWD_KEY)) { self.player.seek_by(keymap::SEEK_STEP); }
            }
        }
        // Dọn tiêu điểm "ma" (như app cũ blur nút sau khi bấm): ô tìm đã đóng mà vẫn giữ phím, hoặc nút / thẻ vừa bấm giữ tiêu điểm => phím 1-6, Space, Backspace bị chặn.
        if !self.quick.open { ctx.memory_mut(|m| m.surrender_focus(egui::Id::new("quick_te"))); }
        if !self.csearch.open { ctx.memory_mut(|m| m.surrender_focus(egui::Id::new("cm_search_te"))); }
        if self.explore.detail_open() || self.follow.detail_open() || self.reader.is_open() { if let Some(f) = ctx.memory(|m| m.focused()) { let keep: Option<egui::Id> = ctx.data(|d| d.get_temp(egui::Id::new("cm_compose_focus"))); if keep != Some(f) { ctx.memory_mut(|m| m.surrender_focus(f)); } } } // v0.7.10: bỏ tiêu điểm "ma" của nút / thẻ, NHƯNG giữ ô gõ bình luận (trước đó mất tiêu điểm mỗi khung hình nên gõ không ăn chữ)
        // Backspace (app cũ nav_back.js / cm_app.js): đang mở cửa sổ truyện = đóng nó (lên một cấp); không thì về trang đã xem trước đó (mọi trang, kể cả COMIC). Không bắt khi đang gõ / có hộp thoại.
        let bs = !ctx.wants_keyboard_input() && !self.mini && !self.settings_open && !self.audio_open && !self.quick.open && !self.csearch.open && !self.now.fr.edit && !self.menus.cur_open() && !self.reader.is_open()
            && ctx.input(|s| (s.key_pressed(egui::Key::Backspace) && !s.modifiers.any()) || s.key_pressed(crate::input::keymap::BACK_KEY)); // v1.1.10: nút Back Android
        if bs && self.artist.is_none() {
            if self.explore.detail_open() { self.explore.close_detail(); }
            else if self.follow.detail_open() { self.follow.close_detail(); }
            else if self.hist.len() >= 2 { self.hist.pop(); if let Some(&p) = self.hist.last() { self.cfg.page = p; self.hist_skip = true; } }
        }
        if !self.mini && !self.hist_skip && self.hist.last() != Some(&self.cfg.page) { self.hist.push(self.cfg.page); if self.hist.len() > 60 { self.hist.remove(0); } }
        self.hist_skip = false;
        if crate::input::esc::hit(ctx, crate::input::esc::Ov::Settings) { self.settings_open = false; }
        else if self.artist.as_ref().map_or(false, |a| !a.modal()) && !self.now.fr.edit && !ctx.wants_keyboard_input()
            && (crate::input::esc::hit(ctx, crate::input::esc::Ov::Artist) || ctx.input(|s| s.key_pressed(egui::Key::Backspace))) { self.artist = None; }

        if self.mini {
            let (mut expand, mut close) = (false, false);
            egui::CentralPanel::default().frame(Frame::new().fill(pal.panel).inner_margin(Margin::same(8)))
                .show(ctx, |ui| { let r = mini_page::show(ui, &pal, &mut self.player, &mut self.thumbs); expand = r.0; close = r.1; });
            if expand { self.set_mini(ctx, false); }
            if close { if self.close_to_tray() { self.win_req = Some(WinReq::Hide); } else { self.quit = true; } }
            if self.cfg != self.saved { self.cfg.save(); self.saved = self.cfg.clone(); }
            return;
        }
        if self.artist.as_ref().map_or(false, |a| a.prev != self.cfg.page) { self.artist = None; }
        let now_pg = self.cfg.page == 1 && self.artist.is_none();
        let mut mini_req = false;
        let mut audio_req = false;
        let mut mixer: Option<egui::Response> = None;
        let mut meta_go: Option<(u8, String)> = None;
        theme::set_dens(self.cfg.dens_tab, self.cfg.dens_page, self.cfg.dens_bar); theme::set_veil(self.cfg.glass_veil); theme::set_times(self.cfg.show_times);
        if self.cfg.page != 4 { self.follow.leave(); } if self.cfg.page != 3 { self.explore.leave(); } self.now.fr.now_pg = now_pg; self.now.fr.art_pg = self.artist.is_some(); self.now.fr.lib_pg = self.cfg.page == 2 && self.artist.is_none();
        self.now.fr.begin(); // gom khối kéo thả (thanh tìm kiếm, Thanh phát, trang Đang phát) trong khung này
        egui::TopBottomPanel::top("tab").exact_height(if cfg!(target_os = "android") { 46.0 } else { 42.0 } + and_t).show_separator_line(false)
            .frame(Frame::new().fill(theme::tab_fill(&pal)).inner_margin(Margin { left: 8, right: 8, top: and_t as i8, bottom: 0 }))
            .show(ctx, |ui| {
                theme::set_zone(100, self.cfg.now_ui.layout.get("f.fstab"));
                let a = tabbar::show(ui, ctx, &pal, &mut self.cfg.page, &mut self.quit, &mut self.now.fr, &self.cfg.now_ui, self.tech_pg.as_ref().and_then(|p| p.get()), self.cfg.win_lock);
                theme::set_fs(100);
                if a.quick { self.toggle_search(); }
                if a.toggle_max { self.win_req = Some(WinReq::ToggleMax); }
            });

        theme::set_page(self.cfg.fs_bar, theme::weight_of(self.cfg.now_ui.layout.get("f.fsbar")));
        let bw = (self.cfg.now_ui.layout.get("f.barw").map_or(0.0, |v| v[0]) / 2.0).clamp(0.0, 120.0) as i8; // thu hẹp bề ngang Thanh phát (Chỉnh khung)
        if !(cfg!(target_os = "android") && now_pg) { // v1.2.12: điện thoại ẩn thanh phát ở trang Đang phát (nút điều khiển nằm trong trang)
        egui::TopBottomPanel::bottom("play").exact_height(((if cfg!(target_os = "android") { 84.0 } else { 91.0 }) + self.cfg.now_ui.layout.get("f.bar").map_or(0.0, |v| v[1])).clamp(70.0, 180.0)).show_separator_line(false)
            .frame(Frame::new().fill(theme::bg_fill(&pal)).inner_margin(Margin { left: 7 + bw, right: 7 + bw, top: if cfg!(target_os = "android") { 3 } else { 0 }, bottom: 7 }))
            .show(ctx, |ui| { crate::ui::common::svg::set_sw(125); if playbar::show(ui, &pal, &mut self.player, &mut self.thumbs, &mut audio_req, &mut mixer, self.cfg.seek_color, &mut meta_go, &mut self.now.fr, &self.cfg.now_ui, !now_pg, &mut mini_req) { self.cfg.volume = self.player.volume; }
                self.cfg.shuffle = self.player.shuffle; self.cfg.repeat = self.player.repeat.to_u8(); crate::ui::common::svg::set_sw(170); });
        }
        theme::set_page(100, 0);

        if audio_req { self.audio_open = !self.audio_open; self.devs.clear(); }
        if crate::ui::now::phone_now::take_audio_req() { self.audio_open = true; self.devs.clear(); } // v1.2.20: nút âm thanh trang Đang phát điện thoại
        if let Some(m) = &mixer { quick_menu::attach(m, &pal, &mut self.cfg, &mut self.player, &mut self.devs); }
        if mini_req && !self.cfg.win_lock { self.set_mini(ctx, true); }
        if self.quit && self.close_to_tray() { self.quit = false; self.win_req = Some(WinReq::Hide); }
        let mut rescan = false;
        let mut art_out = ArtOut::None;
        let bm = if cfg!(target_os = "android") { 3 } else { 8 }; // v1.2.13: điện thoại khe nhỏ (3 + 3 px phía trên thanh phát) // v1.2.8: điện thoại chừa khe rộng hơn để khung trang không chạm thanh phát // có thanh phát: chừa khe 8 px giữa khung trang và thanh phát (như app cũ)
        egui::CentralPanel::default().frame(Frame::new().fill(theme::bg_fill(&pal)).inner_margin(Margin { left: 7, right: 7, top: 5, bottom: bm })).show(ctx, |ui| {
            Frame::new().fill(if cfg!(target_os = "android") { egui::Color32::TRANSPARENT } else { theme::frame_fill(&pal) }).corner_radius(if cfg!(target_os = "android") { 0.0 } else { 14.0 }).show(ui, |ui| { // v1.2.12: điện thoại bỏ khung xám bo góc, nội dung hòa vào nền
                if cfg!(target_os = "android") { let r = egui::Rect::from_min_size(ui.min_rect().min, ui.available_size()); ui.set_max_size(ui.available_size()); ui.set_clip_rect(r.intersect(ui.clip_rect())); } // v1.2.11: nội dung trang (trang album) không tràn đè lên thanh phát
                ui.set_min_size(ui.available_size());
                self.page_rect = ui.max_rect();
                if now_pg { if let Some(ac) = wash { theme::cover_wash(ui, ui.max_rect(), ac, pal.dark); } }
                if !now_pg { let ed = self.now.fr.edit; self.now.leave(); self.now.fr.edit = ed; self.now.fr.page = Some(ui.max_rect()); } // rời trang Đang phát: giữ chế độ Tùy chỉnh nếu đang bật
                if let Some(a) = self.artist.as_mut() {
                    let fa = (100.0 + self.cfg.now_ui.layout.get("f.fsart").map_or(0.0, |v| v[0])).clamp(70.0, 150.0) as u16; // cỡ chữ riêng trang Nghệ sĩ
                    theme::set_page(fa, theme::weight_of(self.cfg.now_ui.layout.get("f.fsart")));
                    art_out = a.ui(ui, &pal, &self.player, &mut self.thumbs, &mut self.now.fr, &self.cfg.now_ui);
                    theme::set_page(100, 0);
                } else if self.cfg.page == 1 {
                    theme::set_page(self.cfg.fs_now, theme::weight_of(self.cfg.now_ui.layout.get("f.fsnow")));
                    if let Some(m) = self.now.ui(ui, &pal, &mut self.player, &mut self.thumbs, &mut self.cfg.now_ui) { meta_go = Some(m); }
                    theme::set_page(100, 0);
                } else if self.cfg.page == 2 {
                    let fl = (100.0 + self.cfg.now_ui.layout.get("f.fslib").map_or(0.0, |v| v[0])).clamp(70.0, 150.0) as u16; // cỡ chữ riêng trang Thư viện
                    theme::set_page(fl, theme::weight_of(self.cfg.now_ui.layout.get("f.fslib")));
                    let ldir = self.lib_dir();
                    rescan |= self.lib.ui(ui, &pal, &mut self.player, &mut self.thumbs, &ldir, self.scan_rx.is_some(), &mut self.now.fr, &self.cfg.now_ui);
                    theme::set_page(100, 0);
                } else if self.cfg.page == 3 {
                    self.explore.cu = self.cfg.cm_ui.clone();
                    self.explore.ui(ui, &pal);
                } else if self.cfg.page == 4 {
                    self.follow.ui(ui, &pal, self.explore.covers_mut(), &self.cfg.cm_fl, &self.cfg.cm_ui);
                } else {
                    ui.centered_and_justified(|ui| ui.label(RichText::new(tabbar::PAGE_NAMES[self.cfg.page]).size(22.0).color(pal.dim)));
                }
            });
        });
        if let Some(r) = self.explore.take_read().or_else(|| self.follow.take_read()) { self.reader.open(r); self.reader_page = self.cfg.page; }
        if self.reader.is_open() && self.cfg.page != self.reader_page { self.reader.close(); } // v0.7.10: đổi trang (bấm chấm tab hoặc phím 1-4) thì đóng Trình đọc
        self.reader.ui(ctx, &pal, &self.cfg.cm_ui, self.page_rect);
        if let Some(f) = self.reader.fs_req.take() { self.win_req = Some(WinReq::Fullscreen(f)); ctx.request_repaint(); }
        if self.cfg.page >= 3 && self.now.fr.edit { if crate::ui::comic::tune::show(ctx, &pal, &mut self.cfg.cm_ui, &mut self.cfg.cm_fl, self.cfg.page == 4, if self.cfg.page == 4 { self.follow.detail_open() } else { self.explore.detail_open() }, self.reader.is_open()) { self.now.fr.edit = false; } } // COMIC: bảng Tùy chỉnh riêng (v0.6.15)
        if self.cfg.page < 3 && self.now.fr.edit { let mut z = [self.cfg.dens_tab as i32, self.cfg.dens_page as i32, self.cfg.dens_bar as i32, self.cfg.fs_now as i32, self.cfg.fs_bar as i32]; let mut m = crate::ui::now::free_layout::Misc { cover_tint: self.cfg.cover_tint, seek_color: self.cfg.seek_color, show_times: self.cfg.show_times, mica: self.cfg.mica, glass_veil: self.cfg.glass_veil, ui_scale: self.cfg.ui_scale, theme: self.cfg.theme.clone() }; self.now.fr.run(ctx, &pal, &mut self.cfg.now_ui, &mut z, &mut m); self.cfg.dens_tab = z[0] as u8; self.cfg.dens_page = z[1] as u8; self.cfg.dens_bar = z[2] as u8; self.cfg.fs_now = z[3] as u16; self.cfg.fs_bar = z[4] as u16; self.cfg.cover_tint = m.cover_tint; self.cfg.seek_color = m.seek_color; self.cfg.show_times = m.show_times; self.cfg.mica = m.mica; self.cfg.glass_veil = m.glass_veil; self.cfg.ui_scale = m.ui_scale; if m.theme != self.cfg.theme { theme::apply(ctx, &theme::palette(&m.theme)); self.cfg.theme = m.theme.clone(); } if (ctx.zoom_factor() - m.ui_scale).abs() > 0.001 && !ctx.input(|i| i.pointer.any_down()) { ctx.set_zoom_factor(m.ui_scale); } } // lớp Tùy chỉnh giao diện phủ cả trang + Thanh phát
        match art_out {
            ArtOut::None => {}
            ArtOut::Back => self.artist = None,
            ArtOut::Play(v, sh) => self.player.play_list(v, sh),
            ArtOut::PlayFrom(v, i) => self.player.play_in(v, i),
            ArtOut::Open(n) => { let pg = self.cfg.page; self.artist = Some(ArtistPage::new(ctx, n, pg, &self.player)); }
            ArtOut::Album(n) => { self.artist = None; self.lib.open_meta(1, n); self.cfg.page = 2; }
        }
        if let Some((k, v)) = meta_go {
            if k == 9 { self.artist = None; self.cfg.page = 1; } // bấm bìa nhỏ thanh phát: mở trang Đang phát
            else if k == 0 { let pg = self.cfg.page; self.artist = Some(ArtistPage::new(ctx, v, pg, &self.player)); } // bấm tên nghệ sĩ: mở trang Nghệ sĩ (như app cũ)
            else { self.artist = None; self.lib.open_meta(k, v); self.cfg.page = 2; }
        }
        if let Some(n) = self.lib.open_artist.take() { let pg = self.cfg.page; self.artist = Some(ArtistPage::new(ctx, n, pg, &self.player)); } // bấm nghệ sĩ trong lưới Thư viện
        crate::ui::common::edge_nav::show(ctx, &pal, &mut self.cfg.page); // mũi tên chuyển trang ở hai mép
        if rescan { self.start_scan(); }
        if let Some(it) = self.csearch.show(ctx, &pal, self.explore.covers_mut(), self.now.fr.search) { self.cfg.page = 3; self.explore.open_item(&it); } // chọn truyện ở ô Tìm truyện: mở cửa sổ truyện ở Khám phá
        self.quick.show(ctx, &pal, &mut self.player, &mut self.thumbs, self.now.fr.search);
        if let Some(n) = self.quick.pick_artist.take() { let pg = self.cfg.page; self.artist = Some(ArtistPage::new(ctx, n, pg, &self.player)); } // chọn nghệ sĩ ở Tìm nhanh

        if self.menus.cur != self.cfg.cur_slot && self.menus.cur != 0 { self.cfg.cur_slot = self.menus.cur; } // nhớ ô đang dùng để mở app lên đúng ô
        match self.menus.show(ctx, &pal, &mut self.cfg.slot_on) {
            crate::ui::common::top_menus::Act::Settings => self.settings_open = true,
            crate::ui::common::top_menus::Act::Save(n) => {
                let mut c = self.cfg.clone();
                if !self.mini && !ctx.input(|i| i.viewport().maximized.unwrap_or(false)) { if let Some((x, y, w, h)) = self.geom { c.win_saved = true; c.win_x = x; c.win_y = y; c.win_w = w; c.win_h = h; } } // ô lưu cả cỡ + VỊ TRÍ cửa sổ (điểm ảnh thật)
                let _ = crate::core::slots::save(n, &c);
            }
            crate::ui::common::top_menus::Act::Load(n) => { if let Some(c) = crate::core::slots::load(n) { self.load_slot(ctx, c); } }
            crate::ui::common::top_menus::Act::None => {}
        }
        if self.settings_open {
            let mut edit_req = false;
            let scan_now = settings_win::show(ctx, &mut self.cfg, &mut self.settings_open, &mut self.win_req, &mut edit_req);
            if settings_win::take_slots() { let cx = ctx.content_rect().center().x; self.menus.toggle(2, egui::Rect::from_min_max(egui::pos2(cx + 176.0, 90.0), egui::pos2(cx + 176.0, 106.0))); } // v1.1.12: Cài đặt > Cấu hình mở bảng 3 ô lưu
            if edit_req { self.settings_open = false; self.now.fr.edit = true; } // trang cần chỉnh do Cài đặt đặt sẵn (cfg.page)
            if scan_now && !self.lib_dir().is_empty() { self.start_scan(); }
        }
        if self.audio_open { audio_center::show(ctx, &pal, &mut self.cfg, &mut self.player, &mut self.devs, &mut self.audio_open); }
        if self.meter.on { self.meter.show(ctx); }
        if let Some(e) = &self.player.error { egui::TopBottomPanel::bottom("err").show(ctx, |ui| { ui.colored_label(egui::Color32::from_rgb(200, 60, 60), e.as_str()); }); }
        self.cfg.cover_px = self.lib.cover_px;
        self.cfg.show_year = self.lib.show_year;
        if self.cfg != self.saved { self.cfg.save(); self.saved = self.cfg.clone(); }
    }
}
