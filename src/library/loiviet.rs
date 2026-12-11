//! Thuộc: Lời. Làm: tìm lời trên loiviet.com (v1.2.20, người dùng yêu cầu): trang tìm kiếm -> tối đa 3 trang bài -> lấy lời (không có mốc thời gian). Không làm: LRCLIB / NetEase (lrclib.rs), vẽ UI.
//! Cách đọc trang là ĐOÁN theo cấu trúc web thường gặp (JSON-LD "lyrics", chuỗi "lyrics" trong dữ liệu trang, khối class có chữ lyric): Chưa xác minh trên trang thật.
use super::lrclib::Row;

const HOST: &str = "https://loiviet.com";

fn strip(h: &str) -> String {
    let h = h.replace("<br>", "\n").replace("<br/>", "\n").replace("<br />", "\n").replace("</p>", "\n").replace("</div>", "\n");
    let (mut out, mut tag) = (String::new(), false);
    for ch in h.chars() { match ch { '<' => tag = true, '>' => tag = false, c if !tag => out.push(c), _ => {} } }
    out.replace("&amp;", "&").replace("&quot;", "\"").replace("&#39;", "'").replace("&#x27;", "'").replace("&nbsp;", " ").replace("&lt;", "<").replace("&gt;", ">")
}

/// Đọc chuỗi JSON bắt đầu tại dấu " ở vị trí `i`.
fn json_str(s: &str, i: usize) -> Option<String> {
    let b = s.as_bytes(); if b.get(i) != Some(&b'"') { return None; }
    let mut j = i + 1; let mut esc = false;
    while j < b.len() { if esc { esc = false } else if b[j] == b'\\' { esc = true } else if b[j] == b'"' { break } j += 1; }
    serde_json::from_str::<String>(&s[i..=j.min(b.len() - 1)]).ok()
}

fn lyric_of(page: &str) -> Option<String> {
    // 1) "lyrics":{"@type":"CreativeWork","text":"..."} hoặc "lyrics":"..."
    let mut from = 0;
    while let Some(k) = page[from..].find("\"lyrics\"") {
        let at = from + k + 8; from = at;
        let rest = page[at..].trim_start_matches(|c: char| c == ':' || c.is_whitespace());
        let off = page.len() - rest.len();
        let t = if rest.starts_with('"') { json_str(page, off) } else { rest.find("\"text\"").filter(|p| *p < 200).and_then(|p| { let r2 = &rest[p + 6..]; let r3 = r2.trim_start_matches(|c: char| c == ':' || c.is_whitespace()); json_str(page, page.len() - r3.len()) }) };
        if let Some(t) = t.map(|t| strip(&t)).filter(|t| t.lines().filter(|l| !l.trim().is_empty()).count() >= 4) { return Some(t); }
    }
    // 2) khối có class chứa "lyric"
    let i = page.find("class=\"lyric").or_else(|| page.find("lyric-content")).or_else(|| page.find("class=\"lyrics"))?;
    let st = page[i..].find('>')? + i + 1;
    let en = page[st..].find("</section>").or_else(|| page[st..].find("</article>")).map_or(page.len().min(st + 20000), |e| st + e);
    let t = strip(&page[st..en]);
    let t = t.lines().map(str::trim).collect::<Vec<_>>().join("\n").trim().to_string();
    (t.lines().filter(|l| !l.is_empty()).count() >= 4).then_some(t)
}

fn h1(page: &str) -> String {
    page.find("<h1").and_then(|i| { let s = page[i..].find('>')? + i + 1; let e = page[s..].find("</h1>")? + s; Some(strip(&page[s..e]).trim().to_string()) }).unwrap_or_default()
}
fn singer(page: &str) -> String {
    page.find("href=\"/ca-si/").or_else(|| page.find("href=\"https://loiviet.com/ca-si/")).and_then(|i| { let s = page[i..].find('>')? + i + 1; let e = page[s..].find("</a>")? + s; Some(strip(&page[s..e]).trim().to_string()) }).unwrap_or_default()
}

/// Tìm theo "tên bài + ca sĩ"; trả tối đa 3 bài (đã chuẩn hóa NFC, B11).
pub fn search(c: &reqwest::blocking::Client, title: &str, artist: &str) -> Result<Vec<Row>, String> {
    let q = format!("{} {}", title, artist).trim().to_string();
    let page = c.get(format!("{HOST}/tim-kiem")).query(&[("q", q.as_str())]).send().and_then(|r| r.error_for_status()).and_then(|r| r.text()).map_err(|e| e.to_string())?;
    let mut links: Vec<String> = vec![];
    let mut from = 0;
    while let Some(k) = page[from..].find("/bai-hat/") {
        let i = from + k; from = i + 9;
        let e = page[i..].find(|ch: char| ch == '"' || ch == '\'' || ch == '?' || ch == '#' || ch.is_whitespace()).map_or(page.len(), |e| i + e);
        let l = page[i..e].to_string();
        if l.len() > 9 && !links.contains(&l) { links.push(l); }
        if links.len() >= 3 { break; }
    }
    let mut out = vec![];
    for l in links {
        let Ok(p) = c.get(format!("{HOST}{l}")).send().and_then(|r| r.error_for_status()).and_then(|r| r.text()) else { continue };
        let Some(text) = lyric_of(&p) else { continue };
        let nf = crate::core::nfc::nfc_vi;
        out.push(Row { title: nf(&h1(&p)), album: String::new(), artist: nf(&singer(&p)), source: "Lời Việt".into(), synced: false, text: nf(&text) });
    }
    Ok(out)
}
