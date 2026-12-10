//! Thuộc: phím media. Làm: nhận phím Phát / Tạm dừng / Bài kế / Bài trước của bàn phím và ô điều khiển media Windows (souvlaki, luồng riêng), hiện tên bài. Không làm: điều khiển phát (app.rs, player.rs), vẽ.
//! Nguồn: chỉnh từ MotlySCL desktop/src/audio/media_keys.rs (GPL-3.0, v1.7.1): bỏ phần chạy nền không cửa sổ, đổi tên, rút gọn.
use crossbeam_channel::Sender;
use std::sync::Arc;

#[derive(Debug, Clone)]
pub enum MediaAction { Play, Pause, Toggle, Next, Prev, SeekTo(f64), Show, ToggleWindow, Quit } // 3 cuối do khay hệ thống gửi

#[cfg_attr(not(windows), allow(dead_code))]
enum MediaCmd { Meta { title: String, artist: String, dur: f64 }, State { playing: bool, pos: f64 } }

pub struct MediaController { tx: Option<std::sync::mpsc::Sender<MediaCmd>> }

#[cfg(windows)]
fn safe_secs(s: f64) -> f64 { if s.is_finite() { s.clamp(0.0, 86_400.0) } else { 0.0 } }

impl MediaController {
    /// `hwnd` = tay cầm cửa sổ (0 = không có); `wake` được gọi khi có phím bấm để đánh thức vòng lặp cửa sổ.
    #[cfg(windows)]
    pub fn start(hwnd: usize, action_tx: Sender<MediaAction>, wake: Arc<dyn Fn() + Send + Sync>) -> Self {
        use souvlaki::{MediaControlEvent, MediaControls, MediaMetadata, MediaPlayback, MediaPosition, PlatformConfig};
        use std::time::Duration;
        use windows_sys::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};
        if hwnd == 0 { return Self { tx: None }; }
        let (cmd_tx, cmd_rx) = std::sync::mpsc::channel::<MediaCmd>();
        let spawned = std::thread::Builder::new().name("media-controls".into()).spawn(move || {
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
                let hr = unsafe { CoInitializeEx(std::ptr::null(), COINIT_MULTITHREADED as u32) };
                let config = PlatformConfig { display_name: "just.k", dbus_name: "justk_rs", hwnd: Some(hwnd as *mut std::ffi::c_void) };
                if let Ok(mut controls) = MediaControls::new(config) {
                    let _ = controls.attach(move |ev: MediaControlEvent| {
                        let a = match ev {
                            MediaControlEvent::Play => Some(MediaAction::Play),
                            MediaControlEvent::Pause => Some(MediaAction::Pause),
                            MediaControlEvent::Toggle => Some(MediaAction::Toggle),
                            MediaControlEvent::Next => Some(MediaAction::Next),
                            MediaControlEvent::Previous => Some(MediaAction::Prev),
                            MediaControlEvent::SetPosition(MediaPosition(d)) => Some(MediaAction::SeekTo(d.as_secs_f64())),
                            _ => None,
                        };
                        if let Some(a) = a { let _ = action_tx.send(a); wake(); }
                    });
                    while let Ok(cmd) = cmd_rx.recv() {
                        match cmd {
                            MediaCmd::Meta { title, artist, dur } => {
                                let d = safe_secs(dur);
                                let _ = controls.set_metadata(MediaMetadata { title: Some(&title), artist: Some(&artist), duration: (d > 0.0).then(|| Duration::from_secs_f64(d)), ..Default::default() });
                            }
                            MediaCmd::State { playing, pos } => {
                                let progress = Some(MediaPosition(Duration::from_secs_f64(safe_secs(pos))));
                                let _ = controls.set_playback(if playing { MediaPlayback::Playing { progress } } else { MediaPlayback::Paused { progress } });
                            }
                        }
                    }
                }
                if hr >= 0 { unsafe { CoUninitialize(); } }
            }));
        });
        Self { tx: if spawned.is_ok() { Some(cmd_tx) } else { None } }
    }
    #[cfg(not(windows))]
    pub fn start(_hwnd: usize, _action_tx: Sender<MediaAction>, _wake: Arc<dyn Fn() + Send + Sync>) -> Self {
        #[cfg(target_os = "android")]
        crate::platform::notify::set_ctl(_action_tx, _wake); // v1.2.10: nút trên màn hình khóa gửi về đây
        Self { tx: None }
    }

    pub fn set_metadata(&self, title: &str, artist: &str, dur: f64) {
        if let Some(t) = &self.tx { let _ = t.send(MediaCmd::Meta { title: title.to_string(), artist: artist.to_string(), dur }); }
    }
    pub fn set_playback(&self, playing: bool, pos: f64) {
        if let Some(t) = &self.tx { let _ = t.send(MediaCmd::State { playing, pos }); }
    }
}
