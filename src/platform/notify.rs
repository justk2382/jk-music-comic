//! Thuộc: Android. Làm: thông báo trên màn hình khóa (v1.2.8; v1.2.9 thêm bìa bài, % và GB khi lưu nhạc): bảng nhạc đang phát (tên bài, ca sĩ, thanh thời gian, kiểu MediaStyle) và bảng tiến độ lưu nhạc về máy; một luồng nền cập nhật mỗi 2 giây nên vẫn chạy khi tắt màn hình, kèm giữ CPU + Wi-Fi thức khi đang phát / đang lưu. v1.2.10: nút Trước / Phát-Dừng / Kế / tua trên màn hình khóa qua lớp Java nhỏ java/com/justk/rs/MediaCb.java (android.yml dịch và gắn vào APK). Không làm: phát nhạc (player.rs), tải nhạc (library/offline.rs).
use jni::objects::{GlobalRef, JObject, JValue};
use std::sync::{atomic::{AtomicBool, Ordering::Relaxed}, Mutex};

#[derive(Clone, Default, PartialEq)]
pub struct NowInfo { pub path: String, pub title: String, pub artist: String, pub playing: bool, pub pos_ms: i64, pub dur_ms: i64 }
static NOW: Mutex<Option<NowInfo>> = Mutex::new(None);
static STARTED: AtomicBool = AtomicBool::new(false);
const ID_PLAY: i32 = 7101;
type Ctl = (crossbeam_channel::Sender<crate::platform::media::MediaAction>, std::sync::Arc<dyn Fn() + Send + Sync>);
static CTL: Mutex<Option<Ctl>> = Mutex::new(None);
/// v1.2.10: nơi gửi lệnh Phát / Dừng / Kế / Trước / Tua từ màn hình khóa (app.rs background xử lý).
pub fn set_ctl(tx: crossbeam_channel::Sender<crate::platform::media::MediaAction>, wake: std::sync::Arc<dyn Fn() + Send + Sync>) { if let Ok(mut g) = CTL.lock() { *g = Some((tx, wake)); } }
fn send(a: crate::platform::media::MediaAction) { if let Ok(g) = CTL.lock() { if let Some((tx, w)) = g.as_ref() { let _ = tx.send(a); w(); } } }
const ID_DL: i32 = 7102;

/// Giao diện gọi mỗi khung (rẻ: chỉ chép khi đổi). None = không có bài.
pub fn set_now(n: Option<NowInfo>) {
    if let Ok(mut g) = NOW.lock() { if *g != n { *g = n; } }
    if !STARTED.swap(true, Relaxed) { std::thread::spawn(worker); }
}

fn worker() {
    let mut asked = false;
    let mut last_p: Option<NowInfo> = None;
    let mut last_d = (u64::MAX, u64::MAX, false);
        let mut sess: Option<GlobalRef> = None;
    let mut cbc: Option<GlobalRef> = None; // lớp Java com.justk.rs.MediaCb (java/, thêm vào APK ở android.yml)
    let mut tick = 0u32;
    let mut force = false;
    let mut art: (String, Option<GlobalRef>) = (String::new(), None); // v1.2.9: bìa bài đang phát (Bitmap), chỉ dựng lại khi đổi bài
    loop {
        let n = NOW.lock().ok().and_then(|g| g.clone());
        let (d, t) = crate::library::offline::counts();
        let act = crate::library::offline::active();
        super::wake::set(n.as_ref().map_or(false, |x| x.playing) || act); // tắt màn hình (giao diện không vẽ) vẫn giữ thức
        force = false;
        let _ = (|| -> Result<(), String> {
            let app = super::runner::ANDROID_APP.get().ok_or("không có app")?;
            let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr() as *mut _) }.map_err(|x| x.to_string())?;
            let mut env = vm.attach_current_thread().map_err(|x| x.to_string())?;
            let e = |x: jni::errors::Error| x.to_string();
            let act_o = unsafe { JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject) };
            if !asked { asked = true; let _ = ask_perm(&mut env, &act_o); let _ = channel(&mut env, &act_o); }
            // Nút trên màn hình khóa: lớp Java ghi lệnh vào trường tĩnh `act`, ở đây đọc 4 lần / giây.
            if let Some(c) = cbc.as_ref() {
                let cls: &jni::objects::JClass = c.as_obj().into();
                let a = env.get_static_field(cls, "act", "I").map_err(e)?.i().map_err(e)?;
                if a != 0 {
                    env.set_static_field(cls, (cls, "act", "I"), JValue::Int(0)).ok();
                    let ps = env.get_static_field(cls, "pos", "J").map_err(e)?.j().map_err(e)?;
                    use crate::platform::media::MediaAction as M;
                    send(match a { 1 => M::Play, 2 => M::Pause, 3 => M::Next, 4 => M::Prev, _ => M::SeekTo(ps as f64 / 1000.0) });
                    last_p = Some(NowInfo { title: "\u{0}".into(), ..Default::default() }); force = true; // vẽ lại ngay trạng thái mới
                }
            }
            if tick % 8 != 0 && !force { return Ok(()); } // phần thông báo: 2 giây / lần
            if n.as_ref().map_or(false, |x| x.playing) { if let Ok(g) = CTL.lock() { if let Some((_, w)) = g.as_ref() { w(); } } } // tắt màn hình: đánh thức app để hết bài tự sang bài kế
            let s = env.new_string("notification").map_err(e)?;
            let nm = env.call_method(&act_o, "getSystemService", "(Ljava/lang/String;)Ljava/lang/Object;", &[JValue::Object(&s)]).map_err(e)?.l().map_err(e)?;
            // Bảng nhạc đang phát
            let p_key = n.clone().map(|mut x| { x.pos_ms /= 5000; x });
            if p_key != last_p {
                last_p = p_key;
                match &n {
                    Some(x) => {
                        if sess.is_none() {
                            let tag = env.new_string("justk").map_err(e)?;
                            let ms = env.new_object("android/media/session/MediaSession", "(Landroid/content/Context;Ljava/lang/String;)V", &[JValue::Object(&act_o), JValue::Object(&tag)]).map_err(e)?;
                            env.call_method(&ms, "setActive", "(Z)V", &[JValue::Bool(1)]).map_err(e)?;
                            if let Ok(c) = load_cb(&mut env, &act_o) { // không có lớp Java (APK cũ) thì chỉ thiếu nút, không lỗi
                                let cls: &jni::objects::JClass = c.as_obj().into();
                                if let Ok(cb) = env.new_object(cls, "()V", &[]) {
                                    let lp = env.call_static_method("android/os/Looper", "getMainLooper", "()Landroid/os/Looper;", &[]).map_err(e)?.l().map_err(e)?;
                                    let h = env.new_object("android/os/Handler", "(Landroid/os/Looper;)V", &[JValue::Object(&lp)]).map_err(e)?;
                                    let _ = env.call_method(&ms, "setCallback", "(Landroid/media/session/MediaSession$Callback;Landroid/os/Handler;)V", &[JValue::Object(&cb), JValue::Object(&h)]);
                                }
                                cbc = Some(c);
                            }
                            sess = Some(env.new_global_ref(&ms).map_err(e)?);
                        }
                        if art.0 != x.path {
                            art = (x.path.clone(), None);
                            if let Some(px) = cover_px(&x.path) {
                                let n = px.len() as i32 / 4;
                                let arr = env.new_int_array(n).map_err(e)?;
                                let v: Vec<i32> = px.chunks(4).map(|c| (0xFFu32 << 24 | (c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32) as i32).collect();
                                env.set_int_array_region(&arr, 0, &v).map_err(e)?;
                                let cfg = env.get_static_field("android/graphics/Bitmap$Config", "ARGB_8888", "Landroid/graphics/Bitmap$Config;").map_err(e)?.l().map_err(e)?;
                                let side = (n as f64).sqrt() as i32;
                                let bm = env.call_static_method("android/graphics/Bitmap", "createBitmap", "([IIILandroid/graphics/Bitmap$Config;)Landroid/graphics/Bitmap;", &[JValue::Object(&arr), JValue::Int(side), JValue::Int(side), JValue::Object(&cfg)]).map_err(e)?.l().map_err(e)?;
                                art.1 = Some(env.new_global_ref(&bm).map_err(e)?);
                            }
                        }
                        let ms = sess.as_ref().unwrap().as_obj();
                        let mb = env.new_object("android/media/MediaMetadata$Builder", "()V", &[]).map_err(e)?;
                        for (k, v) in [("android.media.metadata.TITLE", &x.title), ("android.media.metadata.ARTIST", &x.artist)] {
                            let (k, v) = (env.new_string(k).map_err(e)?, env.new_string(v).map_err(e)?);
                            env.call_method(&mb, "putString", "(Ljava/lang/String;Ljava/lang/String;)Landroid/media/MediaMetadata$Builder;", &[JValue::Object(&k), JValue::Object(&v)]).map_err(e)?;
                        }
                        let k = env.new_string("android.media.metadata.DURATION").map_err(e)?;
                        env.call_method(&mb, "putLong", "(Ljava/lang/String;J)Landroid/media/MediaMetadata$Builder;", &[JValue::Object(&k), JValue::Long(x.dur_ms)]).map_err(e)?;
                        if let Some(bm) = art.1.as_ref() {
                            let k = env.new_string("android.media.metadata.ALBUM_ART").map_err(e)?;
                            env.call_method(&mb, "putBitmap", "(Ljava/lang/String;Landroid/graphics/Bitmap;)Landroid/media/MediaMetadata$Builder;", &[JValue::Object(&k), JValue::Object(bm.as_obj())]).map_err(e)?;
                        }
                        let md = env.call_method(&mb, "build", "()Landroid/media/MediaMetadata;", &[]).map_err(e)?.l().map_err(e)?;
                        env.call_method(ms, "setMetadata", "(Landroid/media/MediaMetadata;)V", &[JValue::Object(&md)]).map_err(e)?;
                        let pb = env.new_object("android/media/session/PlaybackState$Builder", "()V", &[]).map_err(e)?;
                        env.call_method(&pb, "setState", "(IJF)Landroid/media/session/PlaybackState$Builder;", &[JValue::Int(if x.playing { 3 } else { 2 }), JValue::Long(x.pos_ms), JValue::Float(if x.playing { 1.0 } else { 0.0 })]).map_err(e)?;
                        env.call_method(&pb, "setActions", "(J)Landroid/media/session/PlaybackState$Builder;", &[JValue::Long(4 | 2 | 512 | 32 | 16 | 256)]).map_err(e)?; // Phát, Dừng, Phát/Dừng, Kế, Trước, Tua
                        let ps = env.call_method(&pb, "build", "()Landroid/media/session/PlaybackState;", &[]).map_err(e)?.l().map_err(e)?;
                        env.call_method(ms, "setPlaybackState", "(Landroid/media/session/PlaybackState;)V", &[JValue::Object(&ps)]).map_err(e)?;
                        let tok = env.call_method(ms, "getSessionToken", "()Landroid/media/session/MediaSession$Token;", &[]).map_err(e)?.l().map_err(e)?;
                        let st = env.new_object("android/app/Notification$MediaStyle", "()V", &[]).map_err(e)?;
                        env.call_method(&st, "setMediaSession", "(Landroid/media/session/MediaSession$Token;)Landroid/app/Notification$MediaStyle;", &[JValue::Object(&tok)]).map_err(e)?;
                        let b = builder(&mut env, &act_o, 17301540, &x.title, &x.artist)?; // android.R.drawable.ic_media_play
                        if let Some(bm) = art.1.as_ref() { env.call_method(&b, "setLargeIcon", "(Landroid/graphics/Bitmap;)Landroid/app/Notification$Builder;", &[JValue::Object(bm.as_obj())]).map_err(e)?; }
                        env.call_method(&b, "setStyle", "(Landroid/app/Notification$Style;)Landroid/app/Notification$Builder;", &[JValue::Object(&st)]).map_err(e)?;
                        post(&mut env, &nm, &b, ID_PLAY)?;
                    }
                    None => { env.call_method(&nm, "cancel", "(I)V", &[JValue::Int(ID_PLAY)]).map_err(e)?; }
                }
            }
            // Bảng tiến độ lưu nhạc về máy
            let key = (crate::library::offline::bytes().0 / 20_000_000, t, act); // cập nhật mỗi ~20 MB
            if key != last_d {
                last_d = key;
                if act && t > 0 && d < t {
                    let (bd, bt) = crate::library::offline::bytes();
                    let pc = if bt > 0 { (bd as f64 * 100.0 / bt as f64) as i32 } else { 0 };
                    let gb = |b: u64| b as f64 / 1e9;
                    let b = builder(&mut env, &act_o, 17301633, &format!("Lưu nhạc về máy · {pc}%"), &format!("{d}/{t} bài · {:.1}/{:.1} GB", gb(bd), gb(bt)))?; // android.R.drawable.stat_sys_download
                    env.call_method(&b, "setProgress", "(IIZ)Landroid/app/Notification$Builder;", &[JValue::Int(1000), JValue::Int(if bt > 0 { (bd * 1000 / bt) as i32 } else { 0 }), JValue::Bool(0)]).map_err(e)?;
                    post(&mut env, &nm, &b, ID_DL)?;
                } else { env.call_method(&nm, "cancel", "(I)V", &[JValue::Int(ID_DL)]).map_err(e)?; }
            }
            Ok(())
        })();
        tick = tick.wrapping_add(1);
        std::thread::sleep(std::time::Duration::from_millis(250));
    }
}

fn channel(env: &mut jni::JNIEnv, act: &JObject) -> Result<(), String> {
    let e = |x: jni::errors::Error| x.to_string();
    let s = env.new_string("notification").map_err(e)?;
    let nm = env.call_method(act, "getSystemService", "(Ljava/lang/String;)Ljava/lang/Object;", &[JValue::Object(&s)]).map_err(e)?.l().map_err(e)?;
    let (id, nmn) = (env.new_string("justk").map_err(e)?, env.new_string("Nhạc đang phát").map_err(e)?);
    let ch = env.new_object("android/app/NotificationChannel", "(Ljava/lang/String;Ljava/lang/CharSequence;I)V", &[JValue::Object(&id), JValue::Object(&nmn), JValue::Int(2)]).map_err(e)?;
    env.call_method(&ch, "setLockscreenVisibility", "(I)V", &[JValue::Int(1)]).map_err(e)?;
    env.call_method(&nm, "createNotificationChannel", "(Landroid/app/NotificationChannel;)V", &[JValue::Object(&ch)]).map_err(e)?;
    Ok(())
}

/// Android 13+: xin quyền hiện thông báo (một lần).
fn ask_perm(env: &mut jni::JNIEnv, act: &JObject) -> Result<(), String> {
    let e = |x: jni::errors::Error| x.to_string();
    let p = env.new_string("android.permission.POST_NOTIFICATIONS").map_err(e)?;
    let ok = env.call_method(act, "checkSelfPermission", "(Ljava/lang/String;)I", &[JValue::Object(&p)]).map_err(e)?.i().map_err(e)?;
    if ok == 0 { return Ok(()); }
    let arr = env.new_object_array(1, "java/lang/String", &p).map_err(e)?;
    env.call_method(act, "requestPermissions", "([Ljava/lang/String;I)V", &[JValue::Object(&arr), JValue::Int(7)]).map_err(e)?;
    Ok(())
}

fn builder<'a>(env: &mut jni::JNIEnv<'a>, act: &JObject, icon: i32, title: &str, text: &str) -> Result<JObject<'a>, String> {
    let e = |x: jni::errors::Error| x.to_string();
    let id = env.new_string("justk").map_err(e)?;
    let b = env.new_object("android/app/Notification$Builder", "(Landroid/content/Context;Ljava/lang/String;)V", &[JValue::Object(act), JValue::Object(&id)]).map_err(e)?;
    let (t, x) = (env.new_string(title).map_err(e)?, env.new_string(text).map_err(e)?);
    env.call_method(&b, "setSmallIcon", "(I)Landroid/app/Notification$Builder;", &[JValue::Int(icon)]).map_err(e)?;
    env.call_method(&b, "setContentTitle", "(Ljava/lang/CharSequence;)Landroid/app/Notification$Builder;", &[JValue::Object(&t)]).map_err(e)?;
    env.call_method(&b, "setContentText", "(Ljava/lang/CharSequence;)Landroid/app/Notification$Builder;", &[JValue::Object(&x)]).map_err(e)?;
    env.call_method(&b, "setOngoing", "(Z)Landroid/app/Notification$Builder;", &[JValue::Bool(1)]).map_err(e)?;
    env.call_method(&b, "setOnlyAlertOnce", "(Z)Landroid/app/Notification$Builder;", &[JValue::Bool(1)]).map_err(e)?;
    env.call_method(&b, "setShowWhen", "(Z)Landroid/app/Notification$Builder;", &[JValue::Bool(0)]).map_err(e)?;
    env.call_method(&b, "setVisibility", "(I)Landroid/app/Notification$Builder;", &[JValue::Int(1)]).map_err(e)?;
    // chạm vào bảng = mở app
    let pm = env.call_method(act, "getPackageManager", "()Landroid/content/pm/PackageManager;", &[]).map_err(e)?.l().map_err(e)?;
    let pk = env.call_method(act, "getPackageName", "()Ljava/lang/String;", &[]).map_err(e)?.l().map_err(e)?;
    let it = env.call_method(&pm, "getLaunchIntentForPackage", "(Ljava/lang/String;)Landroid/content/Intent;", &[JValue::Object(&pk)]).map_err(e)?.l().map_err(e)?;
    if !it.is_null() {
        let pi = env.call_static_method("android/app/PendingIntent", "getActivity", "(Landroid/content/Context;ILandroid/content/Intent;I)Landroid/app/PendingIntent;", &[JValue::Object(act), JValue::Int(0), JValue::Object(&it), JValue::Int(0x0400_0000 | 0x0800_0000)]).map_err(e)?.l().map_err(e)?;
        env.call_method(&b, "setContentIntent", "(Landroid/app/PendingIntent;)Landroid/app/Notification$Builder;", &[JValue::Object(&pi)]).map_err(e)?;
    }
    Ok(b)
}

fn post(env: &mut jni::JNIEnv, nm: &JObject, b: &JObject, id: i32) -> Result<(), String> {
    let e = |x: jni::errors::Error| x.to_string();
    let n = env.call_method(b, "build", "()Landroid/app/Notification;", &[]).map_err(e)?.l().map_err(e)?;
    env.call_method(nm, "notify", "(ILandroid/app/Notification;)V", &[JValue::Int(id), JValue::Object(&n)]).map_err(e)?;
    Ok(())
}

/// Bìa bài đang phát thu 320 px, RGBA (luồng nền, chỉ khi đổi bài).
fn cover_px(path: &str) -> Option<Vec<u8>> {
    let b = crate::library::cover::embedded_picture(std::path::Path::new(path))?;
    Some(image::load_from_memory(&b).ok()?.resize_to_fill(320, 320, image::imageops::FilterType::Triangle).to_rgba8().into_raw())
}

/// Nạp lớp Java bằng ClassLoader của app (luồng nền không tìm được lớp của app bằng find_class).
fn load_cb(env: &mut jni::JNIEnv, act: &JObject) -> Result<GlobalRef, String> {
    let e = |x: jni::errors::Error| x.to_string();
    let cl = env.call_method(act, "getClassLoader", "()Ljava/lang/ClassLoader;", &[]).map_err(e)?.l().map_err(e)?;
    let nm = env.new_string("com.justk.rs.MediaCb").map_err(e)?;
    let c = env.call_method(&cl, "loadClass", "(Ljava/lang/String;)Ljava/lang/Class;", &[JValue::Object(&nm)]);
    if env.exception_check().unwrap_or(false) { let _ = env.exception_clear(); return Err("không có lớp MediaCb".into()); }
    let c = c.map_err(e)?.l().map_err(e)?;
    env.new_global_ref(&c).map_err(e)
}
