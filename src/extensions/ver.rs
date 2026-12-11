//! Thuộc: Kho tiện ích. Làm: so sánh số phiên bản (1.2.10 > 1.2.9, bản có hậu tố -beta thấp hơn bản chính thức). Không làm: đọc kho, cài đặt.
use std::cmp::Ordering;

fn parse(v: &str) -> (Vec<u64>, String) {
    let t = v.trim().trim_start_matches(|c: char| c == 'v' || c == 'V');
    let (core, pre) = match t.find(|c: char| c == '-' || c == '+') {
        Some(i) => (&t[..i], if t.as_bytes()[i] == b'-' { t[i + 1..].to_string() } else { String::new() }),
        None => (t, String::new()),
    };
    (core.split('.').map(|p| p.trim().parse::<u64>().unwrap_or(0)).collect(), pre)
}

/// So sánh hai chuỗi phiên bản.
pub fn cmp(a: &str, b: &str) -> Ordering {
    let ((na, pa), (nb, pb)) = (parse(a), parse(b));
    for i in 0..na.len().max(nb.len()) {
        let (x, y) = (na.get(i).copied().unwrap_or(0), nb.get(i).copied().unwrap_or(0));
        if x != y { return x.cmp(&y); }
    }
    match (pa.is_empty(), pb.is_empty()) {
        (true, true) => Ordering::Equal,
        (true, false) => Ordering::Greater,
        (false, true) => Ordering::Less,
        _ => pa.cmp(&pb),
    }
}

/// `a` mới hơn `b`.
pub fn newer(a: &str, b: &str) -> bool { cmp(a, b) == Ordering::Greater }

/// Số phiên bản app hiện tại (Cargo.toml).
pub fn app() -> &'static str { env!("CARGO_PKG_VERSION") }
