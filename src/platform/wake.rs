//! Thuộc: Android. Làm: giữ CPU thức (PARTIAL_WAKE_LOCK qua JNI) khi đang phát nhạc hoặc đang lưu nhạc về máy, để tắt màn hình nhạc không bị ngắt. v1.2.8: kèm giữ Wi-Fi thức. v1.2.16: kèm bật / tắt dịch vụ nền (java/com/justk/rs/KeepAlive.java) để Android không cắt mạng khi ẩn app. Không làm: thông báo (notify.rs).
use jni::objects::{GlobalRef, JObject, JValue};
use std::sync::{atomic::{AtomicBool, Ordering::Relaxed}, Mutex};

static ON: AtomicBool = AtomicBool::new(false);
static LOCK: Mutex<Option<GlobalRef>> = Mutex::new(None);
static WIFI: Mutex<Option<GlobalRef>> = Mutex::new(None); // v1.2.8: giữ Wi-Fi thức khi tắt màn hình (lưu nhạc / nghe trực tuyến)

/// Bật / tắt giữ thức; chỉ làm việc khi trạng thái đổi.
pub fn set(on: bool) {
    if ON.swap(on, Relaxed) == on { return; }
    let _ = (|| -> Result<(), String> {
        let app = super::runner::ANDROID_APP.get().ok_or("không có app")?;
        let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr() as *mut _) }.map_err(|x| x.to_string())?;
        let mut env = vm.attach_current_thread().map_err(|x| x.to_string())?;
        let e = |x: jni::errors::Error| x.to_string();
        let mut g = LOCK.lock().map_err(|x| x.to_string())?;
        if on {
            if g.is_none() {
                let act = unsafe { JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject) };
                let s = env.new_string("power").map_err(e)?;
                let pm = env.call_method(&act, "getSystemService", "(Ljava/lang/String;)Ljava/lang/Object;", &[JValue::Object(&s)]).map_err(e)?.l().map_err(e)?;
                let tag = env.new_string("justk:play").map_err(e)?;
                let wl = env.call_method(&pm, "newWakeLock", "(ILjava/lang/String;)Landroid/os/PowerManager$WakeLock;", &[JValue::Int(1), JValue::Object(&tag)]).map_err(e)?.l().map_err(e)?;
                env.call_method(&wl, "setReferenceCounted", "(Z)V", &[JValue::Bool(0)]).map_err(e)?;
                *g = Some(env.new_global_ref(&wl).map_err(e)?);
            }
            if let Some(w) = g.as_ref() { env.call_method(w.as_obj(), "acquire", "()V", &[]).map_err(e)?; }
            let mut wg = WIFI.lock().map_err(|x| x.to_string())?;
            if wg.is_none() {
                let act = unsafe { JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject) };
                let ac = env.call_method(&act, "getApplicationContext", "()Landroid/content/Context;", &[]).map_err(e)?.l().map_err(e)?;
                let s = env.new_string("wifi").map_err(e)?;
                let wm = env.call_method(&ac, "getSystemService", "(Ljava/lang/String;)Ljava/lang/Object;", &[JValue::Object(&s)]).map_err(e)?.l().map_err(e)?;
                let tag = env.new_string("justk:net").map_err(e)?;
                let wl = env.call_method(&wm, "createWifiLock", "(ILjava/lang/String;)Landroid/net/wifi/WifiManager$WifiLock;", &[JValue::Int(3), JValue::Object(&tag)]).map_err(e)?.l().map_err(e)?;
                env.call_method(&wl, "setReferenceCounted", "(Z)V", &[JValue::Bool(0)]).map_err(e)?;
                *wg = Some(env.new_global_ref(&wl).map_err(e)?);
            }
            if let Some(w) = wg.as_ref() { let _ = env.call_method(w.as_obj(), "acquire", "()V", &[]); }
        } else {
            if let Some(w) = g.as_ref() { env.call_method(w.as_obj(), "release", "()V", &[]).map_err(e)?; }
            if let Ok(wg) = WIFI.lock() { if let Some(w) = wg.as_ref() { let _ = env.call_method(w.as_obj(), "release", "()V", &[]); } }
        }
        drop(g);
        // v1.2.16: dịch vụ nền. Lớp nạp bằng ClassLoader của app (luồng nền không find_class được lớp của app).
        let act = unsafe { JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject) };
        let cl = env.call_method(&act, "getClassLoader", "()Ljava/lang/ClassLoader;", &[]).map_err(e)?.l().map_err(e)?;
        let nm = env.new_string("com.justk.rs.KeepAlive").map_err(e)?;
        let c = env.call_method(&cl, "loadClass", "(Ljava/lang/String;)Ljava/lang/Class;", &[JValue::Object(&nm)]);
        if env.exception_check().unwrap_or(false) { let _ = env.exception_clear(); return Err("không có lớp KeepAlive".into()); }
        let c = c.map_err(e)?.l().map_err(e)?;
        let cls: jni::objects::JClass = c.into();
        let _ = env.call_static_method(&cls, if on { "start" } else { "stop" }, "(Landroid/content/Context;)V", &[JValue::Object(&act)]);
        if env.exception_check().unwrap_or(false) { let _ = env.exception_clear(); }
        Ok(())
    })();
}

/// v1.2.19: nhờ KeepAlive.watch tắt hẳn tiến trình khi app bị đóng (tránh màn trắng lúc mở lại). Gọi một lần lúc khởi động.
pub fn watch_close(app: &android_activity::AndroidApp) {
    let _ = (|| -> Result<(), jni::errors::Error> {
        let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr() as *mut _) }?;
        let mut env = vm.attach_current_thread()?;
        let act = unsafe { JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject) };
        let cl = env.call_method(&act, "getClassLoader", "()Ljava/lang/ClassLoader;", &[])?.l()?;
        let nm = env.new_string("com.justk.rs.KeepAlive")?;
        let c = env.call_method(&cl, "loadClass", "(Ljava/lang/String;)Ljava/lang/Class;", &[JValue::Object(&nm)]);
        if env.exception_check().unwrap_or(false) { let _ = env.exception_clear(); return Ok(()); }
        let cls: jni::objects::JClass = c?.l()?.into();
        let _ = env.call_static_method(&cls, "watch", "(Landroid/app/Activity;)V", &[JValue::Object(&act)]);
        if env.exception_check().unwrap_or(false) { let _ = env.exception_clear(); }
        Ok(())
    })();
}
