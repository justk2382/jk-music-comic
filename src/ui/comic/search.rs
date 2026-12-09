//! Thuộc: COMIC > Tìm truyện. Làm: khi đang ở trang COMIC, Ctrl+K / ô Tìm nhanh mở ô gõ tìm truyện (api::search, chờ 0,3 giây sau khi ngừng gõ), khung kết quả bung dưới ô (bìa, tên, chương mới nhất); bấm hoặc Enter mở cửa sổ truyện. Không làm: tải bìa (comic/covers.rs), cửa sổ truyện (detail.rs), tìm nhạc (ui/common/quick.rs). Theo cm_search.js của app cũ.
use crate::comic::{api::{self, Item}, covers::Covers};
use crate::ui::common::{theme::{bold, plain, Palette}, tooltip::tip};
use crossbeam_channel::{unbounded, Receiver, Sender};
use egui::{pos2, vec2, Align2, Area, Color32, Context, Frame, Id, Key, Margin, Order, Rect, ScrollArea, Sense, Stroke, StrokeKind, TextEdit};
use std::time::{Duration, Instant};

const ROW_H: f32 = 72.0;
const WAIT_MS: u128 = 300;
type Res = (u64, Result<Vec<Item>, String>);

pub struct ComicSearch {
    pub open: bool,
    q: String, seen: String, asked: String,
    focus: bool, busy: bool, msg: String,
    hits: Vec<Item>,
    edit_at: Option<Instant>,
    seq: u64,
    tx: Sender<Res>, rx: Receiver<Res>,
    res_rect: Rect,
    ctx: Context,
}

impl ComicSearch {
    pub fn new(ctx: &Context) -> Self {
        let (tx, rx) = unbounded::<Res>();
        Self { open: false, q: String::new(), seen: String::new(), asked: String::new(), focus: false, busy: false, msg: String::new(), hits: vec![], edit_at: None, seq: 0, tx, rx, res_rect: Rect::NOTHING, ctx: ctx.clone() }
    }

    pub fn toggle(&mut self) {
        self.open = !self.open;
        if self.open { self.q.clear(); self.seen.clear(); self.asked.clear(); self.hits.clear(); self.msg.clear(); self.busy = false; self.seq += 1; self.focus = true; }
    }

    fn request(&mut self) {
        let q = self.q.trim().to_string();
        self.asked = q.clone();
        if q.is_empty() { self.hits.clear(); self.msg.clear(); self.busy = false; self.seq += 1; return; }
        self.seq += 1;
        self.busy = true;
        let (seq, tx, ctx) = (self.seq, self.tx.clone(), self.ctx.clone());
        std::thread::spawn(move || {
            let r = std::panic::catch_unwind(|| api::search(&q).map(|p| p.items)).unwrap_or_else(|_| Err("Lỗi bất ngờ khi tìm truyện".to_string()));
            let _ = tx.send((seq, r));
            ctx.request_repaint();
        });
    }

    /// Vẽ ô tìm + khung kết quả. Trả về truyện vừa chọn (bấm hoặc Enter).
    pub fn show(&mut self, ctx: &Context, pal: &Palette, covers: &mut Covers, bar: Option<Rect>) -> Option<Item> {
        if !self.open { return None; }
        if crate::input::esc::hit(ctx, crate::input::esc::Ov::CSearch) { self.open = false; return None; }
        while let Ok((s, r)) = self.rx.try_recv() {
            if s != self.seq { continue; }
            self.busy = false;
            match r { Ok(v) => { self.hits = v.into_iter().take(8).collect(); self.msg.clear(); } Err(e) => { self.hits.clear(); self.msg = e; } }
        }
        covers.poll(ctx);
        if self.q != self.seen { self.seen = self.q.clone(); self.edit_at = Some(Instant::now()); }
        if let Some(t) = self.edit_at {
            if self.q.trim() != self.asked {
                if t.elapsed().as_millis() >= WAIT_MS { self.edit_at = None; self.request(); } else { ctx.request_repaint_after(Duration::from_millis(120)); }
            } else { self.edit_at = None; }
        }
        let scr = ctx.content_rect();
        let sw = 440.0_f32.min((scr.width() - 16.0 - 760.0).max(220.0));
        let sr = bar.unwrap_or_else(|| Rect::from_center_size(pos2(scr.center().x, 21.0), vec2(sw, 30.0)));
        let ks = sr.height() / 30.0;
        let box_fill = if pal.dark { pal.panel } else { Color32::from_rgb(242, 243, 246) };
        let mut pick: Option<Item> = None;
        Area::new(Id::new("cm_search_bar")).order(Order::Foreground).fixed_pos(sr.min).show(ctx, |ui| {
            ui.set_min_size(sr.size());
            ui.painter().rect(sr, sr.height() * 0.5, box_fill, Stroke::new(1.0_f32, pal.text.gamma_multiply(0.55)), StrokeKind::Inside);
            crate::ui::common::icon::paint(ui.painter(), crate::ui::common::icon::Icon::Search, Rect::from_center_size(pos2(sr.left() + 19.0 * ks, sr.center().y), vec2(13.0 * ks, 13.0 * ks)), pal.text);
            if !cfg!(target_os = "android") { ui.painter().text(pos2(sr.right() - 16.0 * ks, sr.center().y), Align2::RIGHT_CENTER, "ctrl K", egui::FontId::monospace(10.0 * ks), pal.dim); }
            let er = Rect::from_min_max(pos2(sr.left() + 36.0 * ks, sr.top() + 3.0), pos2(sr.right() - 62.0 * ks, sr.bottom() - 3.0));
            let te = ui.put(er, TextEdit::singleline(&mut self.q).id(Id::new("cm_search_te")).frame(false).margin(Margin::ZERO).font(plain(12.5 * ks)).hint_text("Tìm truyện...").desired_width(er.width()).vertical_align(egui::Align::Center));
            if self.focus || (!te.has_focus() && !ui.input(|i| i.pointer.any_down())) { te.request_focus(); self.focus = false; } // luôn có con trỏ nháy khi ô đang mở
            tip(te.clone(), "Gõ tên truyện (Enter mở truyện đầu tiên, Esc đóng)");
            if te.has_focus() && ui.input(|i| i.key_pressed(Key::Enter)) { pick = self.hits.first().cloned(); }
        });
        self.res_rect = Rect::NOTHING;
        if !self.q.trim().is_empty() {
            let w = 560.0_f32.min(scr.width() * 0.8);
            let maxh = 560.0_f32.min(scr.height() * 0.76);
            let fill = if pal.dark { pal.panel } else { Color32::from_rgb(240, 241, 245) };
            let r = Area::new(Id::new("cm_search_res")).order(Order::Foreground).fixed_pos(pos2((sr.center().x - w * 0.5).clamp(4.0, (scr.right() - w - 4.0).max(4.0)), sr.bottom() + 6.0)).show(ctx, |ui| {
                Frame::new().fill(fill).stroke(Stroke::new(1.0_f32, pal.line)).corner_radius(12.0).inner_margin(Margin::same(6))
                    .shadow(egui::epaint::Shadow { offset: [0, 10], blur: 28, spread: 0, color: Color32::from_black_alpha(60) })
                    .show(ui, |ui| {
                        ui.set_width(w - 12.0);
                        if self.hits.is_empty() {
                            ui.add_space(10.0);
                            let t = if self.busy || self.q.trim() != self.asked { "Đang tìm…".to_string() } else if !self.msg.is_empty() { self.msg.clone() } else { "Không tìm thấy truyện nào".to_string() };
                            ui.vertical_centered(|ui| ui.label(egui::RichText::new(t).font(plain(12.5)).color(pal.dim)));
                            ui.add_space(10.0);
                        } else {
                            let h = (self.hits.len() as f32 * ROW_H).min(maxh - 12.0);
                            ScrollArea::vertical().max_height(h).min_scrolled_height(h).auto_shrink([false, false]).show(ui, |ui| {
                                for it in &self.hits { if row(ui, pal, covers, it, w - 12.0) { pick = Some(it.clone()); } }
                            });
                        }
                    });
            });
            self.res_rect = r.response.rect;
        }
        if ctx.input(|i| i.pointer.any_pressed()) {
            if let Some(pt) = ctx.input(|i| i.pointer.interact_pos()) { if !sr.contains(pt) && !self.res_rect.contains(pt) { self.open = false; } }
        }
        if pick.is_some() { self.open = false; }
        pick
    }
}

/// Một hàng kết quả: bìa 40x56, tên, "Truyện tranh · Chương N". Trả true khi bấm.
fn row(ui: &mut egui::Ui, pal: &Palette, covers: &mut Covers, it: &Item, w: f32) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(w, ROW_H), Sense::click());
    if resp.hovered() { ui.painter().rect_filled(r, 10.0, pal.line.gamma_multiply(0.55)); ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    let cov = Rect::from_min_size(pos2(r.left() + 12.0, r.center().y - 28.0), vec2(40.0, 56.0));
    match covers.get(&it.cover) {
        Some(tex) => { egui::Image::new(egui::load::SizedTexture::new(tex.id(), tex.size_vec2())).fit_to_exact_size(cov.size()).corner_radius(6.0).paint_at(ui, cov); }
        None => { ui.painter().rect_filled(cov, 6.0, pal.line); }
    }
    let mx = cov.right() + 14.0;
    let pc = ui.painter_at(Rect::from_min_max(pos2(mx, r.top()), pos2(r.right() - 10.0, r.bottom())));
    pc.text(pos2(mx, r.top() + 15.0), Align2::LEFT_TOP, &it.title, bold(14.5), pal.text);
    let sub = if it.chap.is_empty() { "Truyện tranh".to_string() } else { format!("Truyện tranh · {}", it.chap) };
    pc.text(pos2(mx, r.top() + 38.0), Align2::LEFT_TOP, sub, plain(12.5), pal.dim);
    tip(resp, &format!("Mở truyện {}", it.title)).clicked()
}
