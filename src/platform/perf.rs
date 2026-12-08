//! Thuộc: nền tảng / công cụ đo. Làm: đo CPU của app + thời gian mỗi khung hình (cập nhật + vẽ) + số khung / giây, hiện khung nhỏ góc dưới trái khi bấm Ctrl+Shift+P (tắt mặc định, không tốn gì khi tắt). Không làm: tối ưu (mỗi khu tự lo), ghi file.
use std::{sync::atomic::{AtomicU64, Ordering::Relaxed}, time::{Duration, Instant}};

static FRAMES: AtomicU64 = AtomicU64::new(0);
static UPD_US: AtomicU64 = AtomicU64::new(0);
static PAINT_US: AtomicU64 = AtomicU64::new(0);
static MAX_US: AtomicU64 = AtomicU64::new(0);

/// Runner gọi sau mỗi khung hình: `upd` = chạy giao diện (egui + app.update), `paint` = vẽ + swap.
pub fn frame(upd: Duration, paint: Duration) {
    FRAMES.fetch_add(1, Relaxed);
    UPD_US.fetch_add(upd.as_micros() as u64, Relaxed);
    PAINT_US.fetch_add(paint.as_micros() as u64, Relaxed);
    MAX_US.fetch_max((upd + paint).as_micros() as u64, Relaxed);
}

/// Thời gian CPU của tiến trình (đơn vị 100 ns) - cách cũ, chỉ dùng khi không đo được theo chu kỳ (hệ khác Windows x64).
#[allow(dead_code)]
fn cpu_time() -> u64 {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::{Foundation::FILETIME, System::Threading::{GetCurrentProcess, GetProcessTimes}};
        let z = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
        let (mut c, mut e, mut k, mut u) = (z, z, z, z);
        if GetProcessTimes(GetCurrentProcess(), &mut c, &mut e, &mut k, &mut u) != 0 {
            let f = |t: FILETIME| ((t.dwHighDateTime as u64) << 32) | t.dwLowDateTime as u64;
            return f(k) + f(u);
        }
    }
    0
}

// v0.5.0: GetProcessTimes tính theo "nhịp" 15 ms nên đo THIẾU nhiều khi luồng hay ngủ-thức (đo 5% trong khi Task Manager 20%). Đổi sang đếm CHU KỲ CPU (QueryProcessCycleTime / QueryThreadCycleTime) chia cho chu kỳ đồng hồ TSC cùng khoảng thời gian => số lõi đang bận, chính xác hơn.
#[cfg(all(windows, target_arch = "x86_64"))]
mod cyc {
    #[link(name = "kernel32")]
    extern "system" {
        fn QueryProcessCycleTime(h: isize, c: *mut u64) -> i32;
        fn QueryThreadCycleTime(h: isize, c: *mut u64) -> i32;
    }
    pub fn proc() -> u64 { let mut c = 0u64; unsafe { QueryProcessCycleTime(-1, &mut c); } c } // -1 = tiến trình hiện tại
    pub fn thread() -> u64 { let mut c = 0u64; unsafe { QueryThreadCycleTime(-2, &mut c); } c } // -2 = luồng hiện tại
    pub fn tsc() -> u64 { unsafe { core::arch::x86_64::_rdtsc() } }
}

#[derive(Clone, Copy, Default)]
struct Snap { p: u64, u: u64, t: u64 }
#[cfg(all(windows, target_arch = "x86_64"))]
fn snap() -> Snap { Snap { p: cyc::proc(), u: cyc::thread(), t: cyc::tsc() } }
#[cfg(not(all(windows, target_arch = "x86_64")))]
fn snap() -> Snap { Snap { p: cpu_time(), u: 0, t: 0 } }
/// Số lõi đang bận: (cả tiến trình, riêng luồng giao diện).
#[cfg(all(windows, target_arch = "x86_64"))]
fn busy(a: Snap, b: Snap, _dt: f64) -> (f64, f64) { let d = b.t.saturating_sub(a.t).max(1) as f64; (b.p.saturating_sub(a.p) as f64 / d, b.u.saturating_sub(a.u) as f64 / d) }
#[cfg(not(all(windows, target_arch = "x86_64")))]
fn busy(a: Snap, b: Snap, dt: f64) -> (f64, f64) { (b.p.saturating_sub(a.p) as f64 / (dt * 1e7), 0.0) }

pub struct Meter { pub on: bool, t0: Instant, s0: Snap, text: String }
impl Default for Meter { fn default() -> Self { Self { on: false, t0: Instant::now(), s0: Snap::default(), text: String::new() } } }

impl Meter {
    pub fn toggle(&mut self) { self.on = !self.on; self.t0 = Instant::now(); self.s0 = snap(); FRAMES.store(0, Relaxed); UPD_US.store(0, Relaxed); PAINT_US.store(0, Relaxed); MAX_US.store(0, Relaxed); self.text = "đang đo...".into(); }

    /// Vẽ khung đo; mỗi giây tính lại một lần.
    pub fn show(&mut self, ctx: &egui::Context) {
        let dt = self.t0.elapsed();
        if dt >= Duration::from_secs(1) {
            let cores = std::thread::available_parallelism().map_or(1, |n| n.get()) as f64;
            let s1 = snap();
            let (all, ui) = busy(self.s0, s1, dt.as_secs_f64());
            let (pct, ui_pct) = (all * 100.0 / cores, ui * 100.0 / cores); // % tổng như Task Manager
            let (n, u, p, m) = (FRAMES.swap(0, Relaxed), UPD_US.swap(0, Relaxed), PAINT_US.swap(0, Relaxed), MAX_US.swap(0, Relaxed));
            let nf = n.max(1) as f64;
            self.text = format!("CPU {:.1}% (giao diện {:.1}% + nền {:.1}%)\n{} khung/s, chậm nhất {:.1} ms\ngiao diện {:.1} ms + vẽ {:.1} ms", pct, ui_pct, (pct - ui_pct).max(0.0), n, m as f64 / 1000.0, u as f64 / nf / 1000.0, p as f64 / nf / 1000.0);
            self.t0 = Instant::now(); self.s0 = s1;
        }
        egui::Area::new(egui::Id::new("perf_meter")).anchor(egui::Align2::LEFT_BOTTOM, egui::vec2(8.0, -100.0)).order(egui::Order::Tooltip).show(ctx, |ui| {
            egui::Frame::new().fill(egui::Color32::from_black_alpha(190)).corner_radius(6.0).inner_margin(egui::Margin::symmetric(10, 6)).show(ui, |ui| {
                ui.label(egui::RichText::new(&self.text).color(egui::Color32::WHITE).size(12.0));
            });
        });
        ctx.request_repaint_after(Duration::from_secs(1)); // chỉ khi đang bật đo
    }
}
