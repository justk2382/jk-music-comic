//! Thuộc: COMIC > đồng bộ PC <-> điện thoại. Làm: qua Worker của người dùng (/api/dsync, khóa liên kết), gộp chương đã đọc (hợp) và danh sách Theo dõi (bản đổi MỚI HƠN thắng, theo `fts`) giữa các máy đã liên kết, KHÔNG qua website. Chỉ nguồn Góc Truyện. Không làm: đồng bộ với website (comic/sync.rs), vẽ giao diện.
use super::{api::{self, Item}, cache, readstate, sync};
use crate::core::paths;
use crate::platform::link;
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, sync::atomic::{AtomicBool, Ordering::Relaxed}};

#[derive(Default, Serialize, Deserialize, PartialEq, Clone)]
struct Blob { #[serde(default)] fts: u64, #[serde(default)] fol: Vec<Item>, #[serde(default)] unf: Vec<String>, #[serde(default)] rd: HashMap<String, (String, Vec<String>)> }

fn file() -> std::path::PathBuf { paths::comic_dir().join("devsync_fts.txt") }
fn fts() -> u64 { std::fs::read_to_string(file()).ok().and_then(|s| s.trim().parse().ok()).unwrap_or(0) }
fn set_fts(v: u64) { let _ = std::fs::create_dir_all(paths::comic_dir()); let _ = std::fs::write(file(), v.to_string()); }
fn now_ms() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |t| t.as_millis() as u64) }

/// Ghi nhận danh sách Theo dõi của máy này vừa đổi (bật / tắt Theo dõi, website thêm / bớt truyện).
pub fn bump() { set_fts(now_ms()); }

static PEND: AtomicBool = AtomicBool::new(false);
/// Hẹn đồng bộ sau ~6 giây (nhiều lần gọi gộp làm một; chỉ khi đã liên kết). Gọi từ luồng bất kỳ.
pub fn kick() {
    if link::linked_key().is_none() || PEND.swap(true, Relaxed) { return; }
    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_secs(6));
        PEND.store(false, Relaxed);
        let _ = std::panic::catch_unwind(|| run());
    });
}

/// Kéo bản của máy kia, gộp vào máy này, đẩy bản gộp lên nếu khác. None = chưa liên kết / lỗi mạng; Some(true) = máy này có thay đổi (cần nạp lại danh sách). Gọi từ luồng nền.
pub fn run() -> Option<bool> {
    if super::src::cur() == super::src::Src::Hvn { return None; }
    let k = link::linked_key()?;
    let w = link::worker().ok()?;
    let url = format!("{w}/api/dsync?k={k}");
    let r = api::client().get(&url).timeout(std::time::Duration::from_secs(20)).send().ok()?;
    if !r.status().is_success() { return None; }
    let rem: Blob = serde_json::from_str(&r.text().ok()?).unwrap_or_default();
    let mut changed = readstate::merge_remote(&rem.rd);
    let (lf, rf) = (fts(), rem.fts);
    let (mut fol, mut unf, mut out) = (cache::follows_load(), sync::unf_load(), lf);
    if rf > lf {
        if lf == 0 { // máy này chưa từng đồng bộ: gộp, không mất truyện riêng của máy này
            let mut u = rem.fol.clone();
            for f in &fol { if !u.iter().any(|x| x.id == f.id) && !rem.unf.contains(&f.id) { u.push(f.clone()); } }
            for x in &rem.unf { if !unf.contains(x) { unf.push(x.clone()); } }
            fol = u; out = now_ms();
        } else { fol = rem.fol.clone(); unf = rem.unf.clone(); out = rf; }
        cache::follows_save(&fol); sync::unf_set(&unf); set_fts(out); changed = true;
    } else if lf == 0 && rf == 0 && !fol.is_empty() { out = now_ms(); set_fts(out); }
    let mine = Blob { fts: out, fol, unf, rd: readstate::export() };
    if mine != rem {
        if let Ok(t) = serde_json::to_string(&mine) { let _ = api::client().post(&url).header("Content-Type", "text/plain").body(t).timeout(std::time::Duration::from_secs(30)).send(); }
    }
    Some(changed)
}
