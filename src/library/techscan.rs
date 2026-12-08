//! Thuộc: Thư viện nhạc. Làm: sau khi quét / thêm nhạc, soi MỘT lần các bài chưa có Cutoff / DR / RG và nhớ vào techcache.json (luồng mức nền Windows, nghỉ theo hệ số trong analyze.rs); bài đã nhớ (file chưa đổi) thì bỏ qua, không soi lại; báo tiến độ để thanh tab hiện "Quét thông số x/y". Không làm: soi phổ chi tiết (audio/analyze.rs), hiển thị (ui/common/tabbar.rs).
use crate::library::techcache::TechCache;
use crossbeam_channel::Receiver;
use std::{path::PathBuf, sync::{atomic::{AtomicBool, AtomicUsize, Ordering}, Arc}, time::Duration};

/// Tiến độ dùng chung giữa luồng quét và giao diện.
#[derive(Default)]
pub struct Progress { pub done: AtomicUsize, pub total: AtomicUsize, pub stop: AtomicBool, pub fin: AtomicBool }
impl Progress {
    /// (đã soi, tổng cần soi) khi còn đang quét; None khi xong / dừng.
    pub fn get(&self) -> Option<(usize, usize)> {
        if self.fin.load(Ordering::Relaxed) || self.stop.load(Ordering::Relaxed) { return None; }
        Some((self.done.load(Ordering::Relaxed), self.total.load(Ordering::Relaxed)))
    }
}

/// Chạy luồng nền; mỗi lần ghi đĩa (và khi xong) gửi một tín hiệu để giao diện nạp lại.
pub fn spawn(paths: Vec<PathBuf>, ctx: egui::Context) -> (Receiver<()>, Arc<Progress>) {
    let (tx, rx) = crossbeam_channel::unbounded();
    let pg = Arc::new(Progress::default());
    let pg2 = pg.clone();
    std::thread::spawn(move || {
        crate::platform::shell::low_priority();
        let mut c = TechCache::load();
        let todo: Vec<PathBuf> = paths.into_iter().filter(|p| !c.has(p) || !crate::library::speccache::has(p)).collect();
        pg2.total.store(todo.len(), Ordering::Relaxed);
        let mut n = 0;
        for p in todo {
            if pg2.stop.load(Ordering::Relaxed) { break; }
            let rep = std::panic::catch_unwind(|| crate::library::speccache::analyze_cached(&p, false, true));
            if let Ok(r) = rep { c.put(&p, &r); n += 1; }
            let d = pg2.done.fetch_add(1, Ordering::Relaxed) + 1;
            std::thread::sleep(Duration::from_millis(20));
            if n >= 25 { c.save_now(); n = 0; let _ = tx.send(()); }
            if d % 3 == 0 { ctx.request_repaint(); }
        }
        c.save_now();
        pg2.fin.store(true, Ordering::Relaxed);
        let _ = tx.send(());
        ctx.request_repaint();
    });
    (rx, pg)
}
