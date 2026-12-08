//! Thuộc: nền tảng Windows. Làm: Clipboard: đọc ảnh (DIB hoặc file ảnh đã copy), đọc chữ, ghi ảnh; nhận biết vừa bấm Ctrl+V (egui không báo khi clipboard chỉ có ảnh). Không làm: lưu / xử lý ảnh nghệ sĩ (library/artist_store.rs).
//! Hệ khác Windows: mọi hàm trả rỗng.
use std::path::PathBuf;

pub struct Rgba { pub w: u32, pub h: u32, pub px: Vec<u8> }

pub fn read_image() -> Option<Rgba> { imp::read_image() }
pub fn read_file() -> Option<PathBuf> { imp::read_file() }
pub fn read_text() -> Option<String> { imp::read_text() }
pub fn write_image(im: &Rgba) -> bool { imp::write_image(im) }
/// Ghi chữ (Unicode) vào clipboard. false nếu không mở được clipboard.
pub fn write_text(t: &str) -> bool { imp::write_text(t) }
/// true đúng một lần khi vừa bấm Ctrl+V (gọi mỗi khung hình khi cần theo dõi).
pub fn ctrl_v_pressed() -> bool { imp::ctrl_v_pressed() }

#[cfg(windows)]
mod imp {
    use super::Rgba;
    use std::{path::PathBuf, ptr::null_mut, sync::atomic::{AtomicBool, Ordering}, time::Duration};
    use windows_sys::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, GetClipboardData, IsClipboardFormatAvailable, OpenClipboard, SetClipboardData};
    use windows_sys::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock};
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;

    const CF_UNICODETEXT: u32 = 13;
    const CF_DIB: u32 = 8;
    const CF_HDROP: u32 = 15;
    const GMEM_MOVEABLE: u32 = 2;
    static PREV: AtomicBool = AtomicBool::new(false);

    struct Guard;
    impl Guard {
        fn open() -> Option<Guard> {
            for _ in 0..5 {
                if unsafe { OpenClipboard(null_mut()) } != 0 { return Some(Guard); }
                std::thread::sleep(Duration::from_millis(10));
            }
            None
        }
    }
    impl Drop for Guard { fn drop(&mut self) { unsafe { CloseClipboard(); } } }

    fn get_bytes(fmt: u32) -> Option<Vec<u8>> {
        let _g = Guard::open()?;
        unsafe {
            if IsClipboardFormatAvailable(fmt) == 0 { return None; }
            let h = GetClipboardData(fmt);
            if h.is_null() { return None; }
            let n = GlobalSize(h);
            let p = GlobalLock(h) as *const u8;
            if p.is_null() { return None; }
            let v = std::slice::from_raw_parts(p, n).to_vec();
            GlobalUnlock(h);
            Some(v)
        }
    }

    pub fn read_text() -> Option<String> {
        let b = get_bytes(CF_UNICODETEXT)?;
        let u: Vec<u16> = b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|&x| x != 0).collect();
        let s = String::from_utf16_lossy(&u);
        if s.trim().is_empty() { None } else { Some(s) }
    }

    pub fn read_file() -> Option<PathBuf> {
        use std::os::windows::ffi::OsStringExt;
        let b = get_bytes(CF_HDROP)?;
        if b.len() < 20 { return None; }
        let off = u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize;
        let wide = u32::from_le_bytes([b[16], b[17], b[18], b[19]]) != 0;
        if !wide || off >= b.len() { return None; }
        let u: Vec<u16> = b[off..].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|&x| x != 0).collect();
        if u.is_empty() { None } else { Some(PathBuf::from(std::ffi::OsString::from_wide(&u))) }
    }

    pub fn read_image() -> Option<Rgba> { decode_dib(&get_bytes(CF_DIB)?) }

    fn decode_dib(d: &[u8]) -> Option<Rgba> {
        if d.len() < 40 { return None; }
        let u = |o: usize| u32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]]);
        let hs = u(0) as usize;
        let (wi, hi) = (u(4) as i32, u(8) as i32);
        let bpp = u16::from_le_bytes([d[14], d[15]]);
        let (comp, clr) = (u(16), u(32) as usize);
        if hs < 40 || wi <= 0 || hi == 0 || (bpp != 24 && bpp != 32) || (comp != 0 && comp != 3) { return None; }
        let (w, h, top_down) = (wi as usize, hi.unsigned_abs() as usize, hi < 0);
        if w > 16384 || h > 16384 { return None; }
        let mut off = hs + clr * 4;
        if comp == 3 && hs == 40 { off += 12; }
        let bpx = (bpp / 8) as usize;
        let stride = (w * bpx + 3) / 4 * 4;
        if d.len() < off + stride * h { return None; }
        let mut px = vec![0u8; w * h * 4];
        let mut any_a = false;
        for y in 0..h {
            let sy = if top_down { y } else { h - 1 - y };
            let row = &d[off + sy * stride..];
            for x in 0..w {
                let (s, o) = (x * bpx, (y * w + x) * 4);
                px[o] = row[s + 2]; px[o + 1] = row[s + 1]; px[o + 2] = row[s];
                let a = if bpx == 4 { row[s + 3] } else { 255 };
                px[o + 3] = a;
                if a != 0 { any_a = true; }
            }
        }
        if !any_a { for i in 0..w * h { px[i * 4 + 3] = 255; } } // ảnh 32 bit không có kênh trong suốt thật
        Some(Rgba { w: w as u32, h: h as u32, px })
    }

    pub fn write_image(im: &Rgba) -> bool {
        let (w, h) = (im.w as usize, im.h as usize);
        if w == 0 || h == 0 || im.px.len() < w * h * 4 { return false; }
        let mut d: Vec<u8> = Vec::with_capacity(40 + w * h * 4);
        d.extend_from_slice(&40u32.to_le_bytes());
        d.extend_from_slice(&(w as i32).to_le_bytes());
        d.extend_from_slice(&(h as i32).to_le_bytes());
        d.extend_from_slice(&1u16.to_le_bytes());
        d.extend_from_slice(&32u16.to_le_bytes());
        d.extend_from_slice(&0u32.to_le_bytes());
        d.extend_from_slice(&((w * h * 4) as u32).to_le_bytes());
        d.extend_from_slice(&[0u8; 16]);
        for y in (0..h).rev() { // DIB lưu từ dòng dưới lên
            for x in 0..w { let o = (y * w + x) * 4; d.extend_from_slice(&[im.px[o + 2], im.px[o + 1], im.px[o], 255]); }
        }
        let Some(_g) = Guard::open() else { return false };
        unsafe {
            EmptyClipboard();
            let h = GlobalAlloc(GMEM_MOVEABLE, d.len());
            if h.is_null() { return false; }
            let p = GlobalLock(h) as *mut u8;
            if p.is_null() { return false; }
            std::ptr::copy_nonoverlapping(d.as_ptr(), p, d.len());
            GlobalUnlock(h);
            !SetClipboardData(CF_DIB, h).is_null()
        }
    }

    pub fn write_text(t: &str) -> bool {
        let w: Vec<u16> = t.encode_utf16().chain(std::iter::once(0)).collect();
        let bytes = w.len() * 2;
        let Some(_g) = Guard::open() else { return false };
        unsafe {
            EmptyClipboard();
            let h = GlobalAlloc(GMEM_MOVEABLE, bytes);
            if h.is_null() { return false; }
            let p = GlobalLock(h) as *mut u8;
            if p.is_null() { return false; }
            std::ptr::copy_nonoverlapping(w.as_ptr() as *const u8, p, bytes);
            GlobalUnlock(h);
            !SetClipboardData(CF_UNICODETEXT, h).is_null()
        }
    }

    pub fn ctrl_v_pressed() -> bool {
        let down = unsafe { GetAsyncKeyState(0x11) < 0 && GetAsyncKeyState(0x56) < 0 }; // VK_CONTROL, 'V'
        let was = PREV.swap(down, Ordering::Relaxed);
        down && !was
    }
}

#[cfg(not(windows))]
mod imp {
    use super::Rgba;
    use std::path::PathBuf;
    pub fn read_image() -> Option<Rgba> { None }
    pub fn read_file() -> Option<PathBuf> { None }
    pub fn read_text() -> Option<String> { None }
    pub fn write_image(_: &Rgba) -> bool { false }
    pub fn write_text(_: &str) -> bool { false }
    pub fn ctrl_v_pressed() -> bool { false }
}
