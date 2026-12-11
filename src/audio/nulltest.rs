//! Thuộc: âm thanh. Làm: so sánh hai file (null test): canh khớp, cân âm lượng rồi trừ nhau, trả câu kết luận. Không làm: giao diện (ui/now/loud_view.rs).
use rodio::{Decoder, Source};
use std::{fs::File, io::BufReader, path::Path};

fn mono(p: &Path) -> Option<(Vec<f32>, u32)> {
    let d = Decoder::new(BufReader::new(File::open(p).ok()?)).ok()?;
    let (n, rate) = (d.channels().max(1) as usize, d.sample_rate());
    let mut out = Vec::new();
    let (mut sum, mut c) = (0.0f32, 0);
    for s in d.take(rate as usize * n * 600) { // tối đa 10 phút
        sum += s as f32 / 32768.0; c += 1;
        if c == n { out.push(sum / n as f32); sum = 0.0; c = 0; }
    }
    Some((out, rate))
}

pub fn compare(a: &Path, b: &Path) -> String {
    let (Some((x, rx)), Some((y, ry))) = (mono(a), mono(b)) else { return "Không đọc được một trong hai file.".into() };
    if rx != ry { return format!("Khác tần số lấy mẫu ({rx} Hz và {ry} Hz) nên không trừ trực tiếp được."); }
    const SEG: usize = 4096;
    if x.len() < SEG * 4 || y.len() < SEG * 4 { return "File quá ngắn.".into(); }
    let start = x.len() / 3;
    let seg = &x[start..start + SEG];
    let max = rx as isize; // lệch tối đa 1 giây
    let mut best = (f32::MIN, 0isize);
    for lag in -max..=max {
        let at = start as isize + lag;
        if at < 0 || at as usize + SEG > y.len() { continue; }
        let w = &y[at as usize..at as usize + SEG];
        let (mut dot, mut en) = (0.0f32, 1e-9f32);
        for (p, q) in seg.iter().zip(w) { dot += p * q; en += q * q; }
        let score = dot / en.sqrt();
        if score > best.0 { best = (score, lag); }
    }
    let lag = best.1;
    let pairs = || x.iter().enumerate().filter_map(|(i, p)| { let j = i as isize + lag; (j >= 0).then(|| y.get(j as usize)).flatten().map(|q| (*p as f64, *q as f64)) });
    let (xy, yy, xx, n) = pairs().fold((0.0, 0.0, 0.0, 0u64), |a, (p, q)| (a.0 + p * q, a.1 + q * q, a.2 + p * p, a.3 + 1));
    if n == 0 || xx <= 0.0 || yy <= 0.0 { return "Không có phần chung để so.".into(); }
    let g = xy / yy;
    let diff = pairs().map(|(p, q)| (p - g * q).powi(2)).sum::<f64>();
    let rel = 10.0 * (diff / xx).max(1e-20).log10();
    let verdict = if rel < -90.0 { "Hai file giống hệt nhau về âm thanh" } else if rel < -40.0 { "Gần giống, khác biệt rất nhỏ" } else if rel < -15.0 { "Cùng bản nhạc nhưng có khác biệt rõ (nén hoặc master khác)" } else { "Khác nhau nhiều (có thể là bản khác)" };
    format!("{verdict}. Phần khác biệt: {rel:.1} dB · lệch {:.1} ms · chênh âm lượng {:.2} dB", lag as f64 * 1000.0 / rx as f64, 20.0 * g.abs().max(1e-9).log10())
}
