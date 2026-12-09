//! Thuộc: COMIC > đồng bộ website. Làm: kéo danh sách Theo dõi của tài khoản website về máy (gộp, bỏ truyện đã bỏ theo dõi trên website, không thêm lại truyện đã bỏ ở app), đẩy bật / tắt Theo dõi của app lên website (luồng nền), nhớ cờ ws / unf. Không làm: tiến độ đọc / chương đã đọc (bước sau), vẽ giao diện, cache bìa.
//! Dựng lại từ modules/comic/cm_lib_web.py (cm_fav_sync, cm_lib_follow) + cm_gtt.py (follows, follow_ids, follow_set, _raw) + cm_push_web.py. Chưa làm: `rd` (tiến độ đọc) và cm_web_sync.
use super::{api::{self, Item}, cache};
use crate::core::paths;
use serde::{Deserialize, Serialize};
use std::{collections::{HashMap, HashSet}, fs};

/// ws = truyện từng có trong danh sách theo dõi của website; unf = truyện đã bỏ theo dõi ở app (đồng bộ không thêm lại).
#[derive(Default, Serialize, Deserialize, Clone, PartialEq)]
struct Meta { #[serde(default)] ws: Vec<String>, #[serde(default)] unf: Vec<String> }

fn meta_load() -> Meta { fs::read_to_string(paths::comic_dir().join(format!("follow_meta{}.json", super::src::sfx()))).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default() }
fn meta_save(m: &Meta) {
    let d = paths::comic_dir();
    let _ = fs::create_dir_all(&d);
    if let Ok(s) = serde_json::to_string(m) { let _ = fs::write(d.join(format!("follow_meta{}.json", super::src::sfx())), s); }
}

/// v1.1.11: danh sách truyện đã bỏ theo dõi (cho devsync).
pub fn unf_load() -> Vec<String> { meta_load().unf }
pub fn unf_set(v: &[String]) { let mut m = meta_load(); if m.unf != v { m.unf = v.to_vec(); meta_save(&m); } }

/// Ghi một dòng chẩn đoán (không ghi mã đăng nhập).
/// v0.7.12: ghi chẩn đoán từ nơi khác (ví dụ kết quả báo đã đọc).
pub fn log(k: &str, v: &str) { dump(k, v); }

/// v0.8.0: giờ hiện tại (giây Unix) cho dòng chẩn đoán.
pub fn now_s() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |t| t.as_secs()) }

static DUMP_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(()); // v0.8.0: nhiều luồng ghi sync_debug.json không đè nhau

fn dump(k: &str, v: &str) {
    let _g = DUMP_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let d = paths::comic_dir();
    let _ = fs::create_dir_all(&d);
    let p = d.join("sync_debug.json");
    let mut m: HashMap<String, String> = fs::read_to_string(&p).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    m.insert(k.to_string(), v.chars().take(300).collect());
    if let Ok(s) = serde_json::to_string_pretty(&m) { let _ = fs::write(p, s); }
}

/// v0.7.1 (app cũ cm_gtt.py `webread`, cm_lib_web.py `cm_web_sync`): chương ĐÃ ĐỌC của website nằm trong localStorage `read_chapter` = {mã truyện: "31,30,29"}. Lưu ở data/comic_cache/read_web.json.
pub fn read_load() -> HashMap<String, HashSet<String>> {
    fs::read_to_string(paths::comic_dir().join("read_web.json")).ok().and_then(|s| serde_json::from_str::<HashMap<String, Vec<String>>>(&s).ok())
        .map(|m| m.into_iter().map(|(k, v)| (k, v.into_iter().collect())).collect()).unwrap_or_default()
}

/// Kéo chương đã đọc từ localStorage của website. Trả true khi có thay đổi (chỉ ghi đĩa khi đổi, B3.10).
fn pull_read() -> Result<bool, String> {
    // v0.8.1: ưu tiên ĐỌC THẲNG dữ liệu trình duyệt thường trên máy (Chrome/Edge/Brave/Cốc Cốc); không có mới hỏi khung nhúng.
    let rc: serde_json::Value = match super::brread::read_chapter(&api::host()) {
        Some(v) => { dump("doc_tt", "doc tu trinh duyet thuong"); v }
        None => {
            let t = crate::platform::webfetch::storage(&api::host(), "read_chapter")?;
            let d: serde_json::Value = serde_json::from_str(&t).map_err(|_| "localStorage không đọc được".to_string())?;
            d.get("read_chapter").and_then(|v| v.as_str()).and_then(|s| serde_json::from_str(s).ok()).unwrap_or(serde_json::Value::Null)
        }
    };
    let mut m: HashMap<String, Vec<String>> = HashMap::new();
    if let Some(o) = rc.as_object() {
        for (k, v) in o {
            if k.is_empty() || !k.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') { continue; }
            let mut ns: Vec<String> = vec![];
            for x in v.as_str().unwrap_or("").split(',') {
                let x = x.trim();
                if !x.is_empty() && x.chars().all(|c| c.is_ascii_digit() || c == '.') && !ns.iter().any(|n| n == x) { ns.push(x.to_string()); }
            }
            if !ns.is_empty() { ns.truncate(3000); m.insert(k.clone(), ns); }
        }
    }
    if let Some((k, v)) = m.iter().find(|(k, _)| k.contains("thien-ma")) { let mut w = v.clone(); w.sort_by(|a, b| b.parse::<f64>().unwrap_or(0.0).partial_cmp(&a.parse::<f64>().unwrap_or(0.0)).unwrap_or(std::cmp::Ordering::Equal)); dump("doc_mau", &format!("{k}: {} chuong, moi nhat {}", v.len(), w.iter().take(6).cloned().collect::<Vec<_>>().join(","))); } // v0.7.21: chẩn đoán, khung nhúng có chương đọc ở trình duyệt thường chưa
    if m.is_empty() { dump("doc_loi", "chua co read_chapter (chua dang nhap?)"); return Ok(false); } // không xóa dữ liệu đã có khi website trả rỗng
    let old: HashMap<String, Vec<String>> = read_load().into_iter().map(|(k, v)| { let mut v: Vec<String> = v.into_iter().collect(); v.sort(); (k, v) }).collect();
    let mut new = m.clone();
    for v in new.values_mut() { v.sort(); }
    if new == old { return Ok(false); }
    let d = paths::comic_dir();
    let _ = fs::create_dir_all(&d);
    if let Ok(s) = serde_json::to_string(&m) { let _ = fs::write(d.join("read_web.json"), s); }
    super::readstate::reload_web();
    dump("doc", &format!("truyen_da_doc={} chuong={}", m.len(), m.values().map(|v| v.len()).sum::<usize>()));
    Ok(true)
}

/// Theo dõi + chương đã đọc (lỗi đọc chương đã đọc không làm hỏng việc kéo Theo dõi).
pub fn pull_all() -> Result<Report, String> {
    let r = pull_all_web();
    let ds = super::devsync::run(); // v1.1.11: gộp với máy kia (PC <-> điện thoại), không qua website
    match (r, ds) {
        (Ok(mut rep), Some(c)) => { rep.changed |= c; Ok(rep) }
        (Err(_), Some(c)) if cfg!(target_os = "android") && !super::api::jwt_ok() => Ok(Report { total: cache::follows_load().len(), added: 0, removed: 0, changed: c }), // chưa đăng nhập website vẫn dùng được danh sách đồng bộ từ PC
        (r, _) => r,
    }
}

fn pull_all_web() -> Result<Report, String> {
    let hv = super::src::cur() == super::src::Src::Hvn;
    if hv { return Ok(Report { total: cache::follows_load().len(), added: 0, removed: 0, changed: false }); } // v0.8.11: Theo dõi HentaiVnx chỉ lưu trong máy (người dùng yêu cầu), không đọc / đẩy website
    if cfg!(target_os = "android") && !super::api::jwt_ok() { // v1.1.8: hết hạn thì tự lấy mã mới từ Worker (đã liên kết một lần), không nhập mã nữa
        if let Ok(j) = crate::platform::link::renew() { super::api::set_jwt(&j); }
        if !super::api::jwt_ok() { return Err("Bản điện thoại chưa đăng nhập website (hoặc mã đã hết hạn): mở app PC đã đăng nhập một lần, hoặc nhập mã 8 số tạo từ PC ở khung phía trên. Danh sách đang hiện là bản lưu trong máy.".to_string()); }
    }
    if !cfg!(target_os = "android") && super::api::jwt_ok() { // v1.1.8: PC đẩy im lặng mã đăng nhập mới lên Worker (một lần mỗi lần mở app) cho điện thoại đã liên kết
        static PUSHED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        if !PUSHED.swap(true, std::sync::atomic::Ordering::Relaxed) { let j = super::api::jwt(); std::thread::spawn(move || crate::platform::link::push(&j)); }
    } // v1.1.7: có mã (nhập từ PC) thì đồng bộ qua Worker // v0.8.61: báo rõ thay vì im lặng (B24: Android chưa đăng nhập)
    super::prog::FOL.begin(if hv { 2 } else { 4 }); // v0.8.5 / v0.8.6: hiện % trên viên thuốc Theo dõi (bước 1 = trang đầu danh sách về)
    let mut r = pull()?;
    super::prog::FOL.step();
    if hv { return Ok(r); } // HentaiVnx: chưa có chương đã đọc từ website
    match pull_read() { Ok(c) => r.changed |= c, Err(e) => dump("doc_loi", &e) }
    super::prog::FOL.step();
    r.changed |= pull_hist() > 0;
    Ok(r)
}

/// v0.7.20 (app cũ `pull(mod, "history")`): đọc bộ lọc `history` của website, chương đã đọc (nếu server trả) nhập vào app. Ghi chẩn đoán khóa "hist". Trả số truyện có đổi.
fn pull_hist() -> usize {
    let (mut n, mut tot, mut rdn, mut mau) = (0usize, 0usize, 0usize, String::new());
    for p in 0..10u32 {
        match api::history_page(p) {
            Ok(pg) => {
                for it in &pg.items {
                    tot += 1;
                    if !it.rd.is_empty() { rdn += 1; if super::readstate::import_last(&it.id, &it.rd) { n += 1; } }
                    if mau.len() < 200 { mau.push_str(&format!("{}:{}:{} ", it.id, it.chap, it.rd)); }
                }
                if !pg.more { break; }
            }
            Err(e) => { dump("hist_loi", &e); return n; }
        }
    }
    dump("hist_loi", "");
    dump("hist", &format!("truyen={tot} co_rd={rdn} doi={n} mau={mau}"));
    dump("hist_khoa", &api::LAST_KEYS.lock().unwrap_or_else(|e| e.into_inner()).clone());
    n
}

pub struct Report { pub total: usize, pub added: usize, pub removed: usize, pub changed: bool }

/// Đọc hết danh sách theo dõi của website (tối đa 40 trang). Trả (danh sách, đọc hết chưa).
fn web_list() -> Result<(Vec<Item>, bool), String> {
    // v0.8.6: trang đầu một mình (biết có tiếp không), các trang sau mỗi lượt 3 trang CÙNG LÚC rồi xử lý theo thứ tự (như Kotatsu / app cũ nạp song song).
    let (mut out, mut p) = (Vec::<Item>::new(), 0u32);
    while p < 40 {
        let n = if p == 0 { 1 } else { 3 };
        let hs: Vec<_> = (p..p + n).map(|q| std::thread::spawn(move || std::panic::catch_unwind(|| api::follows_page(q)).unwrap_or_else(|_| Err("Lỗi bất ngờ khi tải Theo dõi".to_string())))).collect();
        for (i, h) in hs.into_iter().enumerate() {
            let r = h.join().unwrap_or_else(|_| Err("Lỗi bất ngờ khi tải Theo dõi".to_string()));
            let pg = match r { Ok(pg) => pg, Err(e) => { if p == 0 && i == 0 { return Err(e); } return Ok((out, false)); } }; // lỗi giữa chừng: giữ phần đã có, báo chưa đọc hết (không xóa truyện nào)
            if p == 0 && i == 0 { super::prog::FOL.step(); }
            out.extend(pg.items);
            if !pg.more { return Ok((out, true)); }
        }
        p += n;
    }
    Ok((out, false))
}

/// cm_fav_sync: kéo Theo dõi của website về máy. Chỉ ghi đĩa khi có thay đổi thật (B3.10).
pub fn pull() -> Result<Report, String> {
    let src0 = super::src::cur();
    let (items, full) = match web_list() { Ok(r) => r, Err(e) => { dump("pull_loi", &e); return Err(e); } };
    if super::src::cur() != src0 { return Ok(Report { total: 0, added: 0, removed: 0, changed: false }); } // v0.8.9: đang kéo thì người dùng đổi nguồn G/H => bỏ, không ghi nhầm sang nguồn kia
    let mut fav = cache::follows_load();
    let mut meta = meta_load();
    let (fav0, meta0) = (fav.clone(), meta.clone());
    let wid: HashSet<&str> = items.iter().map(|i| i.id.as_str()).collect();
    let mut added = 0;
    for it in &items {
        match fav.iter_mut().find(|f| f.id == it.id) {
            Some(f) => {
                if !it.cover.is_empty() && f.cover != it.cover { f.cover = it.cover.clone(); }
                if !it.chap.is_empty() && f.chap != it.chap { f.chap = it.chap.clone(); }
                if !it.lat.is_empty() && f.lat != it.lat { f.lat = it.lat.clone(); f.latts = it.latts; } // v0.7.0: chương mới + giờ đăng cho thẻ Theo dõi (đổi mới ghi đĩa, B3.10)
            }
            None => { if meta.unf.contains(&it.id) { continue; } fav.push(it.clone()); added += 1; }
        }
        if !meta.ws.contains(&it.id) { meta.ws.push(it.id.clone()); }
    }
    let mut removed = 0;
    if full && !items.is_empty() {
        let keep: Vec<Item> = fav.iter().filter(|f| !(meta.ws.contains(&f.id) && !wid.contains(f.id.as_str()))).cloned().collect();
        removed = fav.len() - keep.len();
        fav = keep;
        meta.unf.retain(|u| wid.contains(u.as_str()));
        meta.ws.retain(|w| wid.contains(w.as_str()) || fav.iter().any(|f| &f.id == w));
        let pos: HashMap<&str, usize> = items.iter().enumerate().map(|(k, i)| (i.id.as_str(), k)).collect();
        fav.sort_by_key(|f| pos.get(f.id.as_str()).copied().unwrap_or(usize::MAX)); // thứ tự như trang Theo dõi của website; truyện chỉ có ở app xếp cuối (sắp ổn định)
    }
    let mut rd_n = 0;
    for it in &items { if !it.rd.is_empty() && super::readstate::import_last(&it.id, &it.rd) { rd_n += 1; } } // v0.7.15: chương đã đọc do server báo -> chấm đỏ thành xám
    dump("khoa", &api::LAST_KEYS.lock().unwrap_or_else(|e| e.into_inner()).clone());
    let changed = fav != fav0 || rd_n > 0;
    if changed { cache::follows_save(&fav); }
    if meta != meta0 { meta_save(&meta); }
    if added > 0 || removed > 0 { super::devsync::bump(); } // v1.1.11: website đổi danh sách => máy kia nhận bản mới
    dump("pull_loi", ""); // v0.7.18: xóa lỗi cũ khi kéo thành công
    dump("pull", &format!("web={} app={} them={} bo={} doc_het={} rd_server={}", items.len(), fav.len(), added, removed, full, items.iter().filter(|i| !i.rd.is_empty()).count()));
    Ok(Report { total: items.len(), added, removed, changed })
}

/// Mã số của truyện trong trang /truyen/<slug> (dòng `const comic = { id: "123"`).
fn numeric_id(slug: &str) -> Result<String, String> {
    let slug: String = slug.to_lowercase().chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').collect();
    if slug.is_empty() { return Err("Thiếu mã truyện".to_string()); }
    let (_, t) = api::get(&format!("/truyen/{slug}"))?;
    let i = t.find("const comic").ok_or("Không đọc được trang truyện (có thể bị chặn hoặc đổi giao diện website)")?;
    let r = &t[i..];
    let j = r.find("id:").ok_or("Không thấy mã truyện trong trang")?;
    let digits: String = r[j + 3..].chars().skip_while(|c| !c.is_ascii_digit()).take_while(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() { Err("Không thấy mã truyện trong trang".to_string()) } else { Ok(digits) }
}

/// follow_set: chỉ gửi khi trạng thái trên website khác (website dùng một nút đảo).
fn push(id: &str, on: bool) -> Result<String, String> {
    let (list, full) = web_list()?;
    if !full { return Err("Danh sách theo dõi quá dài, không đọc hết".to_string()); }
    if list.iter().any(|i| i.id == id) == on { return Ok("giống nhau, không gửi".to_string()); }
    let cid = numeric_id(id)?;
    let r = api::post_form("/api/comic/follow", &[("comicId", cid.as_str()), ("push", "false"), ("followSessionId", "")])?;
    Ok(r)
}

/// Gọi sau khi người dùng bật / tắt Theo dõi ở app (đã lưu follows.json): nhớ unf, rồi đẩy lên website (nền; lỗi chỉ ghi sync_debug.json).
pub fn on_toggle(id: &str, on: bool) {
    let hv = super::src::is_hv(id);
    let mut m = meta_load();
    let m0 = m.clone();
    if on { m.unf.retain(|u| u != id); } else if !m.unf.iter().any(|u| u == id) { m.unf.push(id.to_string()); if m.unf.len() > 500 { m.unf.remove(0); } }
    if m != m0 { meta_save(&m); }
    if !hv { super::devsync::bump(); super::devsync::kick(); } // v1.1.11: báo máy kia (PC <-> điện thoại)
    if hv { dump("push_loi", &format!("{id}: HentaiVnx chưa có địa chỉ gửi Theo dõi, chỉ lưu trong máy")); return; }
    match push(id, on) { Ok(r) => dump("push", &format!("{id} {on}: {r}")), Err(e) => dump("push_loi", &format!("{id}: {e}")) }
}
