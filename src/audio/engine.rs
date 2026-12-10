//! Thuộc: phát nhạc. Làm: luồng âm thanh riêng (rodio), nhận lệnh, nối sẵn bài kế (Gapless) hoặc chồng bài (Crossfade, báo đổi bài ngay khi nghe bài mới rõ hơn bài cũ), đổi thiết bị phát ngay khi đang nghe, báo vị trí 4 lần/giây khi đang phát. Không làm: danh sách bài, giao diện (player.rs, ui/).
use crossbeam_channel::{unbounded, Receiver, Sender};
use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink, Source};
use super::{dsp::{self, EqShared, EqSource}, symsrc, wasapi_x};
use std::sync::Arc;
use std::{fs::File, io::BufReader, time::Instant, panic::{catch_unwind, AssertUnwindSafe}, path::{Path, PathBuf}, thread, time::Duration};

pub enum Cmd { Mode(bool), Play(PathBuf), Pause, Resume, Stop, Seek(f32), Volume(f32), Device(String), Eq(bool, [i32; 10], i32), Feed(bool), ReplayGain(dsp::RgCfg), Preload(PathBuf), Cross(PathBuf, f32) }
pub enum Evt { Note(String), Pos(f32), Ended, Advanced, Error(String) }

/// Giải mã file và nối vào Sink (nguồn bọc EQ). rodio thử trước; lỗi / panic thì dùng symphonia trực tiếp (symsrc.rs).
fn append_src(s: &Sink, path: &Path, eq: &Arc<EqShared>) -> Result<(), String> { append_from(s, path, eq, Duration::ZERO) }

/// Như append_src nhưng bỏ qua `skip` đầu bài (tua dự phòng cho file mà tua trực tiếp không được).
fn append_from(s: &Sink, path: &Path, eq: &Arc<EqShared>, skip: Duration) -> Result<(), String> {
    let (file, skip) = if !skip.is_zero() && crate::library::gdrive::fast_seek(path) { // MP3 Drive: tua bằng cách mở từ giữa file
        match crate::library::gdrive::open_media_seek(path, skip.as_secs_f32()) { Ok(f) => (f, Duration::ZERO), Err(_) => (crate::library::gdrive::open_media(path, false).map_err(|e| format!("Không mở được file: {e}"))?, skip) }
    } else { (crate::library::gdrive::open_media(path, false).map_err(|e| format!("Không mở được file: {e}"))?, skip) };
    // rodio có thể panic khi mở một số file (B8.5): bắt lại để file lỗi không làm chết luồng âm thanh.
    let first = catch_unwind(AssertUnwindSafe(|| Decoder::new(BufReader::new(file))));
    match first {
        Ok(Ok(d)) => { if skip.is_zero() { s.append(EqSource::new(d, eq.clone())); } else { s.append(EqSource::new(d.skip_duration(skip), eq.clone())); } Ok(()) }
        _ => {
            let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("?").to_lowercase();
            match catch_unwind(AssertUnwindSafe(|| symsrc::open(path))) {
                Ok(Ok(src)) => { if skip.is_zero() { s.append(EqSource::new(src, eq.clone())); } else { s.append(EqSource::new(src.skip_duration(skip), eq.clone())); } Ok(()) }
                Ok(Err(e)) => Err(format!("Không giải mã được file .{ext}: {e}")),
                Err(_) => Err(format!("File .{ext} này làm bộ giải mã bị lỗi, đã bỏ qua")),
            }
        }
    }
}

/// Tên các thiết bị phát (cpal). Gọi khi mở Cài đặt, không gọi mỗi khung.
pub fn output_devices() -> Vec<String> {
    use rodio::cpal::traits::{DeviceTrait, HostTrait};
    match rodio::cpal::default_host().output_devices() {
        Ok(it) => it.filter_map(|d| d.name().ok()).collect(),
        Err(_) => vec![],
    }
}

/// Mở luồng ra thiết bị theo tên; rỗng hoặc không thấy thì dùng thiết bị mặc định.
fn open_stream(dev: &str) -> Result<(OutputStream, OutputStreamHandle), String> {
    use rodio::cpal::traits::{DeviceTrait, HostTrait};
    if !dev.is_empty() {
        if let Ok(it) = rodio::cpal::default_host().output_devices() {
            for d in it {
                if d.name().map_or(false, |n| n == dev) {
                    if let Ok(s) = OutputStream::try_from_device(&d) { return Ok(s); }
                }
            }
        }
    }
    OutputStream::try_default().map_err(|e| e.to_string())
}

/// v0.8.15: đầu ra đang mở: Shared (rodio / cpal) hoặc Exclusive thật (wasapi_x.rs).
enum Out { Shared(OutputStream, OutputStreamHandle), X(wasapi_x::XOut), #[cfg(target_os = "android")] A(super::android_out::AOut) }
impl Out {
    fn sink(&self) -> Result<Sink, String> { match self { Out::Shared(_, h) => Sink::try_new(h).map_err(|e| e.to_string()), Out::X(x) => Ok(x.sink()), #[cfg(target_os = "android")] Out::A(a) => Ok(a.sink()) } }
    /// v1.2.17: Android đứng / chạy cả luồng ra (Dừng là tắt tiếng ngay). Máy tính không cần.
    fn hold(&self, _on: bool) { #[cfg(target_os = "android")] { if let Out::A(a) = self { a.hold(_on); } } }
    fn held(&self) -> bool { #[cfg(target_os = "android")] { if let Out::A(a) = self { return a.held(); } } false }
}

/// Tần số lấy mẫu của file (để mở Exclusive đúng tần số, không đổi mẫu). None nếu không đọc được.
fn file_rate(path: &Path) -> Option<u32> {
    catch_unwind(AssertUnwindSafe(|| { let f = File::open(path).ok()?; Decoder::new(BufReader::new(f)).ok().map(|d| d.sample_rate()) })).ok().flatten()
}

/// Mở đầu ra: `x` = muốn Exclusive. Không được thì lùi về Shared và báo bằng `note` (không phải lỗi, nhạc vẫn phát).
fn open_out(dev: &str, x: bool, rate: Option<u32>, note: &dyn Fn(String)) -> Result<Out, String> {
    if x {
        match wasapi_x::open(rate.unwrap_or(48_000)) {
            Ok(o) => { note(format!("Đang phát WASAPI Exclusive: {}", o.desc)); return Ok(Out::X(o)); }
            Err(m) => note(format!("Không mở được Exclusive ({m}), đang phát Shared.")),
        }
    } else { note(String::new()); }
    #[cfg(target_os = "android")]
    if let Ok(a) = super::android_out::open() { return Ok(Out::A(a)); }
    open_stream(dev).map(|(a, b)| Out::Shared(a, b))
}

/// Bài mới đang chồng vào bài cũ (Crossfade): Sink thứ hai, hệ số ReplayGain, giây đã chạy / tổng giây.
struct Fade { sink: Sink, gain: f32, prog: f32, secs: f32, path: PathBuf, sw: bool } // sw = đã qua nửa chặng: giao diện đã chuyển sang bài mới

/// Kết thúc chồng bài: đã chuyển (sw) thì bài mới thành bài chính; chưa chuyển (tua / đổi thiết bị giữa chừng) thì hủy bài mới.
fn settle_fade(fade: &mut Option<Fade>, sink: &mut Option<Sink>, gain: &mut f32, cur_path: &mut Option<PathBuf>, base: &mut f32, volume: f32) {
    if let Some(f) = fade.take() {
        if f.sw {
            if let Some(o) = sink.take() { o.stop(); }
            f.sink.set_volume(volume * f.gain);
            *gain = f.gain; *sink = Some(f.sink); *cur_path = Some(f.path); *base = 0.0;
        } else {
            f.sink.stop();
            if let Some(s) = sink.as_ref() { s.set_volume(volume * *gain); }
        }
    }
}

pub fn spawn(ctx: egui::Context) -> (Sender<Cmd>, Receiver<Evt>) {
    let (cmd_tx, cmd_rx) = unbounded::<Cmd>();
    let (evt_tx, evt_rx) = unbounded::<Evt>();
    thread::spawn(move || run(cmd_rx, evt_tx, ctx));
    (cmd_tx, evt_rx)
}

fn run(rx: Receiver<Cmd>, evt_tx: Sender<Evt>, ctx: egui::Context) {
    let mut stream: Option<Out> = None;
    let mut xmode = false; // v0.8.15: Exclusive (chế độ đầu ra 0 / 1)
    let mut sink: Option<Sink> = None;
    let mut volume = 0.8_f32;
    let mut playing = false;
    let mut dev = String::new();
    let eq = Arc::new(EqShared::new());
    let mut next_loaded = false; // đã nối sẵn bài kế vào Sink (Gapless)
    let mut rg = dsp::RgCfg { on: false, mode: 0, target: -18, pre: 0.0, clip: true }; // cài đặt ReplayGain
    let mut gain = 1.0_f32; // hệ số ReplayGain của bài đang phát
    let mut reopen = false;
    let mut fade: Option<Fade> = None; // Crossfade đang diễn ra
    let mut cur_path: Option<PathBuf> = None; // bài đang phát (để tua dự phòng)
    let mut next_path: Option<PathBuf> = None; // bài đã nối sẵn (Gapless)
    let mut base = 0.0_f32; // giây đã bỏ qua khi tua dự phòng (cộng vào vị trí báo)
    let mut last = Instant::now();
    let mut last_pos = Instant::now();
    let (mut wd_pos, mut wd_t) = (0.0_f32, Instant::now()); // v1.2.0: canh luồng âm thanh Android (tai nghe Bluetooth đổi đường ra)
    let send = |e: Evt| { let _ = evt_tx.send(e); ctx.request_repaint(); };
    loop {
        match rx.recv_timeout(Duration::from_millis(if fade.is_some() { 40 } else if next_loaded { 100 } else if playing { 250 } else { 2000 })) {
            Ok(Cmd::Play(path)) => {
                if let Some(s) = sink.take() { s.stop(); }
                if let Some(f) = fade.take() { f.sink.stop(); }
                playing = false; next_loaded = false; base = 0.0; cur_path = Some(path.clone());
                if reopen || stream.as_ref().map_or(false, |s| s.held()) { stream = None; reopen = false; } // đang đứng luồng: mở mới để không lọt tiếng bài cũ
                // đổi thiết bị: áp dụng từ bài này
                let fr = if xmode { file_rate(&path) } else { None };
                if let (Some(Out::X(x)), Some(r)) = (stream.as_ref(), fr) { if x.rate != r { stream = None; } } // Exclusive: đổi tần số thì mở lại thiết bị
                if stream.is_none() {
                    match open_out(&dev, xmode, fr, &|s| send(Evt::Note(s))) {
                        Ok(s) => stream = Some(s),
                        Err(e) => { send(Evt::Error(format!("Không mở được thiết bị âm thanh: {e}"))); continue; }
                    }
                }
                let out = match stream.as_ref() { Some(s) => s, None => continue };
                gain = dsp::replaygain_lin(&path, &rg);
                let res: Result<Sink, String> = out.sink().map_err(|e| format!("Lỗi phát: {e}")).and_then(|s| {
                    s.set_volume(volume * gain);
                    append_src(&s, &path, &eq)?;
                    Ok(s)
                });
                match res {
                    Ok(s) => { sink = Some(s); playing = true; send(Evt::Pos(0.0)); }
                    Err(m) => send(Evt::Error(m)),
                }
            }
            Ok(Cmd::Mode(x)) => { if x != xmode { xmode = x; reopen = true; } } // áp dụng từ bài kế tiếp (mở lại thiết bị)
            Ok(Cmd::Pause) => { if let Some(s) = &sink { s.pause(); playing = false; } if let Some(f) = &fade { f.sink.pause(); } if let Some(o) = &stream { o.hold(true); } }
            Ok(Cmd::Resume) => { if let Some(o) = &stream { o.hold(false); } if let Some(s) = &sink { s.play(); playing = true; } if let Some(f) = &fade { f.sink.play(); } }
            Ok(Cmd::Stop) => { if let Some(s) = sink.take() { s.stop(); } if let Some(f) = fade.take() { f.sink.stop(); } playing = false; next_loaded = false; }
            Ok(Cmd::Preload(path)) => {
                if let Some(s) = &sink { if !next_loaded && append_src(s, &path, &eq).is_ok() { next_loaded = true; next_path = Some(path.clone()); } }
            }
            Ok(Cmd::Cross(path, secs)) => {
                // Crossfade: mở Sink thứ hai cho bài kế (âm lượng 0) rồi tăng dần; lỗi thì bỏ qua, bài cũ hết thì Ended như thường.
                if fade.is_none() && !next_loaded && playing {
                    if let Some(h) = stream.as_ref() {
                        let g = dsp::replaygain_lin(&path, &rg);
                        if let Ok(ns) = h.sink() {
                            ns.set_volume(0.0);
                            if append_src(&ns, &path, &eq).is_ok() { fade = Some(Fade { sink: ns, gain: g, prog: 0.0, secs: secs.max(0.5), path: path.clone(), sw: false }); }
                        }
                    }
                }
            }
            Ok(Cmd::Seek(t)) => {
                settle_fade(&mut fade, &mut sink, &mut gain, &mut cur_path, &mut base, volume); // tua: bài mới đã nghe rõ thì giữ làm bài chính, chưa thì hủy chồng bài
                let t = t.max(0.0);
                if let Some(o) = &stream { o.hold(false); } // luồng phải chạy thì tua mới xong (đang đứng mà tua sẽ treo)
                let fast = sink.is_some() && cur_path.as_ref().map_or(false, |p| crate::library::gdrive::fast_seek(p)); // MP3 Drive: không tua trực tiếp (phải tải từ đầu), dùng nhánh mở lại bên dưới
                let stuck = stream.as_ref().map_or(false, |o| o.held()); // luồng không chạy lại được: không tua trực tiếp (tránh treo)
                let ok = !fast && !stuck && sink.as_ref().map_or(true, |s| s.try_seek(Duration::from_secs_f32(t)).is_ok());
                if ok { if sink.is_some() { base = 0.0; send(Evt::Pos(t)); } }
                else if let (Some(h), Some(p)) = (stream.as_ref(), cur_path.as_ref()) {
                    // Tua trực tiếp không được (hay gặp ở MP3 / file không có bảng tua): mở lại bài và bỏ qua đoạn đầu.
                    if let Ok(ns) = h.sink() {
                        ns.set_volume(volume * gain);
                        if append_from(&ns, p, &eq, Duration::from_secs_f32(t)).is_ok() {
                            if !playing { ns.pause(); }
                            if let Some(o) = sink.take() { o.stop(); }
                            sink = Some(ns); base = t; next_loaded = false;
                            send(Evt::Pos(t));
                        }
                    }
                }
                if !playing { if let Some(o) = &stream { o.hold(true); } }
            }
            Ok(Cmd::Device(n)) => {
                if n != dev {
                    dev = n;
                    let live = !xmode && sink.is_some() && cur_path.is_some(); // Exclusive dùng thiết bị mặc định: đổi thiết bị áp dụng từ bài sau
                    if !live { reopen = true; } // chưa có bài đang nghe: áp dụng từ bài sau
                    else {
                        // Đang nghe: chuyển sang thiết bị mới NGAY, giữ đúng bài, vị trí và trạng thái tạm dừng.
                        settle_fade(&mut fade, &mut sink, &mut gain, &mut cur_path, &mut base, volume);
                        let pos = base + sink.as_ref().map_or(0.0, |s| s.get_pos().as_secs_f32());
                        match open_out(&dev, false, None, &|s| send(Evt::Note(s))) {
                            Ok(ns) => {
                                let mut next_ok = false;
                                let built: Option<Sink> = cur_path.clone().and_then(|p| {
                                    let nsk = ns.sink().ok()?;
                                    nsk.pause();
                                    nsk.set_volume(volume * gain);
                                    append_from(&nsk, &p, &eq, Duration::from_secs_f32(pos)).ok()?;
                                    if next_loaded { if let Some(np) = &next_path { next_ok = append_src(&nsk, np, &eq).is_ok(); } } // nối lại bài kế đã nối sẵn (Gapless)
                                    if playing { nsk.play(); }
                                    Some(nsk)
                                });
                                match built {
                                    Some(nsk) => {
                                        if let Some(o) = sink.take() { o.stop(); }
                                        sink = Some(nsk); stream = Some(ns); base = pos; reopen = false;
                                        next_loaded = next_ok; if !next_ok { next_path = None; }
                                        send(Evt::Pos(pos));
                                    }
                                    None => { reopen = true; } // không chuyển được: vẫn nghe thiết bị cũ, áp dụng từ bài sau
                                }
                            }
                            Err(_) => { reopen = true; }
                        }
                    }
                }
            }
            Ok(Cmd::Volume(v)) => { volume = v; if let Some(s) = &sink { s.set_volume(v * gain); } }
            Ok(Cmd::Eq(on, g, pre)) => eq.set(on, g, pre),
            Ok(Cmd::Feed(b)) => eq.set_cf(b),
            Ok(Cmd::ReplayGain(c)) => rg = c,
            Err(crossbeam_channel::RecvTimeoutError::Timeout) => {}
            Err(crossbeam_channel::RecvTimeoutError::Disconnected) => break,
        }
        let now = Instant::now();
        let dt = now.duration_since(last).as_secs_f32();
        last = now;
        let mut fin = false;
        let mut half = false;
        if let Some(f) = fade.as_mut() {
            if playing { f.prog += dt; }
            let t = (f.prog / f.secs).min(1.0);
            if let Some(s) = &sink { s.set_volume(volume * gain * (1.0 - t)); }
            f.sink.set_volume(volume * f.gain * t);
            if !f.sw && t >= 0.5 { f.sw = true; half = true; } // qua nửa chặng: bài mới đã nghe rõ hơn bài cũ => báo đổi bài (ảnh bìa, tên bài) ngay
            fin = t >= 1.0 || sink.as_ref().map_or(true, |s| s.empty());
        }
        if half { if let Some(f) = fade.as_ref() { cur_path = Some(f.path.clone()); } send(Evt::Advanced); }
        if fin {
            let was_sw = fade.as_ref().map_or(true, |f| f.sw);
            if let Some(f) = fade.as_mut() { f.sw = true; }
            settle_fade(&mut fade, &mut sink, &mut gain, &mut cur_path, &mut base, volume);
            if !was_sw { send(Evt::Advanced); }
        }
        if playing {
            if let Some(s) = &sink {
                if s.empty() { sink = None; playing = false; send(Evt::Ended); }
                else {
                    if next_loaded && s.len() < 2 { next_loaded = false; cur_path = next_path.take(); base = 0.0; send(Evt::Advanced); } // Gapless: bài kế đã tự chạy tiếp
                    if fade.is_none() || last_pos.elapsed() >= Duration::from_millis(250) { last_pos = now; let pp = match fade.as_ref() { Some(f) if f.sw => f.sink.get_pos().as_secs_f32(), _ => base + s.get_pos().as_secs_f32() }; send(Evt::Pos(pp)); }
                }
            }
        }
        if !playing { wd_t = now; }
        else if cfg!(target_os = "android") && fade.is_none() && cur_path.is_some() {
            // Android: luồng âm thanh chết khi đổi đường ra (nối tai nghe Bluetooth): vị trí đứng yên mà không phải đang chờ tải mạng thì mở lại luồng, phát tiếp đúng vị trí
            let sp = sink.as_ref().map_or(0.0, |s| s.get_pos().as_secs_f32());
            if (sp - wd_pos).abs() > 0.05 || sink.is_none() || crate::library::gdrive::busy() { wd_pos = sp; wd_t = now; }
            else if now.duration_since(wd_t) > Duration::from_secs(4) {
                wd_t = now;
                let pos = base + sp;
                if let Ok(ns) = open_out(&dev, false, None, &|s| send(Evt::Note(s))) {
                    let built: Option<Sink> = cur_path.clone().and_then(|p| {
                        let nsk = ns.sink().ok()?;
                        nsk.pause();
                        nsk.set_volume(volume * gain);
                        append_from(&nsk, &p, &eq, Duration::from_secs_f32(pos)).ok()?;
                        nsk.play();
                        Some(nsk)
                    });
                    if let Some(nsk) = built {
                        if let Some(o) = sink.take() { o.stop(); }
                        sink = Some(nsk); stream = Some(ns); base = pos; wd_pos = 0.0; next_loaded = false; next_path = None;
                        send(Evt::Pos(pos));
                    }
                }
            }
        }
    }
}
