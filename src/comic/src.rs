//! Thuộc: COMIC > nguồn truyện. Làm: nhớ đang dùng nguồn nào (Góc Truyện Tranh hay HentaiVnx), lưu ra data/comic_cache/source.txt, đưa hậu tố tên file cache theo nguồn. Không làm: gọi mạng (api.rs, hvn.rs), vẽ nút (ui/common/tabbar.rs).
use std::sync::{atomic::{AtomicU8, Ordering}, OnceLock};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Src { Goc, Hvn }

pub const HVN_HOST: &str = "https://www.hentaivnx.com";

fn cell() -> &'static AtomicU8 {
    static C: OnceLock<AtomicU8> = OnceLock::new();
    C.get_or_init(|| {
        let v = std::fs::read_to_string(crate::core::paths::comic_dir().join("source.txt")).map_or(0, |s| if s.trim() == "hvn" { 1 } else { 0 });
        AtomicU8::new(v)
    })
}

pub fn cur() -> Src { if cell().load(Ordering::Relaxed) == 1 { Src::Hvn } else { Src::Goc } }

/// Đổi nguồn; ghi đĩa chỉ khi có đổi (B3.10).
pub fn set(s: Src) {
    let v = if s == Src::Hvn { 1 } else { 0 };
    if cell().swap(v, Ordering::Relaxed) == v { return; }
    let d = crate::core::paths::comic_dir();
    let _ = std::fs::create_dir_all(&d);
    let _ = std::fs::write(d.join("source.txt"), if v == 1 { "hvn" } else { "goc" });
}

/// Hậu tố tên file cache: nguồn Góc Truyện giữ tên cũ.
pub fn sfx() -> &'static str { if cur() == Src::Hvn { "_hv" } else { "" } }

/// Mã truyện của HentaiVnx luôn bắt đầu bằng "hv:".
pub fn is_hv(id: &str) -> bool { id.starts_with("hv:") }

/// Tên miền tài khoản của nguồn đang chọn (dùng cho đăng nhập khung nhúng).
pub fn host() -> String { if cur() == Src::Hvn { HVN_HOST.to_string() } else { super::api::host() } }
