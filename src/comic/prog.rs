//! Thuộc: COMIC > tiến độ tải. Làm: đếm bước đã xong / tổng bước của một lần tải để giao diện hiện "Đang tải… 40%" (LIST = Khám phá, FOL = Theo dõi, DET = cửa sổ truyện). Không làm: mạng, vẽ.
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

pub struct Prog { done: AtomicU32, total: AtomicU32 }

impl Prog {
    const fn new() -> Self { Self { done: AtomicU32::new(0), total: AtomicU32::new(0) } }
    /// Bắt đầu một lần tải gồm `total` bước.
    pub fn begin(&self, total: u32) { self.done.store(0, Relaxed); self.total.store(total.max(1), Relaxed); }
    /// Xong thêm một bước.
    pub fn step(&self) { self.done.fetch_add(1, Relaxed); }
    /// Phần trăm 0-100 (tối đa 99 cho tới khi nơi gọi tắt chữ Đang tải).
    pub fn pct(&self) -> u32 { let t = self.total.load(Relaxed).max(1); (self.done.load(Relaxed) * 100 / t).min(99) }
    /// Chữ hiện trên viên thuốc / khung: "Đang tải… 40%".
    pub fn label(&self) -> String { format!("Đang tải… {}%", self.pct()) }
}

pub static LIST: Prog = Prog::new();
pub static FOL: Prog = Prog::new();
pub static DET: Prog = Prog::new();
