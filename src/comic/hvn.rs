//! Thuộc: COMIC > nguồn HentaiVnx (https://www.hentaivnx.com). Làm: đọc HTML website (trang chủ ?page=N, trang truyện, trang chương có `var cdn1 = '[...]'`, Theo dõi của HentaiVnx chỉ lưu TRONG MÁY, không đọc website), đổi ra cùng kiểu dữ liệu với api.rs (Item / Detail / Chap) để giao diện dùng chung. Mã truyện = "hv:<slug>". Không làm: bìa (covers.rs), cache (cache.rs), vẽ.
//! Dựng từ 3 trang HTML mẫu người dùng gửi (trang chủ, trang truyện, trang chương). CHƯA thử trên mạng thật: địa chỉ tìm kiếm (/tim-truyen?keyword=), trang Theo dõi và nút Theo dõi / báo đã đọc CHƯA xác minh.
use super::api::{self, html_text, Chap, Detail, Item, Page};
use super::src::HVN_HOST as HOST;
use std::{collections::{HashMap, HashSet}, sync::{Mutex, OnceLock}};

fn chap_urls() -> &'static Mutex<HashMap<String, String>> { static M: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new(); M.get_or_init(|| Mutex::new(HashMap::new())) }
fn img_hosts() -> &'static Mutex<HashSet<String>> { static M: OnceLock<Mutex<HashSet<String>>> = OnceLock::new(); M.get_or_init(|| Mutex::new(HashSet::new())) }

fn enc(s: &str) -> String { s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{:02X}", b) }).collect() }

/// GET trang HTML: thử trực tiếp, bị chặn / lỗi thì qua trình duyệt nhúng (có đăng nhập Google sẵn).
fn get(path: &str, web_only: bool) -> Result<String, String> {
    if !web_only {
        let r = api::client().get(format!("{HOST}{path}")).header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0 Safari/537.36").header("Accept", "text/html,*/*;q=0.8").header("Accept-Language", "vi,en;q=0.8").send();
        if let Ok(r) = r { if r.status().is_success() { if let Ok(t) = r.text() { if !t.contains("Just a moment") && !t.contains("challenge-platform") && t.len() > 1500 { return Ok(t); } } } }
    }
    crate::platform::webfetch::fetch(HOST, path)
}

fn abs(u: &str) -> String { let u = api::unesc(u.trim()); if u.starts_with("//") { format!("https:{u}") } else if u.starts_with('/') { format!("{HOST}{u}") } else { u } }

fn between<'a>(s: &'a str, a: &str, b: &str) -> &'a str { match s.find(a) { Some(i) => { let r = &s[i + a.len()..]; &r[..r.find(b).unwrap_or(r.len())] } None => "" } }

/// Mã truyện (slug) từ địa chỉ /truyen-hentai/<slug>[/chapter-N/ID].
fn slug_of(href: &str) -> String { let r = href.split("/truyen-hentai/").nth(1).unwrap_or(""); r.split(|c| c == '/' || c == '?' || c == '#').next().unwrap_or("").to_string() }

/// Số chương từ địa chỉ .../chapter-2/984634 (10-5 -> 10.5).
fn num_of(href: &str) -> String { let r = href.split("/chapter-").nth(1).unwrap_or(""); r.split('/').next().unwrap_or("").replace('-', ".") }

fn ts() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |t| t.as_secs()) }

/// Các thẻ truyện (<figure>) trong trang danh sách. Dải "Truyện đề cử" không có <figure> nên không lẫn vào.
fn parse_items(t: &str) -> Vec<Item> {
    let mut out: Vec<Item> = vec![];
    for seg in t.split("<figure").skip(1) {
        let seg = seg.split("</figure>").next().unwrap_or(seg);
        let href = between(seg, "href=\"", "\"");
        let slug = slug_of(href);
        if slug.is_empty() || out.iter().any(|x| x.id == format!("hv:{slug}")) { continue; }
        let title = html_text(between(seg, "title=\"", "\""));
        let cover = abs(between(seg, "data-original=\"", "\""));
        let mut lat: Vec<(String, String)> = vec![];
        for li in seg.split("<li class=\"chapter").skip(1).take(2) {
            let n = num_of(between(li, "href=\"", "\""));
            let tm = html_text(between(li, "<i class=\"time\">", "</i>"));
            if !n.is_empty() { lat.push((n, tm)); }
        }
        let chap = lat.first().map(|(n, _)| format!("Chương {n}")).unwrap_or_default();
        let latts = if lat.is_empty() { 0 } else { ts() };
        out.push(Item { id: format!("hv:{slug}"), title: if title.is_empty() { "(không tên)".to_string() } else { title }, cover, chap, lat, latts, rd: String::new(), vw: String::new() });
    }
    out
}

fn page_of(t: &str) -> Result<Page, String> {
    let items = parse_items(t);
    if items.is_empty() { return Err("Không đọc được danh sách HentaiVnx (có thể bị chặn hoặc đổi giao diện website)".to_string()); }
    Ok(Page { items, more: t.contains("rel=\"next\"") })
}

/// "Truyện mới cập nhật", trang p (0, 1, ...) = ?page=p+1.
pub fn recent(p: u32) -> Result<Page, String> {
    let path = if p == 0 { "/".to_string() } else { format!("/?page={}", p + 1) };
    let t = get(&path, false)?;
    super::prog::LIST.step(); // v0.8.5: mạng đã trả lời
    page_of(&t)
}

/// Tìm theo tên (địa chỉ /tim-truyen?keyword= là kiểu website cùng mẫu; CHƯA xác minh).
pub fn search(q: &str) -> Result<Page, String> { page_of(&get(&format!("/tim-truyen?keyword={}", enc(q.trim())), false)?) }

fn li_text(t: &str, cls: &str) -> String {
    let Some(i) = t.find(cls) else { return String::new() };
    let r = &t[i..];
    let r = &r[..r.find("</li>").unwrap_or(r.len())];
    let p2 = r.rfind("<p").map_or(0, |k| k);
    html_text(&r[p2..])
}

/// Trang truyện + danh sách chương (xếp từ nhỏ đến lớn).
pub fn detail(id: &str) -> Result<Detail, String> {
    let slug: String = id.trim_start_matches("hv:").chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').collect();
    if slug.is_empty() { return Err("Thiếu mã truyện".to_string()); }
    let t = get(&format!("/truyen-hentai/{slug}"), false)?;
    let title = html_text(between(&t, "<h1 class=\"title-detail\">", "</h1>"));
    if title.is_empty() { return Err("Không đọc được trang truyện (có thể bị chặn hoặc đổi giao diện website)".to_string()); }
    let digits: String = slug.chars().rev().take_while(|c| c.is_ascii_digit()).collect::<Vec<_>>().into_iter().rev().collect();
    let base = slug.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end_matches('-').to_string();
    let og = abs(between(&t, "property=\"og:image\" content=\"", "\""));
    let cover = if og.starts_with("http") { og } else { format!("{HOST}/images/comics/{base}.jpg") };
    let author = { let a = li_text(&t, "class=\"author row\""); if a.to_lowercase().contains("cập nhật") { String::new() } else { a } };
    let status = li_text(&t, "class=\"status row\"");
    let tags: Vec<String> = match t.find("class=\"kind row\"") { Some(i) => { let r = &t[i..]; let r = &r[..r.find("</li>").unwrap_or(r.len())]; r.split("<a ").skip(1).map(|a| html_text(between(a, ">", "</a>"))).filter(|s| !s.is_empty()).take(12).collect() } None => vec![] };
    let mut chaps: Vec<Chap> = vec![];
    let list = t.split("id=\"nt_listchapter\"").nth(1).unwrap_or("");
    if let Ok(mut m) = chap_urls().lock() {
        for li in list.split("<li class=\"row").skip(1) {
            let href = between(li, "href=\"", "\"");
            let num = num_of(href);
            if num.is_empty() || chaps.iter().any(|c| c.num == num) { continue; }
            let txt = html_text(between(li, ">", "</a>").rsplit('>').next().unwrap_or(""));
            let tit = if txt.to_lowercase().contains("chap") { String::new() } else { txt };
            let date = html_text(between(li, "text-center\">", "</div>"));
            m.insert(format!("{slug}|{num}"), abs(href));
            chaps.push(Chap { num, title: tit, date: date.chars().take(10).collect() });
        }
    }
    chaps.reverse(); // website liệt kê chương mới nhất trước
    Ok(Detail { id: format!("hv:{digits}"), title, cover, status, author, desc: String::new(), tags, chaps })
}

/// Địa chỉ ảnh các trang của một chương (biến `var cdn1 = '[...]'` trong trang chương; cdn2 là bản dự phòng).
pub fn pages(id: &str, num: &str) -> Result<Vec<String>, String> {
    let slug = id.trim_start_matches("hv:").to_string();
    let key = format!("{slug}|{num}");
    let known = chap_urls().lock().ok().and_then(|m| m.get(&key).cloned());
    let url = match known { Some(u) => u, None => { detail(id)?; chap_urls().lock().ok().and_then(|m| m.get(&key).cloned()).ok_or("Không tìm thấy chương này trên website")? } };
    let path = url.trim_start_matches(HOST).to_string();
    let t = get(&path, false)?;
    for n in 1..=4 {
        let k = format!("var cdn{n} = '");
        let raw = between(&t, &k, "';");
        if raw.len() < 4 { continue; }
        let Ok(v) = serde_json::from_str::<Vec<String>>(raw) else { continue };
        let v: Vec<String> = v.into_iter().map(|u| u.split("-----").next().unwrap_or("").to_string()).filter(|u| u.starts_with("http")).collect();
        if v.is_empty() { continue; }
        if let Ok(mut h) = img_hosts().lock() { for u in &v { if let Some(d) = u.split('/').nth(2) { h.insert(d.to_string()); } } }
        return Ok(v);
    }
    Err("Chương chưa có ảnh (hoặc website đổi cách đưa ảnh)".to_string())
}

/// Ảnh trang thuộc máy chủ ảnh HentaiVnx đã gặp ở `pages`?
pub fn is_img(url: &str) -> bool { url.split('/').nth(2).map_or(false, |d| img_hosts().lock().map_or(false, |h| h.contains(d))) }

/// Tải ảnh trang: thử có Referer website, không được thì không Referer.
pub fn page_bytes(url: &str) -> Result<Vec<u8>, String> {
    let mut last = String::new();
    for rf in [true, false] {
        let mut rb = api::client().get(url).header("Accept", "image/avif,image/webp,image/*,*/*;q=0.8").timeout(std::time::Duration::from_secs(25));
        if rf { rb = rb.header("Referer", format!("{HOST}/")); }
        match rb.send() {
            Ok(r) if r.status().is_success() => match r.bytes() { Ok(b) if b.len() <= 12_000_000 => return Ok(b.to_vec()), Ok(_) => return Err("Ảnh quá lớn".to_string()), Err(e) => last = e.to_string() },
            Ok(r) => last = format!("HTTP {}", r.status().as_u16()),
            Err(e) => last = e.without_url().to_string(),
        }
    }
    #[cfg(not(windows))]
    if let Some(b) = crate::platform::proxy::img_hvn(url) { return Ok(b); } // v0.8.56: Android: qua Worker khi tải thẳng bị chặn
    Err(last)
}
