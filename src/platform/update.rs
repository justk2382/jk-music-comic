//! Thuộc: tự cập nhật Android (v0.8.50). Làm: lúc mở app hỏi GitHub Releases (kho lấy từ biến GITHUB_REPOSITORY lúc dựng bằng Actions) xem có bản mới hơn không; có thì app.rs hiện thanh "Có bản mới"; bấm Cập nhật = mở link tải APK bằng trình duyệt máy (Android tự hỏi cài). Không làm: tải / cài ngầm (Android không cho), kho riêng tư (cần token).
use std::sync::mpsc::{channel, Receiver};
use std::time::Duration;

pub struct Upd { rx: Option<Receiver<Option<(String, String)>>>, started: bool, pub new: Option<(String, String)>, pub hide: bool }

impl Upd {
    pub fn new() -> Self { Self { rx: None, started: false, new: None, hide: false } }
    /// Gọi mỗi khung: lần đầu mở luồng nền kiểm tra; khi có kết quả thì giữ lại (phiên bản, link APK).
    pub fn poll(&mut self, ctx: &egui::Context) {
        if !self.started {
            self.started = true;
            let (tx, rx) = channel();
            let c = ctx.clone();
            std::thread::spawn(move || { let _ = tx.send(check()); c.request_repaint(); });
            self.rx = Some(rx);
        }
        if let Some(rx) = &self.rx { if let Ok(r) = rx.try_recv() { self.new = r; self.rx = None; } }
    }
}

/// true nếu a > b (so từng số, dạng 0.8.50).
fn newer(a: &str, b: &str) -> bool {
    let p = |s: &str| -> Vec<u32> { s.split('.').map(|x| x.trim().parse().unwrap_or(0)).collect() };
    p(a) > p(b)
}

fn check() -> Option<(String, String)> {
    let repo = option_env!("GITHUB_REPOSITORY")?;
    let cl = reqwest::blocking::Client::builder().user_agent("justk-rs").timeout(Duration::from_secs(15)).build().ok()?;
    let txt = cl.get(format!("https://api.github.com/repos/{repo}/releases/latest")).header("Accept", "application/vnd.github+json").send().ok()?.text().ok()?;
    let v: serde_json::Value = serde_json::from_str(&txt).ok()?;
    let tag = v["tag_name"].as_str()?.trim_start_matches('v').to_string();
    if !newer(&tag, env!("CARGO_PKG_VERSION")) { return None; }
    let url = v["assets"].as_array()?.iter().filter_map(|a| a["browser_download_url"].as_str()).find(|u| u.ends_with(".apk"))?.to_string();
    Some((tag, url))
}

/// Mở link bằng trình duyệt máy (Intent ACTION_VIEW qua JNI).
pub fn open_url(url: &str) -> Result<(), String> {
    use jni::objects::{JObject, JValue};
    let app = super::runner::ANDROID_APP.get().ok_or("không có app")?;
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr() as *mut _) }.map_err(|e| e.to_string())?;
    let mut env = vm.attach_current_thread().map_err(|e| e.to_string())?;
    let act = unsafe { JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject) };
    let e = |x: jni::errors::Error| x.to_string();
    let jurl = env.new_string(url).map_err(e)?;
    let uri = env.call_static_method("android/net/Uri", "parse", "(Ljava/lang/String;)Landroid/net/Uri;", &[JValue::Object(&jurl)]).map_err(e)?.l().map_err(e)?;
    let action = env.new_string("android.intent.action.VIEW").map_err(e)?;
    let intent = env.new_object("android/content/Intent", "(Ljava/lang/String;Landroid/net/Uri;)V", &[JValue::Object(&action), JValue::Object(&uri)]).map_err(e)?;
    env.call_method(&act, "startActivity", "(Landroid/content/Intent;)V", &[JValue::Object(&intent)]).map_err(e)?;
    Ok(())
}
