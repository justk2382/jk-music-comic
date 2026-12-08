//! Thuộc: tìm kiếm. Làm: chuẩn hóa chữ để so khớp không dấu (gõ "son tung" vẫn ra "Sơn Tùng"): chữ thường, bỏ dấu tiếng Việt, đ -> d. Không làm: duyệt danh sách / lọc bài (library/lib_page.rs, ui/common/quick.rs).

/// Bỏ dấu + chữ thường. Gọi lại nhiều lần vẫn cho cùng kết quả.
pub fn fold(s: &str) -> String {
    const MAP: [(char, &str); 7] = [
        ('a', "àáạảãâầấậẩẫăằắặẳẵ"), ('e', "èéẹẻẽêềếệểễ"), ('i', "ìíịỉĩ"), ('o', "òóọỏõôồốộổỗơờớợởỡ"),
        ('u', "ùúụủũưừứựửữ"), ('y', "ỳýỵỷỹ"), ('d', "đ"),
    ];
    let mut out = String::with_capacity(s.len());
    for ch in s.chars().flat_map(|c| c.to_lowercase()) {
        if ('\u{300}'..='\u{36f}').contains(&ch) { continue; } // dấu rời (chuỗi NFD)
        match MAP.iter().find(|(_, set)| set.contains(ch)) { Some((b, _)) => out.push(*b), None => out.push(ch) }
    }
    out
}
