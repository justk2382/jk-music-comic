//! Thuộc: Thư viện nhạc. Làm: lấy lời của bài (ưu tiên file .lrc cùng tên, sau đó lời nhúng trong tag), lưu lời đã sửa, phân tích mốc thời gian hoặc chữ thường. Không làm: vẽ UI (ui/now), phát nhạc.
use std::{fs::File, path::Path};
use symphonia::core::{formats::FormatOptions, io::MediaSourceStream, meta::{MetadataOptions, StandardTagKey, Tag}, probe::Hint};

pub struct Lyrics {
    pub lines: Vec<(f32, String)>, // (giây, chữ); không có mốc thì giây = 0
    pub synced: bool,
}

/// Lời nhúng trong tag (ID3 USLT, Vorbis LYRICS, MP4 ©lyr...) rồi tới `<tên bài>.lrc` cạnh file; không có thì None. Gọi ở luồng nền (có đọc file).
pub fn load(audio: &Path) -> Option<Lyrics> {
    // File .lrc cạnh file nhạc (kể cả do người dùng sửa trong app) ưu tiên hơn lời nhúng trong tag.
    if let Ok(bytes) = std::fs::read(audio.with_extension("lrc")) {
        if let Some(l) = parse(String::from_utf8_lossy(&bytes).trim_start_matches('\u{feff}')) { return Some(l); }
    }
    embedded(audio).and_then(|s| parse(&s))
}

impl Lyrics {
    /// Chữ để sửa: có mốc thì `[mm:ss.xx]chữ` mỗi dòng, không thì mỗi dòng một câu.
    pub fn to_text(&self) -> String {
        let mut s = String::new();
        for (t, txt) in &self.lines {
            if self.synced { s.push_str(&format!("[{:02}:{:05.2}]", (*t / 60.0) as u32, *t % 60.0)); }
            s.push_str(txt); s.push('\n');
        }
        s
    }
}

/// Lưu lời đã sửa thành `<tên bài>.lrc` cạnh file nhạc (không đụng file nhạc). Chữ rỗng thì xóa file .lrc.
pub fn save(audio: &Path, text: &str) -> Result<(), String> {
    let p = audio.with_extension("lrc");
    if text.trim().is_empty() { let _ = std::fs::remove_file(&p); return Ok(()); }
    std::fs::write(&p, text).map_err(|e| format!("Không lưu được lời: {e}"))
}

fn is_lyrics(t: &Tag) -> bool {
    if t.std_key == Some(StandardTagKey::Lyrics) { return true; }
    let k = t.key.to_lowercase();
    k.contains("lyric") || k == "uslt" || k.starts_with("uslt")
}

/// Lời nhúng trong tag (cho nút Tìm lời: hiện như một kết quả "Metadata tags").
pub fn embedded_text(p: &Path) -> Option<String> { embedded(p) }

fn embedded(p: &Path) -> Option<String> {
    let f = File::open(p).ok()?;
    let mss = MediaSourceStream::new(Box::new(f), Default::default());
    let mut hint = Hint::new();
    if let Some(e) = p.extension().and_then(|e| e.to_str()) { hint.with_extension(e); }
    let mut probed = symphonia::default::get_probe().format(&hint, mss, &FormatOptions::default(), &MetadataOptions::default()).ok()?;
    let find = |tags: &[Tag]| tags.iter().filter(|t| is_lyrics(t)).map(|t| t.value.to_string()).find(|v| !v.trim().is_empty());
    if let Some(m) = probed.metadata.get() { if let Some(r) = m.current() { if let Some(v) = find(r.tags()) { return Some(v); } } }
    let mut fmt = probed.format;
    fmt.metadata().current().and_then(|r| find(r.tags()))
}

fn stamp(tag: &str) -> Option<f32> {
    let (m, s) = tag.split_once(':')?;
    let m: u32 = m.trim().parse().ok()?;
    let s: f32 = s.trim().replace(',', ".").parse().ok()?;
    Some(m as f32 * 60.0 + s)
}

pub fn parse(s: &str) -> Option<Lyrics> {
    let s = crate::core::nfc::nfc_vi(&s.replace('\r', "\n"));
    let (mut timed, mut plain): (Vec<(f32, String)>, Vec<(f32, String)>) = (vec![], vec![]);
    for raw in s.lines() {
        let mut rest = raw.trim();
        let mut times: Vec<f32> = vec![];
        let mut had_tag = false;
        while rest.starts_with('[') {
            let Some(end) = rest.find(']') else { break };
            had_tag = true;
            if let Some(t) = stamp(&rest[1..end]) { times.push(t); }
            rest = rest[end + 1..].trim_start();
        }
        if !times.is_empty() { for t in times { timed.push((t, rest.to_string())); } }
        else if !had_tag && !rest.is_empty() { plain.push((0.0, rest.to_string())); }
    }
    if !timed.is_empty() {
        timed.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        Some(Lyrics { lines: timed, synced: true })
    } else if !plain.is_empty() {
        Some(Lyrics { lines: plain, synced: false })
    } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parse_lrc() {
        let l = parse("[ti:x]\n[00:12.50]Hai\n[00:05.00][01:00.00]Mot\n").unwrap();
        assert!(l.synced && l.lines.len() == 3 && l.lines[0].1 == "Mot" && (l.lines[2].0 - 60.0).abs() < 0.01);
        assert!(!parse("abc\ndef").unwrap().synced);
        assert!(parse("[ti:x]").is_none());
        let t = l.to_text();
        let l2 = parse(&t).unwrap();
        assert!(l2.synced && l2.lines.len() == 3 && (l2.lines[1].0 - 12.5).abs() < 0.01);
    }
}
