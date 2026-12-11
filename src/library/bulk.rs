//! Thuộc: Thư viện nhạc > công cụ hàng loạt. Làm: luồng nền tìm bìa >= 1200 px (iTunes / Deezer), tra thể loại (iTunes rồi Deezer), tính tên bài sau khi xóa cụm chữ, rồi ghi vào file khi người dùng bấm Áp dụng. Không làm: vẽ cửa sổ (ui/library/lib_bulk.rs), ghi tag mức thấp (tagwrite.rs).
use super::tagwrite;
use crossbeam_channel::{unbounded, Receiver};
use serde_json::Value;
use std::{collections::HashMap, path::PathBuf, sync::{atomic::{AtomicBool, Ordering}, Arc}, thread, time::Duration};

const SIZE: u32 = 1200; // cạnh tối thiểu của bìa (ảnh lớn hơn giữ nguyên)

#[derive(Clone, Copy, PartialEq)]
pub enum Kind { Cover, Genre, Cut }
#[derive(Clone, Copy, PartialEq)]
pub enum St { Ready, Skip, Miss, Err }

#[derive(Clone)]
pub struct BTrack { pub path: PathBuf, pub title: String, pub artist: String, pub album: String, pub genre: String }

#[derive(Clone)]
pub struct Row { pub name: String, pub path: PathBuf, pub st: St, pub note: String, pub found: String, pub val: String, pub on: bool, pub weak: bool, pub before: String }

pub enum Msg { Prog(usize, usize), Row(Row), Scanned, AProg(usize, usize), Applied(usize, Vec<String>) }

pub type Job = (Receiver<Msg>, Arc<AtomicBool>);

// ---------- chữ ----------
pub(crate) fn norm(s: &str) -> String {
    let f = crate::core::fold::fold(s);
    f.chars().map(|c| if c.is_alphanumeric() { c } else { ' ' }).collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ")
}
fn key(g: &str) -> String { // 'Rap/Hip Hop' và 'Hip-Hop/Rap' cùng khóa
    let mut w: Vec<String> = norm(g).split(' ').filter(|x| !x.is_empty()).map(String::from).collect();
    w.sort(); w.dedup(); w.join(" ")
}
fn split_by(s: &str, seps: &[&str], words: &[&str]) -> Vec<String> {
    let mut t = format!(" {} ", s.to_lowercase());
    for x in seps { t = t.replace(x, "|"); }
    for x in words { t = t.replace(x, "|"); }
    t.split('|').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect()
}
const WORDS: [&str; 7] = [" feat. ", " feat ", " ft. ", " ft ", " featuring ", " vs. ", " vs "];
pub(crate) fn main_artist(a: &str) -> String { split_by(a, &[";", "/"], &[WORDS.as_slice(), &[" x "]].concat()).into_iter().next().unwrap_or_default() }
pub(crate) fn artists(a: &str) -> Vec<String> { split_by(a, &[";", "/", ",", "&"], &[WORDS.as_slice(), &[" x ", " and ", " with "]].concat()).iter().map(|x| norm(x)).filter(|x| !x.is_empty()).collect() }

/// Bỏ `cut` khỏi `title` (không phân biệt hoa thường); None nếu không có cụm hoặc tên sẽ trống.
pub fn remove_ci(title: &str, cut: &str) -> Option<String> {
    let (t, c): (Vec<char>, Vec<char>) = (title.chars().collect(), cut.chars().collect());
    if c.is_empty() || t.len() < c.len() { return None; }
    let eq = |a: char, b: char| a == b || a.to_lowercase().eq(b.to_lowercase());
    let (mut out, mut i, mut hit) = (String::new(), 0, false);
    while i < t.len() {
        if i + c.len() <= t.len() && (0..c.len()).all(|k| eq(t[i + k], c[k])) { i += c.len(); hit = true; } else { out.push(t[i]); i += 1; }
    }
    if !hit { return None; }
    let n = out.split_whitespace().collect::<Vec<_>>().join(" ");
    let n = n.trim_matches(|ch: char| " -|/–—·,.".contains(ch)).to_string();
    if n.is_empty() || n == title { None } else { Some(n) }
}

// ---------- mạng ----------
pub(crate) fn client() -> Option<reqwest::blocking::Client> {
    reqwest::blocking::Client::builder().user_agent("just.k-music").timeout(Duration::from_secs(8)).build().ok()
}
pub(crate) fn get_json(c: &reqwest::blocking::Client, url: &str, q: &[(&str, String)]) -> Option<Value> {
    serde_json::from_str(&c.get(url).query(q).send().ok()?.text().ok()?).ok()
}
pub(crate) fn s(v: &Value, k: &str) -> String { crate::core::nfc::nfc_vi(v.get(k).and_then(|x| x.as_str()).unwrap_or("")) }

struct Hit { artist: String, title: String, album: String, full: String }

fn itunes_cov(c: &reqwest::blocking::Client, q: &str, ent: &str, lim: u32, country: &str) -> Vec<Hit> {
    let d = get_json(c, "https://itunes.apple.com/search", &[("term", q.into()), ("entity", ent.into()), ("limit", lim.to_string()), ("country", country.into())]);
    d.and_then(|d| d.get("results").and_then(|r| r.as_array()).cloned()).unwrap_or_default().iter().filter_map(|it| {
        let a = it.get("artworkUrl100")?.as_str()?;
        Some(Hit { artist: s(it, "artistName"), title: if it.get("trackName").is_some() { s(it, "trackName") } else { s(it, "collectionName") }, album: s(it, "collectionName"), full: a.replace("100x100bb", "100000x100000-999") })
    }).collect()
}
fn deezer_cov(c: &reqwest::blocking::Client, q: &str) -> Vec<Hit> {
    let d = get_json(c, "https://api.deezer.com/search/album", &[("q", q.into()), ("limit", "12".into())]);
    d.and_then(|d| d.get("data").and_then(|r| r.as_array()).cloned()).unwrap_or_default().iter().filter_map(|it| {
        let f = it.get("cover_xl").and_then(|x| x.as_str()).filter(|x| !x.is_empty()).or_else(|| it.get("cover_big").and_then(|x| x.as_str()))?;
        Some(Hit { artist: it.get("artist").map(|a| s(a, "name")).unwrap_or_default(), title: s(it, "title"), album: s(it, "title"), full: f.replace("/1000x1000-", "/1900x1900-") })
    }).collect()
}
/// iTunes VN + US (album + bài) và Deezer, xen kẽ, bỏ trùng, tối đa 18 (v1.2.20: thêm iTunes US để có nhiều kết quả hơn).
fn cover_search(c: &reqwest::blocking::Client, q: &str) -> Vec<Hit> {
    let mut lists = vec![itunes_cov(c, q, "album", 12, "VN"), deezer_cov(c, q), itunes_cov(c, q, "album", 8, "US"), itunes_cov(c, q, "song", 6, "VN")];
    let (mut out, mut seen) = (Vec::new(), std::collections::HashSet::new());
    for i in 0..lists.iter().map(|l| l.len()).max().unwrap_or(0) {
        for l in lists.iter_mut() {
            if i >= l.len() { continue; }
            let it = std::mem::replace(&mut l[i], Hit { artist: String::new(), title: String::new(), album: String::new(), full: String::new() });
            if it.full.is_empty() { continue; }
            if seen.insert((norm(if it.album.is_empty() { &it.title } else { &it.album }), norm(&it.artist))) { out.push(it); }
        }
    }
    out.truncate(18); out
}
/// Chọn kết quả khớp nhất với nghệ sĩ + tên bài (không lấy bừa kết quả đầu). Trả (vị trí, điểm, điểm cần đạt).
fn best(res: &[Hit], artist: &str, title: &str, album: &str) -> (Option<usize>, i32, i32) {
    let (arts, ttl, alb) = (artists(artist), norm(title), norm(album));
    let need = if arts.is_empty() { 0 } else { 4 } + if ttl.is_empty() { 0 } else { 3 };
    let (mut b, mut bs) = (None, -99);
    for (i, it) in res.iter().enumerate() {
        let ia = norm(&it.artist); let mut sc = 0;
        if !arts.is_empty() && !ia.is_empty() { if arts.contains(&ia) { sc += 6 } else if arts.iter().any(|a| a.contains(&ia) || ia.contains(a.as_str())) { sc += 4 } else { sc -= 4 } }
        let names = [norm(&it.title), norm(&it.album)];
        if !ttl.is_empty() { if names.contains(&ttl) { sc += 5 } else if names.iter().any(|n| !n.is_empty() && (ttl.contains(n.as_str()) || n.contains(&ttl))) { sc += 3 } }
        if !alb.is_empty() && names.contains(&alb) { sc += 2 }
        if sc > bs { b = Some(i); bs = sc; }
    }
    (b, bs, need)
}
/// Tên file 'Nghệ sĩ - Tên bài' là nguồn chính; không có ' - ' thì dùng tag.
fn query_for(t: &BTrack) -> (String, String, String) {
    let stem = t.path.file_stem().and_then(|x| x.to_str()).unwrap_or("").to_string();
    match stem.split_once(" - ") { Some((a, b)) if !a.trim().is_empty() => (a.trim().into(), t.album.clone(), b.trim().into()), _ => (t.artist.clone(), t.album.clone(), if t.title.is_empty() { stem.clone() } else { t.title.clone() }) }
}

pub(crate) fn download(c: &reqwest::blocking::Client, url: &str) -> Result<Vec<u8>, String> {
    let mut v = vec![url.to_string()];
    if url.contains("100000x100000-999") { v.push(url.replace("100000x100000-999", "3000x3000bb")); v.push(url.replace("100000x100000-999", "1200x1200bb")); }
    else if url.contains("/1900x1900-") { v.push(url.replace("/1900x1900-", "/1000x1000-")); }
    let mut last = String::from("không tải được ảnh");
    for u in v { match c.get(&u).send().and_then(|r| r.error_for_status()).and_then(|r| r.bytes()) { Ok(b) => return Ok(b.to_vec()), Err(e) => last = e.to_string() } }
    Err(last)
}
/// Vuông >= 1200 giữ nguyên; không vuông thì cắt vuông giữa; nhỏ hơn 1200 thì phóng lên 1200.
pub(crate) fn to_std(raw: Vec<u8>) -> Result<(Vec<u8>, lofty::picture::MimeType), String> {
    use lofty::picture::MimeType;
    let fmt = image::guess_format(&raw).ok();
    let mut im = image::load_from_memory(&raw).map_err(|e| e.to_string())?;
    let (w, h) = (im.width(), im.height());
    if w == h && w >= SIZE { match fmt { Some(image::ImageFormat::Jpeg) => return Ok((raw, MimeType::Jpeg)), Some(image::ImageFormat::Png) => return Ok((raw, MimeType::Png)), _ => {} } }
    if w != h { let m = w.min(h); im = im.crop_imm((w - m) / 2, (h - m) / 2, m, m); }
    if im.width() < SIZE { im = im.resize_exact(SIZE, SIZE, image::imageops::FilterType::Lanczos3); }
    let rgb = im.to_rgb8(); let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 92).encode(rgb.as_raw(), rgb.width(), rgb.height(), image::ExtendedColorType::Rgb8).map_err(|e| e.to_string())?;
    Ok((out, MimeType::Jpeg))
}

// ---------- thể loại ----------
fn canon(g: &str) -> Option<&'static str> {
    match key(g).as_str() { "rap" | "hip hop" => Some("Hip-Hop/Rap"), "rnb" | "b r" => Some("R&B"), "pop v" | "vpop" => Some("V-Pop"), _ => None }
}
/// Dùng tên thể loại đang có trong thư viện nếu trùng khóa; không thì tên chuẩn; không biết thì giữ nguyên.
pub fn resolve(g: &str, lm: &HashMap<String, String>) -> String {
    let g = g.trim(); if g.is_empty() { return String::new(); }
    match canon(g) { Some(c) => lm.get(&key(c)).cloned().unwrap_or_else(|| c.to_string()), None => lm.get(&key(g)).cloned().unwrap_or_else(|| g.to_string()) }
}
fn matches(artist: &str, title: &str, ra: &str, rt: &str) -> bool {
    if norm(title).is_empty() || norm(title) != norm(rt) { return false; }
    let (a, r) = (norm(artist), norm(ra));
    a.is_empty() || r.is_empty() || a.contains(&r) || r.contains(&a)
}
fn genre_lookup(c: &reqwest::blocking::Client, artist: &str, title: &str) -> Option<String> {
    let term = format!("{} {}", artist, title).trim().to_string();
    for country in ["VN", "US"] {
        let d = get_json(c, "https://itunes.apple.com/search", &[("term", term.clone()), ("entity", "song".into()), ("limit", "10".into()), ("country", country.into())]);
        for r in d.and_then(|d| d.get("results").and_then(|r| r.as_array()).cloned()).unwrap_or_default() {
            let g = s(&r, "primaryGenreName");
            if !g.is_empty() && matches(artist, title, &s(&r, "artistName"), &s(&r, "trackName")) { return Some(g); }
        }
    }
    let d = get_json(c, "https://api.deezer.com/search", &[("q", format!("artist:\"{}\" track:\"{}\"", artist, title))]);
    for r in d.and_then(|d| d.get("data").and_then(|r| r.as_array()).cloned()).unwrap_or_default().iter().take(10) {
        if !matches(artist, title, &r.get("artist").map(|a| s(a, "name")).unwrap_or_default(), &s(r, "title")) { continue; }
        let Some(aid) = r.get("album").and_then(|a| a.get("id")).and_then(|x| x.as_i64()) else { continue };
        let a = get_json(c, &format!("https://api.deezer.com/album/{}", aid), &[]);
        if let Some(n) = a.and_then(|a| a.get("genres")?.get("data")?.as_array()?.first().map(|g| s(g, "name"))).filter(|n| !n.is_empty()) { return Some(n); }
    }
    None
}

// ---------- việc nền ----------
fn row(t: &BTrack, st: St, note: &str) -> Row {
    Row { name: t.path.file_name().and_then(|x| x.to_str()).unwrap_or("").to_string(), path: t.path.clone(), st, note: note.into(), found: String::new(), val: String::new(), on: false, weak: false, before: String::new() }
}

/// Xóa cụm chữ: tính ngay (không mạng), trả danh sách bài sẽ đổi tên.
pub fn cut_rows(tracks: &[BTrack], cut: &str) -> Vec<Row> {
    let cut = cut.trim();
    tracks.iter().filter_map(|t| remove_ci(&t.title, cut).map(|n| { let mut r = row(t, St::Ready, ""); r.found = format!("{}  →  {}", t.title, n); r.val = n; r.on = true; r })).collect()
}

/// BƯỚC 1 (không ghi file): tìm bìa hoặc thể loại cho từng bài. `genres` = tên thể loại đang có trong thư viện.
pub fn scan(kind: Kind, tracks: Vec<BTrack>, overwrite: bool, genres: Vec<String>, ctx: egui::Context) -> Job {
    let (tx, rx) = unbounded(); let stop = Arc::new(AtomicBool::new(false)); let st = stop.clone();
    thread::spawn(move || {
        crate::platform::shell::low_priority();
        let Some(c) = client() else { let _ = tx.send(Msg::Scanned); return };
        let mut lm: HashMap<String, String> = HashMap::new();
        for g in genres { lm.entry(key(&g)).or_insert(g); }
        let n = tracks.len();
        for (i, t) in tracks.iter().enumerate() {
            if st.load(Ordering::Relaxed) { break; }
            let r = if kind == Kind::Cover { scan_cover(&c, t) } else { scan_genre(&c, t, overwrite, &lm) };
            if let Some(r) = r { let _ = tx.send(Msg::Row(r)); }
            let _ = tx.send(Msg::Prog(i + 1, n)); ctx.request_repaint();
            if kind == Kind::Genre { thread::sleep(Duration::from_millis(300)); } // lịch sự với dịch vụ tra cứu
        }
        let _ = tx.send(Msg::Scanned); ctx.request_repaint();
    });
    (rx, stop)
}
fn scan_cover(c: &reqwest::blocking::Client, t: &BTrack) -> Option<Row> {
    let mut r = scan_cover0(c, t)?;
    r.before = tagwrite::cover_size(&t.path).map(|(w, h)| format!("{w}×{h}")).unwrap_or_else(|| "Chưa có".into()); // cột Trước
    Some(r)
}
fn scan_cover0(c: &reqwest::blocking::Client, t: &BTrack) -> Option<Row> {
    if let Some((w, h)) = tagwrite::cover_size(&t.path) { if w.min(h) >= SIZE && w.abs_diff(h) <= 2 { return Some(row(t, St::Skip, "Đã đủ từ 1200 trở lên")); } }
    let (artist, album, title) = query_for(t);
    let qa = main_artist(&artist);
    let q = |a: &str, b: &str| format!("{} {}", a, b).trim().to_string();
    let mut res = cover_search(c, &q(&qa, &title));
    let (mut b, mut sc, mut need) = best(&res, &artist, &title, &album);
    if !album.is_empty() && (b.is_none() || sc < need) { res.extend(cover_search(c, &q(&qa, &album))); (b, sc, need) = best(&res, &artist, &title, &album); }
    let Some(i) = b else { return Some(row(t, St::Miss, "Không tìm thấy bìa online")) };
    let it = &res[i]; let weak = sc < need;
    let mut r = row(t, St::Ready, if weak { "Chưa chắc khớp, hãy kiểm tra" } else { "" });
    r.found = [it.artist.as_str(), if it.album.is_empty() { it.title.as_str() } else { it.album.as_str() }].iter().filter(|x| !x.is_empty()).cloned().collect::<Vec<_>>().join(" · ");
    r.val = it.full.clone(); r.weak = weak; r.on = !weak; Some(r)
}
fn scan_genre(c: &reqwest::blocking::Client, t: &BTrack, overwrite: bool, lm: &HashMap<String, String>) -> Option<Row> {
    if !t.genre.trim().is_empty() && !overwrite { return None; }
    match genre_lookup(c, t.artist.trim(), t.title.trim()) {
        Some(g) => { let g = resolve(&g, lm); let mut r = row(t, St::Ready, ""); r.found = if t.genre.is_empty() { g.clone() } else { format!("{}  →  {}", t.genre, g) }; r.val = g; r.on = true; Some(r) }
        None => Some(row(t, St::Miss, "Không tìm thấy thể loại")),
    }
}

/// BƯỚC 2: chỉ lúc này mới ghi vào file các dòng đã chọn (Ready + on).
pub fn apply(kind: Kind, rows: Vec<Row>, ctx: egui::Context) -> Job {
    let (tx, rx) = unbounded(); let stop = Arc::new(AtomicBool::new(false)); let st = stop.clone();
    thread::spawn(move || {
        crate::platform::shell::low_priority();
        let c = client(); let (mut ok, mut errs) = (0usize, Vec::<String>::new()); let n = rows.len();
        for (i, r) in rows.iter().enumerate() {
            if st.load(Ordering::Relaxed) { break; }
            let res = match kind {
                Kind::Cover => c.as_ref().ok_or("không có mạng".to_string()).and_then(|c| download(c, &r.val)).and_then(to_std).and_then(|(b, m)| tagwrite::set_cover(&r.path, b, m)),
                Kind::Genre => tagwrite::set_genre(&r.path, &r.val),
                Kind::Cut => tagwrite::set_title(&r.path, &r.val),
            };
            match res { Ok(()) => ok += 1, Err(e) => errs.push(format!("{}: {}", r.name, e)) }
            let _ = tx.send(Msg::AProg(i + 1, n)); ctx.request_repaint();
        }
        let _ = tx.send(Msg::Applied(ok, errs)); ctx.request_repaint();
    });
    (rx, stop)
}
