//! Thuộc: Lời. Làm: tìm lời trên LRCLIB + NetEase + Lời Việt (loiviet.rs, v1.2.20) (2 truy vấn song song, chạy luồng nền) + lời có sẵn trong tag của file. Không làm: vẽ UI (ui/now/lyric_find.rs), lưu lời (lyrics.rs).
//! Chép cách làm từ app cũ: modules/lyrics/lyrics_core.py (lrclib_search) và ly_web.py (ly_search).
use super::lyrics;
use crossbeam_channel::Sender;
use std::{collections::HashSet, path::PathBuf, time::Duration};

#[derive(Clone)]
pub struct Row { pub title: String, pub album: String, pub artist: String, pub source: String, pub synced: bool, pub text: String }
pub struct Res { pub tok: u32, pub rows: Vec<Row>, pub err: String, pub hidden: usize }

type Q = Vec<(&'static str, String)>;

fn get(c: &reqwest::blocking::Client, q: &Q) -> Result<serde_json::Value, String> {
    let r = c.get("https://lrclib.net/api/search").query(q).send().and_then(|r| r.error_for_status()).map_err(|e| e.to_string())?;
    serde_json::from_str(&r.text().map_err(|e| e.to_string())?).map_err(|e| e.to_string())
}

fn add_rows(v: &serde_json::Value, seen: &mut HashSet<i64>, out: &mut Vec<Row>) {
    let Some(a) = v.as_array() else { return };
    for d in a {
        if let Some(id) = d.get("id").and_then(|x| x.as_i64()) { if !seen.insert(id) { continue; } }
        let s = |k: &str| d.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
        let (syn, pl) = (s("syncedLyrics"), s("plainLyrics"));
        if syn.is_empty() && pl.is_empty() { continue; }
        let synced = !syn.is_empty();
        out.push(Row { title: s("trackName"), album: s("albumName"), artist: s("artistName"), source: "LRCLIB".into(), synced, text: if synced { syn } else { pl } });
    }
}

/// Bỏ phần phụ trong tên bài: (…), […], đuôi " - Remastered", "feat." ... để tìm khớp hơn.
fn clean(s: &str) -> String {
    let (mut o, mut depth) = (String::new(), 0);
    for ch in s.chars() {
        match ch { '(' | '[' | '（' => depth += 1, ')' | ']' | '）' => { if depth > 0 { depth -= 1; } } _ => if depth == 0 { o.push(ch); } }
    }
    let l = o.to_ascii_lowercase();
    let mut cut = o.len();
    for m in [" feat.", " feat ", " ft.", " ft ", " - ", " | "] { if let Some(i) = l.find(m) { cut = cut.min(i); } }
    o[..cut].trim().to_string()
}


/// Lọc rác (v0.8.24): kết quả chỉ giữ khi TÊN BÀI khớp (bằng nhau hoặc chứa nhau, không dấu) VÀ nghệ sĩ khớp (nếu ô Nghệ sĩ có chữ).
fn relevant(r: &Row, title: &str, artist: &str) -> bool {
    use super::bulk::{artists, norm};
    let (want, got) = (norm(&clean(title)), norm(&clean(&r.title)));
    if !want.is_empty() && !(got == want || (got.chars().count() >= 2 && want.contains(&got)) || (want.chars().count() >= 2 && got.contains(&want))) { return false; }
    let wa = artists(artist);
    if wa.is_empty() { return true; }
    let ra = norm(&r.artist);
    wa.iter().any(|a| a.chars().count() >= 2 && (ra.contains(a.as_str()) || a.contains(ra.as_str()) && !ra.is_empty()))
}

/// Nghệ sĩ đầu tiên trong chuỗi "A, B & C".
fn first_artist(s: &str) -> String { s.split(|c| c == ',' || c == '&' || c == ';').next().unwrap_or("").trim().to_string() }

fn rg(c: &reqwest::blocking::Client, url: &str, q: &Q) -> Result<serde_json::Value, String> {
    let r = c.get(url).query(q).header("Referer", "https://music.163.com/").send().and_then(|r| r.error_for_status()).map_err(|e| e.to_string())?;
    serde_json::from_str(&r.text().map_err(|e| e.to_string())?).map_err(|e| e.to_string())
}

/// Nguồn thứ hai: NetEase Cloud Music (API công khai không khóa, có mốc thời gian; nhiều bài Hoa / Hàn / Nhật / Việt). Lấy tối đa 3 bài khớp tên.
fn netease(c: &reqwest::blocking::Client, title: &str, artist: &str) -> Result<Vec<Row>, String> {
    let ct = clean(title);
    let q: Q = vec![("s", format!("{} {}", ct, first_artist(artist)).trim().to_string()), ("type", "1".into()), ("limit", "6".into()), ("offset", "0".into()), ("total", "true".into()), ("csrf_token", String::new())];
    let v = rg(c, "https://music.163.com/api/search/get/web", &q)?;
    let want = crate::core::fold::fold(&ct);
    let mut out = vec![];
    let Some(songs) = v.pointer("/result/songs").and_then(|x| x.as_array()) else { return Ok(out) };
    for s in songs {
        if out.len() >= 3 { break; }
        let name = s.get("name").and_then(|x| x.as_str()).unwrap_or("");
        let nf = crate::core::fold::fold(name);
        if want.is_empty() || !(nf.contains(&want) || want.contains(&nf)) { continue; }
        let Some(id) = s.get("id").and_then(|x| x.as_i64()) else { continue };
        let ar = s.get("artists").and_then(|x| x.as_array()).map(|a| a.iter().filter_map(|x| x.get("name").and_then(|n| n.as_str())).collect::<Vec<_>>().join(", ")).unwrap_or_default();
        let al = s.pointer("/album/name").and_then(|x| x.as_str()).unwrap_or("").to_string();
        let lq: Q = vec![("id", id.to_string()), ("lv", "1".into()), ("kv", "1".into()), ("tv", "-1".into())];
        let Ok(lv) = rg(c, "https://music.163.com/api/song/lyric", &lq) else { continue };
        let text = lv.pointer("/lrc/lyric").and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
        if text.is_empty() { continue; }
        let synced = text.contains("[0");
        out.push(Row { title: name.to_string(), album: al, artist: ar, source: "NetEase".into(), synced, text });
    }
    Ok(out)
}

/// Tìm lời ở luồng nền; kết quả gửi qua `tx` (kèm `tok` để bỏ kết quả của lần tìm cũ) rồi đánh thức giao diện.
/// Nguồn: lời trong tag + LRCLIB (tối đa 5 cách hỏi chạy song song: đủ tên / bỏ phần phụ trong ngoặc, feat / chỉ nghệ sĩ đầu / chỉ tên bài) + NetEase.
pub fn search(ctx: egui::Context, tx: Sender<Res>, tok: u32, path: PathBuf, title: String, artist: String, album: String) {
    std::thread::spawn(move || {
        let mut rows: Vec<Row> = vec![];
        let mut err = String::new();
        let mut hidden = 0usize;
        if let Some(t) = lyrics::embedded_text(&path) {
            let synced = lyrics::parse(&t).map_or(false, |l| l.synced);
            rows.push(Row { title: title.clone(), album: album.clone(), artist: artist.clone(), source: "Metadata tags".into(), synced, text: t });
        }
        if title.is_empty() && artist.is_empty() {
            err = "Nhập tên bài hoặc nghệ sĩ".into();
        } else {
            match reqwest::blocking::Client::builder().timeout(Duration::from_secs(12)).user_agent("just.k-music v2").build() {
                Err(e) => err = format!("Lỗi mạng: {e}"),
                Ok(c) => {
                    let (ct, fa) = (clean(&title), first_artist(&artist));
                    let mut qs: Vec<Q> = vec![];
                    let mut q1: Q = vec![];
                    for (k, v) in [("track_name", &title), ("artist_name", &artist), ("album_name", &album)] { if !v.is_empty() { q1.push((k, v.clone())); } }
                    qs.push(q1);
                    qs.push(vec![("q", format!("{} {}", title, artist).trim().to_string())]);
                    if !ct.is_empty() && (ct != title || fa != artist) {
                        let mut q3: Q = vec![("track_name", ct.clone())];
                        if !fa.is_empty() { q3.push(("artist_name", fa.clone())); }
                        qs.push(q3);
                        qs.push(vec![("q", format!("{} {}", ct, fa).trim().to_string())]);
                    }
                    if !ct.is_empty() { qs.push(vec![("q", ct.clone())]); } // chỉ tên bài (khi tag nghệ sĩ sai / lệch)
                    let hs: Vec<_> = qs.into_iter().map(|q| { let c2 = c.clone(); std::thread::spawn(move || get(&c2, &q)) }).collect();
                    let hn = { let (c2, t2, a2) = (c.clone(), title.clone(), artist.clone()); std::thread::spawn(move || netease(&c2, &t2, &a2)) };
                    let hv = { let (c2, t2, a2) = (c.clone(), ct.clone(), fa.clone()); std::thread::spawn(move || super::loiviet::search(&c2, &t2, &a2)) }; // v1.2.20: thêm Lời Việt (loiviet.com)
                    let (mut seen, mut errs, mut got) = (HashSet::new(), vec![], vec![]);
                    let n = hs.len();
                    for h in hs { match h.join().unwrap_or_else(|_| Err("lỗi luồng".into())) { Ok(v) => add_rows(&v, &mut seen, &mut got), Err(e) => errs.push(e) } }
                    let mut ne = false;
                    match hn.join().unwrap_or_else(|_| Err("lỗi luồng".into())) { Ok(r) => got.extend(r), Err(_) => ne = true }
                    if let Ok(Ok(r)) = hv.join() { got.extend(r); }
                    if got.is_empty() && errs.len() == n && ne { err = format!("Không kết nối được nguồn lời nào (kiểm tra mạng): {}", errs[0]); }
                    let n0 = got.len();
                    got.retain(|r| relevant(r, &title, &artist));
                    hidden = n0 - got.len();
                    got.truncate(40);
                    rows.extend(got);
                }
            }
        }
        let tl = title.to_lowercase();
        rows.sort_by_key(|r| (r.title.to_lowercase() != tl, !r.synced)); // trùng tên lên trước, có mốc thời gian lên trước (như app cũ)
        let _ = tx.send(Res { tok, rows, err, hidden });
        ctx.request_repaint();
    });
}
