//! Thuộc: phát nhạc > đầu ra. Làm: WASAPI Exclusive thật (chiếm thiết bị phát MẶC ĐỊNH của Windows, chạy theo sự kiện): mở đúng tần số file, 2 kênh, thử lần lượt 24-bit / 16-bit / 32-bit / float; một luồng riêng kéo mẫu từ bộ trộn rodio (dynamic_mixer) rồi ghi ra thiết bị. Không làm: giải mã, EQ, ReplayGain (engine.rs, dsp.rs), chọn thiết bị theo tên (Exclusive dùng thiết bị mặc định).
//! Thư viện `windows` của Microsoft (MIT / Apache-2.0), cùng bản 0.54 mà cpal đã dùng. Mọi lỗi trả về Err để engine lùi về Shared, không làm chết app.
use rodio::{dynamic_mixer::{mixer, DynamicMixer, DynamicMixerController}, Sink};
use std::sync::{atomic::{AtomicBool, Ordering}, mpsc, Arc};
use std::time::Duration;
use windows::core::{GUID, PCSTR};
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Media::Audio::{eConsole, eRender, IAudioClient, IAudioRenderClient, IMMDeviceEnumerator, MMDeviceEnumerator, AUDCLNT_E_BUFFER_SIZE_NOT_ALIGNED, AUDCLNT_SHAREMODE_EXCLUSIVE, AUDCLNT_STREAMFLAGS_EVENTCALLBACK, WAVEFORMATEX, WAVEFORMATEXTENSIBLE};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_MULTITHREADED};
use windows::Win32::System::Threading::{CreateEventA, GetCurrentThread, SetThreadPriority, WaitForSingleObject, THREAD_PRIORITY_TIME_CRITICAL};

fn e<T: std::fmt::Display>(x: T) -> String { x.to_string() }

#[derive(Clone, Copy, PartialEq)]
enum Fmt { P24, P16, P32, F32 }
const FMTS: [Fmt; 4] = [Fmt::P24, Fmt::P16, Fmt::P32, Fmt::F32];

impl Fmt {
    fn name(self) -> &'static str { match self { Fmt::P24 => "24-bit", Fmt::P16 => "16-bit", Fmt::P32 => "32-bit", Fmt::F32 => "32-bit float" } }
    fn wave(self, rate: u32) -> WAVEFORMATEXTENSIBLE {
        let (bits, valid, float): (u16, u16, bool) = match self { Fmt::P24 => (32, 24, false), Fmt::P16 => (16, 16, false), Fmt::P32 => (32, 32, false), Fmt::F32 => (32, 32, true) };
        let block = bits / 8 * 2;
        // SAFETY: cấu trúc C thuần số, điền đủ các trường cần.
        unsafe {
            let mut w: WAVEFORMATEXTENSIBLE = std::mem::zeroed();
            w.Format.wFormatTag = 0xFFFE; // WAVE_FORMAT_EXTENSIBLE
            w.Format.nChannels = 2;
            w.Format.nSamplesPerSec = rate;
            w.Format.nAvgBytesPerSec = rate * block as u32;
            w.Format.nBlockAlign = block;
            w.Format.wBitsPerSample = bits;
            w.Format.cbSize = 22;
            w.Samples.wValidBitsPerSample = valid;
            w.dwChannelMask = 3;
            w.SubFormat = GUID::from_u128(if float { 0x00000003_0000_0010_8000_00aa00389b71 } else { 0x00000001_0000_0010_8000_00aa00389b71 });
            w
        }
    }
}

struct Dev { client: IAudioClient, rc: IAudioRenderClient, ev: HANDLE, frames: u32, fmt: Fmt }

/// Mở thiết bị mặc định ở chế độ Exclusive, thử từng định dạng cho tới khi được.
unsafe fn init(rate: u32) -> Result<Dev, String> {
    let en: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).map_err(e)?;
    let dev = en.GetDefaultAudioEndpoint(eRender, eConsole).map_err(e)?;
    let mut last = format!("thiết bị không nhận {rate} Hz ở chế độ Exclusive");
    for fmt in FMTS {
        let wf = fmt.wave(rate);
        let p = &wf as *const WAVEFORMATEXTENSIBLE as *const WAVEFORMATEX;
        let mut client: IAudioClient = dev.Activate(CLSCTX_ALL, None).map_err(e)?;
        if !client.IsFormatSupported(AUDCLNT_SHAREMODE_EXCLUSIVE, p, None).is_ok() { continue; }
        let (mut def, mut min) = (0i64, 0i64);
        client.GetDevicePeriod(Some(&mut def), Some(&mut min)).map_err(e)?;
        let ev = CreateEventA(None, false, false, PCSTR::null()).map_err(e)?;
        let mut res = client.Initialize(AUDCLNT_SHAREMODE_EXCLUSIVE, AUDCLNT_STREAMFLAGS_EVENTCALLBACK, def, def, p, None);
        if let Err(er) = &res {
            if er.code() == AUDCLNT_E_BUFFER_SIZE_NOT_ALIGNED {
                // Windows đòi bộ đệm khớp biên: lấy cỡ bộ đệm được phép rồi mở lại thiết bị.
                let frames = client.GetBufferSize().map_err(e)?;
                let dur = (10_000_000.0 / rate as f64 * frames as f64 + 0.5) as i64;
                client = dev.Activate(CLSCTX_ALL, None).map_err(e)?;
                res = client.Initialize(AUDCLNT_SHAREMODE_EXCLUSIVE, AUDCLNT_STREAMFLAGS_EVENTCALLBACK, dur, dur, p, None);
            }
        }
        if let Err(er) = res { last = e(er); let _ = CloseHandle(ev); continue; }
        client.SetEventHandle(ev).map_err(e)?;
        let frames = client.GetBufferSize().map_err(e)?;
        let rc: IAudioRenderClient = client.GetService().map_err(e)?;
        return Ok(Dev { client, rc, ev, frames, fmt });
    }
    Err(last)
}

/// Ghi một bộ đệm đầy mẫu từ bộ trộn ra thiết bị.
unsafe fn fill(d: &Dev, mix: &mut DynamicMixer<f32>) -> Result<(), String> {
    let p = d.rc.GetBuffer(d.frames).map_err(e)?;
    let n = d.frames as usize * 2;
    let mut next = || mix.next().unwrap_or(0.0).clamp(-1.0, 1.0);
    match d.fmt {
        Fmt::P24 => { let b = std::slice::from_raw_parts_mut(p as *mut i32, n); for x in b { *x = ((next() * 8_388_607.0) as i32) << 8; } }
        Fmt::P32 => { let b = std::slice::from_raw_parts_mut(p as *mut i32, n); for x in b { *x = (next() as f64 * 2_147_483_647.0) as i32; } }
        Fmt::P16 => { let b = std::slice::from_raw_parts_mut(p as *mut i16, n); for x in b { *x = (next() * 32_767.0) as i16; } }
        Fmt::F32 => { let b = std::slice::from_raw_parts_mut(p as *mut f32, n); for x in b { *x = next(); } }
    }
    d.rc.ReleaseBuffer(d.frames, 0).map_err(e)
}

fn render(rate: u32, mut mix: DynamicMixer<f32>, stop: Arc<AtomicBool>, tx: mpsc::Sender<Result<String, String>>) {
    // SAFETY: gọi COM / WASAPI đúng thứ tự; mọi giao diện COM sống và chết trong hàm này (trước CoUninitialize).
    unsafe {
        if CoInitializeEx(None, COINIT_MULTITHREADED).is_err() { let _ = tx.send(Err("không khởi tạo được COM".into())); return; }
        {
            match init(rate) {
                Err(m) => { let _ = tx.send(Err(m)); }
                Ok(d) => {
                    let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_TIME_CRITICAL);
                    if let Err(m) = fill(&d, &mut mix).and_then(|_| d.client.Start().map_err(e)) { let _ = tx.send(Err(m)); }
                    else {
                        let _ = tx.send(Ok(format!("{} Hz, {}", rate, d.fmt.name())));
                        while !stop.load(Ordering::Relaxed) {
                            let r = WaitForSingleObject(d.ev, 200);
                            if stop.load(Ordering::Relaxed) { break; }
                            if r.0 == 0 { if fill(&d, &mut mix).is_err() { break; } } else if r.0 != 0x102 { break; } // 0x102 = hết giờ chờ, chờ tiếp
                        }
                        let _ = d.client.Stop();
                    }
                    let _ = CloseHandle(d.ev);
                }
            }
        }
        CoUninitialize();
    }
}

/// Đầu ra Exclusive đang mở. `sink()` cho Sink mới nối vào bộ trộn; thả (Drop) thì trả thiết bị lại cho Windows.
pub struct XOut { pub rate: u32, pub desc: String, ctrl: Arc<DynamicMixerController<f32>>, stop: Arc<AtomicBool>, th: Option<std::thread::JoinHandle<()>> }

impl XOut {
    pub fn sink(&self) -> Sink { let (s, q) = Sink::new_idle(); self.ctrl.add(q); s }
}

impl Drop for XOut {
    fn drop(&mut self) { self.stop.store(true, Ordering::Relaxed); if let Some(t) = self.th.take() { let _ = t.join(); } }
}

/// Mở Exclusive ở tần số `rate` (Hz). Lỗi (thiết bị bận, không hỗ trợ...) trả về lý do ngắn.
pub fn open(rate: u32) -> Result<XOut, String> {
    let (ctrl, mix) = mixer::<f32>(2, rate);
    let stop = Arc::new(AtomicBool::new(false));
    let (tx, rx) = mpsc::channel();
    let s2 = stop.clone();
    let th = std::thread::spawn(move || { let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| render(rate, mix, s2, tx))); });
    match rx.recv_timeout(Duration::from_secs(4)) {
        Ok(Ok(desc)) => Ok(XOut { rate, desc, ctrl, stop, th: Some(th) }),
        Ok(Err(m)) => { stop.store(true, Ordering::Relaxed); let _ = th.join(); Err(m) }
        Err(_) => { stop.store(true, Ordering::Relaxed); Err("hết thời gian chờ mở thiết bị".into()) }
    }
}
