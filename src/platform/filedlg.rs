//! Thuộc: nền tảng Windows. Làm: hộp chọn file ảnh của Windows, chạy ở luồng riêng để giao diện không đứng; trả đường dẫn qua kênh. Không làm: đọc / lưu ảnh (ui/artist/).
//! Dùng cho "Chọn ảnh từ máy…" của ảnh nghệ sĩ (app cũ cũng mở hộp chọn file của hệ điều hành).
use crossbeam_channel::Sender;
use std::path::PathBuf;

/// Mở hộp chọn ảnh; xong gửi Some(đường dẫn) hoặc None (bỏ qua) rồi đánh thức giao diện.
pub fn pick_image(tx: Sender<Option<PathBuf>>, ctx: egui::Context) {
    std::thread::spawn(move || { let _ = tx.send(run()); ctx.request_repaint(); });
}

#[cfg(windows)]
fn run() -> Option<PathBuf> { open("Ảnh (jpg, png, bmp)\0*.jpg;*.jpeg;*.png;*.bmp\0Tất cả tệp\0*.*\0\0", "Chọn ảnh nghệ sĩ\0") }

/// Chọn một file nhạc để so sánh.
pub fn pick_audio(tx: Sender<Option<PathBuf>>, ctx: egui::Context) {
    std::thread::spawn(move || {
        #[cfg(windows)]
        let r = open("Nhạc\0*.flac;*.wav;*.mp3;*.m4a;*.ogg\0Tất cả tệp\0*.*\0\0", "Chọn file để so sánh\0");
        #[cfg(not(windows))]
        let r = None;
        let _ = tx.send(r); ctx.request_repaint();
    });
}

#[cfg(windows)]
fn open(filter: &str, title: &str) -> Option<PathBuf> {
    use windows_sys::Win32::UI::Controls::Dialogs::{GetOpenFileNameW, OPENFILENAMEW};
    let filter: Vec<u16> = filter.encode_utf16().collect();
    let title: Vec<u16> = title.encode_utf16().collect();
    let mut buf = vec![0u16; 2048];
    let ok = unsafe {
        let mut o: OPENFILENAMEW = std::mem::zeroed();
        o.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
        o.lpstrFilter = filter.as_ptr();
        o.nFilterIndex = 1;
        o.lpstrFile = buf.as_mut_ptr();
        o.nMaxFile = buf.len() as u32;
        o.lpstrTitle = title.as_ptr();
        o.Flags = 0x0008 | 0x0800 | 0x1000 | 0x0008_0000; // NOCHANGEDIR | PATHMUSTEXIST | FILEMUSTEXIST | EXPLORER
        GetOpenFileNameW(&mut o) != 0
    };
    if !ok { return None; }
    let n = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    if n == 0 { return None; }
    use std::os::windows::ffi::OsStringExt;
    Some(PathBuf::from(std::ffi::OsString::from_wide(&buf[..n])))
}

#[cfg(not(windows))]
fn run() -> Option<PathBuf> { None }
