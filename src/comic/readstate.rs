//! Thuộc: COMIC > tiến độ đọc. Làm: nhớ chương ĐÃ ĐỌC ngay trong app (data/comic_cache/read_app.json, ghi nền) gộp với chương đã đọc kéo từ website (read_web.json), để chấm đỏ -> xám ở thẻ Theo dõi và chương đã đọc / chưa đọc ở cửa sổ truyện đổi NGAY khi đọc, không chờ đồng bộ. Không làm: gọi mạng (comic/api.rs `track`, comic/sync.rs), vẽ (ui/comic).
//! Dựng lại từ web/js/comic/cm_app.js `rdn` (đã đọc = có trong web, trong hist.read, hoặc số chương <= chương đọc gần nhất) + cm_lib_web.py `cm_hist_set`; `.cma-ch.rd` (mờ, không viền) / `.cma-ch.nw` (chưa đọc, đậm, vạch màu nhấn).
use crate::core::paths;
use serde::{Deserialize, Serialize};
use std::{collections::{HashMap, HashSet}, fs, sync::Mutex};

#[derive(Default, Serialize, Deserialize, Clone)]
struct Loc { #[serde(default)] last: String, #[serde(default)] read: Vec<String> }

#[derive(Default)]
struct St { loc: HashMap<String, (f64, HashSet<String>)>, web: HashMap<String, HashSet<String>> }

static ST: Mutex<Option<St>> = Mutex::new(None);
static WR: Mutex<()> = Mutex::new(());

fn num(s: &str) -> f64 { s.trim().parse::<f64>().unwrap_or(f64::NAN) }

fn load() -> St {
    let m: HashMap<String, Loc> = fs::read_to_string(paths::comic_dir().join("read_app.json")).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    St { loc: m.into_iter().map(|(k, v)| (k, (num(&v.last), v.read.into_iter().collect()))).collect(), web: super::sync::read_load() }
}

fn with<R>(f: impl FnOnce(&mut St) -> R) -> R {
    let mut g = ST.lock().unwrap_or_else(|e| e.into_inner());
    f(g.get_or_insert_with(load))
}

/// Nạp lại chương đã đọc của website (gọi sau khi kéo về có thay đổi).
pub fn reload_web() { with(|s| s.web = super::sync::read_load()); }

/// Ghi nhận đã đọc chương `n` của truyện `slug` (bộ nhớ ngay, đĩa ở luồng nền).
pub fn mark(slug: &str, n: &str) { mark_many(slug, &[n.to_string()]); }

/// v1.1.12: ghi nhận đã đọc NHIỀU chương một lần (nút "Đã đọc"): một lần ghi đĩa, một lần đồng bộ.
pub fn mark_many(slug: &str, ns: &[String]) {
    if slug.is_empty() || ns.is_empty() { return; }
    let snap: HashMap<String, Loc> = with(|s| {
        let e = s.loc.entry(slug.to_string()).or_insert((f64::NAN, HashSet::new()));
        for n in ns {
            if n.is_empty() { continue; }
            let v = num(n);
            if v.is_finite() && (!e.0.is_finite() || v > e.0) { e.0 = v; }
            e.1.insert(n.clone());
        }
        s.loc.iter().map(|(k, (l, r))| { let mut r: Vec<String> = r.iter().cloned().collect(); r.sort(); let k2 = r.len().saturating_sub(1500); (k.clone(), Loc { last: if l.is_finite() { l.to_string() } else { String::new() }, read: r.split_off(k2) }) }).collect()
    });
    std::thread::spawn(move || {
        let _g = WR.lock().unwrap_or_else(|e| e.into_inner());
        let d = paths::comic_dir();
        let _ = fs::create_dir_all(&d);
        if let Ok(t) = serde_json::to_string(&snap) { let tmp = d.join("read_app.tmp"); if fs::write(&tmp, t).is_ok() { let _ = fs::rename(&tmp, d.join("read_app.json")); } }
        drop(_g);
        super::devsync::kick(); // v1.1.11: đẩy tiến độ đọc sang máy kia (sau vài giây, gộp nhiều lần làm một)
    });
}


/// v1.1.12: vị trí (trong `nums`) của chương đọc gần nhất đã nhớ; None nếu chưa đọc chương nào.
pub fn last_idx(slug: &str, nums: &[String]) -> Option<usize> {
    let l = with(|s| s.loc.get(slug).map_or(f64::NAN, |x| x.0));
    if !l.is_finite() { return None; }
    nums.iter().position(|n| num(n) == l)
}

/// v0.7.15: nhập chương đọc gần nhất do SERVER báo (đọc ở trình duyệt thường). Chỉ ghi khi mới hơn (B3.10); trả true nếu có đổi.
pub fn import_last(slug: &str, n: &str) -> bool {
    let v = num(n);
    if slug.is_empty() || !v.is_finite() { return false; }
    let newer = with(|s| s.loc.get(slug).map_or(true, |e| !e.0.is_finite() || v > e.0));
    if newer { mark(slug, n); }
    newer
}

/// 0 = bình thường, 1 = ĐÃ ĐỌC, 2 = CHƯA ĐỌC và mới hơn chương đọc gần nhất (đậm + vạch màu nhấn).
pub fn state(slug: &str, n: &str) -> u8 {
    with(|s| {
        let v = num(n);
        let l = s.loc.get(slug);
        let last = l.map_or(f64::NAN, |x| x.0);
        // v0.7.16: ĐÃ ĐỌC chỉ khi chương đó thật sự nằm trong danh sách đã đọc (web hoặc app), như website; bỏ luật cũ "số chương <= chương đọc gần nhất" làm mờ cả truyện.
        if s.web.get(slug).map_or(false, |w| w.contains(n)) || l.map_or(false, |x| x.1.contains(n)) { 1 }
        else if v.is_finite() && last.is_finite() && v > last { 2 } else { 0 }
    })
}

/// v1.1.11: chương đã đọc trong app (tối đa 400 chương mới nhất mỗi truyện) để đồng bộ PC <-> điện thoại.
pub fn export() -> HashMap<String, (String, Vec<String>)> {
    with(|s| s.loc.iter().map(|(k, (l, r))| {
        let mut v: Vec<String> = r.iter().cloned().collect();
        v.sort_by(|a, b| num(a).partial_cmp(&num(b)).unwrap_or(std::cmp::Ordering::Equal));
        let n = v.len().saturating_sub(400);
        (k.clone(), (if l.is_finite() { l.to_string() } else { String::new() }, v.split_off(n)))
    }).collect())
}

/// v1.1.11: gộp (hợp) chương đã đọc từ máy kia vào máy này, ghi đĩa nếu có thay đổi. Trả true nếu có đổi.
pub fn merge_remote(m: &HashMap<String, (String, Vec<String>)>) -> bool {
    let snap: Option<HashMap<String, Loc>> = with(|s| {
        let mut ch = false;
        for (k, (last, rd)) in m {
            if k.is_empty() { continue; }
            let e = s.loc.entry(k.clone()).or_insert((f64::NAN, HashSet::new()));
            let v = num(last);
            if v.is_finite() && (!e.0.is_finite() || v > e.0) { e.0 = v; ch = true; }
            for n in rd { if !n.is_empty() && e.1.insert(n.clone()) { ch = true; } }
        }
        if !ch { return None; }
        Some(s.loc.iter().map(|(k, (l, r))| { let mut r: Vec<String> = r.iter().cloned().collect(); r.sort(); let k2 = r.len().saturating_sub(1500); (k.clone(), Loc { last: if l.is_finite() { l.to_string() } else { String::new() }, read: r.split_off(k2) }) }).collect())
    });
    let Some(snap) = snap else { return false };
    let _g = WR.lock().unwrap_or_else(|e| e.into_inner());
    let d = paths::comic_dir();
    let _ = fs::create_dir_all(&d);
    if let Ok(t) = serde_json::to_string(&snap) { let tmp = d.join("read_app.tmp"); if fs::write(&tmp, t).is_ok() { let _ = fs::rename(&tmp, d.join("read_app.json")); } }
    true
}
