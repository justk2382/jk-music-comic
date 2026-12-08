//! Thuộc: icon. Làm: vẽ icon nét đơn bằng đường nét, cùng màu chữ. Không làm: tooltip (tooltip.rs).
//! Icon thêm dần theo từng đợt (DAC_TA_TOOLTIP_ICON mục 1); icon Cài đặt đang tạm.
use super::svg::{self, P};
use egui::{self, pos2, vec2, Color32, Rect, Response, Sense, Stroke, Ui, Vec2};

#[derive(Clone, Copy, PartialEq)]
pub enum Icon { Gear, Min, Max, Restore, Close, Prev, Next, Play, Pause, Vol, Shuffle, Repeat, Repeat1, Mini, Reload, Tool, Slots, Search, Plus, Folder, Reset, Full, Back }

/// Màu tim khi đã Thích (giống app cũ).
pub const LIKE: Color32 = Color32::from_rgb(255, 107, 138);

/// Vẽ tim (đường nét SVG của app cũ): đã Thích = tô màu LIKE; chưa = chỉ viền màu `off`. `s` = cỡ (px).
pub fn draw_heart(p: &egui::Painter, c: egui::Pos2, s: f32, liked: bool, off: Color32) {
    let r = Rect::from_center_size(c, vec2(s * 1.3, s * 1.3));
    if liked { svg::paint(p, r, &HEART, LIKE, Some(LIKE)); } else { svg::paint(p, r, &HEART, off, None); }
}

const HEART: [P; 1] = [P::Path("M12 20.5s-8-4.8-8-11a4.5 4.5 0 018-2.7 4.5 4.5 0 018 2.7c0 6.2-8 11-8 11z")];
const MIXER: [P; 4] = [P::Path("M6 4v16M12 4v16M18 4v16"), P::Rect(3.8, 13.0, 4.4, 3.4, 0.9, true), P::Rect(9.8, 6.5, 4.4, 3.4, 0.9, true), P::Rect(15.8, 10.0, 4.4, 3.4, 0.9, true)];
const PREV: [P; 2] = [P::Path("M6 5v14"), P::Path("M19 5.5L9 12l10 6.5z")];
const NEXT: [P; 2] = [P::Path("M18 5v14"), P::Path("M5 5.5L15 12 5 18.5z")];
const PLAY: [P; 1] = [P::Path("M8 5.2v13.6L19.2 12z")];
const PAUSE: [P; 2] = [P::Rect(6.5, 5.0, 4.0, 14.0, 1.0, false), P::Rect(13.5, 5.0, 4.0, 14.0, 1.0, false)];
const SHUFFLE: [P; 1] = [P::Path("M3 7h3.5c5 0 5 10 10 10H21M3 17h3.5c1.6 0 2.7-.8 3.6-2M13.9 9c.9-1.2 2-2 3.6-2H21M18 4l3 3-3 3M18 14l3 3-3 3")];
const REPEAT: [P; 1] = [P::Path("M17 3l3 3-3 3M4 11V9a3 3 0 013-3h13M7 21l-3-3 3-3M20 13v2a3 3 0 01-3 3H4")];
const REPEAT1: [P; 1] = [P::Path("M17 3l3 3-3 3M4 11V9a3 3 0 013-3h13M7 21l-3-3 3-3M20 13v2a3 3 0 01-3 3H4M11 10.2l1.4-.9v5.7")];
const VOL: [P; 2] = [P::Path("M4 9.5h3.5L12 6v12l-4.5-3.5H4z"), P::Path("M15.5 9a4 4 0 010 6M18 6.5a7.5 7.5 0 010 11")];
const RELOAD: [P; 2] = [P::Path("M20 12a8 8 0 1 1-2.6-5.9"), P::Path("M20 4v5h-5")];
const SEARCH: [P; 2] = [P::Path("M17.5 11a6.5 6.5 0 1 1-13 0 6.5 6.5 0 0 1 13 0"), P::Path("M16 16l4.5 4.5")];
const TOOL: [P; 3] = [P::Path("M4 8h16a1 1 0 011 1v10a1 1 0 01-1 1H4a1 1 0 01-1-1V9a1 1 0 011-1z"), P::Path("M9 8V6a1 1 0 011-1h4a1 1 0 011 1v2"), P::Path("M3 13.5h18M10.5 13.5v2.5h3v-2.5")];
const SLOTS: [P; 3] = [P::Path("M12 3l9 5-9 5-9-5 9-5z"), P::Path("M3 12.5l9 5 9-5"), P::Path("M3 17l9 5 9-5")];
const BACK: [P; 1] = [P::Path("M15 5l-7 7 7 7")];
const PLUS: [P; 1] = [P::Path("M12 5v14M5 12h14")];
const FOLDER: [P; 1] = [P::Path("M3 7a2 2 0 012-2h4l2 2h8a2 2 0 012 2v8a2 2 0 01-2 2H5a2 2 0 01-2-2V7z")];
const RESET: [P; 1] = [P::Path("M20 12a8 8 0 11-2.6-5.9M20 4v5h-5")];
const FULL: [P; 1] = [P::Path("M4 9V4h5M15 4h5v5M20 15v5h-5M9 20H4v-5")];

/// Nút tim bấm được (thanh phát, trang Đang phát).
pub fn heart_button(ui: &mut Ui, liked: bool, off: Color32) -> Response {
    let (rect, r) = ui.allocate_exact_size(vec2(30.0, 26.0), Sense::click());
    if r.hovered() { ui.painter().rect_filled(rect, 6.0, off.gamma_multiply(0.12)); }
    draw_heart(ui.painter(), rect.center(), 15.0, liked, off);
    r
}

pub fn icon_button(ui: &mut Ui, ic: Icon, color: Color32) -> Response { icon_button_sized(ui, ic, color, vec2(30.0, 26.0), 14.0) }

pub fn icon_button_sized(ui: &mut Ui, ic: Icon, color: Color32, size: Vec2, glyph: f32) -> Response {
    let (rect, r) = ui.allocate_exact_size(size, Sense::click());
    if r.hovered() { ui.painter().rect_filled(rect, 6.0, color.gamma_multiply(0.12)); }
    draw(ui, ic, Rect::from_center_size(rect.center(), vec2(glyph, glyph)), color);
    r
}

/// Icon không bấm được (chỉ để nhận diện, ví dụ cạnh thanh âm lượng).
pub fn icon_static(ui: &mut Ui, ic: Icon, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::hover());
    draw(ui, ic, Rect::from_center_size(rect.center(), vec2(14.0, 14.0)), color);
}

fn draw(ui: &Ui, ic: Icon, r: Rect, c: Color32) { paint(ui.painter(), ic, r, c); }

/// Vẽ icon `ic` vào ô `r` (icon cửa sổ vẽ tay nét mảnh; các icon còn lại theo SVG app cũ).
pub fn paint(p: &egui::Painter, ic: Icon, r: Rect, c: Color32) {
    let s = Stroke::new(1.4_f32, c);
    let (l, t, rt, b, m) = (r.left(), r.top(), r.right(), r.bottom(), r.center());
    let svg_of = |pr: &[P]| svg::paint(p, r.expand(r.width() * 0.2), pr, c, None);
    match ic {
        Icon::Min => { p.line_segment([pos2(l, m.y), pos2(rt, m.y)], s); }
        Icon::Max => { p.rect_stroke(r.shrink(1.0), 2.0, s, egui::StrokeKind::Inside); }
        Icon::Restore => {
            p.rect_stroke(Rect::from_min_max(pos2(l, t + 3.0), pos2(rt - 3.0, b)), 2.0, s, egui::StrokeKind::Inside);
            p.line_segment([pos2(l + 3.0, t), pos2(rt, t)], s);
            p.line_segment([pos2(rt, t), pos2(rt, b - 3.0)], s);
        }
        Icon::Mini => { p.rect_stroke(r.shrink(1.0), 2.0, s, egui::StrokeKind::Inside); p.rect_filled(Rect::from_min_max(pos2(m.x, m.y), pos2(rt - 2.5, b - 2.5)), 1.0, c); }
        Icon::Close => { p.line_segment([pos2(l + 1.0, t + 1.0), pos2(rt - 1.0, b - 1.0)], s); p.line_segment([pos2(rt - 1.0, t + 1.0), pos2(l + 1.0, b - 1.0)], s); }
        Icon::Gear => svg_of(&MIXER),
        Icon::Play => svg_of(&PLAY),
        Icon::Pause => svg_of(&PAUSE),
        Icon::Next => svg_of(&NEXT),
        Icon::Prev => svg_of(&PREV),
        Icon::Shuffle => svg_of(&SHUFFLE),
        Icon::Repeat => svg_of(&REPEAT),
        Icon::Repeat1 => svg_of(&REPEAT1),
        Icon::Vol => svg_of(&VOL),
        Icon::Reload => svg_of(&RELOAD),
        Icon::Tool => svg_of(&TOOL),
        Icon::Slots => svg_of(&SLOTS),
        Icon::Search => svg_of(&SEARCH),
        Icon::Plus => svg_of(&PLUS),
        Icon::Folder => svg_of(&FOLDER),
        Icon::Reset => svg_of(&RESET),
        Icon::Full => svg_of(&FULL),
        Icon::Back => svg_of(&BACK),
    }
}
