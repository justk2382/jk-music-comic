//! Thuộc: icon. Làm: đọc đường nét SVG (viewBox 24x24, như bộ icon app cũ) và vẽ bằng egui, để icon giống app cũ. Không làm: chọn icon nào ở đâu (icon.rs).
use egui::{epaint::Mesh, pos2, Color32, Painter, Pos2, Rect, Shape, Stroke, StrokeKind};

/// Một nét của icon: đường (chỉ nét), đường tô đặc, hình chữ nhật (x, y, rộng, cao, bo góc, tô đặc?).
pub enum P { Path(&'static str), Solid(&'static str), Rect(f32, f32, f32, f32, f32, bool) }

struct Lexer { c: Vec<char>, i: usize }
impl Lexer {
    fn skip(&mut self) { while self.i < self.c.len() && (self.c[self.i].is_whitespace() || self.c[self.i] == ',') { self.i += 1; } }
    fn peek_cmd(&mut self) -> Option<char> { self.skip(); self.c.get(self.i).copied().filter(|c| c.is_ascii_alphabetic()) }
    fn has_num(&mut self) -> bool { self.skip(); self.c.get(self.i).map_or(false, |c| c.is_ascii_digit() || *c == '-' || *c == '+' || *c == '.') }
    fn num(&mut self) -> f32 {
        self.skip();
        let s = self.i;
        if self.i < self.c.len() && (self.c[self.i] == '-' || self.c[self.i] == '+') { self.i += 1; }
        while self.i < self.c.len() && self.c[self.i].is_ascii_digit() { self.i += 1; }
        if self.i < self.c.len() && self.c[self.i] == '.' { self.i += 1; while self.i < self.c.len() && self.c[self.i].is_ascii_digit() { self.i += 1; } }
        self.c[s..self.i].iter().collect::<String>().parse().unwrap_or(0.0)
    }
    fn flag(&mut self) -> bool { self.skip(); let f = self.c.get(self.i).copied() == Some('1'); self.i += 1; f }
}

/// Đổi đường SVG thành các đường gấp khúc (toạ độ 0..24) và cờ "đóng kín".
pub fn flatten(d: &str) -> Vec<(Vec<Pos2>, bool)> {
    let mut lx = Lexer { c: d.chars().collect(), i: 0 };
    let mut out: Vec<(Vec<Pos2>, bool)> = vec![];
    let (mut cur, mut start) = (pos2(0.0, 0.0), pos2(0.0, 0.0));
    let mut pts: Vec<Pos2> = vec![];
    let (mut last_c, mut last_q): (Option<Pos2>, Option<Pos2>) = (None, None);
    let mut cmd = 'M';
    macro_rules! flush { ($closed:expr) => { if pts.len() > 1 { out.push((std::mem::take(&mut pts), $closed)); } else { pts.clear(); } } }
    loop {
        if let Some(c) = lx.peek_cmd() { cmd = c; lx.i += 1; } else if !lx.has_num() { break; }
        let rel = cmd.is_ascii_lowercase();
        let base = if rel { cur } else { pos2(0.0, 0.0) };
        match cmd.to_ascii_uppercase() {
            'M' => { flush!(false); let p = pos2(base.x + lx.num(), base.y + lx.num()); cur = p; start = p; pts.push(p); cmd = if rel { 'l' } else { 'L' }; last_c = None; last_q = None; }
            'L' => { let p = pos2(base.x + lx.num(), base.y + lx.num()); cur = p; pts.push(p); last_c = None; last_q = None; }
            'H' => { let x = lx.num(); cur = pos2(if rel { cur.x + x } else { x }, cur.y); pts.push(cur); last_c = None; last_q = None; }
            'V' => { let y = lx.num(); cur = pos2(cur.x, if rel { cur.y + y } else { y }); pts.push(cur); last_c = None; last_q = None; }
            'C' | 'S' => {
                let c1 = if cmd.to_ascii_uppercase() == 'C' { pos2(base.x + lx.num(), base.y + lx.num()) } else { last_c.map_or(cur, |c| pos2(2.0 * cur.x - c.x, 2.0 * cur.y - c.y)) };
                let c2 = pos2(base.x + lx.num(), base.y + lx.num());
                let e = pos2(base.x + lx.num(), base.y + lx.num());
                for k in 1..=12 { let t = k as f32 / 12.0; let u = 1.0 - t;
                    pts.push(pos2(u * u * u * cur.x + 3.0 * u * u * t * c1.x + 3.0 * u * t * t * c2.x + t * t * t * e.x, u * u * u * cur.y + 3.0 * u * u * t * c1.y + 3.0 * u * t * t * c2.y + t * t * t * e.y)); }
                cur = e; last_c = Some(c2); last_q = None;
            }
            'Q' => {
                let c1 = pos2(base.x + lx.num(), base.y + lx.num());
                let e = pos2(base.x + lx.num(), base.y + lx.num());
                for k in 1..=10 { let t = k as f32 / 10.0; let u = 1.0 - t; pts.push(pos2(u * u * cur.x + 2.0 * u * t * c1.x + t * t * e.x, u * u * cur.y + 2.0 * u * t * c1.y + t * t * e.y)); }
                cur = e; last_c = None; last_q = Some(c1);
            }
            'A' => {
                let (rx, ry, rot) = (lx.num().abs(), lx.num().abs(), lx.num());
                let (fa, fs) = (lx.flag(), lx.flag());
                let e = pos2(base.x + lx.num(), base.y + lx.num());
                arc(&mut pts, cur, rx, ry, rot, fa, fs, e);
                cur = e; last_c = None; last_q = None;
            }
            'Z' => { cur = start; flush!(true); pts.push(cur); last_c = None; last_q = None; }
            _ => break,
        }
        let _ = last_q;
    }
    flush!(false);
    out
}

fn arc(pts: &mut Vec<Pos2>, p0: Pos2, mut rx: f32, mut ry: f32, rot_deg: f32, fa: bool, fs: bool, p1: Pos2) {
    if rx < 1e-4 || ry < 1e-4 || (p0 - p1).length() < 1e-4 { pts.push(p1); return; }
    let phi = rot_deg.to_radians();
    let (cp, sp) = (phi.cos(), phi.sin());
    let (dx, dy) = ((p0.x - p1.x) * 0.5, (p0.y - p1.y) * 0.5);
    let (x1, y1) = (cp * dx + sp * dy, -sp * dx + cp * dy);
    let lam = (x1 * x1) / (rx * rx) + (y1 * y1) / (ry * ry);
    if lam > 1.0 { let s = lam.sqrt(); rx *= s; ry *= s; }
    let num = rx * rx * ry * ry - rx * rx * y1 * y1 - ry * ry * x1 * x1;
    let den = rx * rx * y1 * y1 + ry * ry * x1 * x1;
    let mut co = (num / den).max(0.0).sqrt();
    if fa == fs { co = -co; }
    let (cxp, cyp) = (co * rx * y1 / ry, -co * ry * x1 / rx);
    let (cx, cy) = (cp * cxp - sp * cyp + (p0.x + p1.x) * 0.5, sp * cxp + cp * cyp + (p0.y + p1.y) * 0.5);
    let ang = |ux: f32, uy: f32, vx: f32, vy: f32| -> f32 { (ux * vy - uy * vx).atan2(ux * vx + uy * vy) };
    let th1 = ang(1.0, 0.0, (x1 - cxp) / rx, (y1 - cyp) / ry);
    let mut dth = ang((x1 - cxp) / rx, (y1 - cyp) / ry, (-x1 - cxp) / rx, (-y1 - cyp) / ry);
    if !fs && dth > 0.0 { dth -= std::f32::consts::TAU; }
    if fs && dth < 0.0 { dth += std::f32::consts::TAU; }
    let n = ((dth.abs() / 0.2).ceil() as usize).max(2);
    for k in 1..=n {
        let t = th1 + dth * k as f32 / n as f32;
        let (ex, ey) = (rx * t.cos(), ry * t.sin());
        pts.push(pos2(cp * ex - sp * ey + cx, sp * ex + cp * ey + cy));
    }
}

fn fill_fan(p: &Painter, pts: &[Pos2], col: Color32) {
    if pts.len() < 3 { return; }
    let n = pts.len() as f32;
    let c = pos2(pts.iter().map(|q| q.x).sum::<f32>() / n, pts.iter().map(|q| q.y).sum::<f32>() / n);
    let mut m = Mesh::default();
    m.colored_vertex(c, col);
    for q in pts { m.colored_vertex(*q, col); }
    for k in 1..pts.len() { m.add_triangle(0, k as u32, k as u32 + 1); }
    m.add_triangle(0, pts.len() as u32, 1);
    p.add(Shape::mesh(m));
}

/// Vẽ các nét `prims` (hệ 24x24) vào `r`. `fill` != None thì các nét đóng kín được tô thêm (vd. tim đã Thích).
/// Độ dày nét (x100 của 1.7 px / 24): 170 mặc định; Thanh phát đặt mảnh hơn cho giống app cũ.
static SW: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(170);
pub fn set_sw(v: u32) { SW.store(v, std::sync::atomic::Ordering::Relaxed); }

pub fn paint(p: &Painter, r: Rect, prims: &[P], col: Color32, fill: Option<Color32>) {
    let k = r.width().min(r.height()) / 24.0;
    let o = pos2(r.center().x - 12.0 * k, r.center().y - 12.0 * k);
    let tf = |q: Pos2| pos2(o.x + q.x * k, o.y + q.y * k);
    let st = Stroke::new((SW.load(std::sync::atomic::Ordering::Relaxed) as f32 / 100.0 * k).max(1.0), col);
    for pr in prims {
        match pr {
            P::Path(d) | P::Solid(d) => {
                let solid = matches!(pr, P::Solid(_));
                for (v, closed) in flatten(d) {
                    let v: Vec<Pos2> = v.into_iter().map(tf).collect();
                    if solid { fill_fan(p, &v, col); }
                    else if let (true, Some(f)) = (closed || v.first() == v.last(), fill) { fill_fan(p, &v, f); }
                    if !solid { p.add(if closed { Shape::closed_line(v, st) } else { Shape::line(v, st) }); }
                }
            }
            P::Rect(x, y, w, h, rx, solid) => {
                let rr = Rect::from_min_size(tf(pos2(*x, *y)), egui::vec2(w * k, h * k));
                if *solid { p.rect_filled(rr, rx * k, col); } else { p.rect_stroke(rr, rx * k, st, StrokeKind::Middle); }
            }
        }
    }
}
