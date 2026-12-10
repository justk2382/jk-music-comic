//! Thuộc: Thư viện nhạc. Làm: chuyển Album | Bài hát | Danh sách phát, cây thư mục bên trái (lọc + số bài), lưới Album ảo hóa (bìa nhỏ), trang một album, danh sách bài ảo hóa + ô tìm, ô sắp xếp, cột chữ cái A-Z của lưới Album, chuột phải album (Phát / Trộn), tim Thích từng bài, bộ lọc Đã thích, Thập niên, Chất lượng, Bài trùng, Năm trên bìa, Cỡ bìa; bấm bài để phát; nút Phát / Trộn phát cả danh sách đang xem. chuột phải một bài: Phát tiếp theo / Thêm vào hàng chờ / Hiện trong thư mục. Phần vẽ lưới / danh sách / trang danh sách phát nằm ở lib_views.rs (module con). Không làm: quét (library/scan.rs), lưu danh sách phát (library/playlists.rs), phát và hàng đợi (player.rs; trang chỉ gửi danh sách đang xem).
use crate::library::thumbs::Thumbs;
use crate::platform::shell;
use crate::player::Player;
use crate::ui::artist::artists_grid::ArtistsGrid;
use super::lib_widgets as lw;
use crate::ui::common::{icon::Icon, theme::Palette, tooltip::tip};
use egui::{self, pos2, vec2, Align2, Color32, ComboBox, FontId, Rect, RichText, ScrollArea, Sense, TextEdit, Ui};
use std::{collections::{BTreeMap, HashMap}, path::{Path, PathBuf}};
use crate::{core::config::NowUi, ui::now::free_layout::Free};

#[path = "lib_views.rs"]
mod views;
#[path = "lib_info.rs"]
mod info; // v0.8.17: panel thông tin bài hát

#[derive(Clone, Copy, PartialEq)]
enum Mode { Album, Artist, Song, Lists, Liked }

#[derive(Default)]
struct RowActs { play: Option<usize>, q: Option<(usize, bool)>, fav: Option<usize>, pl: Option<PlAct>, art: Option<String>, alb: Option<String>, pick: Option<PathBuf> }
/// Việc với danh sách phát từ menu chuột phải: (bài, danh sách) thêm / bài vào danh sách mới / bài bỏ khỏi danh sách đang xem.
enum PlAct { Add(usize, usize), New(usize), Remove(usize), Move(usize, i32) }

struct Folder { name: String, n_text: String, subs: Vec<(String, String)> } // subs = thư mục con cấp 2 (tên, số bài)
/// Đầu trang một album (kiểu Tidal, lib_albhero.js): tính sẵn khi lọc, không tính trong vòng vẽ.
struct Hero { title: String, artist: String, year: String, lossless: bool, stat: String, cover: Option<PathBuf> }
struct Album { artist: String, title: String, meta: String, tracks: Vec<usize>, year: u16, ytext: String, added: u64 }

pub struct LibPage {
    pub hold_rescan: bool, // v1.1.12: đè giữ 1,5 giây ở đầu danh sách (Android) = quét lại
    pub open_artist: Option<String>, agrid: ArtistsGrid, // bấm nghệ sĩ trong lưới -> app mở trang Nghệ sĩ
    query: String, shown_q: String, ver: u32, dir: String, dirty: bool,
    mode: Mode, folder: Option<usize>, sel_album: Option<String>, // tên album đang xem
    folders: Vec<Folder>, tfolder: Vec<u32>, tsub: Vec<u32>, sub: Option<usize>, // tsub: chỉ số thư mục con của từng bài (u32::MAX = không có)
     total_text: String,
    filtered: Vec<usize>, albums: Vec<Album>, count_text: String,
    sort_album: u8, sort_song: u8, sort_desc: bool, // sort_song: 0 = mặc định (ca sĩ -> album -> tên bài), 1 tên bài, 2 nghệ sĩ, 3 album (bấm tiêu đề cột); sort_desc = giảm dần
    fav_ver: u32, hero: Option<Hero>,
    side_open: bool, // Android: cột Thư mục / Danh sách phát ẩn mặc định, bấm nút "Thư mục" để mở (v0.8.52)
    tree_open: bool, pl_open: bool, // cây thư mục / cây Danh sách phát mở hay thu gọn
     // cây thư mục mở / thu gọn (tiêu đề "Thư mục")
    dup_only: bool, dup: Vec<bool>, pub show_year: bool, pub cover_px: u16, // Bài trùng; Năm trên bìa; cỡ bìa lưới Album (px, 110-260)
    sel_list: Option<usize>, lists_ver: u32, list_texts: Vec<String>, renaming: Option<(usize, String)>, confirm_del: Option<usize>,
    decade: u16, quality: u8, decades: Vec<(u16, String)>, // decade 0 = mọi thập niên; quality 0 = mọi, 1 = lossless, 2 = lossy
    letters: [usize; 27], // chỉ số album đầu tiên của mỗi chữ (0 = '#', 1..26 = A..Z); usize::MAX = không có
    jump: Option<usize>,  // album cần cuộn tới (do bấm cột chữ cái)
    letter_tips: Vec<String>,
    meta: Option<(u8, String)>, // bộ lọc từ trang Đang phát: 0 = ca sĩ, 2 = năm (album dùng sel_album)
    info: info::InfoPanel, // v0.8.17: panel thông tin bài hát (bìa, tag sửa được, Lưu tag, Xóa bài)
    bulk: super::lib_bulk::Bulk, // v0.8.16: Công cụ hàng loạt (Tải bìa / Điền thể loại / Xóa cụm chữ)
    multi: std::collections::HashSet<PathBuf>, anchor: Option<PathBuf>, // v0.8.21: nhiều bài được chọn (Ctrl + bấm: thêm / bớt, Shift + bấm: cả dải)
}

const ALBUM_SORTS: [&str; 5] = ["Theo nghệ sĩ", "Theo tên album", "Năm mới nhất", "Năm cũ nhất", "Mới thêm"];
const QUALITIES: [&str; 3] = ["Mọi chất lượng", "Lossless", "Lossy"];
/// Bề ngang tự nhiên của ô chọn (ComboBox) = chữ dài nhất + đệm + mũi tên.
fn combo_w(ui: &Ui, names: &[&str]) -> f32 { names.iter().map(|n| ui.painter().layout_no_wrap(n.to_string(), crate::ui::common::theme::plain(14.0), Color32::WHITE).size().x).fold(0.0_f32, f32::max) + 56.0 }

/// Chữ cái đầu (bỏ dấu tiếng Việt) -> 1..26 (A..Z), ngoài ra 0 ('#').
fn initial(s: &str) -> usize {
    let Some(c) = s.trim().chars().next() else { return 0 };
    let c = c.to_lowercase().next().unwrap_or(c);
    let b = match c {
        'a'..='z' => c,
        'à'|'á'|'ạ'|'ả'|'ã'|'â'|'ầ'|'ấ'|'ậ'|'ẩ'|'ẫ'|'ă'|'ằ'|'ắ'|'ặ'|'ẳ'|'ẵ' => 'a',
        'đ' => 'd',
        'è'|'é'|'ẹ'|'ẻ'|'ẽ'|'ê'|'ề'|'ế'|'ệ'|'ể'|'ễ' => 'e',
        'ì'|'í'|'ị'|'ỉ'|'ĩ' => 'i',
        'ò'|'ó'|'ọ'|'ỏ'|'õ'|'ô'|'ồ'|'ố'|'ộ'|'ổ'|'ỗ'|'ơ'|'ờ'|'ớ'|'ợ'|'ở'|'ỡ' => 'o',
        'ù'|'ú'|'ụ'|'ủ'|'ũ'|'ư'|'ừ'|'ứ'|'ự'|'ử'|'ữ' => 'u',
        'ỳ'|'ý'|'ỵ'|'ỷ'|'ỹ' => 'y',
        _ => return 0,
    };
    (b as u8 - b'a') as usize + 1
}

/// Loại phát hành: 1 bài = Single, tên có chữ EP = EP, còn lại = Album.
fn kind_of(title: &str, n: usize) -> &'static str {
    if n == 1 { "Single" } else if title.split(|c: char| !c.is_alphanumeric()).any(|w| w.eq_ignore_ascii_case("ep")) { "EP" } else { "Album" }
}

fn album_name(s: &str) -> &str { if s.is_empty() { "Không có album" } else { s } }

impl LibPage {
    pub fn new() -> Self {
        Self {
            query: String::new(), shown_q: String::new(), ver: u32::MAX, dir: String::new(), dirty: true,
            hold_rescan: false, open_artist: None, agrid: ArtistsGrid::default(), mode: Mode::Song, folder: None, sel_album: None,
            folders: vec![], tfolder: vec![], tsub: vec![], sub: None, total_text: String::new(),
            filtered: vec![], albums: vec![], count_text: String::new(),
            sort_album: 0, sort_song: 0, sort_desc: false, sel_list: None, lists_ver: u32::MAX, list_texts: vec![], renaming: None, confirm_del: None, decade: 0, quality: 0, decades: vec![], side_open: !cfg!(target_os = "android"), tree_open: true, pl_open: true, dup_only: false, dup: vec![], show_year: false, cover_px: 150, fav_ver: 0, hero: None, letters: [usize::MAX; 27], jump: None, bulk: super::lib_bulk::Bulk::new(), info: info::InfoPanel::default(), multi: Default::default(), anchor: None,
            meta: None,
            letter_tips: (0..27).map(|k| if k == 0 { "Nhảy tới các mục không bắt đầu bằng chữ cái".to_string() } else { format!("Nhảy tới các mục bắt đầu bằng chữ {}", (b'A' + k as u8 - 1) as char) }).collect(),
        }
    }

    pub fn release(&mut self) { self.agrid.release(); }
    pub fn bulk_open(&self) -> bool { self.bulk.open }
    pub fn lyric_open(&self) -> bool { self.info.lyric_open() }
    pub fn cover_open(&self) -> bool { self.info.cover_open() || self.bulk.cov_open() }

    /// Mở Công cụ hàng loạt cho các bài đã chọn (từ 2 bài); chưa chọn nhiều bài thì cho cả danh sách đang xem.
    fn open_bulk(&mut self, p: &Player, kind: crate::library::bulk::Kind) {
        use crate::library::bulk::BTrack;
        let mk = |t: &crate::library::scan::Track| BTrack { path: t.path.clone(), title: t.title.clone(), artist: t.artist.clone(), album: t.album.clone(), genre: t.genre.clone() };
        let tr: Vec<BTrack> = if self.multi.len() >= 2 { p.tracks.iter().filter(|t| self.multi.contains(&t.path)).map(mk).collect() } else { self.filtered.iter().filter_map(|&i| p.tracks.get(i)).map(mk).collect() };
        let mut gs: Vec<String> = p.tracks.iter().map(|t| t.genre.clone()).filter(|g| !g.is_empty()).collect(); gs.sort(); gs.dedup();
        self.bulk.open_with(tr, gs, kind);
    }

    /// Panel khi chọn từ 2 bài: số bài + 3 công cụ + Bỏ chọn.
    fn multi_panel(&mut self, ui: &mut Ui, pal: &Palette, p: &Player) {
        use crate::library::bulk::Kind;
        ui.add_space(8.0);
        ui.label(RichText::new(format!("Đã chọn {} bài", self.multi.len())).font(crate::ui::common::theme::semi(15.0)));
        ui.label(RichText::new("Ctrl + bấm: thêm / bớt bài. Shift + bấm: chọn cả dải.").font(crate::ui::common::theme::plain(11.5)).color(pal.dim));
        ui.add_space(8.0);
        for (k, name, t) in [(Kind::Cover, "Tải bìa", "Tìm ảnh bìa online cho các bài đã chọn, xem trước rồi mới ghi"), (Kind::Genre, "Điền thể loại", "Tra thể loại cho các bài đã chọn rồi ghi vào tag"), (Kind::Cut, "Xóa cụm chữ", "Xóa một cụm chữ khỏi tên các bài đã chọn")] {
            if tip(ui.add_sized([ui.available_width().min(220.0), 30.0], egui::Button::new(name)), t).clicked() { self.open_bulk(p, k); }
            ui.add_space(4.0);
        }
        if tip(ui.add_sized([ui.available_width().min(220.0), 30.0], egui::Button::new("Bỏ chọn")), "Bỏ chọn tất cả, quay về xem một bài").clicked() { self.multi.clear(); }
    }

    /// Mở Thư viện đã lọc theo album (1) / năm (2) khi bấm ở trang Đang phát (ca sĩ mở trang Nghệ sĩ).
    pub fn open_meta(&mut self, kind: u8, val: String) {
        self.query.clear(); self.folder = None; self.sub = None; self.dup_only = false; self.decade = 0; self.quality = 0;
        self.sel_list = None; self.meta = None; self.sel_album = None;
        if kind == 1 { self.mode = Mode::Album; self.sel_album = Some(val); }
        else { self.mode = Mode::Song; self.meta = Some((kind, val)); }
        self.dirty = true;
    }

    /// Thư mục = thư mục con cấp 1 dưới thư mục nhạc ("" = file nằm thẳng trong thư mục nhạc).
    fn rebuild_folders(&mut self, p: &Player, dir: &str) {
        let root = Path::new(dir);
        let names: Vec<String> = p.tracks.iter().map(|t| {
            t.path.strip_prefix(root).ok().and_then(|r| {
                let mut c = r.components();
                let first = c.next()?;
                if c.next().is_some() { Some(first.as_os_str().to_string_lossy().into_owned()) } else { None }
            }).unwrap_or_default()
        }).collect();
        let mut count: BTreeMap<&str, usize> = BTreeMap::new();
        for n in &names { *count.entry(n.as_str()).or_insert(0) += 1; }
        let mut idx: HashMap<&str, u32> = HashMap::new();
        self.folders = count.iter().enumerate().map(|(k, (n, c))| {
            idx.insert(*n, k as u32);
            Folder { name: (*n).to_string(), n_text: c.to_string(), subs: vec![] }
        }).collect();
        self.tfolder = names.iter().map(|n| idx[n.as_str()]).collect();
        // Thư mục con cấp 2: thư mục ngay dưới thư mục cấp 1 (ví dụ ca sĩ -> album).
        let subn: Vec<String> = p.tracks.iter().map(|t| {
            t.path.strip_prefix(root).ok().and_then(|r| {
                let mut c = r.components(); c.next()?; let s = c.next()?;
                if c.next().is_some() { Some(s.as_os_str().to_string_lossy().into_owned()) } else { None }
            }).unwrap_or_default()
        }).collect();
        let mut sc: Vec<BTreeMap<&str, usize>> = vec![BTreeMap::new(); self.folders.len()];
        for (i, s) in subn.iter().enumerate() { if !s.is_empty() { *sc[self.tfolder[i] as usize].entry(s.as_str()).or_insert(0) += 1; } }
        let mut sidx: Vec<HashMap<&str, u32>> = vec![HashMap::new(); self.folders.len()];
        for (k, m) in sc.iter().enumerate() {
            for (j, (n, c)) in m.iter().enumerate() { sidx[k].insert(*n, j as u32); self.folders[k].subs.push(((*n).to_string(), c.to_string())); }
        }
        self.tsub = subn.iter().enumerate().map(|(i, s)| if s.is_empty() { u32::MAX } else { sidx[self.tfolder[i] as usize][s.as_str()] }).collect();
        if let Some(f) = self.folder { if self.sub.map_or(false, |s| self.folders.get(f).map_or(true, |x| s >= x.subs.len())) { self.sub = None; } }
        // Bài trùng = cùng tên bài + cùng nghệ sĩ (không phân biệt hoa thường).
        let keys: Vec<(String, String)> = p.tracks.iter().map(|t| (t.title.to_lowercase(), t.artist.to_lowercase())).collect();
        let mut kc: HashMap<&(String, String), u32> = HashMap::new();
        for k in &keys { *kc.entry(k).or_insert(0) += 1; }
        self.dup = keys.iter().map(|k| kc[k] > 1).collect();
        self.total_text = p.tracks.len().to_string();
        if let Some(f) = self.folder { if f >= self.folders.len() { self.folder = None; } }
        let mut ds: Vec<u16> = p.tracks.iter().map(|t| t.year / 10 * 10).filter(|&d| d > 0).collect();
        ds.sort_unstable_by(|a, b| b.cmp(a)); ds.dedup();
        self.decades = ds.into_iter().map(|d| (d, format!("{}s", d))).collect();
        if self.decade != 0 && !self.decades.iter().any(|d| d.0 == self.decade) { self.decade = 0; }
        self.ver = p.ver;
        self.dir = dir.to_string();
        self.dirty = true;
    }

    fn refilter(&mut self, p: &Player) {
        let q = crate::core::fold::fold(&self.query);
        if self.mode == Mode::Lists {
            self.filtered = match self.sel_list {
                Some(k) => p.list_indices(k).into_iter().filter(|&i| q.is_empty() || p.tracks[i].search.contains(&q)).collect(),
                None => vec![],
            };
            self.albums.clear();
            self.hero = None;
            self.letters = [usize::MAX; 27];
            self.count_text = if self.sel_list.is_some() { format!("{} bài", self.filtered.len()) } else { format!("{} danh sách", p.lists.items.len()) };
            self.shown_q = self.query.clone();
            self.lists_ver = p.lists.ver;
            self.dirty = false;
            return;
        }
        let folder = self.folder;
        let (subf, ts) = (self.sub, &self.tsub);
        let sel = self.sel_album.clone();
        let only_fav = self.mode == Mode::Liked;
        let grid = self.mode == Mode::Album && self.sel_album.is_none();
        let (decade, quality) = if grid { (self.decade, self.quality) } else { (0, 0) }; // Thập niên / Chất lượng chỉ thuộc lưới Album (như app cũ: .alb-tools)
        let dup_only = self.dup_only;
        let meta: Option<(u8, String)> = if self.mode == Mode::Song { self.meta.as_ref().map(|(k, v)| (*k, v.to_lowercase())) } else { None };
        let dp = &self.dup;
        let tf = &self.tfolder;
        self.filtered = (0..p.tracks.len()).filter(|&i| {
            let t = &p.tracks[i];
            folder.map_or(true, |f| tf.get(i).map_or(false, |&x| x as usize == f))
                && subf.map_or(true, |s| ts.get(i).map_or(false, |&x| x as usize == s))
                && (q.is_empty() || t.search.contains(&q))
                && (!only_fav || p.favs.has(&t.path))
                && (!dup_only || dp.get(i).copied().unwrap_or(false))
                && (decade == 0 || t.year / 10 * 10 == decade)
                && (quality == 0 || (quality == 1) == t.lossless)
                && sel.as_ref().map_or(true, |a| &t.album == a)
                && meta.as_ref().map_or(true, |(_, v)| t.year.to_string() == *v)
        }).collect();
        if self.dup_only && self.sort_song == 0 { self.filtered.sort_by_cached_key(|&i| (p.tracks[i].title.to_lowercase(), p.tracks[i].artist.to_lowercase())); } // bài trùng nằm cạnh nhau
        {
            // Sắp xếp bài như app cũ (lib_core.js rebuild): so tên không dấu / không phân biệt hoa thường; hòa thì theo tên bài.
            let tr = &p.tracks;
            match self.sort_song {
                1 => self.filtered.sort_by_cached_key(|&i| (crate::core::fold::fold(&tr[i].title), tr[i].path.to_string_lossy().to_lowercase())),
                2 => self.filtered.sort_by_cached_key(|&i| (crate::core::fold::fold(&tr[i].artist), crate::core::fold::fold(&tr[i].album), tr[i].path.to_string_lossy().to_lowercase())),
                3 => self.filtered.sort_by_cached_key(|&i| (crate::core::fold::fold(&tr[i].album), tr[i].path.to_string_lossy().to_lowercase())),
                // Mặc định (v0.8.28): ca sĩ chính A-Z -> album A-Z -> tên bài A-Z. Mỗi album lấy ca sĩ chính phổ biến nhất của nó làm khóa chung để bài cùng album LUÔN nằm cạnh nhau. Danh sách phát giữ thứ tự riêng; "Bài trùng" xếp theo tên bài.
                _ if !self.dup_only && self.mode != Mode::Lists => {
                    let fo = crate::core::fold::fold;
                    let first = |a: &str| crate::library::bulk::artists(a).into_iter().next().unwrap_or_default();
                    let mut cnt: std::collections::HashMap<String, std::collections::HashMap<String, usize>> = Default::default();
                    for &i in &self.filtered { let al = fo(&tr[i].album); if !al.is_empty() { *cnt.entry(al).or_default().entry(first(&tr[i].artist)).or_insert(0) += 1; } }
                    let rep: std::collections::HashMap<String, String> = cnt.into_iter().map(|(al, m)| (al, m.into_iter().max_by(|a, b| a.1.cmp(&b.1).then_with(|| b.0.cmp(&a.0))).map(|x| x.0).unwrap_or_default())).collect();
                    self.filtered.sort_by_cached_key(|&i| {
                        let al = fo(&tr[i].album);
                        let ar = if al.is_empty() { first(&tr[i].artist) } else { rep.get(&al).cloned().unwrap_or_default() };
                        (ar.is_empty(), ar, al, fo(&tr[i].title), tr[i].path.to_string_lossy().to_lowercase())
                    });
                }
                _ => {}
            }
            if self.sort_desc && self.sort_song != 0 { self.filtered.reverse(); }
        }
        self.albums.clear();
        self.letters = [usize::MAX; 27];
        if self.mode == Mode::Album && self.sel_album.is_none() {
            // Gom theo TÊN album (không theo nghệ sĩ) để album nhiều nghệ sĩ không bị tách; bài không có tag vào "Không có album".
            let mut map: HashMap<String, usize> = HashMap::new();
            for &i in &self.filtered {
                let t = &p.tracks[i];
                let n = self.albums.len();
                let k = *map.entry(t.album.to_lowercase()).or_insert(n);
                if k == n { self.albums.push(Album { artist: String::new(), title: t.album.clone(), meta: String::new(), tracks: vec![], year: 0, ytext: String::new(), added: 0 }); }
                self.albums[k].tracks.push(i);
            }
            for a in &mut self.albums {
                // Nghệ sĩ hiển thị = nghệ sĩ chính (đoạn đầu trước dấu phẩy) xuất hiện nhiều nhất trong album.
                let mut cnt: HashMap<&str, usize> = HashMap::new();
                for &i in &a.tracks { *cnt.entry(p.tracks[i].artist.split(',').next().unwrap_or("").trim()).or_insert(0) += 1; }
                a.artist = cnt.into_iter().max_by(|x, y| x.1.cmp(&y.1).then_with(|| y.0.cmp(x.0))).map(|x| x.0.to_string()).unwrap_or_default();
                a.year = a.tracks.iter().map(|&i| p.tracks[i].year).filter(|&y| y > 0).min().unwrap_or(0);
                a.added = a.tracks.iter().map(|&i| p.tracks[i].added).max().unwrap_or(0);
                a.ytext = if a.year > 0 { a.year.to_string() } else { String::new() };
                let who = if a.artist.is_empty() { "—" } else { a.artist.as_str() };
                a.meta = if a.tracks.len() > 1 { format!("{} · {} bài", who, a.tracks.len()) } else { format!("{} · Single", who) }; // như app cũ: chỉ ghi số bài khi > 1
            }
            // 5 kiểu như lib_albums.js sorted(): album trống / năm 0 xuống cuối; hòa thì theo nghệ sĩ rồi tên album.
            let (fo, so) = (crate::core::fold::fold, self.sort_album);
            let key = |a: &Album| (fo(&a.artist), fo(&a.title));
            match so {
                1 => self.albums.sort_by_cached_key(|a| (a.title.is_empty(), fo(&a.title), fo(&a.artist))),
                2 => self.albums.sort_by(|a, b| (a.year == 0).cmp(&(b.year == 0)).then(b.year.cmp(&a.year)).then_with(|| key(a).cmp(&key(b)))),
                3 => self.albums.sort_by(|a, b| (a.year == 0).cmp(&(b.year == 0)).then(a.year.cmp(&b.year)).then_with(|| key(a).cmp(&key(b)))),
                4 => self.albums.sort_by(|a, b| b.added.cmp(&a.added).then_with(|| key(a).cmp(&key(b)))),
                _ => self.albums.sort_by_cached_key(|a| (fo(&a.artist), a.title.is_empty(), fo(&a.title))),
            }
            if so <= 1 { // cột A-Z chỉ có khi xếp theo nghệ sĩ / tên album
                for (k, a) in self.albums.iter().enumerate() {
                    let l = initial(if so == 1 { a.title.as_str() } else { a.artist.as_str() });
                    if self.letters[l] == usize::MAX { self.letters[l] = k; }
                }
            }
            // Gom 1 bài (do tag album trùng tên bài) là Single, không tính vào số album.
            let singles = self.albums.iter().filter(|a| a.tracks.len() == 1).count();
            let alb = self.albums.len() - singles;
            self.count_text = if singles == 0 { format!("{} album · {} bài", alb, self.filtered.len()) } else { format!("{} album · {} single · {} bài", alb, singles, self.filtered.len()) };
        } else {
            // như app cũ (lib_core.js): đang lọc thì "x / tổng bài"
            let total = p.tracks.len();
            self.count_text = if self.mode == Mode::Liked || self.filtered.len() == total { format!("{} bài", self.filtered.len()) } else { format!("{} / {} bài", self.filtered.len(), total) };
        }
        self.hero = match (&self.mode, &self.sel_album) { (Mode::Album, Some(al)) => Some(Self::make_hero(p, &self.filtered, al)), _ => None };
        self.shown_q = self.query.clone();
        self.fav_ver = p.favs.ver;
        self.dirty = false;
    }

    fn sync(&mut self, p: &Player) {
        if self.lists_ver != p.lists.ver {
            self.list_texts = p.lists.items.iter().map(|l| format!("{} bài", l.tracks.len())).collect();
            self.lists_ver = p.lists.ver;
            if self.mode == Mode::Lists { self.dirty = true; }
        }
        if self.dirty || self.shown_q != self.query || (self.mode == Mode::Liked && self.fav_ver != p.favs.ver) { self.refilter(p); }
    }

    /// Trả về true nếu bấm "Quét lại".
    pub fn ui(&mut self, ui: &mut Ui, pal: &Palette, p: &mut Player, thumbs: &mut Thumbs, dir: &str, scanning: bool, fr: &mut Free, nu: &NowUi) -> bool {
        let has_dir = !dir.is_empty();
        // v0.4.12: cỡ chữ riêng từng khu của Thư viện (nhân thêm lên cỡ cả trang f.fslib): hàng nút f.fslrow, cây thư mục f.fsltree, danh sách / lưới f.fslist.
        let base = crate::ui::common::theme::fs_get();
        let zone = |k: &str| crate::ui::common::theme::set_zone(base, nu.layout.get(k));
        zone("f.fslrow");
        let mut rescan = false;
        let mut act: Option<bool> = None; // Some(false) = Phát, Some(true) = Trộn
        let mut aact: Option<(usize, bool)> = None; // (album, true = Trộn) từ chuột phải
        if self.ver != p.ver || self.dir != dir { self.rebuild_folders(p, dir); }
        self.sync(p);
        ui.add_space(10.0);
        let album_view = self.mode == Mode::Album && self.sel_album.is_none();
        // v0.4.11: hàng đầu xếp tay theo ô tự nhiên; mỗi nút là một khối dời / đổi cỡ được trong Tùy chỉnh giao diện (Free::xf, như album_hero).
        let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::hover());
        let cy = row.center().y;
        let x = row.left() + 14.0;
        // Nhóm chuyển Album | Bài hát | Nghệ sĩ trong MỘT khung chung (như .lib-vtog của app cũ, kiểu mềm hiện tại). v0.4.15: bỏ nút Danh sách phát / Đã thích và ô tổng bài.
        let cur = match self.mode { Mode::Album => 0, Mode::Song => 1, Mode::Artist => 2, _ => usize::MAX };
        let items = [("Album", "Xem thư viện theo album: lưới ảnh bìa, mỗi ô là một album"), ("Bài hát", "Xem thư viện theo bài hát: danh sách từng bài"), ("Nghệ sĩ", "Xem các nghệ sĩ trong thư viện, bấm để mở trang nghệ sĩ")];
        {
            let mut cu = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(pos2(x, row.top()), vec2(row.width(), 36.0))).layout(egui::Layout::left_to_right(egui::Align::Center)));
            if let Some(k) = lw::seg(&mut cu, pal, &items, cur) { self.set_mode([Mode::Album, Mode::Song, Mode::Artist][k]); }
        }
        let can = !self.filtered.is_empty() && self.mode != Mode::Artist;
        let mut rx = row.right() - 14.0; // nhóm bên phải xếp từ phải sang trái: Trộn, Phát, sắp xếp, ô tìm, Làm mới, Bài trùng
        // v0.6.2: cửa sổ hẹp thì KHÔNG đè lên nhóm Album | Bài hát | Nghệ sĩ: nút nào không đủ chỗ thì ẩn theo thứ tự ưu tiên Trộn > Phát > ô tìm (co tới 150) > Bài trùng > Sắp xếp > Làm mới; ô tìm giãn ra tới 280 khi còn chỗ.
        let avail = rx - (x + lw::seg_w(ui, pal, &items, cur)) - 12.0;
        let w_dup_on = self.mode != Mode::Artist && self.mode != Mode::Lists;
        let q_on = self.mode != Mode::Artist;
        let and = cfg!(target_os = "android");
        let (s_side, s_shuf, s_play, s_q, s_dup, s_rf, s_bulk, sw) = {
            let mut used = 0.0f32;
            let mut fits = |w: f32| -> bool { if used + w + 8.0 <= avail { used += w + 8.0; true } else { false } };
            let t = false && and && fits(lw::pill_w(ui, None, "Thư mục", 34.0));
            let a = fits(lw::pill_w(ui, Some(Icon::Shuffle), "Trộn", 34.0));
            let b = fits(lw::pill_w(ui, Some(Icon::Play), "Phát", 34.0));
            let c = q_on && fits(150.0);
            let d = w_dup_on && fits(lw::pill_w(ui, None, "Bài trùng", 34.0));
            let f = has_dir && fits(lw::pill_w(ui, None, "Làm mới", 34.0));
            let g = can && fits(lw::pill_w(ui, None, "Hàng loạt", 34.0));
            (t, a, b, c, d, f, g, (150.0 + (avail - used).max(0.0)).min(280.0))
        };
        if s_side {
            let w = lw::pill_w(ui, None, "Thư mục", 34.0);
            let nat = Rect::from_min_size(pos2(rx - w, cy - 17.0), vec2(w, 34.0));
            if tip(lw::pill_at(ui, pal, None, "Thư mục", self.side_open, true, 34.0, nat, fr, nu, "l.side", "Thư viện: Thư mục"), "Hiện / ẩn cột Thư mục và Danh sách phát").clicked() { self.side_open = !self.side_open; }
            rx = nat.left() - 8.0;
        }
        let w = lw::pill_w(ui, Some(Icon::Shuffle), "Trộn", 34.0);
        let nat = Rect::from_min_size(pos2(rx - w, cy - 17.0), vec2(w, 34.0));
        if s_shuf && tip(lw::pill_at(ui, pal, Some(Icon::Shuffle), "Trộn", false, can, 34.0, nat, fr, nu, "l.shuf", "Thư viện: Trộn"), "Phát danh sách đang xem theo thứ tự ngẫu nhiên").clicked() { act = Some(true); }
        if s_shuf { rx = nat.left() - 8.0; }
        let w = lw::pill_w(ui, Some(Icon::Play), "Phát", 34.0);
        let nat = Rect::from_min_size(pos2(rx - w, cy - 17.0), vec2(w, 34.0));
        if s_play && tip(lw::pill_at(ui, pal, Some(Icon::Play), "Phát", false, can, 34.0, nat, fr, nu, "l.play", "Thư viện: Phát"), "Phát toàn bộ danh sách đang xem từ đầu").clicked() { act = Some(false); }
        if s_play { rx = nat.left() - 8.0; }
        if s_q { // tab Nghệ sĩ có ô tìm riêng
            let nat = Rect::from_min_size(pos2(rx - sw, cy - 17.0), vec2(sw, 34.0));
            let (sr, ss) = fr.xf_wh(nu, "l.q", "f.lq", "Thư viện: Ô tìm", nat);
            let r = lw::search_at(ui, pal, &mut self.query, "Tìm bài, nghệ sĩ, album...", sr, ss);
            tip(r, "Gõ để lọc theo tên bài, nghệ sĩ hoặc album");
            rx = nat.left() - 8.0;
        }
        if s_rf {
            let w = lw::pill_w(ui, None, "Làm mới", 34.0);
            let nat = Rect::from_min_size(pos2(rx - w, cy - 17.0), vec2(w, 34.0));
            if tip(lw::pill_at(ui, pal, None, "Làm mới", false, !scanning, 34.0, nat, fr, nu, "l.rf", "Thư viện: Làm mới"), "Quét lại thư mục nhạc để cập nhật danh sách bài").clicked() { rescan = true; }
            rx = nat.left() - 8.0;
        }
        if s_dup {
            let w = lw::pill_w(ui, None, "Bài trùng", 34.0);
            let nat = Rect::from_min_size(pos2(rx - w, cy - 17.0), vec2(w, 34.0));
            if tip(lw::pill_at(ui, pal, None, "Bài trùng", self.dup_only, true, 34.0, nat, fr, nu, "l.dup", "Thư viện: Bài trùng"), "Chỉ hiện các bài trùng (cùng tên bài và nghệ sĩ), xếp cạnh nhau (bấm lại để hiện tất cả)").clicked() { self.dup_only = !self.dup_only; self.dirty = true; }
            rx = nat.left() - 8.0;
        }
        if s_bulk { // v0.8.16: Công cụ hàng loạt cho các bài đang xem
            let w = lw::pill_w(ui, None, "Hàng loạt", 34.0);
            let nat = Rect::from_min_size(pos2(rx - w, cy - 17.0), vec2(w, 34.0));
            if tip(lw::pill_at(ui, pal, None, "Hàng loạt", self.bulk.open, can, 34.0, nat, fr, nu, "l.bulk", "Thư viện: Công cụ hàng loạt"), "Công cụ hàng loạt cho các bài đang xem: Tải bìa, Điền thể loại, Xóa cụm chữ").clicked() {
                self.open_bulk(p, crate::library::bulk::Kind::Cover);
            }
        }
        ui.add_space(8.0);
        if !has_dir {
            crate::ui::common::theme::set_fs(base);
            ui.centered_and_justified(|ui| ui.label(RichText::new(if cfg!(target_os = "android") { "Chưa có nhạc. Chép nhạc vào thư mục Music của điện thoại, cấp quyền Âm nhạc cho app rồi kéo xuống làm mới." } else { "Chưa chọn thư mục nhạc. Mở Cài đặt (phím `) và nhập đường dẫn thư mục nhạc." }).color(pal.dim)));
            return rescan;
        }
        if p.tracks.is_empty() && scanning { // v0.8.63: đang quét lần đầu thì báo, không để trống im lặng
            crate::ui::common::theme::set_fs(base);
            ui.centered_and_justified(|ui| ui.label(RichText::new("Đang quét nhạc, đợi một chút...").color(pal.dim)));
            return rescan;
        }
        if p.tracks.is_empty() && !scanning { // v0.8.61: thư viện trống thì nói rõ lý do (trước đây im lặng)
            let why = crate::library::gdrive::status();
            crate::ui::common::theme::set_fs(base);
            ui.centered_and_justified(|ui| ui.label(RichText::new(if why.is_empty() { "Chưa thấy bài nhạc nào. Kéo xuống / bấm Làm mới để quét lại.".to_string() } else { why }).color(pal.dim)));
            return rescan;
        }
        let h = ui.available_height();
        let mut play: Option<usize> = None;
        let mut qact: Option<(usize, bool)> = None; // (bài, true = phát tiếp theo / false = thêm cuối)
        let mut fav: Option<usize> = None;
        let mut pact: Option<PlAct> = None;
        ui.horizontal_top(|ui| {
            ui.add_space(10.0);
            if self.mode != Mode::Artist && self.side_open {
                // Tùy chỉnh giao diện: cây thư mục kéo dời / đổi dài-hẹp được (n.libtree, f.libtree); chỗ dành cho cột theo độ rộng đã chỉnh.
                let nat = Rect::from_min_size(ui.cursor().min, vec2(190.0, h));
                let (tr, _) = fr.xf_wh(nu, "n.libtree", "f.libtree", "Thư viện: Cây thư mục", nat);
                let rw = (190.0 + nu.layout.get("f.libtree").map_or(0.0, |v| v[0])).clamp(110.0, 520.0);
                ui.allocate_space(vec2(rw, h));
                let mut cu = ui.new_child(egui::UiBuilder::new().max_rect(tr).layout(egui::Layout::top_down(egui::Align::Min)));
                cu.set_clip_rect(tr.intersect(ui.clip_rect()));
                zone("f.fsltree");
                self.tree(&mut cu, pal, p);
                // Gạch mỏng ngăn cột cây thư mục / danh sách phát với nội dung trang; Tùy chỉnh giao diện kéo dời / đổi dài được (n.libdiv).
                let dn = Rect::from_min_size(ui.cursor().min, vec2(10.0, h));
                let (dr, _) = fr.xf_wh(nu, "n.libdiv", "f.libdiv", "Thư viện: Gạch ngăn", dn);
                ui.allocate_space(vec2(10.0, h));
                ui.painter().line_segment([pos2(dr.center().x, dr.top() + 2.0), pos2(dr.center().x, dr.bottom() - 2.0)], egui::Stroke::new(1.0_f32, pal.dim.gamma_multiply(0.35)));
            }
            zone("f.fslist");
            self.sync(p);
            let w = ui.available_width();
            ui.allocate_ui_with_layout(vec2(w, h), egui::Layout::top_down(egui::Align::Min), |ui| {
                if album_view { self.sort_row(ui, pal, fr, nu); ui.add_space(6.0); } // hàng lọc chỉ có ở lưới Album (app cũ: .alb-tools)
                if self.mode == Mode::Artist {
                    if let Some(n) = self.agrid.ui(ui, pal, p) { self.open_artist = Some(n); }
                } else if self.mode == Mode::Lists && self.sel_list.is_none() {
                    self.lists_view(ui, pal, p);
                } else if self.mode == Mode::Album && self.sel_album.is_none() {
                    let (gw, gh) = (ui.available_width() - 28.0, ui.available_height());
                    ui.horizontal_top(|ui| {
                        ui.allocate_ui_with_layout(vec2(gw, gh), egui::Layout::top_down(egui::Align::Min), |ui| { aact = self.album_grid(ui, pal, p, thumbs); });
                        ui.allocate_ui_with_layout(vec2(24.0, gh), egui::Layout::top_down(egui::Align::Min), |ui| self.letter_bar(ui, pal, gh));
                    });
                } else {
                    if let Some(k) = self.sel_list {
                        let nm = p.lists.items.get(k).map(|l| l.name.clone()).unwrap_or_default();
                        ui.horizontal(|ui| {
                            if tip(ui.button("‹ Danh sách phát"), "Quay lại các danh sách phát").clicked() { self.sel_list = None; self.dirty = true; }
                            ui.label(RichText::new(nm).strong().size(16.0));
                        });
                        ui.add_space(6.0);
                    }
                    if self.mode == Mode::Album && self.hero.is_some() {
                        let (back, art, hp) = self.album_hero(ui, pal, thumbs, fr, nu);
                        if back { self.sel_album = None; self.dirty = true; }
                        if let Some(n) = art { self.open_artist = Some(n); }
                        if hp.is_some() { act = hp; }
                        ui.add_space(10.0);
                    }
                    if let Some((_, v)) = self.meta.clone() {
                        ui.horizontal(|ui| {
                            if tip(ui.button("‹ Bài hát"), "Bỏ bộ lọc, xem lại toàn bộ bài hát").clicked() { self.meta = None; self.dirty = true; }
                            ui.label(RichText::new(format!("Năm: {}", v)).strong().size(16.0));
                        });
                        ui.add_space(6.0);
                    }
                    let a = if ui.available_width() >= 760.0 {
                        // Danh sách bài bên trái, panel thông tin bài hát bên phải (thay 3 cột Định dạng / Thời gian / Tim).
                        let hh = ui.available_height();
                        let pw = (info::PANEL_W + nu.layout.get("f.libinfo").map_or(0.0, |v| v[0])).clamp(240.0, 520.0); // Tùy chỉnh giao diện: kéo dời / đổi dài-hẹp (n.libinfo, f.libinfo)
                        let lwid = (ui.available_width() - pw - 10.0).max(300.0);
                        let mut a = RowActs::default();
                        ui.horizontal_top(|ui| {
                            ui.allocate_ui_with_layout(vec2(lwid, hh), egui::Layout::top_down(egui::Align::Min), |ui| { a = self.song_list(ui, pal, p, thumbs); });
                            // Gạch mỏng dọc ngăn danh sách và panel; Tùy chỉnh giao diện kéo dời / đổi dài được (n.libdiv2).
                            let dn = Rect::from_min_size(ui.cursor().min, vec2(10.0, hh));
                            let (dr, _) = fr.xf_wh(nu, "n.libdiv2", "f.libdiv2", "Thư viện: Gạch ngăn panel thông tin", dn);
                            ui.allocate_space(vec2(10.0, hh));
                            ui.painter().line_segment([pos2(dr.center().x, dr.top() + 2.0), pos2(dr.center().x, dr.bottom() - 2.0)], egui::Stroke::new(1.0_f32, pal.dim.gamma_multiply(0.35)));
                            let nat = Rect::from_min_size(ui.cursor().min, vec2(pw, hh));
                            let (ir, _) = fr.xf_wh(nu, "n.libinfo", "f.libinfo", "Thư viện: Panel thông tin bài", nat);
                            ui.allocate_space(vec2(pw, hh));
                            let mut cu = ui.new_child(egui::UiBuilder::new().max_rect(ir).layout(egui::Layout::top_down(egui::Align::Min)));
                            cu.set_clip_rect(ir.intersect(ui.clip_rect()));
                            if self.multi.len() >= 2 { self.multi_panel(&mut cu, pal, p); } else { self.info.ui(&mut cu, pal, p, thumbs); }
                        });
                        if self.info.take_rescan() { rescan = true; }
                        a
                    } else { self.song_list(ui, pal, p, thumbs) };
                    if let Some(pp) = a.pick.clone() { self.info.sel = Some(pp); }
                    play = a.play; qact = a.q; fav = a.fav; pact = a.pl;
                    if let Some(n) = a.art { self.open_artist = Some(n); } // bấm tên ca sĩ trong danh sách bài
                    if let Some(al) = a.alb { self.query.clear(); self.folder = None; self.sub = None; self.meta = None; self.sel_list = None; self.mode = Mode::Album; self.sel_album = Some(al); self.dirty = true; } // bấm tên album: mở trang album
                }
            });
        });
        if let Some(i) = play { p.play_in(self.filtered.clone(), i); }
        if let Some(i) = fav { p.favs.toggle(&p.tracks[i].path); }
        if let Some(a) = pact {
            match a {
                PlAct::Add(i, k) => p.lists.add(k, &p.tracks[i].path),
                PlAct::New(i) => { let k = p.lists.new_list(); p.lists.add(k, &p.tracks[i].path); }
                PlAct::Remove(i) => { if let Some(k) = self.sel_list { p.lists.remove(k, &p.tracks[i].path); } }
                PlAct::Move(i, d) => { if let Some(k) = self.sel_list { p.lists.move_track(k, &p.tracks[i].path, d); } }
            }
        }
        if let Some((k, sh)) = aact { if let Some(a) = self.albums.get(k) { p.play_list(a.tracks.clone(), sh); } }
        if let Some((i, next)) = qact { if next { p.queue_next(i); } else { p.queue_add(i); } }
        if let Some(sh) = act { p.play_list(self.filtered.clone(), sh); }
        crate::ui::common::theme::set_fs(base);
        self.info.lyric_ui(ui.ctx(), pal); // v0.8.25: bảng Tìm lyric
                        if self.info.cover_ui(ui.ctx(), pal, thumbs) { rescan = true; } // v0.8.20: bảng Tìm ảnh bìa Online
        if std::mem::take(&mut self.hold_rescan) { rescan = true; }
        if self.bulk.ui(ui.ctx(), pal, thumbs) { rescan = true; } // ghi xong thì quét lại thư viện (file đổi ngày sửa nên chỉ đọc lại tag bài đã đổi)
        rescan
    }

    /// Thông số đầu trang album (lib_albhero.js): nghệ sĩ chính nhiều nhất, năm sớm nhất, LOSSLESS nếu đa số bài lossless, \"N BÀI (m:ss)\".
    fn make_hero(p: &Player, ids: &[usize], al: &str) -> Hero {
        let mut cnt: HashMap<&str, usize> = HashMap::new();
        let (mut ll, mut dur) = (0usize, 0.0_f32);
        for &i in ids { let t = &p.tracks[i]; *cnt.entry(t.artist.split(',').next().unwrap_or("").trim()).or_insert(0) += 1; if t.lossless { ll += 1; } dur += t.dur; }
        let artist = cnt.into_iter().max_by(|x, y| x.1.cmp(&y.1).then_with(|| y.0.cmp(x.0))).map(|x| x.0.to_string()).unwrap_or_default();
        let year = ids.iter().map(|&i| p.tracks[i].year).filter(|&y| y > 0).min().map(|y| y.to_string()).unwrap_or_default();
        let d = dur.round() as u32;
        let t = if d >= 3600 { format!("{}:{:02}:{:02}", d / 3600, d % 3600 / 60, d % 60) } else { format!("{}:{:02}", d / 60, d % 60) };
        let kind = kind_of(al, ids.len()).to_uppercase();
        let stat = if d > 0 { format!("{} · {} BÀI ({})", kind, ids.len(), t) } else { format!("{} · {} BÀI", kind, ids.len()) };
        Hero { title: album_name(al).to_string(), artist, year, lossless: ll * 2 >= ids.len(), stat, cover: ids.first().map(|&i| p.tracks[i].path.clone()) }
    }

    /// Chuyển chế độ xem (giữ đúng phần đặt lại trạng thái như trước).
    fn set_mode(&mut self, m: Mode) {
        match m {
            Mode::Album => { self.sel_list = None; }
            Mode::Artist | Mode::Song => { self.sel_album = None; self.meta = None; self.sel_list = None; }
            Mode::Lists | Mode::Liked => { self.sel_album = None; self.sel_list = None; }
        }
        self.mode = m;
        self.dirty = true;
    }

    /// Ô chọn cách sắp xếp lưới Album (hàng lọc). Danh sách Bài hát không còn ô này (v0.8.28): mặc định ca sĩ -> album -> tên bài, đổi bằng bấm tiêu đề cột.
    fn sort_combo(&mut self, ui: &mut Ui, w: f32) {
        let cur = self.sort_album;
        let mut pick = cur;
        let r = ComboBox::from_id_salt("sort_a").width(w).selected_text(ALBUM_SORTS[cur as usize]).show_ui(ui, |ui| {
            for (k, n) in ALBUM_SORTS.iter().enumerate() { ui.selectable_value(&mut pick, k as u8, *n); }
        });
        tip(r.response, "Chọn cách sắp xếp danh sách đang xem");
        if pick != cur { self.sort_album = pick; self.dirty = true; }
    }

    /// Hàng lọc (.alb-tools của app cũ), chỉ ở lưới Album: sắp xếp, thập niên, chất lượng, Năm trên bìa, Cỡ bìa. v0.4.11: xếp tay (tự xuống dòng khi hết chỗ), mỗi ô là khối dời / đổi cỡ được (l.asort, l.dec, l.qual, l.year, l.csz).
    fn sort_row(&mut self, ui: &mut Ui, pal: &Palette, fr: &mut Free, nu: &NowUi) {
        if cfg!(target_os = "android") { // v1.2.8: điện thoại chỉ còn nút Năm trên bìa (bỏ Sắp xếp, Thập niên, Chất lượng, Cỡ bìa)
            if self.decade != 0 || self.quality != 0 { self.decade = 0; self.quality = 0; self.dirty = true; }
            let w = lw::toggle_w(ui, "Năm trên bìa", self.show_year);
            let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::hover());
            let r = Rect::from_min_size(pos2(row.left(), row.top() + 2.0), vec2(w, 30.0));
            if tip(lw::toggle_at(ui, pal, "Năm trên bìa", self.show_year, r, fr, nu, "l.year", "Thư viện: Năm trên bìa"), "Bật / tắt số năm phát hành ở góc bìa album (theo tag năm)").clicked() { self.show_year = !self.show_year; }
            return;
        }
        let dtxt = self.decades.iter().find(|d| d.0 == self.decade).map_or("Mọi thập niên", |d| d.1.as_str()).to_string();
        let mut dn: Vec<&str> = vec!["Mọi thập niên"];
        dn.extend(self.decades.iter().map(|d| d.1.as_str()));
        let ws = [combo_w(ui, &ALBUM_SORTS), combo_w(ui, &dn), combo_w(ui, &QUALITIES), lw::toggle_w(ui, "Năm trên bìa", self.show_year), 170.0];
        let avail = ui.available_width();
        let (mut x, mut line) = (0.0_f32, 0usize);
        let mut pos = [(0.0_f32, 0usize); 5];
        for (k, w) in ws.iter().enumerate() { if x > 0.0 && x + *w > avail { x = 0.0; line += 1; } pos[k] = (x, line); x += *w + 8.0; }
        let lines = line + 1;
        let (row, _) = ui.allocate_exact_size(vec2(avail, 38.0 * lines as f32 - 4.0), Sense::hover());
        let at = |k: usize| Rect::from_min_size(pos2(row.left() + pos[k].0, row.top() + pos[k].1 as f32 * 38.0 + 2.0), vec2(ws[k], 30.0));
        let sub = |ui: &mut Ui, r: Rect| { let mut cu = ui.new_child(egui::UiBuilder::new().max_rect(r).layout(egui::Layout::left_to_right(egui::Align::Center))); lw::pill_style(&mut cu, pal, 30.0); cu };
        let (cr, _) = fr.xf_wh(nu, "l.asort", "f.lasort", "Thư viện: Sắp xếp album", at(0));
        let mut cu = sub(ui, cr);
        self.sort_combo(&mut cu, cr.width());
        let (cr, _) = fr.xf_wh(nu, "l.dec", "f.ldec", "Thư viện: Thập niên", at(1));
        let mut cu = sub(ui, cr);
        let mut dpick = self.decade;
        let r = ComboBox::from_id_salt("flt_dec").width(cr.width()).selected_text(dtxt).show_ui(&mut cu, |ui| {
            ui.selectable_value(&mut dpick, 0, "Mọi thập niên");
            for (d, n) in &self.decades { ui.selectable_value(&mut dpick, *d, n.as_str()); }
        });
        tip(r.response, "Chỉ hiện nhạc phát hành trong một thập niên (theo tag năm)");
        let (cr, _) = fr.xf_wh(nu, "l.qual", "f.lqual", "Thư viện: Chất lượng", at(2));
        let mut cu = sub(ui, cr);
        let mut qpick = self.quality;
        let r = ComboBox::from_id_salt("flt_q").width(cr.width()).selected_text(QUALITIES[self.quality as usize]).show_ui(&mut cu, |ui| {
            for (k, n) in QUALITIES.iter().enumerate() { ui.selectable_value(&mut qpick, k as u8, *n); }
        });
        tip(r.response, "Lọc theo chất lượng: lossless (FLAC, ALAC, WAV) hoặc lossy (MP3, AAC...)");
        if tip(lw::toggle_at(ui, pal, "Năm trên bìa", self.show_year, at(3), fr, nu, "l.year", "Thư viện: Năm trên bìa"), "Bật / tắt số năm phát hành ở góc bìa album (theo tag năm)").clicked() { self.show_year = !self.show_year; }
        let (cr, _) = fr.xf_wh(nu, "l.csz", "f.lcsz", "Thư viện: Cỡ bìa", at(4));
        let mut cu = sub(ui, cr);
        cu.label(RichText::new("Cỡ bìa").size(12.5).color(pal.dim));
        let mut sz = self.cover_px as i32;
        let sw = (cr.width() - 58.0).clamp(40.0, 400.0);
        let r = cu.scope(|ui| { // núm tròn nhỏ, thanh mảnh (không dùng cỡ ô 30 của hàng lọc)
            ui.spacing_mut().slider_width = sw; ui.spacing_mut().interact_size.y = 14.0; ui.spacing_mut().slider_rail_height = 4.0;
            ui.visuals_mut().handle_shape = egui::style::HandleShape::Circle;
            ui.add(egui::Slider::new(&mut sz, 110..=260).show_value(false))
        }).inner;
        tip(r.clone(), "Kéo để đổi cỡ bìa trong lưới Album (nhỏ đến lớn)");
        if r.changed() { self.cover_px = sz as u16; }
        if dpick != self.decade || qpick != self.quality { self.decade = dpick; self.quality = qpick; self.dirty = true; }
    }

}
