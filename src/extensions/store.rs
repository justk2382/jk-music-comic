//! Thuộc: Kho tiện ích. Làm: lưu / nạp trạng thái ổn định (danh sách kho, tiện ích đã cài) bằng ghi nguyên tử + bản sao dự phòng, cache registry và biểu tượng ra đĩa (B3.8), đường dẫn gói đã cài. Không làm: tải mạng (net.rs), quyết định cài (hub.rs).
//! Thư mục: <data>/extensions/{state.json, state.json.prev, registry/, icons/, installed/<id>/<phiên bản>/<file>, tmp/}.
use super::{model::valid_id, net::sha256_hex};
use crate::core::paths;
use serde::{Deserialize, Serialize};
use std::{fs, io::Write, path::{Path, PathBuf}};

pub const STATE_VER: u32 = 1;
fn yes() -> bool { true }

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct RepoRec {
    pub url: String,
    #[serde(default)] pub name: String,
    #[serde(default = "yes")] pub enabled: bool,
    #[serde(default)] pub last_ok: u64,
    #[serde(default)] pub last_err: String,
}
#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Installed {
    pub id: String,
    #[serde(default)] pub name: String,
    pub version: String,
    #[serde(default)] pub repo: String,
    pub file: String, // đường dẫn tương đối trong thư mục extensions/, dạng installed/<id>/<ver>/<tên file>
    pub sha256: String,
    #[serde(default)] pub size: u64,
    #[serde(default)] pub at: u64,
    #[serde(default)] pub icon_url: String,
}
#[derive(Serialize, Deserialize, Clone, Default)]
pub struct State {
    #[serde(default)] pub v: u32, // != STATE_VER nghĩa là chưa nạp an toàn -> KHÔNG được ghi đè file trạng thái
    #[serde(default)] pub repos: Vec<RepoRec>,
    #[serde(default)] pub installed: Vec<Installed>,
}

pub fn root() -> PathBuf { paths::ext_dir() }
fn state_file() -> PathBuf { root().join("state.json") }
fn prev_file() -> PathBuf { root().join("state.json.prev") }

pub fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(p) = path.parent() { fs::create_dir_all(p)?; }
    let mut t = path.as_os_str().to_owned();
    t.push(".tmp");
    let t = PathBuf::from(t);
    { let mut f = fs::File::create(&t)?; f.write_all(bytes)?; f.sync_all()?; }
    fs::rename(&t, path)
}

pub fn save_state(st: &State) -> Result<(), String> {
    if st.v != STATE_VER { return Err("Trạng thái chưa nạp an toàn nên không ghi đè (tránh mất dữ liệu)".into()); }
    let js = serde_json::to_vec_pretty(st).map_err(|e| e.to_string())?;
    let f = state_file();
    if f.exists() { let _ = fs::copy(&f, prev_file()); }
    write_atomic(&f, &js).map_err(|e| e.to_string())
}

fn stamp() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) }

/// Nạp trạng thái. Trả (trạng thái, ghi chú cho người dùng nếu có chuyện). File hỏng: khôi phục từ bản sao, giữ lại file hỏng (đổi tên, không xóa).
pub fn load_state() -> (State, Option<String>) {
    let f = state_file();
    let raw = match fs::read(&f) {
        Ok(r) => r,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return (State { v: STATE_VER, ..Default::default() }, None),
        Err(e) => return (State::default(), Some(format!("Không đọc được trạng thái tiện ích ({}); tạm thời không ghi để giữ dữ liệu cũ", e))),
    };
    if let Ok(mut s) = serde_json::from_slice::<State>(&raw) { s.v = STATE_VER; return (s, None); }
    let bad = root().join(format!("state.corrupt-{}.json", stamp()));
    let _ = fs::rename(&f, &bad);
    if let Ok(r2) = fs::read(prev_file()) {
        if let Ok(mut s) = serde_json::from_slice::<State>(&r2) { s.v = STATE_VER; return (s, Some("File trạng thái bị hỏng, đã khôi phục từ bản sao gần nhất (file hỏng được giữ lại để kiểm tra)".into())); }
    }
    (State { v: STATE_VER, ..Default::default() }, Some("File trạng thái bị hỏng và không có bản sao: bắt đầu danh sách mới. File hỏng được giữ lại; các gói đã cài vẫn nằm trong thư mục tiện ích".into()))
}

fn h16(url: &str) -> String { sha256_hex(url.as_bytes())[..16].to_string() }
fn reg_file(url: &str) -> PathBuf { root().join("registry").join(format!("{}.json", h16(url))) }
pub fn save_registry(url: &str, text: &str) -> std::io::Result<()> { write_atomic(&reg_file(url), text.as_bytes()) }
pub fn load_registry(url: &str) -> Option<String> { fs::read_to_string(reg_file(url)).ok() }
pub fn delete_registry(url: &str) { let _ = fs::remove_file(reg_file(url)); }

pub fn icon_file(url: &str) -> PathBuf { root().join("icons").join(format!("{}.bin", h16(url))) }
pub fn clear_icons() { let _ = fs::remove_dir_all(root().join("icons")); }
/// Xóa file tạm còn sót (tải dở lần trước).
pub fn clean_tmp() { let _ = fs::remove_dir_all(root().join("tmp")); }

/// Biến chuỗi thành một đoạn tên thư mục / file an toàn (chỉ chữ, số, . _ + -).
pub fn safe_seg(s: &str) -> String {
    let t: String = s.chars().map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '+' || c == '-' { c } else { '_' }).collect();
    let t = t.trim_start_matches('.').to_string();
    if t.is_empty() { "x".into() } else { t.chars().take(80).collect() }
}

/// Đường dẫn tuyệt đối của gói đã cài; None nếu bản ghi bất thường (id lạ, có "..", không nằm trong installed/).
pub fn package_path(rec: &Installed) -> Option<PathBuf> {
    if !valid_id(&rec.id) || rec.file.contains("..") || rec.file.contains('\\') || !rec.file.starts_with("installed/") { return None; }
    Some(root().join(&rec.file))
}
/// Thư mục chứa mọi phiên bản của một tiện ích.
pub fn id_dir(id: &str) -> Option<PathBuf> { if valid_id(id) { Some(root().join("installed").join(id)) } else { None } }
/// Thư mục của MỘT phiên bản đã cài (cha của file gói); chỉ trả khi nằm trong installed/.
pub fn version_dir(rec: &Installed) -> Option<PathBuf> {
    let p = package_path(rec)?;
    let d = p.parent()?.to_path_buf();
    if d.starts_with(root().join("installed")) && d != root().join("installed") { Some(d) } else { None }
}
