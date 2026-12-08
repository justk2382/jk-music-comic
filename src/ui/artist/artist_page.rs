//! Thuộc: trang Nghệ sĩ. Làm: trạng thái trang (bài của nghệ sĩ, album, nghệ sĩ liên quan), Ctrl+V theo vị trí chuột (rê vào ảnh: dán ảnh / file ảnh / link ảnh; rê vào khung thông tin: dán chữ 3 mục GIỚI THIỆU, THÔNG TIN CƠ BẢN, HÀNH TRÌNH SỰ NGHIỆP), sao chép / xóa / chọn ảnh, thông báo ngắn. Không làm: vẽ (artist_view.rs), lưu dữ liệu (library/artist_store.rs), clipboard (platform/clip.rs), phát nhạc (app.rs nhận `Out`).
//! Dựng lại từ web/js/artist/artist_page.js, artist_paste.js, artist_photo_menu.js của app cũ.
use super::artist_crop::{Crop, CropRes, View};
use super::artist_photo::Photos;
use crate::core::config::NowUi;
use crate::core::fold::fold;
use crate::library::{artist_store::{self as store, Rec}, artists::split_artists, thumbs::Thumbs};
use crate::platform::{clip, filedlg};
use crate::player::Player;
use crate::ui::common::theme::Palette;
use crate::ui::now::free_layout::Free;
use crossbeam_channel::{unbounded, Receiver, Sender};
use egui::{self, Context, Rect, Ui};
use std::{collections::HashMap, path::{Path, PathBuf}, time::Duration};

#[path = "artist_view.rs"]
mod view;

/// Việc trang nhờ app làm.
pub enum Out { None, Back, Play(Vec<usize>, bool), PlayFrom(Vec<usize>, usize), Open(String), Album(String) }

pub(super) enum PhotoAct { Copy, Paste, Pick, Clear, Crop, View }

pub(super) struct AlbumRow { pub name: String, pub track: usize, pub n: usize }

pub struct ArtistPage {
    pub name: String,
    pub prev: usize, // trang đang mở trước đó (đổi trang là đóng trang nghệ sĩ)
    rec: Rec,
    rows: Vec<usize>, // chỉ số bài (Player.tracks), theo album rồi tên bài
    albums: Vec<AlbumRow>,
    related: Vec<(String, usize)>,
    meta: String,
    tags: Vec<String>,
    ver: u32,
    photos: Photos,
    crop: Option<Crop>, view: Option<View>, // hộp Cắt ảnh / Xem cách hiển thị
    toast: Option<(String, f64)>,
    r_photo: Rect, r_info: Rect, r_main: Rect, // vùng rê chuột để Ctrl+V (khung ảnh; khung thông tin + phần tên)
    net_tx: Sender<Result<Vec<u8>, String>>, net_rx: Receiver<Result<Vec<u8>, String>>,
    pick_tx: Sender<Option<PathBuf>>, pick_rx: Receiver<Option<PathBuf>>,
}

const MAX_IMG: u64 = 12 * 1024 * 1024;

pub const PROMPT: &str = "Tìm thông tin về ca sĩ [TÊN NGHỆ SĨ] (người Việt Nam). Trả lời bằng tiếng Việt, theo đúng 3 mục sau, không thêm lời dẫn. Viết toàn bộ kết quả trong MỘT khung văn bản (code block) có nút copy.\n\nGIỚI THIỆU: 3-5 câu tóm tắt.\n\nTHÔNG TIN CƠ BẢN: mỗi dòng một mục, đúng thứ tự: Nghệ danh khác; Tên thật; Ngày sinh (dd/mm/yyyy); Quê quán; Thể loại. Nếu không rõ thì ghi \"Không rõ\", không đoán.\n\nHÀNH TRÌNH SỰ NGHIỆP: gạch đầu dòng theo năm, mỗi dòng dạng \"Năm: sự kiện\". Chỉ ghi sự kiện có nguồn đáng tin.\n\nKhông liệt kê nguồn, không chèn ký hiệu trích dẫn như [1], [1.2.2, 1.4.1].";

impl ArtistPage {
    pub fn new(ctx: &Context, name: String, prev: usize, p: &Player) -> Self {
        let (net_tx, net_rx) = unbounded();
        let (pick_tx, pick_rx) = unbounded();
        let mut s = Self {
            rec: store::load(&name), name, prev, rows: vec![], albums: vec![], related: vec![], meta: String::new(), tags: vec![], ver: u32::MAX,
            photos: Photos::new(ctx), crop: None, view: None, toast: None, r_photo: Rect::NOTHING, r_info: Rect::NOTHING, r_main: Rect::NOTHING, net_tx, net_rx, pick_tx, pick_rx,
        };
        s.rebuild(p);
        let _ = clip::ctrl_v_pressed(); // đồng bộ trạng thái phím, tránh tính nhầm lần bấm cũ
        s
    }

    /// Đang mở hộp Cắt ảnh / Xem cách hiển thị (Esc chỉ đóng hộp, không thoát trang).
    pub fn modal(&self) -> bool { self.crop.is_some() || self.view.is_some() }

    /// Ẩn cửa sổ lâu: xả ảnh (nạp lại khi mở).
    pub fn release(&mut self) { self.photos.clear(); }

    fn rebuild(&mut self, p: &Player) {
        let k = fold(&self.name);
        let mut rows: Vec<usize> = (0..p.tracks.len()).filter(|&i| split_artists(&p.tracks[i].artist).iter().any(|a| fold(a) == k)).collect();
        rows.sort_by_cached_key(|&i| (fold(&p.tracks[i].album), fold(&p.tracks[i].title)));
        let mut alb: Vec<AlbumRow> = vec![];
        let mut idx: HashMap<String, usize> = HashMap::new();
        let mut rel: HashMap<String, usize> = HashMap::new();
        let mut total = 0.0_f32;
        for &i in &rows {
            let t = &p.tracks[i];
            total += t.dur;
            let al = t.album.trim();
            if !al.is_empty() {
                let n = alb.len();
                let j = *idx.entry(fold(al)).or_insert(n);
                if j == n { alb.push(AlbumRow { name: al.to_string(), track: i, n: 0 }); }
                alb[j].n += 1;
            }
            let names = split_artists(&t.artist);
            if names.len() >= 2 { for n in names { if fold(&n) != k { *rel.entry(n).or_insert(0) += 1; } } }
        }
        alb.sort_by_cached_key(|a| fold(&a.name));
        let mut rel: Vec<(String, usize)> = rel.into_iter().collect();
        rel.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| fold(&a.0).cmp(&fold(&b.0))));
        rel.truncate(4);
        self.meta = if rows.is_empty() { "Chưa có bài nào trong thư viện".to_string() } else { format!("{} bài · {}", rows.len(), fmt_total(total)) };
        self.rows = rows; self.albums = alb; self.related = rel;
        self.tags = self.rec.fact("Thể loại").split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).take(5).collect();
        self.ver = p.ver;
    }

    pub fn ui(&mut self, ui: &mut Ui, pal: &Palette, p: &Player, thumbs: &mut Thumbs, fr: &mut Free, nu: &NowUi) -> Out {
        let ctx = ui.ctx().clone();
        self.photos.poll(&ctx);
        if self.ver != p.ver { self.rebuild(p); }
        let now = ctx.input(|i| i.time);
        self.poll_jobs(now);
        self.handle_paste(&ctx, now);
        if let Some((_, exp)) = &self.toast { if now >= *exp { self.toast = None; } else { ctx.request_repaint_after(Duration::from_secs_f64(*exp - now)); } }
        let mut out = Out::None;
        let mut pact: Option<PhotoAct> = None;
        let mut copy_prompt = false;
        self.draw(ui, pal, p, thumbs, &mut out, &mut pact, &mut copy_prompt, fr, nu);
        if copy_prompt { let t = PROMPT.replace("[TÊN NGHỆ SĨ]", &self.name); if !clip::write_text(&t) { ctx.copy_text(t); } self.say(now, "Đã sao chép prompt. Dán vào Google, rồi rê chuột vào khung thông tin và bấm Ctrl+V kết quả."); }
        if let Some(a) = pact { self.photo_act(&ctx, now, a); }
        self.dialogs(&ctx, pal, now);
        out
    }

    fn say(&mut self, now: f64, m: &str) { self.toast = Some((m.to_string(), now + 5.0)); }

    fn changed_photo(&mut self, now: f64, msg: &str) { self.photos.invalidate(&self.name); self.say(now, msg); }

    fn poll_jobs(&mut self, now: f64) {
        while let Ok(r) = self.net_rx.try_recv() {
            match r.and_then(|b| store::store_photo(&self.name, &b)) { Ok(()) => self.changed_photo(now, "Đã đổi ảnh nghệ sĩ"), Err(e) => self.say(now, &e) }
        }
        while let Ok(r) = self.pick_rx.try_recv() { if let Some(f) = r { self.photo_from_file(now, &f); } }
    }

    fn photo_from_file(&mut self, now: f64, f: &Path) {
        if std::fs::metadata(f).map(|m| m.len() > MAX_IMG).unwrap_or(false) { return self.say(now, "Ảnh quá lớn (tối đa 12 MB)"); }
        match std::fs::read(f).map_err(|_| "Không đọc được tệp ảnh".to_string()).and_then(|b| store::store_photo(&self.name, &b)) {
            Ok(()) => self.changed_photo(now, "Đã đổi ảnh nghệ sĩ"),
            Err(e) => self.say(now, &e),
        }
    }

    fn photo_from_url(&mut self, ctx: &Context, now: f64, url: String) {
        self.say(now, "Đang tải ảnh từ link...");
        let (tx, ctx) = (self.net_tx.clone(), ctx.clone());
        std::thread::spawn(move || { let _ = tx.send(fetch(&url)); ctx.request_repaint(); });
    }

    /// Dán ảnh: ảnh trong clipboard, hoặc file ảnh đã copy, hoặc link ảnh.
    fn paste_photo(&mut self, ctx: &Context, now: f64) {
        if let Some(im) = clip::read_image() {
            match store::store_rgba(&self.name, im.w, im.h, im.px) { Ok(()) => self.changed_photo(now, "Đã dán ảnh nghệ sĩ"), Err(e) => self.say(now, &e) }
            return;
        }
        if let Some(f) = clip::read_file() { return self.photo_from_file(now, &f); }
        if let Some(t) = clip::read_text() {
            let u = t.trim();
            if (u.starts_with("http://") || u.starts_with("https://")) && !u.contains(char::is_whitespace) { return self.photo_from_url(ctx, now, u.to_string()); }
        }
        self.say(now, "Chưa có hình ảnh để dán (hãy Sao chép ảnh hoặc copy một hình)");
    }

    /// Dán chữ vào khung thông tin: đúng mẫu 3 mục thì chép cả 3, chữ thường thì thành phần giới thiệu.
    fn paste_info(&mut self, now: f64) {
        let Some(t) = clip::read_text() else { return self.say(now, "Clipboard chưa có chữ để dán") };
        let r = match store::parse_paste(&t) {
            Some(r) if r.is_empty() => return self.say(now, "Các mục đang trống, chưa có gì để nhập."),
            Some(r) => r,
            None => { let mut r = self.rec.clone(); r.bio = t.trim().chars().take(6000).collect(); r.paste = false; r }
        };
        if store::save(&self.name, &r) { self.rec = r; self.tags = self.rec.fact("Thể loại").split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).take(5).collect(); self.say(now, "Đã cập nhật thông tin nghệ sĩ"); }
        else { self.say(now, "Không lưu được thông tin"); }
    }

    fn handle_paste(&mut self, ctx: &Context, now: f64) {
        if !clip::ctrl_v_pressed() { return; }
        if ctx.wants_keyboard_input() || !ctx.input(|i| i.viewport().focused.unwrap_or(true)) { return; }
        let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) else { return };
        if self.r_photo.contains(pos) { self.paste_photo(ctx, now); }
        else if self.r_info.contains(pos) { self.paste_info(now); }
    }

    fn dialogs(&mut self, ctx: &Context, pal: &Palette, now: f64) {
        if let Some(c) = self.crop.as_mut() {
            match c.ui(ctx, pal, "Cắt ảnh nghệ sĩ") {
                CropRes::None => {}
                CropRes::Close => self.crop = None,
                CropRes::Say(m) => self.say(now, m),
                CropRes::Apply(r) => {
                    self.crop = None;
                    match store::crop_photo(&self.name, r) { Ok(()) => self.changed_photo(now, "Đã cắt ảnh nghệ sĩ"), Err(e) => self.say(now, &e) }
                }
            }
        }
        if let Some(v) = self.view.as_mut() { if v.ui(ctx, pal) { self.view = None; } }
    }

    fn photo_act(&mut self, ctx: &Context, now: f64, a: PhotoAct) {
        match a {
            PhotoAct::Paste => self.paste_photo(ctx, now),
            PhotoAct::Pick => filedlg::pick_image(self.pick_tx.clone(), ctx.clone()),
            PhotoAct::Clear => { if store::has_photo(&self.name) { store::remove_photo(&self.name); self.changed_photo(now, "Đã xóa ảnh nghệ sĩ"); } else { self.say(now, "Nghệ sĩ này chưa có ảnh"); } }
            PhotoAct::Crop | PhotoAct::View => {
                let (Some(tex), Some(dim)) = (self.photos.get(&self.name), store::photo_dim(&self.name)) else { return self.say(now, "Nghệ sĩ này chưa có ảnh") };
                if matches!(a, PhotoAct::Crop) { self.crop = Some(Crop::new(tex, dim)); } else { self.view = Some(View::new(tex, dim)); }
            }
            PhotoAct::Copy => match store::read_photo(&self.name) {
                Some(im) => { let r = im.to_rgba8(); let ok = clip::write_image(&clip::Rgba { w: r.width(), h: r.height(), px: r.into_raw() }); self.say(now, if ok { "Đã sao chép ảnh" } else { "Không sao chép được" }); }
                None => self.say(now, "Nghệ sĩ này chưa có ảnh"),
            },
        }
    }
}

fn fmt_total(sec: f32) -> String {
    let s = sec.round().max(0.0) as u32;
    let (h, m) = (s / 3600, s % 3600 / 60);
    if h > 0 { format!("{} giờ {} phút", h, m) } else { format!("{} phút", m) }
}

fn fetch(url: &str) -> Result<Vec<u8>, String> {
    let c = reqwest::blocking::Client::builder().timeout(Duration::from_secs(15)).user_agent("just.k-rs/0.1").build().map_err(|_| "Không tải được ảnh".to_string())?;
    let r = c.get(url).send().map_err(|_| "Không tải được ảnh (kiểm tra mạng hoặc link)".to_string())?;
    if !r.status().is_success() { return Err(format!("Không tải được ảnh (lỗi {})", r.status().as_u16())); }
    let b = r.bytes().map_err(|_| "Không tải được ảnh".to_string())?;
    if b.len() as u64 > MAX_IMG { return Err("Ảnh quá lớn (tối đa 12 MB)".to_string()); }
    Ok(b.to_vec())
}
