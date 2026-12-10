//! Thuộc: trang Đang phát. Làm: vẽ lời có mốc thời gian như app cũ (neo ~38% khung, dòng đang hát đậm, dòng càng xa càng mờ 1 / .32 / .2 / .15, cuộn mượt 0,65 giây, mờ dần mép trên / dưới, bấm dòng để tua). Không làm: đọc lời (library/lyrics.rs), lời không có mốc (now_page.rs), đổi bài.
use crate::library::lyrics::Lyrics;
use crate::ui::common::theme::{bold, Palette};
use crate::ui::common::tooltip::tip;
use egui::{self, epaint::Mesh, pos2, Color32, CursorIcon, Id, Rect, Sense, Ui};
use std::sync::Arc;

const ANCHOR_START: f32 = 0.115; // đầu bài: dòng đầu ở 11,5% khung (như app cũ)
const ANCHOR_PLAY: f32 = 0.38;   // sau 3 dòng: dòng đang hát luôn ở 38% khung
const ANCHOR_RAMP: f32 = 3.0;
const SCROLL_SECS: f64 = 0.5;    // thời gian cuộn giữa hai dòng
const FADE_SECS: f32 = 0.35;     // thời gian đổi độ mờ một dòng

struct Lay { w: f32, fs: f32, ppp: f32, n: usize, ents: Vec<(f32, Option<usize>)>, g: Vec<Arc<egui::Galley>>, tops: Vec<f32>, hs: Vec<f32>, last_text: usize }

const GAP_MIN: f32 = 4.0; // khoảng lặng tối thiểu (giây) sau khi hát xong một câu thì mới hiện ♫

fn blank(s: &str) -> bool { s.chars().all(|c| c.is_whitespace() || c == '\u{a0}' || c == '♫' || c == '♪') }

/// Danh sách dòng để vẽ: các dòng thật + dòng ♫ ảo chèn sau câu có chữ khi câu đó hát xong mà dòng kế (hoặc hết bài) còn cách xa (đoạn nhạc nền). Mỗi mục: (giây, chỉ số dòng thật hoặc None = ♫ ảo).
fn entries(l: &Lyrics, dur: f32) -> Vec<(f32, Option<usize>)> {
    let mut v = Vec::with_capacity(l.lines.len() + 8);
    for (i, (t, s)) in l.lines.iter().enumerate() {
        v.push((*t, Some(i)));
        if blank(s) { continue; }
        let next = match l.lines.get(i + 1) { Some((nt, ns)) => if blank(ns) { continue } else { *nt }, None => if dur > 0.0 { dur } else { continue } };
        let est = (s.chars().count() as f32 * 0.11 + 2.0).clamp(3.0, 8.0); // thời gian ước tính để hát xong câu
        if next - (t + est) >= GAP_MIN { v.push((t + est, None)); }
    }
    v
}

#[derive(Default)]
pub struct LyView { lay: Option<Lay>, from: f32, to: f32, t0: f64, fresh: bool }

/// Độ mờ theo khoảng cách tới dòng đang hát (bảng của app cũ).
fn alpha_for(d: i64) -> f32 { match d.abs() { 0 => 1.0, 1 => 0.32, 2 => 0.2, _ => 0.15 } }

impl LyView {
    /// Gọi khi đổi bài / đổi lời: dựng lại bố cục và nhảy thẳng tới vị trí (không cuộn).
    pub fn reset(&mut self) { self.lay = None; self.fresh = true; }

    /// Vẽ trong `area`; dòng đang hát tính từ `pos` (đã cộng độ trễ `off`; `dur` = độ dài bài để biết đoạn nhạc cuối bài). Trả về dòng vừa được bấm.
    pub fn show(&mut self, ui: &mut Ui, pal: &Palette, l: &Lyrics, pos: f32, off: f32, dur: f32, area: Rect) -> Option<usize> {
        let ctx = ui.ctx().clone();
        let (w, h) = (area.width(), area.height());
        if h < 40.0 || l.lines.is_empty() { return None; }
        let fs = 32.0_f32.min((w * 0.062).max(14.0)).min((h * 0.13).max(14.0));
        let ppp = ctx.pixels_per_point();
        let rebuild = match &self.lay { Some(x) => (x.w - w).abs() > 0.5 || (x.fs - fs).abs() > 0.1 || x.ppp != ppp || x.n != l.lines.len(), None => true };
        if rebuild {
            let lh = (fs * 2.1).round();
            let wrap = (w * 0.93 - 8.0).max(40.0);
            let (mut g, mut tops, mut hs, mut y) = (vec![], vec![], vec![], 0.0_f32);
            let ents = entries(l, dur);
            for (_, ix) in &ents {
                let s = ix.map_or("", |i| l.lines[i].1.as_str());
                let gl = ui.painter().layout(if s.trim().is_empty() { "♫".to_string() } else { s.to_string() }, bold(fs), Color32::PLACEHOLDER, wrap);
                let hh = lh.max(gl.size().y + 8.0);
                tops.push(y); hs.push(hh); g.push(gl); y += hh;
            }
            // dòng cuối thật sự có chữ (bỏ dòng ♫ kết thúc)
            let mut last = ents.len() - 1;
            while last > 0 && ents[last].1.map_or(true, |i| blank(&l.lines[i].1)) { last -= 1; }
            self.lay = Some(Lay { w, fs, ppp, n: l.lines.len(), ents, g, tops, hs, last_text: last });
        }
        let lay = self.lay.as_ref().unwrap();
        let cur = if l.synced { lay.ents.partition_point(|e| e.0 + off <= pos) as i64 - 1 } else { -1 };
        // --- Vị trí neo (cùng công thức app cũ) ---
        let k = (cur as f32 / ANCHOR_RAMP).clamp(0.0, 1.0);
        let j = cur.max(0) as usize;
        let j = j.min(lay.tops.len() - 1);
        let centre = lay.tops[j] + lay.hs[j] * 0.5;
        let mut target = (h * (ANCHOR_START + (ANCHOR_PLAY - ANCHOR_START) * k) - centre).round();
        let e = lay.last_text;
        let y_min = (h * 0.92 - (lay.tops[e] + lay.hs[e])).round();
        target = target.max(y_min.min(0.0)); // gần cuối bài: câu cuối nằm gọn ở đáy
        // --- Chuyển động mượt (ease-out 0,65 giây) ---
        let now = ctx.input(|i| i.time);
        if self.fresh { self.from = target; self.to = target; self.t0 = now - SCROLL_SECS; self.fresh = false; }
        else if (target - self.to).abs() > 0.5 {
            let t = ((now - self.t0) / SCROLL_SECS).clamp(0.0, 1.0) as f32;
            let shown = self.from + (self.to - self.from) * (1.0 - (1.0 - t).powi(4));
            self.from = shown; self.to = target; self.t0 = now;
        }
        let t = ((now - self.t0) / SCROLL_SECS).clamp(0.0, 1.0) as f32;
        let y = self.from + (self.to - self.from) * (1.0 - (1.0 - t).powi(4));
        if t < 1.0 { ctx.request_repaint(); }
        // --- Vẽ các dòng nhìn thấy ---
        let painter = ui.painter_at(area);
        let mut clicked = None;
        for kx in 0..lay.g.len() {
            let top = area.top() + y + lay.tops[kx];
            if top + lay.hs[kx] < area.top() || top > area.bottom() { continue; }
            let a = ctx.animate_value_with_time(Id::new(("ly_alpha", kx)), alpha_for(kx as i64 - cur), FADE_SECS);
            let g = &lay.g[kx];
            let edge = if crate::ui::common::theme::glass() { let cyl = top + lay.hs[kx] * 0.5 - area.top(); (cyl / (h * 0.08)).min((h - cyl) / (h * 0.06)).clamp(0.0, 1.0) } else { 1.0 }; // Mica: mờ dần chữ ở hai mép (không phủ dải màu đặc, tránh hai vệt)
            painter.galley(pos2(area.left() + 4.0, top + (lay.hs[kx] - g.size().y) * 0.5), g.clone(), pal.text.gamma_multiply(a * edge));
            if l.synced && lay.ents[kx].1.is_some() {
                let r = Rect::from_min_size(pos2(area.left(), top), egui::vec2(w, lay.hs[kx])).intersect(area);
                if r.is_positive() {
                    let resp = ui.interact(r, Id::new(("ly_line", kx)), Sense::click());
                    if resp.hovered() { ui.ctx().set_cursor_icon(CursorIcon::PointingHand); }
                    if tip(resp, "Tua tới dòng này").clicked() { clicked = lay.ents[kx].1; }
                }
            }
        }
        // --- Mờ dần mép trên (8%) và mép dưới (6%) như mặt nạ của app cũ ---
        let solid = pal.panel;
        let clear = Color32::TRANSPARENT;
        let band = |top: f32, bot: f32, c_top: Color32, c_bot: Color32| {
            let mut m = Mesh::default();
            m.colored_vertex(pos2(area.left(), top), c_top); m.colored_vertex(pos2(area.right(), top), c_top);
            m.colored_vertex(pos2(area.right(), bot), c_bot); m.colored_vertex(pos2(area.left(), bot), c_bot);
            m.add_triangle(0, 1, 2); m.add_triangle(0, 2, 3);
            painter.add(egui::Shape::mesh(m));
        };
        if !crate::ui::common::theme::glass() && !cfg!(target_os = "android") { // v1.2.15: điện thoại lời chạy thẳng trên nền, không dải mờ
            band(area.top(), area.top() + h * 0.08, solid, clear);
            band(area.top() + h * 0.94, area.bottom(), clear, solid);
        }
        clicked
    }
}
