//! Thuộc: Thư viện nhạc > bảng "Tìm ảnh bìa Online" của MỘT bài (v0.8.20). Làm: tìm ảnh bìa trên Apple Music (iTunes: kho VN + US, album + bài) và Deezer chạy song song, LỌC kết quả rác (không khớp từ khóa), xếp theo độ khớp; tải ảnh nhỏ cho lưới; tải ảnh lớn rồi ghi vào file nhạc. Không làm: vẽ bảng (ui/library/lib_cover.rs), ghi tag mức thấp (tagwrite.rs), tải bìa hàng loạt (bulk.rs).
//! Tidal / Qobuz: CHƯA làm (cần khóa API, Chưa xác minh cách lấy), xem TIEN_DO_FIX v0.8.20.
use super::{bulk::{client, download, get_json, main_artist, norm, s, to_std}, tagwrite};
use crossbeam_channel::Sender;
use serde_json::Value;
use std::{collections::HashSet, path::Path, sync::atomic::{AtomicUsize, Ordering}};

const MAX: usize = 30; // tối đa kết quả hiện ra

#[derive(Clone)]
pub struct Cand { pub name: String, pub artist: String, pub src: &'static str, pub thumb: String, pub full: String }

/// Ảnh nhỏ đã giải mã: (rộng, cao, RGBA).
pub type Thumb = (usize, usize, Vec<u8>);

/// Từ khóa mặc định từ tag: nghệ sĩ chính + album (không có album thì tên bài).
pub fn default_query(artist: &str, album: &str, title: &str) -> String {
    let a = main_artist(artist);
    let rest = if album.trim().is_empty() { title } else { album };
    format!("{} {}", a.trim(), rest.trim()).trim().to_string()
}

fn arr(d: Option<Value>, k: &str) -> Vec<Value> { d.and_then(|d| d.get(k).and_then(|r| r.as_array()).cloned()).unwrap_or_default() }

fn apple(c: &reqwest::blocking::Client, q: &str, ent: &str, country: &str) -> Vec<Cand> {
    let d = get_json(c, "https://itunes.apple.com/search", &[("term", q.into()), ("entity", ent.into()), ("limit", "25".into()), ("country", country.into())]);
    arr(d, "results").iter().filter_map(|it| {
        let a = it.get("artworkUrl100")?.as_str()?;
        let name = { let n = s(it, "collectionName"); if n.is_empty() { s(it, "trackName") } else { n } };
        Some(Cand { name, artist: s(it, "artistName"), src: "Apple Music", thumb: a.replace("100x100bb", "300x300bb"), full: a.replace("100x100bb", "100000x100000-999") })
    }).collect()
}

fn deezer(c: &reqwest::blocking::Client, q: &str) -> Vec<Cand> {
    let d = get_json(c, "https://api.deezer.com/search/album", &[("q", q.into()), ("limit", "25".into())]);
    arr(d, "data").iter().filter_map(|it| {
        let f = it.get("cover_xl").and_then(|x| x.as_str()).filter(|x| !x.is_empty()).or_else(|| it.get("cover_big").and_then(|x| x.as_str()))?;
        let th = it.get("cover_medium").and_then(|x| x.as_str()).unwrap_or(f);
        Some(Cand { name: s(it, "title"), artist: it.get("artist").map(|a| s(a, "name")).unwrap_or_default(), src: "Deezer", thumb: th.to_string(), full: f.replace("/1000x1000-", "/1900x1900-") })
    }).collect()
}

/// Điểm khớp với từ khóa; None = rác (bị loại). Từ ngắn (< 3 ký tự) phải trùng nguyên từ; từ dài chỉ cần nằm trong chữ.
fn score(toks: &[String], c: &Cand) -> Option<i32> {
    if toks.is_empty() { return Some(0); }
    let hay = norm(&format!("{} {}", c.artist, c.name));
    let words: HashSet<&str> = hay.split(' ').filter(|w| !w.is_empty()).collect();
    let hits = toks.iter().filter(|t| words.contains(t.as_str()) || (t.chars().count() >= 3 && hay.contains(t.as_str()))).count();
    let need = if toks.len() <= 2 { toks.len() } else { (toks.len() * 6 + 9) / 10 }; // >= 60%
    if hits < need { return None; }
    let extra = words.iter().filter(|w| !toks.iter().any(|t| t == *w)).count().min(6) as i32; // chữ thừa: kết quả càng "đúng gọn" càng lên đầu
    Some(hits as i32 * 10 - extra)
}

/// Tìm trên các nguồn (song song), bỏ rác + trùng, xếp theo độ khớp.
pub fn search(q: &str) -> Vec<Cand> {
    let q = q.trim();
    let Some(c) = client() else { return vec![] };
    if q.is_empty() { return vec![]; }
    let c = &c;
    let lists: Vec<Vec<Cand>> = std::thread::scope(|sc| {
        let hs = vec![sc.spawn(|| apple(c, q, "album", "VN")), sc.spawn(|| apple(c, q, "album", "US")), sc.spawn(|| apple(c, q, "song", "VN")), sc.spawn(|| deezer(c, q))];
        hs.into_iter().map(|h| h.join().unwrap_or_default()).collect()
    });
    let toks: Vec<String> = norm(q).split(' ').filter(|w| !w.is_empty()).map(String::from).collect();
    let mut scored: Vec<(i32, usize, Cand)> = Vec::new();
    let (mut seen, mut order) = (HashSet::new(), 0usize);
    for l in lists { for it in l {
        order += 1;
        let Some(sc) = score(&toks, &it) else { continue };
        if !seen.insert((norm(&it.name), norm(&it.artist))) { continue; }
        scored.push((sc, order, it));
    } }
    scored.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    scored.into_iter().take(MAX).map(|x| x.2).collect()
}

fn fetch_thumb(c: &reqwest::blocking::Client, url: &str) -> Option<Thumb> {
    let raw = c.get(url).send().ok()?.error_for_status().ok()?.bytes().ok()?;
    let im = image::load_from_memory(&raw).ok()?.thumbnail(200, 200).to_rgba8();
    Some((im.width() as usize, im.height() as usize, im.into_raw()))
}

/// Địa chỉ ảnh nhỏ suy từ địa chỉ ảnh lớn (Apple Music / Deezer) để hiện trong bảng hàng loạt.
pub fn thumb_of(full: &str) -> String { full.replace("100000x100000-999", "300x300bb").replace("/1900x1900-", "/250x250-") }

/// Tải ảnh nhỏ cho lưới (6 luồng nền), gửi từng ảnh về khi xong; ảnh được giải mã và thu nhỏ ở nền, không giữ ảnh gốc.
pub fn load_thumbs(urls: Vec<String>, tx: Sender<(usize, Option<Thumb>)>, ctx: egui::Context) {
    std::thread::spawn(move || {
        let Some(c) = client() else { return };
        let next = AtomicUsize::new(0);
        std::thread::scope(|sc| {
            for _ in 0..urls.len().min(6) {
                sc.spawn(|| loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    if i >= urls.len() { break; }
                    if tx.send((i, fetch_thumb(&c, &urls[i]))).is_err() { break; }
                    ctx.request_repaint();
                });
            }
        });
    });
}

/// Tải ảnh lớn rồi ghi làm bìa vào file nhạc (chuẩn hóa như Tải bìa hàng loạt: vuông, tối thiểu 1200 px).
pub fn use_cover(path: &Path, full: &str) -> Result<(), String> {
    let c = client().ok_or("không tạo được kết nối")?;
    let (data, mime) = to_std(download(&c, full)?)?;
    tagwrite::set_cover(path, data, mime)
}
