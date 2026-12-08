//! Thuộc: Sửa lời (trang Đang phát). Làm: cửa sổ Sửa lời kiểu app cũ (Tìm lời LRCLIB, Chuẩn hóa lời, Quy tắc & Từ thay đổi, Xóa timestamp, Chế độ Timestamp: Space / Enter / ↑↓ / Esc, dải phát thử Lùi 5s / Phát / Tiến 5s / Chạy thử + thanh tua, mẹo phím ở đáy, Lưu lời); hàm chuẩn hóa lời chép từ app cũ (modules/lyrics/lyrics_core.py). Không làm: ghi file .lrc (library/lyrics.rs), gọi mạng (library/lrclib.rs), bảng Tìm lời (lyric_find.rs).
use crate::core::{config::NowUi, defaults};
use crate::player::Player;
use super::lyric_find::Find;
use crate::ui::common::{theme::{bold, plain, Palette}, tooltip::tip};
use egui::{self, pos2, vec2, Align2, Color32, Rect, RichText, Sense};
use std::{collections::HashSet, path::PathBuf};

const NOTE: &str = "♫";

pub enum Act { None, Save, Close }

pub struct LyEdit {
    pub text: String,
    pub err: Option<String>,
    cur_line: usize,                 // dòng đang đặt con trỏ (cho nút Chạy thử / Chế độ Timestamp)
    rules: Option<(String, String)>, // bảng Quy tắc đang mở: (thay thế, xóa)
    find: Find,                      // bảng Tìm lời LRCLIB
    ts: bool,                        // Chế độ Timestamp đang bật
    kara: bool,                      // Chạy thử đang bật (dòng đang hát sáng)
    act: usize,                      // dòng đang chọn trong chế độ xem từng dòng
    scroll: bool,                    // cuộn tới dòng đang chọn ở khung hình kế
    msg: Option<(String, f64)>,      // thông báo ngắn ở đáy (nội dung, giờ đặt)
}
impl LyEdit {
    pub fn new(text: String, path: PathBuf, title: &str, artist: &str, album: &str) -> Self {
        Self { text, err: None, cur_line: 0, rules: None, find: Find::new(path, title, artist, album), ts: false, kara: false, act: 0, scroll: false, msg: None }
    }
}

// ---------------- Logic lời (chép từ lyrics_core.py) ----------------

/// Độ dài (byte) của một thẻ [mm:ss.xx] ở đầu `s`, nếu có.
fn eat_ts(s: &str) -> Option<usize> {
    let b = s.as_bytes();
    if b.first() != Some(&b'[') { return None; }
    let mut i = 1; let mut d = 0;
    while i < b.len() && b[i].is_ascii_digit() { i += 1; d += 1; }
    if d == 0 || d > 3 || i >= b.len() || b[i] != b':' { return None; }
    i += 1;
    let mut d2 = 0;
    while i < b.len() && b[i].is_ascii_digit() { i += 1; d2 += 1; }
    if d2 != 2 { return None; }
    if i < b.len() && (b[i] == b'.' || b[i] == b':') {
        let mut j = i + 1; let mut d3 = 0;
        while j < b.len() && b[j].is_ascii_digit() { j += 1; d3 += 1; }
        if (1..=3).contains(&d3) { i = j; }
    }
    if i < b.len() && b[i] == b']' { Some(i + 1) } else { None }
}

/// Tách (các thẻ mốc thời gian đầu dòng, phần chữ).
fn split_ts(line: &str) -> (String, String) {
    let l = line.trim();
    let mut pos = 0;
    while let Some(n) = eat_ts(&l[pos..]) {
        pos += n;
        let rest = &l[pos..];
        pos += rest.len() - rest.trim_start().len();
    }
    (l[..pos].trim().to_string(), l[pos..].trim().to_string())
}

/// Xóa timestamp: bỏ mọi [mm:ss.xx] đầu dòng, giữ chữ.
pub fn strip_all(text: &str) -> String { text.lines().map(|l| split_ts(l).1).collect::<Vec<_>>().join("\n") }

/// Giây của thẻ mốc đầu tiên ở đầu dòng (cho Chạy thử).
fn first_ts_sec(line: &str) -> Option<f32> {
    let l = line.trim();
    let n = eat_ts(l)?;
    let t = &l[1..n - 1];
    let (m, rest) = t.split_once(':')?;
    let rest = rest.replace(':', ".");
    Some(m.parse::<f32>().ok()? * 60.0 + rest.parse::<f32>().ok()?)
}

pub fn parse_rules(s: &str) -> Vec<(String, String)> {
    s.lines().filter_map(|l| {
        let i = l.find('=')?;
        if i == 0 { return None; }
        let k = l[..i].trim();
        if k.is_empty() { None } else { Some((k.to_string(), l[i + 1..].trim().to_string())) }
    }).collect()
}

fn is_word(c: char) -> bool { c.is_alphanumeric() || c == '_' }
fn eq_ci(a: char, b: char) -> bool { a == b || a.to_lowercase().eq(b.to_lowercase()) }

fn adapt_case(w: &str, new: &str) -> String {
    let upper = w.chars().count() > 1 && !w.chars().any(|c| c.is_lowercase()) && w.chars().any(|c| c.is_uppercase());
    if upper { return new.to_uppercase(); }
    if w.chars().next().map_or(false, |c| c.is_uppercase()) {
        let mut it = new.chars();
        return match it.next() { Some(f) => f.to_uppercase().collect::<String>() + it.as_str(), None => String::new() };
    }
    new.to_string()
}

/// Thay từ nguyên từ, không phân biệt hoa thường, từ dài khớp trước.
pub fn apply_rules(text: &str, rules: &[(String, String)]) -> String {
    let mut keys: Vec<(Vec<char>, &str)> = rules.iter().filter(|(k, _)| !k.trim().is_empty()).map(|(k, v)| (k.chars().collect(), v.as_str())).collect();
    if keys.is_empty() { return text.to_string(); }
    keys.sort_by(|a, b| b.0.len().cmp(&a.0.len()));
    let s: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < s.len() {
        if i == 0 || !is_word(s[i - 1]) {
            let hit = keys.iter().find(|(k, _)| i + k.len() <= s.len() && k.iter().zip(&s[i..]).all(|(a, b)| eq_ci(*a, *b)) && (i + k.len() == s.len() || !is_word(s[i + k.len()])));
            if let Some((k, v)) = hit {
                let w: String = s[i..i + k.len()].iter().collect();
                out.push_str(&adapt_case(&w, v));
                i += k.len();
                continue;
            }
        }
        out.push(s[i]); i += 1;
    }
    out
}

/// Thay mọi đoạn `c` lặp từ `min` lần trở lên bằng `rep`.
fn squash(s: &str, c: char, min: usize, rep: &str) -> String {
    let mut out = String::new();
    let ch: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < ch.len() {
        if ch[i] == c {
            let mut j = i; while j < ch.len() && ch[j] == c { j += 1; }
            if j - i >= min { out.push_str(rep); } else { for _ in i..j { out.push(c); } }
            i = j;
        } else { out.push(ch[i]); i += 1; }
    }
    out
}

fn fix_body(body: &str, rules: &[(String, String)]) -> String {
    let b = apply_rules(body, rules).replace('…', "...").replace('\t', " ");
    // bỏ khoảng trắng đứng trước dấu câu
    let ch: Vec<char> = b.chars().collect();
    let mut s = String::new();
    let mut i = 0;
    while i < ch.len() {
        if ch[i] == ' ' {
            let mut j = i; while j < ch.len() && ch[j] == ' ' { j += 1; }
            if j < ch.len() && ",.;:!?".contains(ch[j]) { i = j; continue; }
            for _ in i..j { s.push(' '); }
            i = j;
        } else { s.push(ch[i]); i += 1; }
    }
    let s = squash(&s, '.', 2, "...");
    let s = squash(&s, ',', 2, ",");
    let s = squash(&squash(&s, '!', 2, "!"), '?', 2, "?");
    // thêm cách sau , ; : ! ? khi liền chữ; sau ... khi liền chữ
    let ch: Vec<char> = s.chars().collect();
    let mut s = String::new();
    for (i, &c) in ch.iter().enumerate() {
        s.push(c);
        if ",;:!?".contains(c) && ch.get(i + 1).map_or(false, |n| n.is_alphabetic()) { s.push(' '); }
    }
    let ch: Vec<char> = s.chars().collect();
    let mut s = String::new();
    for (i, &c) in ch.iter().enumerate() {
        s.push(c);
        if c == '.' && i >= 2 && ch[i - 1] == '.' && ch[i - 2] == '.' && ch.get(i + 1).map_or(false, |n| n.is_alphabetic()) { s.push(' '); }
    }
    let mut s = squash(&s, ' ', 2, " ").trim().to_string();
    if !s.ends_with("...") { s = s.trim_end_matches(|c| c == ',' || c == ';' || c == '.').trim().to_string(); }
    let mut it = s.chars();
    match it.next() { Some(f) if f.is_alphabetic() => f.to_uppercase().collect::<String>() + it.as_str(), _ => s }
}

fn strip_brackets(s: &str) -> String {
    let mut out = String::new(); let mut rest = s;
    while let Some(i) = rest.find('[') {
        match rest[i..].find(']') { Some(j) => { out.push_str(&rest[..i]); rest = &rest[i + j + 1..]; } None => break }
    }
    out.push_str(rest);
    out
}

fn strip_count(s: &str) -> String {
    let mut out = String::new(); let mut rest = s;
    while let Some(i) = rest.find('(') {
        let Some(j) = rest[i..].find(')') else { break };
        let inner = rest[i + 1..i + j].trim().to_lowercase();
        let a = inner.strip_prefix('x').unwrap_or(&inner);
        let b = a.strip_suffix('x').unwrap_or(a);
        if !b.is_empty() && b.chars().all(|c| c.is_ascii_digit()) { out.push_str(&rest[..i]); rest = &rest[i + j + 1..]; }
        else { out.push_str(&rest[..i + 1]); rest = &rest[i + 1..]; }
    }
    out.push_str(rest);
    out
}

/// Chuẩn hóa lời: xóa rác ([Verse], (x2)...), sửa dấu câu, thay từ viết tắt, thêm nốt nhạc đầu / cuối. Giữ cấu trúc dòng, dòng chỉ có mốc thời gian được giữ.
pub fn fix_lyrics(text: &str, rules: &[(String, String)], removes: &[String]) -> String {
    let text = text.replace("\r\n", "\n").replace('\u{a0}', " ").replace('\u{200b}', "");
    let rem: HashSet<String> = removes.iter().map(|x| x.trim().to_lowercase()).filter(|x| !x.is_empty()).collect();
    let mut out: Vec<String> = vec![];
    let mut gap = false;
    for raw in text.split(|c| matches!(c, '\r' | '\n' | '\u{2028}' | '\u{2029}' | '\u{b}' | '\u{c}' | '\u{1c}' | '\u{1d}' | '\u{1e}' | '\u{85}')) {
        let line = raw.trim();
        if line.is_empty() { gap = !out.is_empty(); continue; }
        let (ts, body) = split_ts(line);
        let mut body = strip_count(&strip_brackets(&body)).trim().to_string();
        if body == NOTE || rem.contains(&body.trim_end_matches(|c| c == ':' || c == '-' || c == ' ').to_lowercase()) { continue; }
        if !body.is_empty() { body = fix_body(&body, rules); }
        if body.is_empty() && ts.is_empty() { continue; }
        if gap { out.push(String::new()); gap = false; }
        out.push(if ts.is_empty() { body } else { format!("{} {}", ts, body).trim().to_string() });
    }
    while out.first().map_or(false, |x| x.trim() == NOTE) { out.remove(0); }
    while out.last().map_or(false, |x| x.trim() == NOTE) { out.pop(); }
    while out.first().map_or(false, |x| x.is_empty()) { out.remove(0); }
    while out.last().map_or(false, |x| x.is_empty()) { out.pop(); }
    if !out.iter().any(|x| !x.trim().is_empty()) { return String::new(); }
    out.insert(0, format!("[00:00.00] {}", NOTE));
    out.push(NOTE.to_string());
    out.join("\n")
}

/// Như app cũ (ly_fix): nghi ngờ kết quả lỗi (mất gần hết dòng) thì giữ nguyên văn.
pub fn fix_safe(src: &str, rules: &[(String, String)], removes: &[String]) -> String {
    let out = fix_lyrics(src, rules, removes);
    let n_src = src.lines().filter(|l| !l.trim().is_empty()).count();
    let n_out = out.lines().filter(|l| !l.trim().is_empty()).count();
    if (n_src >= 3 && n_out < 2) || (!src.trim().is_empty() && out.trim().is_empty()) { src.to_string() } else { out }
}

fn mmss(t: f32) -> String { let t = t.max(0.0); format!("{:02}:{:05.2}", (t / 60.0) as u32, t % 60.0) }

// ---------------- Chế độ Timestamp / Chạy thử ----------------

/// `[mm:ss.xx]` (phần trăm giây cắt xuống, như app cũ fmtLrc).
fn fmt_lrc(t: f32) -> String {
    let t = t.max(0.0);
    format!("[{:02}:{:02}.{:02}]", (t / 60.0) as u32, (t % 60.0) as u32, ((t.fract() * 100.0 + 1e-4) as u32).min(99))
}

/// Nút bật / tắt: đang bật thì nền đậm màu nhấn (như p2b-btn-on của app cũ).
fn tbtn(label: &str, on: bool, pal: &Palette) -> egui::Button<'static> {
    let b = egui::Button::new(label.to_string());
    if on { b.fill(pal.accent.gamma_multiply(0.3)) } else { b }
}

fn n_lines(s: &str) -> usize { s.split('\n').count() }

fn say(ed: &mut LyEdit, ctx: &egui::Context, s: &str) { ed.msg = Some((s.to_string(), ctx.input(|i| i.time))); }

fn enter_ts(ed: &mut LyEdit, ctx: &egui::Context, p: &mut Player) {
    ed.ts = true; ed.kara = false; ed.act = ed.cur_line; ed.scroll = true;
    ctx.memory_mut(|m| m.surrender_focus(egui::Id::new("ly_ta"))); // thôi gõ chữ để Enter / ↑↓ thuộc về chế độ này
    if !p.playing { p.toggle(); }
}

/// Đóng dấu giờ hiện tại vào dòng đang chọn rồi xuống dòng có chữ kế tiếp (hết dòng thì thoát chế độ).
fn stamp(ed: &mut LyEdit, ctx: &egui::Context, t: f32) {
    let mut v: Vec<String> = ed.text.replace("\r\n", "\n").split('\n').map(|s| s.to_string()).collect();
    let i = ed.act.min(v.len() - 1);
    let body = split_ts(&v[i]).1;
    v[i] = format!("{} {}", fmt_lrc(t), body).trim_end().to_string();
    let mut n = i + 1;
    while n < v.len() && v[n].trim().is_empty() { n += 1; }
    let end = n >= v.len();
    ed.text = v.join("\n");
    if end { ed.act = i; ed.ts = false; say(ed, ctx, "Đã gắn tới dòng cuối! Nhớ Lưu lời."); } else { ed.act = n; ed.scroll = true; }
}

/// Chạy thử: phát từ mốc gần nhất phía trên dòng con trỏ, dòng đang hát sáng; bấm lại để quay về soạn thảo.
fn try_run(ed: &mut LyEdit, p: &mut Player) {
    if ed.kara { ed.kara = false; return; }
    let idx = if ed.ts { ed.act } else { ed.cur_line };
    let sec = ed.text.split('\n').take(idx + 1).collect::<Vec<_>>().into_iter().rev().find_map(first_ts_sec).unwrap_or(0.0);
    ed.ts = false; ed.kara = true; ed.act = idx; ed.scroll = true;
    p.seek(sec);
    if !p.playing { p.toggle(); }
}

/// Danh sách từng dòng (thay ô soạn thảo khi bật Chế độ Timestamp / Chạy thử).
fn lines_view(ui: &mut egui::Ui, pal: &Palette, ed: &mut LyEdit, p: &mut Player) {
    let n = n_lines(&ed.text);
    if ed.kara && p.playing {
        let mut c = None;
        for (i, l) in ed.text.split('\n').enumerate() { if first_ts_sec(l).map_or(false, |t| t <= p.pos + 0.15) { c = Some(i); } }
        if let Some(c) = c { if c != ed.act { ed.act = c; ed.scroll = true; } }
    }
    ed.act = ed.act.min(n - 1);
    let (act, kara, scroll) = (ed.act, ed.kara, std::mem::take(&mut ed.scroll));
    let mut click: Option<(usize, Option<f32>)> = None;
    egui::ScrollArea::vertical().id_salt("ly_lines").max_height(380.0).auto_shrink([false, true]).show(ui, |ui| {
        for (i, ln) in ed.text.split('\n').enumerate() {
            let ln = ln.trim_end_matches('\r');
            let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
            let on = i == act;
            let (fg, font) = if on && !kara { (pal.bg, bold(15.0)) } else if on { (pal.text, bold(15.0)) } else { (pal.text, plain(15.0)) };
            if on && !kara { ui.painter().rect_filled(rect, 8.0, pal.accent); }
            else if on {
                ui.painter().rect_filled(rect, 8.0, pal.accent.gamma_multiply(0.22));
                ui.painter().rect_filled(Rect::from_min_size(rect.min, vec2(3.0, rect.height())), 1.5, pal.accent);
            } else if r.hovered() { ui.painter().rect_filled(rect, 8.0, pal.line.gamma_multiply(0.6)); }
            ui.painter_at(rect).text(pos2(rect.left() + 12.0, rect.center().y), Align2::LEFT_CENTER, if ln.is_empty() { " " } else { ln }, font, fg);
            if on && scroll { r.scroll_to_me(Some(egui::Align::Center)); }
            if r.clicked() { click = Some((i, first_ts_sec(ln))); }
        }
    });
    if let Some((i, t)) = click {
        ed.act = i; ed.scroll = true;
        if kara { if let Some(t) = t { p.seek(t); } } // Chạy thử: bấm dòng = phát từ mốc của dòng đó
    }
}

// ---------------- Cửa sổ ----------------

pub fn window(ctx: &egui::Context, pal: &Palette, ed: &mut LyEdit, p: &mut Player, nu: &mut NowUi, title: &str, off: f32) -> Act {
    let mut act = Act::None;
    let mut open = true;
    // Thông báo ngắn tự tắt sau 4 giây.
    if let Some(old) = ed.msg.as_ref().map(|m| ctx.input(|i| i.time) - m.1 > 4.0) {
        if old { ed.msg = None; } else { ctx.request_repaint_after(std::time::Duration::from_millis(500)); }
    }
    // Chế độ Timestamp: Enter = đóng dấu, ↑/↓ = đổi dòng (Space đã là Phát/Dừng chung của app). Không bắt phím khi đang gõ chữ.
    if ed.ts && !ctx.wants_keyboard_input() {
        let (enter, up, down) = ctx.input(|i| (i.key_pressed(egui::Key::Enter), i.key_pressed(egui::Key::ArrowUp), i.key_pressed(egui::Key::ArrowDown)));
        if enter { stamp(ed, ctx, p.pos - off); }
        if up { ed.act = ed.act.saturating_sub(1); ed.scroll = true; }
        if down { ed.act = (ed.act + 1).min(n_lines(&ed.text) - 1); ed.scroll = true; }
    }
    egui::Window::new(format!("Lời bài hát (.lrc) — {}", title)).id(egui::Id::new("ly_edit_win")).collapsible(false).resizable(true).default_width(980.0).open(&mut open).show(ctx, |ui| {
        ui.horizontal_wrapped(|ui| {
            if tip(ui.button("Tìm lời LRCLIB"), "Tìm lời bài này trên LRCLIB và trong tag của file; xem trước rồi bấm Áp dụng lời này").clicked() { ed.find.toggle(ui.ctx()); }
            if tip(ui.button("Chuẩn hóa lời"), "Xóa rác ([Verse], (x2)...), sửa dấu câu, thay từ viết tắt theo bảng Quy tắc, thêm nốt nhạc đầu / cuối (giữ nguyên mốc thời gian)").clicked() {
                ed.text = fix_safe(&ed.text, &parse_rules(&nu.ly_rules), &nu.ly_del.lines().map(|x| x.to_string()).collect::<Vec<_>>());
                say(ed, ui.ctx(), "Đã chuẩn hóa lời");
            }
            if tip(ui.button("Quy tắc & Từ thay đổi"), "Sửa bảng thay từ (từ cũ = từ mới) và danh sách từ khóa / dòng cần xóa khi Chuẩn hóa lời").clicked() { ed.rules = Some((nu.ly_rules.clone(), nu.ly_del.clone())); }
            if tip(ui.button("Xóa timestamp"), "Bỏ mọi mốc thời gian [mm:ss.xx] đầu dòng, giữ phần chữ").clicked() { ed.text = strip_all(&ed.text); say(ed, ui.ctx(), "Đã xóa timestamp"); }
            if tip(ui.add(tbtn("Chế độ Timestamp", ed.ts, pal)), "Bật để đóng dấu thời gian từng dòng khi nghe: Space phát / dừng, Enter gắn mốc rồi xuống dòng, ↑/↓ đổi dòng, Esc thoát").clicked() {
                if ed.ts { ed.ts = false; } else { enter_ts(ed, ui.ctx(), p); }
            }
        });
        ui.add_space(4.0);
        if ed.find.open {
            if let Some(t) = ed.find.ui(ui, pal) { ed.text = t; say(ed, ui.ctx(), "Đã chèn lời — nhớ Lưu lời"); }
            ui.add_space(4.0);
        }
        // Dải phát thử.
        ui.horizontal(|ui| {
            if tip(ui.button("⏮ Lùi 5s"), "Tua lùi 5 giây").clicked() { p.seek_by(-5.0); }
            if tip(ui.button(if p.playing { "Tạm dừng" } else { "Phát" }), "Phát / tạm dừng bài đang phát").clicked() { p.toggle(); }
            if tip(ui.button("Tiến 5s ⏭"), "Tua tới 5 giây").clicked() { p.seek_by(5.0); }
            if tip(ui.add(tbtn("▶ Chạy thử", ed.kara, pal)), "Phát từ mốc thời gian gần nhất phía trên dòng đặt con trỏ, dòng đang hát sáng lên (bấm một dòng để tua tới mốc của nó); bấm lại để quay về soạn thảo").clicked() { try_run(ed, p); }
            let dur = p.dur().max(1.0);
            let dt = p.cur_track().map(|t| t.dur_text.clone()).unwrap_or_default();
            ui.label(RichText::new(format!("{} / {}", mmss(p.pos), dt)).color(pal.text));
            let mut v = p.pos.min(dur);
            let r = ui.add(egui::Slider::new(&mut v, 0.0..=dur).show_value(false));
            if r.drag_stopped() || (r.changed() && !r.dragged()) { p.seek(v); }
            tip(r, "Kéo để tua tới vị trí khác trong bài");
        });
        ui.add_space(4.0);
        if ed.ts || ed.kara {
            lines_view(ui, pal, ed, p);
        } else {
            egui::ScrollArea::vertical().max_height(380.0).show(ui, |ui| {
                let out = egui::TextEdit::multiline(&mut ed.text).id(egui::Id::new("ly_ta")).desired_width(f32::INFINITY).desired_rows(18).lock_focus(true).show(ui);
                if let Some(cr) = out.cursor_range {
                    let idx = cr.primary.index;
                    ed.cur_line = ed.text.chars().take(idx).filter(|c| *c == '\n').count();
                }
            });
        }
        if let Some(e) = &ed.err { ui.colored_label(Color32::from_rgb(200, 60, 60), e.as_str()); }
        ui.horizontal(|ui| {
            let (hint, col) = if let Some((m, _)) = &ed.msg { (m.as_str(), pal.text) }
                else if ed.ts { ("Space = Phát/Dừng · Enter = Đóng dấu [mm:ss.xx] & xuống dòng · ↑/↓ = Chuyển dòng · Esc = Thoát", pal.dim) }
                else { ("Mẹo: Bật “Chế độ Timestamp” để dùng Space (Phát/Dừng) & Enter (Đóng dấu & xuống dòng).", pal.dim) };
            ui.label(RichText::new(hint).size(12.0).color(col));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if tip(ui.button("Lưu lời"), "Lưu lời thành file .lrc cùng tên cạnh file nhạc (để trống rồi Lưu = xóa file .lrc)").clicked() { act = Act::Save; }
            });
        });
    });
    // Bảng Quy tắc & Từ thay đổi.
    let mut close_rules = false;
    if let Some((rep, del)) = ed.rules.as_mut() {
        let mut ro = true; let mut save = false;
        egui::Window::new("Quy tắc & Từ thay đổi").id(egui::Id::new("ly_rules_win")).collapsible(false).resizable(true).default_width(640.0).open(&mut ro).show(ctx, |ui| {
            ui.columns(2, |cols| {
                cols[0].label(RichText::new("1. Thay thế từ (từ cũ = từ mới)").size(12.0).color(pal.dim));
                egui::ScrollArea::vertical().id_salt("lr_rep").max_height(280.0).show(&mut cols[0], |ui| { ui.add(egui::TextEdit::multiline(rep).desired_width(f32::INFINITY).desired_rows(14)); });
                cols[1].label(RichText::new("2. Từ khóa / dòng xóa").size(12.0).color(pal.dim));
                egui::ScrollArea::vertical().id_salt("lr_del").max_height(280.0).show(&mut cols[1], |ui| { ui.add(egui::TextEdit::multiline(del).desired_width(f32::INFINITY).desired_rows(14)); });
            });
            ui.horizontal(|ui| {
                if tip(ui.button("Mặc định"), "Khôi phục bảng quy tắc và danh sách xóa mặc định (chưa lưu cho tới khi bấm Lưu quy tắc)").clicked() { *rep = defaults::LY_RULES.to_string(); *del = defaults::LY_DEL.to_string(); }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if tip(ui.button("Lưu quy tắc"), "Lưu hai bảng này để dùng cho Chuẩn hóa lời").clicked() { save = true; }
                });
            });
        });
        if save { nu.ly_rules = rep.clone(); nu.ly_del = del.clone(); close_rules = true; }
        if !ro { close_rules = true; }
    }
    if ed.rules.is_some() && ctx.input(|i| i.key_pressed(egui::Key::Escape)) { close_rules = true; ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)); }
    if close_rules { ed.rules = None; }
    // Esc: đang ở Chế độ Timestamp thì chỉ thoát chế độ (như app cũ); còn lại đóng cửa sổ.
    let esc = ctx.input(|i| i.key_pressed(egui::Key::Escape));
    if esc && ed.ts { ed.ts = false; } else if !open || esc { act = Act::Close; }
    act
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rules() -> Vec<(String, String)> { parse_rules(defaults::LY_RULES) }
    #[test]
    fn strip_keeps_text() { assert_eq!(strip_all("[00:01.20] [00:02.00]Xin chào\nabc"), "Xin chào\nabc"); }
    #[test]
    fn rules_whole_word_case() { assert_eq!(apply_rules("Ko biết, k sao; kg", &rules()), "Không biết, không sao; không"); }
    #[test]
    fn fix_adds_notes_and_cleans() {
        let o = fix_lyrics("[Verse 1]\nem  ko biết ,xin chào!!\n(x2)\n[00:05.00]hello", &rules(), &parse_rules("").iter().map(|x| x.0.clone()).collect::<Vec<_>>());
        assert_eq!(o, "[00:00.00] ♫\nEm không biết, xin chào!\n[00:05.00] Hello\n♫");
    }
    #[test]
    fn first_ts() { assert!((first_ts_sec("[01:23.40]x").unwrap() - 83.4).abs() < 0.01); }
}
