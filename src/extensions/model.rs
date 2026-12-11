//! Thuộc: Kho tiện ích. Làm: đọc dữ liệu registry (JSON) của một kho thành danh sách tiện ích, bỏ qua mục lỗi thay vì hỏng cả kho; kiểm tra mã tiện ích, chuẩn hóa SHA256. Không làm: tải mạng (net.rs), lưu (store.rs).
//! Định dạng kho (chung, không gắn loại tiện ích): {"version":1,"name":"..","extensions":[{"id","name","version","description","download_url","sha256", + tùy chọn: "details","author","homepage","category","tags","icon_url","size","min_app_version","updated_at"}]}. Chấp nhận thêm tên kiểu camelCase (downloadUrl, iconUrl, displayName, minAppVersion, checksumSha256).
//! Địa chỉ tải / biểu tượng viết tương đối được nối theo địa chỉ của kho.
use crate::core::nfc::nfc_vi;
use serde_json::Value;
use std::collections::HashSet;

pub const REG_VER: u64 = 1; // định dạng kho mới nhất app hiểu
const MAX_ENTRIES: usize = 5000;

#[derive(Clone, Debug, Default)]
pub struct Entry {
    pub id: String, pub name: String, pub version: String, pub description: String, pub details: String,
    pub author: String, pub homepage: String, pub category: String, pub tags: Vec<String>,
    pub download_url: String, pub icon_url: String, pub sha256: String, pub size: u64,
    pub min_app: String, pub updated_at: String,
}
#[derive(Clone, Debug, Default)]
pub struct Registry { pub name: String, pub updated_at: String, pub entries: Vec<Entry>, pub skipped: usize }

/// Mã tiện ích hợp lệ: chữ thường / số / . _ - , 1-64 ký tự, bắt đầu bằng chữ hoặc số (dùng làm tên thư mục nên không cho / \ ..).
pub fn valid_id(id: &str) -> bool {
    let b = id.as_bytes();
    !b.is_empty() && b.len() <= 64 && (b[0].is_ascii_lowercase() || b[0].is_ascii_digit())
        && b.iter().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'.' || *c == b'_' || *c == b'-')
        && !id.contains("..")
}

/// SHA256 hợp lệ (64 ký tự hex, chấp nhận tiền tố "sha256:") -> chữ thường; sai thì trả chuỗi rỗng.
pub fn norm_sha(s: &str) -> String {
    let t = s.trim().to_ascii_lowercase();
    let t = t.strip_prefix("sha256:").unwrap_or(&t).to_string();
    if t.len() == 64 && t.bytes().all(|c| c.is_ascii_hexdigit()) { t } else { String::new() }
}

fn cut(s: String, max: usize) -> String { if s.chars().count() > max { s.chars().take(max).collect() } else { s } }

fn pick(v: &Value, keys: &[&str], max: usize) -> String {
    for k in keys {
        if let Some(x) = v.get(*k).and_then(|x| x.as_str()) {
            let t = x.trim();
            if !t.is_empty() { return cut(nfc_vi(t), max); } // B11: chữ từ mạng qua nfc_vi một lần ở đầu vào
        }
    }
    String::new()
}

fn join(base: &reqwest::Url, rel: &str) -> String {
    if rel.is_empty() { return String::new(); }
    base.join(rel).map(|u| u.to_string()).unwrap_or_default()
}

/// Đọc nội dung kho. `base` = địa chỉ kho (để nối địa chỉ tương đối).
pub fn parse_registry(text: &str, base: &str) -> Result<Registry, String> {
    let v: Value = serde_json::from_str(text).map_err(|e| format!("Dữ liệu kho không đọc được: {}", e))?;
    let base_url = reqwest::Url::parse(base).map_err(|_| "Địa chỉ kho không hợp lệ".to_string())?;
    let (arr, name, upd): (&Vec<Value>, String, String) = if let Some(a) = v.as_array() {
        (a, String::new(), String::new())
    } else {
        if let Some(ver) = v.get("version").and_then(|x| x.as_u64()) {
            if ver > REG_VER { return Err(format!("Kho dùng định dạng mới hơn (v{}), hãy cập nhật app", ver)); }
        }
        let a = v.get("extensions").and_then(|x| x.as_array()).ok_or_else(|| "Kho thiếu danh sách \"extensions\"".to_string())?;
        (a, pick(&v, &["name"], 80), pick(&v, &["updated_at", "updatedAt"], 40))
    };
    let mut reg = Registry { name, updated_at: upd, entries: Vec::new(), skipped: 0 };
    let mut seen: HashSet<String> = HashSet::new();
    for it in arr.iter() {
        if reg.entries.len() >= MAX_ENTRIES { reg.skipped += 1; continue; }
        let id = it.get("id").and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
        let version = pick(it, &["version"], 40);
        let dl = pick(it, &["download_url", "downloadUrl"], 600);
        if !valid_id(&id) || version.is_empty() || dl.is_empty() || !seen.insert(id.clone()) { reg.skipped += 1; continue; }
        let name = pick(it, &["display_name", "displayName", "name"], 80);
        let tags: Vec<String> = it.get("tags").and_then(|x| x.as_array())
            .map(|a| a.iter().filter_map(|t| t.as_str()).map(|t| cut(nfc_vi(t.trim()), 30)).filter(|t| !t.is_empty()).take(12).collect())
            .unwrap_or_default();
        reg.entries.push(Entry {
            name: if name.is_empty() { id.clone() } else { name },
            id, version,
            description: pick(it, &["description"], 400),
            details: pick(it, &["details", "long_description", "longDescription"], 4000),
            author: pick(it, &["author"], 80), homepage: pick(it, &["homepage"], 300), category: pick(it, &["category"], 40), tags,
            download_url: join(&base_url, &dl),
            icon_url: join(&base_url, &pick(it, &["icon_url", "iconUrl"], 600)),
            sha256: norm_sha(&pick(it, &["sha256", "checksum_sha256", "checksumSha256"], 100)),
            size: it.get("size").and_then(|x| x.as_u64()).unwrap_or(0),
            min_app: pick(it, &["min_app_version", "minAppVersion"], 40),
            updated_at: pick(it, &["updated_at", "updatedAt"], 40),
        });
    }
    reg.entries.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(reg)
}
