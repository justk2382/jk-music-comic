//! Thuộc: Thư viện nhạc (nút / ô kiểu app cũ). Làm: vẽ nhóm chuyển (.lib-vtog), nút viên thuốc (.pill, .pill.ghost, .pill.on), ô tìm kiếm bo tròn (.search), kiểu ô chọn (select) bo tròn. Số đo lấy từ web/css/core/app.css (.pill, .search) và web/css/library/lib_albums.css (.lib-vtog, .alb-tools) của app cũ. Không làm: dữ liệu / lọc / sắp xếp (lib_page.rs), lưới, cây, danh sách (lib_views.rs).
use crate::ui::common::{icon::{self, Icon}, theme::{bold, plain, semi, Palette}};
use crate::{core::config::NowUi, ui::now::free_layout::Free};
use egui::{pos2, vec2, Align, Color32, CornerRadius, Layout, Rect, Response, RichText, Sense, Stroke, StrokeKind, TextEdit, Ui, UiBuilder};

/// Màu chữ trên nền đặc (nút bật): đối màu với `pal.text`.
pub fn on_text(pal: &Palette) -> Color32 { if pal.dark { Color32::from_rgb(16, 17, 20) } else { Color32::from_rgb(246, 247, 250) } }

/// Nút viên thuốc: cao `h` (34 thường, 30 nhỏ), đệm 16, bo h/2, viền mảnh (ghost); `on` = nền đặc (như .pill.on). `ic` = icon 16 px bên trái chữ.
/// Độ đục nền trắng của nút mềm (tối / sáng, thường / rê chuột / đang bật): dùng chung cho mọi nút viên thuốc của Thư viện.
pub fn soft_alpha(pal: &Palette, on: bool, hov: bool) -> u8 {
    match (pal.dark, on, hov) { (true, true, _) => 56, (true, false, true) => 34, (true, false, false) => 20, (false, true, _) => 200, (false, false, true) => 160, (false, false, false) => 110 }
}

pub fn pill(ui: &mut Ui, pal: &Palette, ic: Option<Icon>, label: &str, on: bool, enabled: bool, h: f32) -> Response { pill_pad(ui, pal, ic, label, on, enabled, h, 16.0) }

/// Như `pill` nhưng chỉnh đệm hai bên (nút Phát / Trộn đầu trang album: cao 40, đệm 22).
pub fn pill_pad(ui: &mut Ui, pal: &Palette, ic: Option<Icon>, label: &str, on: bool, enabled: bool, h: f32, pad: f32) -> Response {
    let col = pal.text;
    let fg = if enabled { col } else { col.gamma_multiply(0.4) };
    let fs = if h < 32.0 { 12.5 } else { 14.0 };
    let g = ui.painter().layout_no_wrap(label.to_string(), semi(fs), fg);
    let iw = if ic.is_some() { 16.0 + 7.0 } else { 0.0 };
    let (r, resp) = ui.allocate_exact_size(vec2(pad * 2.0 + iw + g.size().x, h), if enabled { Sense::click() } else { Sense::hover() });
    let hov = enabled && resp.hovered();
    if enabled && hov { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    let p = ui.painter();
    p.rect_filled(r, h * 0.5, Color32::from_white_alpha(soft_alpha(pal, on, hov))); // nền mềm, không viền, cùng tông các ô lọc
    let mut x = r.left() + pad;
    if let Some(ic) = ic { icon::paint(p, ic, Rect::from_center_size(pos2(x + 8.0, r.center().y), vec2(16.0, 16.0)), fg); x += iw; }
    p.galley(pos2(x, r.center().y - g.size().y * 0.5), g, fg);
    resp
}

/// Nút bật / tắt nhẹ (KHÔNG khung đen): tắt = nền mờ như ô chọn khác; bật = nền sáng hơn + chữ đậm + dấu chấm nhỏ.
pub fn soft_toggle(ui: &mut Ui, pal: &Palette, label: &str, on: bool, h: f32) -> Response {
    let g = ui.painter().layout_no_wrap(label.to_string(), if on { semi(12.5) } else { plain(12.5) }, pal.text);
    let dot = if on { 14.0 } else { 0.0 };
    let (r, resp) = ui.allocate_exact_size(vec2(28.0 + dot + g.size().x, h), Sense::click());
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    let a = if on { if pal.dark { 52 } else { 190 } } else if resp.hovered() { if pal.dark { 34 } else { 160 } } else if pal.dark { 20 } else { 110 };
    let p = ui.painter();
    p.rect_filled(r, h * 0.5, Color32::from_white_alpha(a));
    if on { p.circle_filled(pos2(r.left() + 16.0, r.center().y), 3.0, pal.text); }
    p.galley(pos2(r.left() + 14.0 + dot, r.center().y - g.size().y * 0.5), g, pal.text);
    resp
}

/// Nhóm chuyển kiểu .lib-vtog: viên thuốc viền mảnh cao 34, mỗi mục đệm 14, mục đang chọn nền nhấn + chữ đậm, mục khác chữ mờ 70%. `items` = (tên, tooltip); `cur` = mục đang chọn (số ngoài phạm vi = không mục nào). Trả về mục vừa bấm.
/// Bề ngang của nhóm `seg` (để bố cục tính chỗ trống cho các nút bên phải).
pub fn seg_w(ui: &Ui, pal: &Palette, items: &[(&str, &str)], cur: usize) -> f32 {
    items.iter().enumerate().map(|(k, (t, _))| (if k == cur { ui.painter().layout_no_wrap(t.to_string(), bold(14.0), pal.text) } else { ui.painter().layout_no_wrap(t.to_string(), semi(14.0), pal.text) }).size().x + 28.0).sum::<f32>() + 6.0
}

pub fn seg(ui: &mut Ui, pal: &Palette, items: &[(&str, &str)], cur: usize) -> Option<usize> {
    // v0.4.15: cả nhóm nằm trong MỘT khung chung (như .lib-vtog app cũ) nhưng theo kiểu hiện tại: nền mềm, không viền; mục đang chọn là viên sáng hơn bên trong khung.
    let (h, pad) = (34.0, 3.0);
    let ih = h - pad * 2.0;
    let gs: Vec<_> = items.iter().enumerate().map(|(k, (t, _))| {
        if k == cur { ui.painter().layout_no_wrap(t.to_string(), bold(14.0), pal.text) } else { ui.painter().layout_no_wrap(t.to_string(), semi(14.0), pal.text.gamma_multiply(0.75)) }
    }).collect();
    let total: f32 = gs.iter().map(|g| g.size().x + 28.0).sum::<f32>() + pad * 2.0;
    let (r, _) = ui.allocate_exact_size(vec2(total, h), Sense::hover());
    ui.painter().rect_filled(r, h * 0.5, Color32::from_white_alpha(soft_alpha(pal, false, false)));
    let mut hit = None;
    let mut x = r.left() + pad;
    for (k, g) in gs.into_iter().enumerate() {
        let cell = Rect::from_min_size(pos2(x, r.top() + pad), vec2(g.size().x + 28.0, ih));
        x = cell.right();
        let resp = ui.interact(cell, ui.id().with(("lib_seg", k)), Sense::click());
        if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
        if k == cur || resp.hovered() { ui.painter().rect_filled(cell, ih * 0.5, Color32::from_white_alpha(soft_alpha(pal, k == cur, resp.hovered()))); }
        ui.painter().galley(pos2(cell.left() + 14.0, cell.center().y - g.size().y * 0.5), g, pal.text);
        if resp.on_hover_text(items[k].1).clicked() { hit = Some(k); }
    }
    hit
}

/// Ô tìm kiếm bo tròn (.search): cao 34, nền mờ, icon kính lúp 16 bên trái, ô gõ không viền.
pub fn search(ui: &mut Ui, pal: &Palette, q: &mut String, hint: &str, w: f32) -> Response {
    let fill = if pal.dark { Color32::from_white_alpha(20) } else { Color32::from_white_alpha(110) };
    let (r, _) = ui.allocate_exact_size(vec2(w, 34.0), Sense::hover());
    ui.painter().rect_filled(r, 17.0, fill);
    icon::paint(ui.painter(), Icon::Search, Rect::from_center_size(pos2(r.left() + 20.0, r.center().y), vec2(16.0, 16.0)), pal.dim);
    let te = Rect::from_min_max(pos2(r.left() + 36.0, r.top() + 2.0), pos2(r.right() - 12.0, r.bottom() - 2.0));
    // child ui riêng: không làm xê dịch con trỏ bố cục của hàng cha (trước đây ô tìm đè nút "Làm mới")
    let mut child = ui.new_child(UiBuilder::new().max_rect(te).layout(Layout::left_to_right(Align::Center)));
    child.add(TextEdit::singleline(q).frame(false).font(plain(14.0)).hint_text(RichText::new(hint).color(pal.dim)).desired_width(te.width()))
}

/// Kiểu ô chọn (ComboBox) bo tròn nền mờ như select của app cũ; gọi một lần đầu hàng, chỉ ảnh hưởng ui con đó.
pub fn pill_style(ui: &mut Ui, pal: &Palette, h: f32) {
    let fill = if pal.dark { Color32::from_white_alpha(20) } else { Color32::from_white_alpha(110) };
    let hov = if pal.dark { Color32::from_white_alpha(34) } else { Color32::from_white_alpha(160) };
    { let sp = ui.spacing_mut(); sp.button_padding = vec2(14.0, 6.0); sp.interact_size.y = h; }
    let cr = CornerRadius::same((h * 0.5) as u8);
    let v = ui.visuals_mut();
    for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] { w.corner_radius = cr; w.bg_stroke = Stroke::NONE; w.expansion = 0.0; }
    v.widgets.inactive.weak_bg_fill = fill; v.widgets.inactive.bg_fill = fill;
    for w in [&mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] { w.weak_bg_fill = hov; w.bg_fill = hov; }
}

/// Vùng ảnh cắt giữa hình vuông (như background-size: cover), để bìa không bị méo khi ảnh không vuông.
pub fn cover_uv(sz: egui::Vec2) -> Rect {
    let (w, h) = (sz.x.max(1.0), sz.y.max(1.0));
    if w > h { let f = h / w; Rect::from_min_max(pos2((1.0 - f) * 0.5, 0.0), pos2((1.0 + f) * 0.5, 1.0)) } else { let f = w / h; Rect::from_min_max(pos2(0.0, (1.0 - f) * 0.5), pos2(1.0, (1.0 + f) * 0.5)) }
}

/// Tách chuỗi nhiều nghệ sĩ thành các đoạn (chữ, là_tên): tên nghệ sĩ bấm được, dấu nối (", ", " & ", " feat. ", " x "...) thì không.
pub fn artist_parts(s: &str) -> Vec<(&str, bool)> {
    const SEPS: [&str; 10] = [",", ";", "&", "/", " feat. ", " feat ", " ft. ", " ft ", " x ", " vs "];
    fn name<'a>(out: &mut Vec<(&'a str, bool)>, seg: &'a str) {
        let t = seg.trim();
        if t.is_empty() { if !seg.is_empty() { out.push((seg, false)); } return; }
        let lead = seg.len() - seg.trim_start().len();
        let trail = seg.len() - seg.trim_end().len();
        if lead > 0 { out.push((&seg[..lead], false)); }
        out.push((t, true));
        if trail > 0 { out.push((&seg[seg.len() - trail..], false)); }
    }
    let lower = s.to_ascii_lowercase(); // cùng độ dài byte với s nên chỉ số dùng chung được
    let mut out = Vec::new();
    let (mut st, mut i) = (0usize, 0usize);
    while i < s.len() {
        if !s.is_char_boundary(i) { i += 1; continue; }
        if let Some(sep) = SEPS.iter().find(|p| lower[i..].starts_with(**p)) {
            name(&mut out, &s[st..i]);
            out.push((&s[i..i + sep.len()], false));
            i += sep.len(); st = i;
        } else { i += 1; }
    }
    name(&mut out, &s[st..]);
    out
}

// ---- v0.4.11: khối kéo dời / đổi cỡ được trong Tùy chỉnh giao diện (Free::xf / xf_wh). `nat` = ô tự nhiên; vị trí thật do Free quyết. ----

/// Bề ngang tự nhiên của nút viên thuốc `pill` (đệm 16 hai bên, icon 16 + 7).
pub fn pill_w(ui: &Ui, ic: Option<Icon>, label: &str, h: f32) -> f32 {
    let g = ui.painter().layout_no_wrap(label.to_string(), semi(if h < 32.0 { 12.5 } else { 14.0 }), Color32::WHITE);
    32.0 + if ic.is_some() { 23.0 } else { 0.0 } + g.size().x
}

/// Nút viên thuốc như `pill` nhưng dời / đổi cỡ được (khối `id`).
pub fn pill_at(ui: &mut Ui, pal: &Palette, ic: Option<Icon>, label: &str, on: bool, enabled: bool, h: f32, nat: Rect, fr: &mut Free, nu: &NowUi, id: &'static str, name: &'static str) -> Response {
    let (r, s) = fr.xf(nu, id, name, nat);
    let resp = ui.interact(r, ui.id().with(id), if enabled { Sense::click() } else { Sense::hover() });
    let hov = enabled && resp.hovered();
    if hov { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    let fg = if enabled { pal.text } else { pal.text.gamma_multiply(0.4) };
    let g = ui.painter().layout_no_wrap(label.to_string(), semi((if h < 32.0 { 12.5 } else { 14.0 }) * s), fg);
    let p = ui.painter();
    p.rect_filled(r, r.height() * 0.5, Color32::from_white_alpha(soft_alpha(pal, on, hov)));
    let mut x = r.left() + 16.0 * s;
    if let Some(ic) = ic { icon::paint(p, ic, Rect::from_center_size(pos2(x + 8.0 * s, r.center().y), vec2(16.0, 16.0) * s), fg); x += 23.0 * s; }
    p.galley(pos2(x, r.center().y - g.size().y * 0.5), g, fg);
    resp
}

/// Bề ngang tự nhiên của `soft_toggle`.
pub fn toggle_w(ui: &Ui, label: &str, on: bool) -> f32 {
    ui.painter().layout_no_wrap(label.to_string(), if on { semi(12.5) } else { plain(12.5) }, Color32::WHITE).size().x + 28.0 + if on { 14.0 } else { 0.0 }
}

/// Nút bật / tắt nhẹ như `soft_toggle` nhưng dời / đổi cỡ được.
pub fn toggle_at(ui: &mut Ui, pal: &Palette, label: &str, on: bool, nat: Rect, fr: &mut Free, nu: &NowUi, id: &'static str, name: &'static str) -> Response {
    let (r, s) = fr.xf(nu, id, name, nat);
    let resp = ui.interact(r, ui.id().with(id), Sense::click());
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    let g = ui.painter().layout_no_wrap(label.to_string(), if on { semi(12.5 * s) } else { plain(12.5 * s) }, pal.text);
    let dot = if on { 14.0 * s } else { 0.0 };
    let a = if on { if pal.dark { 52 } else { 190 } } else if resp.hovered() { if pal.dark { 34 } else { 160 } } else if pal.dark { 20 } else { 110 };
    let p = ui.painter();
    p.rect_filled(r, r.height() * 0.5, Color32::from_white_alpha(a));
    if on { p.circle_filled(pos2(r.left() + 16.0 * s, r.center().y), 3.0 * s, pal.text); }
    p.galley(pos2(r.left() + 14.0 * s + dot, r.center().y - g.size().y * 0.5), g, pal.text);
    resp
}

/// Ô tìm kiếm như `search` nhưng nằm đúng ô `r` (đã dời / đổi cỡ), chữ theo hệ số `s`.
pub fn search_at(ui: &mut Ui, pal: &Palette, q: &mut String, hint: &str, r: Rect, s: f32) -> Response {
    let fill = if pal.dark { Color32::from_white_alpha(20) } else { Color32::from_white_alpha(110) };
    ui.painter().rect_filled(r, r.height() * 0.5, fill);
    icon::paint(ui.painter(), Icon::Search, Rect::from_center_size(pos2(r.left() + 20.0 * s, r.center().y), vec2(16.0, 16.0) * s), pal.dim);
    let te = Rect::from_min_max(pos2(r.left() + 36.0 * s, r.top() + 2.0), pos2((r.right() - 12.0 * s).max(r.left() + 40.0), r.bottom() - 2.0));
    let mut child = ui.new_child(UiBuilder::new().max_rect(te).layout(Layout::left_to_right(Align::Center)));
    child.add(TextEdit::singleline(q).frame(false).font(plain(14.0 * s)).hint_text(RichText::new(hint).color(pal.dim)).desired_width(te.width()))
}
