//! Thuộc: Thư viện nhạc, tab "Nghệ sĩ". Làm: gom nghệ sĩ từ thư viện, vẽ lưới ảnh tròn + số bài (ảo hóa theo hàng), ô tìm không dấu, sắp xếp Tên A-Z / Nhiều bài nhất, trả tên nghệ sĩ khi bấm. Không làm: trang chi tiết (artist_page.rs), tra internet.
//! Dựng lại từ web/js/artist/artists_grid.js + web/css/artist/artist.css (lưới minmax 148, gap 22x16, ảnh tròn tối đa 124).
use super::artist_photo::Photos;
use crate::core::fold::fold;
use crate::library::artists::split_artists;
use crate::player::Player;
use crate::ui::common::{theme::{bold, plain, semi, Palette}, tooltip::tip};
use egui::{pos2, vec2, Align2, Color32, ComboBox, Image, Rect, RichText, ScrollArea, Sense, TextEdit, Ui};
use egui::load::SizedTexture;
use std::collections::HashMap;

struct Item { name: String, key: String, n: usize }

#[derive(Default)]
pub struct ArtistsGrid {
    list: Vec<Item>, ver: u32, built: bool,
    q: String, sort: u8, // 0 = Tên A-Z, 1 = Nhiều bài nhất
    view: Vec<usize>, view_q: String, view_sort: u8, view_ver: u32,
    photos: Option<Photos>, pver: u32,
}

const SORTS: [&str; 2] = ["Tên A–Z", "Nhiều bài nhất"];
const COL_MIN: f32 = 148.0;
const GAP_X: f32 = 16.0;
const ROW_H: f32 = 196.0;
const NARROW: f32 = 560.0; // v1.2.1: dưới độ rộng này (điện thoại) lưới cố định 3 nghệ sĩ / hàng, ô tìm + sắp xếp xuống hai dòng cho vừa màn hình

impl ArtistsGrid {
    /// Ẩn cửa sổ / rời tab: xả ảnh.
    /// (số nghệ sĩ đang hiện, tổng số nghệ sĩ); (0, 0) khi lưới chưa dựng.
    pub fn counts(&self) -> (usize, usize) { (self.view.len(), self.list.len()) }
    pub fn release(&mut self) { if let Some(p) = self.photos.as_mut() { p.clear(); } }

    fn build(&mut self, p: &Player) {
        let mut m: HashMap<String, usize> = HashMap::new();
        let mut list: Vec<Item> = vec![];
        for t in &p.tracks {
            for a in split_artists(&t.artist) {
                let k = fold(&a);
                if k.is_empty() { continue; }
                match m.get(&k) { Some(&i) => list[i].n += 1, None => { m.insert(k.clone(), list.len()); { if cfg!(target_os = "android") { super::artist_photo::set_fallback(&a, &t.path); } list.push(Item { name: a, key: k, n: 1 }) }; } }
            }
        }
        self.list = list; self.ver = p.ver; self.built = true; self.view_ver = u32::MAX;
    }

    fn refilter(&mut self) {
        let q = fold(self.q.trim());
        let mut v: Vec<usize> = (0..self.list.len()).filter(|&i| q.is_empty() || self.list[i].key.contains(&q)).collect();
        if self.sort == 1 { v.sort_by(|&a, &b| self.list[b].n.cmp(&self.list[a].n).then_with(|| self.list[a].key.cmp(&self.list[b].key))); }
        else { v.sort_by(|&a, &b| self.list[a].key.cmp(&self.list[b].key)); }
        self.view = v; self.view_q = self.q.clone(); self.view_sort = self.sort; self.view_ver = self.ver;
    }

    /// Vẽ tab Nghệ sĩ. Trả Some(tên) khi người dùng bấm một nghệ sĩ.
    pub fn ui(&mut self, ui: &mut Ui, pal: &Palette, p: &Player) -> Option<String> {
        let ctx = ui.ctx().clone();
        let ph = self.photos.get_or_insert_with(|| Photos::with_cap(&ctx, 160, 192));
        let pv = crate::library::artist_store::photo_ver();
        if pv != self.pver { ph.clear(); self.pver = pv; } // v0.4.15: chỉ nạp lại ảnh khi ảnh nghệ sĩ THẬT SỰ đổi (trước đây xả hết mỗi lần vào tab => giải mã lại hàng chục ảnh, ~15% CPU)
        ph.poll(&ctx);
        if !self.built || self.ver != p.ver { self.build(p); }
        if self.view_ver != self.ver || self.view_q != self.q || self.view_sort != self.sort { self.refilter(); }

        let narrow = ui.available_width() < NARROW;
        let cnt = if self.list.is_empty() { String::new() } else { format!("{} nghệ sĩ", self.list.len()) };
        let mut pick = self.sort;
        let sort_box = |ui: &mut Ui, pick: &mut u8, w: f32| {
            let r = ComboBox::from_id_salt("art_grid_sort").width(w).selected_text(SORTS[*pick as usize]).show_ui(ui, |ui| { for (k, n) in SORTS.iter().enumerate() { ui.selectable_value(pick, k as u8, *n); } });
            tip(r.response, "Chọn cách sắp xếp nghệ sĩ");
        };
        if cfg!(target_os = "android") { // v1.2.11: điện thoại bỏ số nghệ sĩ, ô sắp xếp, ô tìm (đã có Tìm nhanh)
            let _ = (&cnt, &sort_box);
        } else if narrow {
            ui.horizontal(|ui| {
                ui.label(RichText::new(&cnt).font(plain(13.0)).color(pal.dim));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| sort_box(ui, &mut pick, 120.0));
            });
            ui.add_space(4.0);
            let r = ui.add(TextEdit::singleline(&mut self.q).hint_text("Tìm nghệ sĩ…").desired_width(ui.available_width()));
            tip(r, "Gõ để lọc danh sách nghệ sĩ theo tên (không cần gõ dấu)");
        } else {
            ui.horizontal(|ui| {
                ui.label(RichText::new(&cnt).font(plain(13.0)).color(pal.dim));
                ui.add_space(10.0);
                let r = ui.add(TextEdit::singleline(&mut self.q).hint_text("Tìm nghệ sĩ…").desired_width(220.0));
                tip(r, "Gõ để lọc danh sách nghệ sĩ theo tên (không cần gõ dấu)");
                sort_box(ui, &mut pick, 120.0);
            });
        }
        self.sort = pick;
        ui.add_space(8.0);
        if self.view.is_empty() {
            ui.label(RichText::new(if self.list.is_empty() { "Thư viện chưa có bài nào, nên chưa có nghệ sĩ." } else { "Không có nghệ sĩ nào khớp ô tìm." }).font(plain(13.0)).color(pal.dim));
            return None;
        }
        let aw = ui.available_width() - if narrow { 4.0 } else { 14.0 };
        let gap = if narrow { 8.0 } else { GAP_X };
        let cols = if narrow { 3 } else { (((aw + gap) / (COL_MIN + gap)).floor() as usize).max(1) };
        let cw = ((aw - gap * (cols - 1) as f32) / cols as f32).floor();
        let d = (cw - 16.0).min(124.0);
        let row_h = if narrow { d + 72.0 } else { ROW_H };
        let nf = if narrow { 13.0 } else { 14.0 };
        let rows = (self.view.len() + cols - 1) / cols;
        let mut out: Option<String> = None;
        let photos = self.photos.as_mut().unwrap();
        ui.spacing_mut().item_spacing.y = 0.0;
        ScrollArea::vertical().id_salt("art_grid_scroll").auto_shrink([false, false]).show_rows(ui, row_h, rows, |ui, range| {
            for r in range {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for c in 0..cols {
                        let Some(&i) = self.view.get(r * cols + c) else { break };
                        let it = &self.list[i];
                        let (rect, resp) = ui.allocate_exact_size(vec2(cw, row_h), Sense::click());
                        if resp.hovered() { ui.painter().rect_filled(rect, 14.0, Color32::from_white_alpha(if pal.dark { 18 } else { 60 })); ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
                        let av = Rect::from_center_size(pos2(rect.center().x, rect.top() + 12.0 + d * 0.5), vec2(d, d));
                        match photos.get(&it.name) {
                            Some(t) => { let a = t.size_vec2().x / t.size_vec2().y.max(1.0); let uv = if a > 1.0 { let m = (1.0 - 1.0 / a) / 2.0; Rect::from_min_max(pos2(m, 0.0), pos2(1.0 - m, 1.0)) } else { let m = (1.0 - a) / 2.0; Rect::from_min_max(pos2(0.0, m), pos2(1.0, 1.0 - m)) };
                                Image::new(SizedTexture::new(t.id(), t.size_vec2())).uv(uv).fit_to_exact_size(av.size()).corner_radius(d * 0.5).paint_at(ui, av); }
                            None => {
                                ui.painter().circle_filled(av.center(), d * 0.5, Color32::from_white_alpha(if pal.dark { 20 } else { 70 }));
                                let ch = it.name.trim().chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_else(|| "?".to_string());
                                ui.painter().text(av.center(), Align2::CENTER_CENTER, ch, bold((d * 0.34).max(20.0)), pal.dim.gamma_multiply(0.8));
                            }
                        }
                        let ty = av.bottom() + 8.0;
                        ui.painter_at(Rect::from_min_max(pos2(rect.left() + 4.0, ty), pos2(rect.right() - 4.0, ty + 22.0))).text(pos2(rect.center().x, ty), Align2::CENTER_TOP, &it.name, semi(nf), pal.text);
                        ui.painter().text(pos2(rect.center().x, ty + 20.0), Align2::CENTER_TOP, format!("{} bài", it.n), plain(if narrow { 11.0 } else { 12.0 }), pal.dim);
                        if resp.clicked() { out = Some(it.name.clone()); }
                        if resp.hovered() { tip(resp, &format!("Mở trang nghệ sĩ {}", it.name)); } // v0.4.16: chỉ tạo chuỗi tooltip cho ô đang rê chuột (trước: mọi ô mỗi khung hình)
                    }
                });
            }
        });
        out
    }
}
