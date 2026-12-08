//! Thuộc: Thư viện nhạc (dùng chung thanh phát + trang Đang phát). Làm: tách chuỗi nhiều ca sĩ như app cũ (dấu phẩy, &, ;, feat, ft, x). Không làm: vẽ, lọc thư viện.

pub fn split_artists(s: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    let norm = s.replace(';', ",").replace('&', ",");
    for tok in norm.split(',') {
        let mut piece = String::new();
        for w in tok.split_whitespace() {
            let lw = w.to_lowercase();
            if matches!(lw.as_str(), "feat" | "feat." | "ft" | "ft." | "x") {
                if !piece.is_empty() { out.push(std::mem::take(&mut piece)); }
            } else { if !piece.is_empty() { piece.push(' '); } piece.push_str(w); }
        }
        if !piece.is_empty() { out.push(piece); }
    }
    out.dedup();
    if out.is_empty() && !s.trim().is_empty() { out.push(s.trim().to_string()); }
    out
}
