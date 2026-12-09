//! Thuộc: COMIC > Đăng nhập điện thoại. Làm: (PC) nút "Tạo mã điện thoại" hiện mã 8 số; (điện thoại) ô nhập 8 số để đăng nhập website, hiện trạng thái, nút Đăng xuất. Không làm: mạng (platform/link.rs), lưu mã (comic/api.rs).
use crate::comic::api;
use crate::platform::link;
use crate::ui::common::{theme::{bold, plain, Palette}, tooltip::tip};
use egui::{RichText, Ui};
use std::sync::Mutex;

static SHOWN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static OK_AT: Mutex<Option<std::time::Instant>> = Mutex::new(None);
/// True nếu khung đăng nhập đang hiện (trang COMIC không vẽ viên thuốc tiến độ đè lên).
pub fn showing() -> bool { SHOWN.load(std::sync::atomic::Ordering::Relaxed) }

struct St { code: String, wurl: String, msg: String, busy: bool, done: Option<Result<String, String>> }
static ST: Mutex<St> = Mutex::new(St { code: String::new(), wurl: String::new(), msg: String::new(), busy: false, done: None });
fn st() -> std::sync::MutexGuard<'static, St> { ST.lock().unwrap_or_else(|e| e.into_inner()) }

/// PC (cuối hộp Kết nối website): tạo mã 8 số cho điện thoại.
pub fn pc_box(ui: &mut Ui, pal: &Palette) {
    let mut s = st();
    if let Some(r) = s.done.take() { s.busy = false; s.msg = match r { Ok(c) => format!("Mã điện thoại: {c} (nhập vào app điện thoại trong 1 giờ, dùng 1 lần; chỉ cần làm một lần duy nhất)"), Err(e) => e }; }
    ui.separator();
    ui.label(RichText::new("Đăng nhập điện thoại").font(bold(13.0)).color(pal.text));
    if link::worker().is_err() {
        ui.label(RichText::new("Nhập địa chỉ Worker (https://...workers.dev) một lần:").font(plain(12.0)).color(pal.dim));
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut s.wurl).desired_width(260.0).font(plain(12.0)).hint_text("https://ten.tai-khoan.workers.dev"));
            if tip(ui.button("Lưu địa chỉ"), "Lưu địa chỉ Worker của bạn trên máy này").clicked() { let u = s.wurl.clone(); link::save_url(&u); }
        });
    }
    if tip(ui.add_enabled(!s.busy, egui::Button::new("Tạo mã điện thoại")), "Tạo mã 8 số để đăng nhập website trên điện thoại (cần đã đăng nhập website trên PC)").clicked() {
        if !api::jwt_ok() { s.msg = "PC chưa có mã đăng nhập: vào trang Theo dõi > Đăng nhập website trước, rồi tạo lại.".to_string(); }
        else { s.busy = true; s.msg = "Đang tạo mã...".to_string(); let (j, ctx) = (api::jwt(), ui.ctx().clone()); std::thread::spawn(move || { let r = link::make(&j); st().done = Some(r); ctx.request_repaint(); }); }
    }
    if s.busy { ui.ctx().request_repaint_after(std::time::Duration::from_millis(300)); }
    if !s.msg.is_empty() { ui.label(RichText::new(s.msg.clone()).font(plain(12.5)).color(pal.text)); }
}

/// Điện thoại (trang Theo dõi): khung nhập mã 8 số. Trả true khi vừa đăng nhập xong (để đồng bộ ngay).
pub fn phone_box(ui: &mut Ui, pal: &Palette) -> bool {
    let mut s = st();
    let mut ok = false;
    if let Some(r) = s.done.take() { s.busy = false; match r { Ok(j) => { api::set_jwt(&j); s.code.clear(); s.msg.clear(); ok = true; } Err(e) => s.msg = e } }
    SHOWN.store(false, std::sync::atomic::Ordering::Relaxed);
    if ok { *OK_AT.lock().unwrap_or_else(|e| e.into_inner()) = Some(std::time::Instant::now()); }
    if api::jwt_ok() { // v1.1.12: đã đăng nhập thì ẩn khung; chỉ báo "Đã đăng nhập." vài giây sau khi vừa đăng nhập (đầu app hoặc đăng nhập lại)
        let at = *OK_AT.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(t) = at { if t.elapsed().as_secs() < 4 { ui.label(RichText::new("Đã đăng nhập.").font(plain(12.0)).color(pal.dim)); SHOWN.store(true, std::sync::atomic::Ordering::Relaxed); ui.ctx().request_repaint_after(std::time::Duration::from_millis(500)); } }
        s.msg.clear();
    } else {
        static TRIED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        if !s.busy && !TRIED.swap(true, std::sync::atomic::Ordering::Relaxed) { // v1.1.8: đã liên kết thì tự lấy mã đăng nhập mới, không cần nhập mã
            s.busy = true; let ctx = ui.ctx().clone();
            std::thread::spawn(move || { let r = link::renew().map_err(|_| String::new()); st().done = Some(r); ctx.request_repaint(); });
        }
        SHOWN.store(true, std::sync::atomic::Ordering::Relaxed);
        ui.label(RichText::new("Chưa đăng nhập website. Chỉ cần làm MỘT lần: trên PC vào Khám phá > Kết nối website > Tạo mã điện thoại, rồi nhập 8 số vào đây (sau đó điện thoại tự đăng nhập lại, không cần mã nữa):").font(plain(12.0)).color(pal.dim));
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut s.code).desired_width(140.0).font(plain(14.0)).hint_text("8 số"));
            if tip(ui.add_enabled(!s.busy, egui::Button::new("Đăng nhập")), "Đăng nhập website bằng mã 8 số tạo từ PC").clicked() {
                let c = s.code.clone(); s.busy = true; s.msg = "Đang đăng nhập...".to_string(); let ctx = ui.ctx().clone();
                std::thread::spawn(move || { let r = link::redeem(&c); st().done = Some(r); ctx.request_repaint(); });
            }
        });
    }
    if s.busy { ui.ctx().request_repaint_after(std::time::Duration::from_millis(300)); }
    if !s.msg.is_empty() && !api::jwt_ok() { ui.label(RichText::new(s.msg.clone()).font(plain(12.0)).color(pal.dim)); }
    ok
}
