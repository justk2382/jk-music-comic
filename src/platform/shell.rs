//! Thuộc: nền tảng Windows. Làm: mở File Explorer tại file; chuyển file vào Thùng rác (recycle); mở địa chỉ web bằng trình duyệt mặc định (COMIC); bo góc cửa sổ không viền (Windows 11, qua DWM). Không làm: logic nhạc / giao diện.
use std::path::Path;

/// Mở địa chỉ https bằng trình duyệt mặc định (Windows). Chỉ nhận địa chỉ bắt đầu bằng https://.
pub fn open_url(url: &str) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        if url.starts_with("https://") && !url.contains(['"', ' ', '&', '^', '|', '<', '>']) { let _ = std::process::Command::new("explorer").raw_arg(format!("\"{url}\"")).spawn(); }
    }
    #[cfg(not(windows))]
    { let _ = url; }
}

/// Mở thư mục chứa file và chọn sẵn file đó (Windows). Hệ khác: không làm gì.
pub fn reveal(path: &Path) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("explorer").raw_arg(format!("/select,\"{}\"", path.display())).spawn();
    }
    #[cfg(not(windows))]
    { let _ = path; }
}

/// Hạ luồng hiện tại xuống mức nền của Windows (CPU, ổ đĩa, bộ nhớ ưu tiên thấp nhất): dùng cho luồng soi phổ. Hệ khác: không làm gì.
pub fn low_priority() {
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::Threading::{GetCurrentThread, SetThreadPriority};
        unsafe { SetThreadPriority(GetCurrentThread(), 0x0001_0000); } // 0x10000 = THREAD_MODE_BACKGROUND_BEGIN
    }
}

/// Đặt luồng hiện tại ở mức ưu tiên "dưới thường" (giao diện và nhạc được ưu tiên hơn; khác low_priority: không hạ ưu tiên ổ đĩa / mạng). Dùng cho luồng giải mã bìa COMIC. Hệ khác: không làm gì.
pub fn below_normal() {
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::Threading::{GetCurrentThread, SetThreadPriority};
        unsafe { SetThreadPriority(GetCurrentThread(), -1); } // THREAD_PRIORITY_BELOW_NORMAL
    }
}

/// Trả luồng hiện tại về mức thường (kết thúc chế độ nền): dùng khi người dùng đang CHỜ kết quả soi phổ (bấm xem). Hệ khác: không làm gì.
pub fn normal_priority() {
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::Threading::{GetCurrentThread, SetThreadPriority};
        unsafe { SetThreadPriority(GetCurrentThread(), 0x0002_0000); } // 0x20000 = THREAD_MODE_BACKGROUND_END
    }
}

/// Thu gọn working set của app (trả RAM nhàn rỗi cho hệ điều hành; trang cần lại sẽ nạp lại khi dùng). Gọi sau khi ẩn / thu nhỏ một lúc. Hệ khác: không làm gì.
pub fn trim_memory() {
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::{ProcessStatus::K32EmptyWorkingSet, Threading::GetCurrentProcess};
        unsafe { let _ = K32EmptyWorkingSet(GetCurrentProcess()); } // cách của MotlySCL: xả trang nhàn rỗi, gọi MỘT lần sau khi ẩn
    }
}

/// Windows 11 build >= 22621 mới có Mica (app cũ win_backdrop.py: cùng điều kiện). Khác thì false -> nền xám đặc như cũ.
pub fn mica_supported() -> bool {
    #[cfg(windows)]
    {
        #[repr(C)]
        struct OsVer { size: u32, major: u32, minor: u32, build: u32, platform: u32, csd: [u16; 128] }
        #[link(name = "ntdll")]
        extern "system" { fn RtlGetVersion(v: *mut OsVer) -> i32; }
        let mut v = OsVer { size: std::mem::size_of::<OsVer>() as u32, major: 0, minor: 0, build: 0, platform: 0, csd: [0; 128] };
        unsafe { RtlGetVersion(&mut v) == 0 && v.major >= 10 && v.build >= 22621 }
    }
    #[cfg(not(windows))]
    { false }
}

/// Bật Mica cho cửa sổ (trình tự như app cũ win_backdrop.py): chế độ sáng, nền hệ thống kiểu MAINWINDOW (2), kéo khung DWM ra toàn cửa sổ. Trả về true nếu thành công; lỗi thì false (app dùng nền đặc).
pub fn enable_mica(hwnd: usize) -> bool {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
        #[link(name = "dwmapi")]
        extern "system" { fn DwmExtendFrameIntoClientArea(hwnd: *mut std::ffi::c_void, m: *const Margins) -> i32; } // windows-sys 0.59 không có hàm này trong mô-đun Dwm: khai báo tay
        if hwnd == 0 { return false; }
        #[repr(C)]
        struct Margins { l: i32, r: i32, t: i32, b: i32 }
        let dark: u32 = 0; // DWMWA_USE_IMMERSIVE_DARK_MODE = 0 (Mica sáng)
        let kind: u32 = 3; // DWMSBT_TRANSIENTWINDOW (Acrylic, như kiểu Kính trong suốt của app cũ: mờ hình nền VÀ cửa sổ phía sau); lỗi thì lùi Mica (2)
        let m = Margins { l: -1, r: -1, t: -1, b: -1 };
        unsafe {
            DwmSetWindowAttribute(hwnd as _, 20, &dark as *const u32 as *const std::ffi::c_void, 4);
            if DwmSetWindowAttribute(hwnd as _, 38, &kind as *const u32 as *const std::ffi::c_void, 4) != 0 { // 38 = DWMWA_SYSTEMBACKDROP_TYPE
                let k2: u32 = 2;
                if DwmSetWindowAttribute(hwnd as _, 38, &k2 as *const u32 as *const std::ffi::c_void, 4) != 0 { return false; }
            }
            DwmExtendFrameIntoClientArea(hwnd as *mut std::ffi::c_void, &m as *const Margins) == 0
        }
    }
    #[cfg(not(windows))]
    { let _ = hwnd; false }
}

/// Phóng to / khôi phục cửa sổ trực tiếp bằng Windows (ShowWindow). Trả về false nếu không làm được (hệ khác): người gọi dùng winit.
pub fn toggle_max(hwnd: usize) -> bool {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{IsZoomed, ShowWindow};
        if hwnd == 0 { return false; }
        unsafe { let z = IsZoomed(hwnd as _) != 0; ShowWindow(hwnd as _, if z { 9 } else { 3 }); } // 9 = SW_RESTORE, 3 = SW_MAXIMIZE
        true
    }
    #[cfg(not(windows))]
    { let _ = hwnd; false }
}

/// Bỏ nút hệ thống (thu nhỏ / phóng to / đóng) mà DWM vẽ đè lên thanh tab khi khung Mica / Acrylic được kéo ra toàn cửa sổ (nút giả mờ chồng lên nút của app). Gỡ kiểu WS_SYSMENU; gọi lại mỗi lần đổi cỡ vì Windows / winit đặt lại kiểu này khi phóng to (nút hệ thống chồng lên nút app). Chưa xác minh trên máy người dùng.
pub fn hide_sys_buttons(hwnd: usize) {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{GetWindowLongPtrW, SetWindowLongPtrW, SetWindowPos};
        if hwnd == 0 { return; }
        unsafe {
            let st = GetWindowLongPtrW(hwnd as _, -16); // GWL_STYLE
            if st & 0x0008_0000 == 0 { return; } // đã bỏ rồi: không làm lại (tránh vòng lặp WM_SIZE)
            SetWindowLongPtrW(hwnd as _, -16, st & !0x0008_0000); // bỏ WS_SYSMENU
            SetWindowPos(hwnd as _, std::ptr::null_mut(), 0, 0, 0, 0, 0x0001 | 0x0002 | 0x0004 | 0x0020); // NOSIZE | NOMOVE | NOZORDER | FRAMECHANGED
        }
    }
    #[cfg(not(windows))]
    { let _ = hwnd; }
}

/// Bo góc cửa sổ không viền như app cũ (Windows 11; Windows 10 bỏ qua, không lỗi). `hwnd` = 0 thì không làm gì.
pub fn round_corners(hwnd: usize) {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
        if hwnd == 0 { return; }
        let pref: u32 = 2; // DWMWCP_ROUND
        unsafe { DwmSetWindowAttribute(hwnd as _, 33, &pref as *const u32 as *const std::ffi::c_void, 4); } // 33 = DWMWA_WINDOW_CORNER_PREFERENCE
    }
    #[cfg(not(windows))]
    { let _ = hwnd; }
}

/// Chuyển file vào Thùng rác Windows (khôi phục được). Hệ khác: báo lỗi, không xóa.
pub fn recycle(path: &Path) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::UI::Shell::{SHFileOperationW, SHFILEOPSTRUCTW};
        let mut from: Vec<u16> = path.as_os_str().encode_wide().collect();
        from.extend([0u16, 0u16]); // chuỗi kết thúc bằng hai số 0
        let mut op: SHFILEOPSTRUCTW = unsafe { std::mem::zeroed() };
        op.wFunc = 3; // FO_DELETE
        op.pFrom = from.as_ptr();
        op.fFlags = (0x0040 | 0x0010 | 0x0004 | 0x0400) as _; // ALLOWUNDO | NOCONFIRMATION | SILENT | NOERRORUI
        let r = unsafe { SHFileOperationW(&mut op) };
        if r == 0 && op.fAnyOperationsAborted == 0 { Ok(()) } else { Err(format!("Không chuyển được vào Thùng rác (mã {r})")) }
    }
    #[cfg(not(windows))]
    { let _ = path; Err("Chỉ hỗ trợ trên Windows".into()) }
}
