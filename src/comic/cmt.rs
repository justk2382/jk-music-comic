//! Thuộc: COMIC > bình luận. Làm: lấy bình luận của một truyện (GET /api/comic/comments, đường lấy từ cm_cmt.py của app cũ) và làm sạch: @@mã@@ -> #tên, <br> -> xuống dòng, bỏ thẻ HTML, chữ qua nfc_vi. Không làm: vẽ (ui/comic/comments.rs), trả lời / cảm xúc / xóa / báo cáo (bước 3c), cache đĩa. v0.7.9: có GỬI bình luận gốc (`send`).
//! Dựng lại từ modules/comic/cm_cmt.py (comments, _item, _clean).
use super::api;
use crate::core::nfc::{clean_name, nfc_vi};
use serde_json::Value;
use std::collections::HashMap;

/// Một bình luận (gốc hoặc trả lời). `rx` = số cảm xúc theo thứ tự Thích, Thương, Haha, Buồn, Giận.
#[derive(Clone, Default, Debug)]
pub struct Cmt { pub id: String, pub name: String, pub ch: String, pub rk: String, pub time: String, pub text: String, pub spoil: bool, pub pin: bool, pub own: bool, pub rx: [u32; 5], pub kids: Vec<Cmt> }

pub struct CmtPage { pub items: Vec<Cmt>, pub more: bool }

const RX_KEYS: [&str; 5] = ["like", "care", "haha", "sad", "angry"];

fn enc(s: &str) -> String {
    s.chars().filter(|c| !c.is_control()).take(24).map(|c| if c.is_ascii_alphanumeric() || "-_.".contains(c) { c.to_string() } else { c.to_string().bytes().map(|b| format!("%{b:02X}")).collect() }).collect()
}

fn vs(v: &Value, k: &str) -> String {
    match v.get(k) { Some(Value::String(s)) => s.clone(), Some(Value::Number(n)) => n.to_string(), _ => String::new() }
}
fn vn(v: &Value, k: &str) -> u32 {
    match v.get(k) { Some(Value::Number(n)) => n.as_u64().unwrap_or(0).min(u32::MAX as u64) as u32, Some(Value::String(s)) => s.trim().parse().unwrap_or(0), _ => 0 }
}
fn vb(v: &Value, k: &str) -> bool {
    match v.get(k) { Some(Value::Bool(b)) => *b, Some(Value::Number(n)) => n.as_i64().unwrap_or(0) != 0, Some(Value::String(s)) => s == "true" || s == "1", _ => false }
}

/// v0.8.31: bỏ thẻ HTML; nội dung thẻ <a> / <span> bắt đầu bằng "#" (ngắn) được bọc U+E000..U+E001 = #tên được tag (tô xanh ở comments.rs).
fn strip(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let b = s.replace("<br />", "\n").replace("<br/>", "\n").replace("<br>", "\n");
    let (mut inside, mut tag, mut st) = (false, String::new(), Vec::<usize>::new());
    for c in b.chars() {
        if !inside { if c == '<' { inside = true; tag.clear(); } else { out.push(c); } continue; }
        if c != '>' { tag.push(c); continue; }
        inside = false;
        let t = tag.trim().to_ascii_lowercase();
        if let Some(n) = t.strip_prefix('/') {
            if matches!(n.trim(), "a" | "span") {
                if let Some(p) = st.pop() { if out[p + 3..].starts_with('#') && out[p + 3..].chars().count() <= 80 { out.push('\u{E001}'); } else { out.replace_range(p..p + 3, ""); } }
            }
        } else if matches!(t.split(|ch: char| ch.is_whitespace() || ch == '/').next().unwrap_or(""), "a" | "span") {
            st.push(out.len()); out.push('\u{E000}');
        }
    }
    for p in st.into_iter().rev() { out.replace_range(p..p + 3, ""); }
    api::unesc(&api::unesc(&out)) // 2 lượt: bình luận có thể bị mã hóa hai lần (&amp;agrave;)
}

/// Nội dung: @@mã@@ thành #tên (không biết tên thì bỏ), bỏ thẻ HTML, tối đa 1500 ký tự.
fn clean(s: &str, names: &HashMap<String, String>) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(i) = rest.find("@@") {
        out.push_str(&rest[..i]);
        let r = &rest[i + 2..];
        match r.find("@@") {
            Some(j) => { if let Some(n) = names.get(&r[..j]).filter(|n| !n.is_empty()) { out.push('\u{E000}'); out.push('#'); out.push_str(n); out.push('\u{E001}'); } rest = &r[j + 2..]; }
            None => { rest = r; }
        }
    }
    out.push_str(rest);
    let t: String = nfc_vi(strip(&out).trim()).chars().take(1500).collect();
    // v0.8.31: website gửi "#Tên ..." thuần chữ (không thẻ) => nhận tên dài nhất khớp tên người trong cụm bình luận này (cha / anh em)
    if !t.contains('\u{E000}') && t.starts_with('#') {
        if let Some(n) = names.values().filter(|n| !n.is_empty() && t[1..].starts_with(n.as_str())).max_by_key(|n| n.len()) {
            return format!("\u{E000}#{}\u{E001}{}", n, &t[1 + n.len()..]);
        }
    }
    t
}

fn short(s: &str, n: usize) -> String { nfc_vi(strip(s).trim()).chars().filter(|c| !matches!(c, '\u{E000}' | '\u{E001}')).take(n).collect() }
/// v0.8.14: như `short` nhưng cho TÊN / huy hiệu (bỏ ký tự lạ làm ô vuông, xem core/nfc.rs `clean_name`).
fn nshort(s: &str, n: usize) -> String { clean_name(strip(s).trim()).chars().filter(|c| !matches!(c, '\u{E000}' | '\u{E001}')).take(n).collect() }

fn item(c: &Value, names: &HashMap<String, String>) -> Cmt {
    let mut rx = [0u32; 5];
    for (i, k) in RX_KEYS.iter().enumerate() { rx[i] = vn(c, k); }
    Cmt { id: short(&vs(c, "id"), 40), name: nshort(&vs(c, "username"), 60), ch: short(&vs(c, "chapterNumber"), 20), rk: nshort(&vs(c, "title"), 40), time: short(&vs(c, "dateTime"), 40), text: clean(&vs(c, "content"), names), spoil: vb(c, "spoil"), pin: vb(c, "attached"), own: vb(c, "owner"), rx, kids: vec![] }
}

/// Bình luận của truyện `id` (mã SỐ của website, Detail.id), `num` = số chương ("" = bình luận của truyện), trang `page` từ 0.
pub fn comments(id: &str, num: &str, page: u32) -> Result<CmtPage, String> {
    if super::src::is_hv(id) { return Err("HentaiVnx: chưa có bình luận trong app".to_string()); }
    let (_, body) = api::get(&format!("/api/comic/comments?value={}&extraData={}&p={}", enc(id), enc(num), page.min(200)))?;
    let j: Value = serde_json::from_str(&body).map_err(|_| "Website trả dữ liệu lạ (có thể bị chặn hoặc đổi giao diện)".to_string())?;
    if !vb(&j, "status") {
        let m = j.get("messages").and_then(Value::as_array).and_then(|a| a.first()).and_then(Value::as_str).unwrap_or("Website từ chối bình luận");
        return Err(short(m, 120));
    }
    let r = j.get("result").cloned().unwrap_or(Value::Null);
    let mut items = vec![];
    for c in r.get("comments").and_then(Value::as_array).map(|a| a.as_slice()).unwrap_or(&[]).iter().take(60) {
        if !c.is_object() { continue; }
        let kids: Vec<&Value> = c.get("childrenComments").and_then(Value::as_array).map(|a| a.iter().filter(|k| k.is_object()).take(100).collect()).unwrap_or_default();
        let mut names = HashMap::new();
        for x in std::iter::once(c).chain(kids.iter().copied()) { names.insert(short(&vs(x, "id"), 40), nshort(&vs(x, "username"), 60)); }
        let mut it = item(c, &names);
        it.kids = kids.iter().map(|k| item(k, &names)).collect();
        items.push(it);
    }
    Ok(CmtPage { items, more: vb(&r, "hasMore") })
}

/// v0.7.9: gửi bình luận GỐC (app cũ cm_cmt.py `send`: POST /api/user/addComment, comicId = mã số truyện, chapterNumber = số chương, "" = bình luận của truyện). Ok((đã đăng, thông báo)); đã đăng = false khi website bảo đợi.
pub fn send(id: &str, num: &str, text: &str) -> Result<(bool, String), String> {
    if super::src::is_hv(id) { return Err("HentaiVnx: chưa gửi được bình luận trong app".to_string()); }
    let t = text.trim();
    let n = t.chars().count();
    if n < 5 { return Err("Bình luận cần ít nhất 5 ký tự".to_string()); }
    if n > 500 { return Err("Bình luận tối đa 500 ký tự".to_string()); }
    let num: String = num.chars().take(20).collect();
    let body = api::post_form("/api/user/addComment", &[("comicId", id), ("chapterNumber", &num), ("content", t), ("type", "")])?;
    let j: Value = serde_json::from_str(&body).map_err(|_| "Website trả dữ liệu lạ (có thể chưa đăng nhập)".to_string())?;
    if !vb(&j, "status") {
        let m = j.get("messages").and_then(Value::as_array).and_then(|a| a.first()).and_then(Value::as_str).unwrap_or("Website từ chối bình luận (có thể chưa đăng nhập)");
        return Err(short(m, 160));
    }
    let r = j.get("result").cloned().unwrap_or(Value::Null);
    let msg = r.get("message").and_then(Value::as_str).map(|m| short(m, 160)).unwrap_or_default();
    if vb(&r, "wait") { return Ok((false, if msg.is_empty() { "Bạn gửi quá nhanh, hãy đợi giây lát".to_string() } else { msg })); }
    Ok((true, msg))
}

const REACT: [&str; 5] = ["LIKE", "CARE", "HAHA", "SAD", "ANGRY"];

fn id_ok(s: &str) -> bool { !s.is_empty() && s.len() <= 40 && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') }

/// v0.8.13: xóa / báo cáo / cảm xúc (app cũ cm_cmt.py `act`). kind: "delete" {id = mã gốc, childId = mã trả lời hoặc rỗng}, "report" {index, commentId = mã gốc}, "react" {index, commentId = mã gốc, type}. index: 0 = bình luận gốc, i = trả lời thứ i (từ 1). Trả về "01" (thêm / đổi cảm xúc), "02" (gỡ) hoặc rỗng.
pub fn act(kind: &str, root: &str, index: usize, child: &str, typ: usize) -> Result<String, String> {
    if !id_ok(root) || (!child.is_empty() && !id_ok(child)) { return Err("Mã bình luận không hợp lệ".to_string()); }
    let ix = index.min(200).to_string();
    let (path, form): (&str, Vec<(&str, &str)>) = match kind {
        "delete" => ("/api/user/deleteComment", vec![("id", root), ("childId", child)]),
        "report" => ("/api/user/reportComment", vec![("index", ix.as_str()), ("commentId", root)]),
        "react" => ("/api/user/addReactComment", vec![("index", ix.as_str()), ("commentId", root), ("type", REACT.get(typ).copied().ok_or("Cảm xúc không hợp lệ")?)]),
        _ => return Err("Hành động không hợp lệ".to_string()),
    };
    let body = api::post_form(path, &form)?;
    let j: Value = serde_json::from_str(&body).map_err(|_| "Website trả dữ liệu lạ (có thể chưa đăng nhập)".to_string())?;
    if !vb(&j, "status") {
        let m = j.get("messages").and_then(Value::as_array).and_then(|a| a.first()).and_then(Value::as_str).unwrap_or("Website từ chối (có thể chưa đăng nhập)");
        return Err(short(m, 160));
    }
    if kind == "react" {
        let st = vs(&j, "result");
        if st == "00" { return Err("Website không nhận cảm xúc này".to_string()); }
        return Ok(st);
    }
    Ok(String::new())
}
