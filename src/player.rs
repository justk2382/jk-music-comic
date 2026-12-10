//! Thuộc: phát nhạc. Làm: trạng thái phát (danh sách bài, hàng đợi = danh sách đang phát, bài hiện tại, vị trí, âm lượng, trộn / lặp, lịch sử bài đã nghe) và gửi lệnh tới luồng âm thanh. Không làm: giải mã (audio/), quét (library/), vẽ (ui/).
use crate::audio::engine::{Cmd, Evt};
use crate::library::{favs::Favs, playlists::Playlists, scan::{fmt_time, Track}};
use std::{collections::HashMap, path::Path};
use crossbeam_channel::{Receiver, Sender};

#[derive(Clone, Copy, PartialEq)]
pub enum Repeat { Off, All, One }
impl Repeat {
    pub fn from_u8(v: u8) -> Self { match v { 1 => Repeat::All, 2 => Repeat::One, _ => Repeat::Off } }
    pub fn to_u8(self) -> u8 { match self { Repeat::Off => 0, Repeat::All => 1, Repeat::One => 2 } }
    pub fn cycle(self) -> Self { match self { Repeat::Off => Repeat::All, Repeat::All => Repeat::One, Repeat::One => Repeat::Off } }
}

const HIST_MAX: usize = 200;

pub struct Player {
    pub tracks: Vec<Track>,
    pub ver: u32, // tăng mỗi khi danh sách đổi, để trang Thư viện lọc lại
    pub cur: Option<usize>,
    pub playing: bool,
    pub ended: bool,
    pub pos: f32,
    pub pos_text: String,
    pub volume: f32,
    mute_prev: f32, // mức âm lượng trước khi tắt tiếng
    pub shuffle: bool,
    pub repeat: Repeat,
    pub error: Option<String>,
    pub out_note: String, // v0.8.15: dòng báo đầu ra (Exclusive đang chạy / đã lùi về Shared)
    pub locked: bool, // chế độ Bit-Perfect: bỏ qua EQ, Crossfeed, ReplayGain, Crossfade và âm lượng phần mềm
    pub gapless: bool, // nối sẵn bài kế để chuyển bài liền mạch
    pub crossfade: f32, // giây chồng hai bài (0 = tắt; bật thì thay Gapless)
    preloaded: Option<usize>, // bài kế đã gửi nối sẵn cho engine
    preload_sent: bool,
    warm_cur: Option<usize>, // bài đang phát đã gọi tải sẵn bài kế chưa (nhạc Drive)
    resume: f32, // giây nhớ từ lần trước: bấm Phát lần đầu thì nhảy tới đó
    pub favs: Favs, // bài đã Thích (lưu favorites.json)
    pub lists: Playlists, // danh sách phát (lưu playlists.json)
    /// Hàng đợi = chỉ số các bài trong `tracks` của danh sách đang phát (rỗng = cả thư viện).
    queue: Vec<usize>,
    qpos: usize, // vị trí bài hiện tại trong hàng đợi
    pending: Vec<usize>, // các bài sắp phát đã chọn trước khi Trộn bật (để hiện ở "Tiếp theo" và Bài kế phát đúng bài đã hiện)
    hist: Vec<usize>,
    rng: u64,
    tx: Sender<Cmd>,
    rx: Receiver<Evt>,
}

impl Player {
    pub fn new(tx: Sender<Cmd>, rx: Receiver<Evt>, volume: f32, shuffle: bool, repeat: Repeat) -> Self {
        let _ = tx.send(Cmd::Volume(volume));
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(88172645463325252);
        Self {
            tracks: vec![], ver: 0, cur: None, playing: false, ended: false, pos: 0.0, pos_text: "0:00".into(),
            volume, mute_prev: volume, shuffle, repeat, error: None, out_note: String::new(), locked: false, gapless: false, crossfade: 0.0, preloaded: None, warm_cur: None, preload_sent: false, resume: 0.0, favs: Favs::load(), lists: Playlists::load(), queue: vec![], qpos: 0, pending: vec![], hist: vec![], rng: seed | 1, tx, rx,
        }
    }
    fn rand(&mut self) -> usize {
        let mut x = self.rng;
        x ^= x << 13; x ^= x >> 7; x ^= x << 17;
        self.rng = x;
        (x >> 11) as usize
    }
    pub fn clear_tracks(&mut self) {
        let _ = self.tx.send(Cmd::Stop);
        self.tracks.clear(); self.cur = None; self.playing = false; self.pos = 0.0; self.pos_text = "0:00".into(); self.hist.clear(); self.queue.clear(); self.pending.clear(); self.qpos = 0; self.ver += 1;
    }
    pub fn add_tracks(&mut self, v: Vec<Track>) { self.tracks.extend(v); self.ver += 1; }
    /// Sắp xếp theo nghệ sĩ / album / tên khi quét xong; giữ đúng bài đang phát.
    pub fn finish_scan(&mut self) {
        let cp = self.cur.map(|i| self.tracks[i].path.clone());
        self.tracks.sort_by_cached_key(|t| (t.artist.to_lowercase(), t.album.to_lowercase(), t.title.to_lowercase()));
        if let Some(p) = cp { self.cur = self.tracks.iter().position(|t| t.path == p); }
        self.hist.clear(); self.queue.clear(); self.pending.clear(); // chỉ số cũ không còn đúng sau khi sắp xếp
        self.qpos = self.cur.unwrap_or(0);
        self.ver += 1;
    }
    /// Quét lại kiểu tăng dần (v0.4.15): thay danh sách mới nhưng KHÔNG dừng nhạc; giữ đúng bài đang phát theo đường dẫn.
    pub fn replace_tracks(&mut self, v: Vec<Track>) {
        let cp = self.cur.and_then(|i| self.tracks.get(i)).map(|t| t.path.clone());
        self.tracks = v;
        self.tracks.sort_by_cached_key(|t| (t.artist.to_lowercase(), t.album.to_lowercase(), t.title.to_lowercase()));
        self.cur = cp.and_then(|p| self.tracks.iter().position(|t| t.path == p));
        self.hist.clear(); self.queue.clear(); self.pending.clear(); self.preloaded = None; self.preload_sent = false;
        self.qpos = self.cur.unwrap_or(0);
        self.ver += 1;
    }
    /// Nạp danh sách đã lưu (đã sắp xếp sẵn).
    pub fn set_tracks(&mut self, v: Vec<Track>) { self.tracks = v; self.cur = None; self.hist.clear(); self.queue.clear(); self.pending.clear(); self.qpos = 0; self.ver += 1; }

    /// v1.2.6: đang phát theo một danh sách phát (hàng đợi riêng, ít hơn toàn bộ thư viện).
    pub fn queue_is_list(&self) -> bool { !self.queue.is_empty() && self.queue.len() < self.tracks.len() }
    fn qn(&self) -> usize { if self.queue.is_empty() { self.tracks.len() } else { self.queue.len() } }
    fn qat(&self, k: usize) -> usize { if self.queue.is_empty() { k } else { self.queue[k] } }
    /// Phát bài `i` và lấy `list` (chỉ số bài của danh sách đang xem) làm hàng đợi.
    pub fn play_in(&mut self, list: Vec<usize>, i: usize) { self.queue = list; self.pending.clear(); self.play(i); }
    /// Phát cả danh sách từ đầu; `shuffle` = true thì bật Trộn và bắt đầu từ bài ngẫu nhiên.
    pub fn play_list(&mut self, list: Vec<usize>, shuffle: bool) {
        if list.is_empty() { return; }
        let n = list.len();
        self.queue = list; self.pending.clear();
        if shuffle { self.shuffle = true; }
        let k = if self.shuffle { self.rand() % n } else { 0 };
        let i = self.queue[k];
        self.play(i);
    }

    /// Phát bài i và nhớ bài đang phát vào lịch sử (để "Bài trước" quay lại đúng bài đã nghe).
    pub fn play(&mut self, i: usize) {
        if i >= self.tracks.len() { return; }
        if let Some(c) = self.cur { if c != i { self.hist.push(c); if self.hist.len() > HIST_MAX { self.hist.remove(0); } } }
        self.play_raw(i);
    }
    fn play_raw(&mut self, i: usize) {
        if i >= self.tracks.len() { return; }
        let _ = self.tx.send(Cmd::Play(self.tracks[i].path.clone()));
        self.enter(i);
    }
    /// Ghi nhận bài `i` đang là bài hiện tại (vị trí hàng đợi, trạng thái); không gửi lệnh phát.
    fn enter(&mut self, i: usize) {
        // Vị trí trong hàng đợi; bài ngoài hàng đợi (vd. đổi danh sách) thì quay về phát cả thư viện.
        self.qpos = if self.queue.is_empty() { i } else { match self.queue.iter().position(|&x| x == i) { Some(k) => k, None => { self.queue.clear(); i } } };
        self.pending.retain(|&x| x != i);
        self.preloaded = None; self.preload_sent = false;
        self.cur = Some(i); self.playing = true; self.ended = false; self.error = None; self.pos = 0.0; self.pos_text = "0:00".into();
    }
    /// Chọn sẵn bài `i` làm bài hiện tại nhưng chưa phát (mở app lên; bấm Phát thì nghe từ đầu).
    pub fn select(&mut self, i: usize) { self.select_at(i, 0.0); }
    /// Như `select` nhưng nhớ vị trí `t` giây: bấm Phát thì nghe tiếp từ đó (thanh tua hiện sẵn vị trí này).
    pub fn select_at(&mut self, i: usize, t: f32) {
        if i >= self.tracks.len() { return; }
        let d = self.tracks[i].dur;
        let t = if t > 1.0 && (d <= 0.0 || t < d - 3.0) { t } else { 0.0 };
        self.qpos = i; self.cur = Some(i); self.playing = false; self.ended = true; self.resume = t; self.pos = t; self.pos_text = fmt_time(t);
    }
    pub fn toggle(&mut self) {
        match self.cur {
            None => { let n = self.qn(); if n > 0 { let k = if self.shuffle { self.rand() % n } else { 0 }; let i = self.qat(k); self.play(i); } }
            Some(i) if self.ended => {
                let r = std::mem::take(&mut self.resume);
                self.play_raw(i);
                if r > 0.0 { self.seek(r); } // nghe tiếp từ vị trí đã nhớ
            }
            Some(_) if self.playing => { let _ = self.tx.send(Cmd::Pause); self.playing = false; }
            Some(_) => { let _ = self.tx.send(Cmd::Resume); self.playing = true; }
        }
    }
    /// Chỉ số bài kế. `auto` = hết bài tự chuyển (lặp một bài chỉ áp dụng ở đây).
    fn next_index(&mut self, auto: bool) -> Option<usize> {
        let i = self.cur?;
        let n = self.qn();
        if auto && self.repeat == Repeat::One { return Some(i); }
        if self.shuffle && n > 1 {
            self.fill_pending(1);
            return self.pending.first().copied();
        }
        if self.qpos + 1 < n { Some(self.qat(self.qpos + 1)) } else if self.repeat == Repeat::All && n > 0 { Some(self.qat(0)) } else { None }
    }
    /// Bổ sung `pending` (bài sắp phát khi Trộn) cho đủ `n` bài, không trùng bài đang phát / bài đã chọn.
    fn fill_pending(&mut self, n: usize) {
        let total = self.qn();
        let mut guard = 0;
        while self.pending.len() < n && total > 1 && guard < 200 {
            guard += 1;
            let k = self.rand() % total;
            let t = self.qat(k);
            if Some(t) != self.cur && !self.pending.contains(&t) { self.pending.push(t); }
        }
    }
    /// Tối đa `n` bài sắp phát (đúng thứ tự Bài kế sẽ phát). Dùng cho "Tiếp theo".
    pub fn upcoming(&mut self, n: usize) -> Vec<usize> {
        if self.cur.is_none() { return vec![]; }
        if self.shuffle {
            self.fill_pending(n);
            return self.pending.iter().take(n).copied().collect();
        }
        let total = self.qn();
        (1..=n).filter_map(|d| {
            let k = self.qpos + d;
            if k < total { Some(self.qat(k)) } else if self.repeat == Repeat::All && total > 1 && k - total < self.qpos { Some(self.qat(k - total)) } else { None }
        }).collect()
    }
    /// Đưa hàng đợi về dạng liệt kê đủ (để chèn / thêm bài).
    fn materialize(&mut self) { if self.queue.is_empty() { self.queue = (0..self.tracks.len()).collect(); } }
    /// Phát bài `i` ngay sau bài đang phát.
    pub fn queue_next(&mut self, i: usize) {
        if i >= self.tracks.len() || self.cur == Some(i) { return; }
        if self.shuffle { self.pending.retain(|&x| x != i); self.pending.insert(0, i); return; }
        self.materialize();
        if let Some(k) = self.queue.iter().position(|&x| x == i) { self.queue.remove(k); if k < self.qpos { self.qpos -= 1; } }
        let at = if self.cur.is_some() { (self.qpos + 1).min(self.queue.len()) } else { 0 };
        self.queue.insert(at, i);
    }
    /// Thêm bài `i` vào cuối hàng chờ.
    pub fn queue_add(&mut self, i: usize) {
        if i >= self.tracks.len() || self.cur == Some(i) { return; }
        if self.shuffle { if !self.pending.contains(&i) { self.pending.push(i); } return; }
        self.materialize();
        if let Some(k) = self.queue.iter().position(|&x| x == i) { self.queue.remove(k); if k < self.qpos { self.qpos -= 1; } }
        self.queue.push(i);
    }
    pub fn next(&mut self) { if let Some(j) = self.next_index(false) { self.play(j); } }
    pub fn prev(&mut self) {
        let Some(i) = self.cur else { return };
        if self.pos > 3.0 { self.play_raw(i); return; }
        match self.hist.pop() {
            Some(j) => self.play_raw(j),
            None => if !self.shuffle && self.qpos > 0 { let j = self.qat(self.qpos - 1); self.play_raw(j) } else { self.play_raw(i) },
        }
    }
    /// Chỉ số (trong `tracks`) các bài của danh sách phát `k`, đúng thứ tự trong danh sách; bài không còn trong thư viện bị bỏ qua.
    pub fn list_indices(&self, k: usize) -> Vec<usize> {
        let Some(l) = self.lists.items.get(k) else { return vec![] };
        let idx: HashMap<&Path, usize> = self.tracks.iter().enumerate().map(|(i, t)| (t.path.as_path(), i)).collect();
        l.tracks.iter().filter_map(|x| idx.get(x.as_path()).copied()).collect()
    }
    pub fn seek(&mut self, t: f32) {
        let d = self.dur();
        if d <= 1.0 { return; } // v1.1.14: chưa biết thời lượng thì không tua
        let t = t.clamp(0.0, d - 0.5); // không tua quá cuối bài
        if self.ended { self.resume = t; self.pos = t; self.pos_text = fmt_time(t); return; } // chưa phát: chỉ nhớ, bấm Phát sẽ nghe từ đó
        let _ = self.tx.send(Cmd::Seek(t)); self.pos = t; self.pos_text = fmt_time(t);
    }
    /// Tua tương đối (giây, âm = lùi).
    pub fn seek_by(&mut self, dt: f32) { if self.cur.is_some() { let t = self.pos + dt; self.seek(t); } }
    /// Vị trí giây để lưu cấu hình (0 nếu không có bài).
    pub fn resume_pos(&self) -> f32 { if self.cur.is_some() { self.pos } else { 0.0 } }
    pub fn set_eq(&self, on: bool, g: [i32; 10], pre: i32) { let _ = self.tx.send(Cmd::Eq(on && !self.locked, g, pre)); }
    pub fn set_crossfeed(&self, on: bool) { let _ = self.tx.send(Cmd::Feed(on && !self.locked)); }
    pub fn set_replaygain(&self, mut c: crate::audio::dsp::RgCfg) { if self.locked { c.on = false; } let _ = self.tx.send(Cmd::ReplayGain(c)); }
    pub fn set_out_exclusive(&self, x: bool) { let _ = self.tx.send(Cmd::Mode(x)); }
    pub fn set_device(&mut self, name: &str) { let _ = self.tx.send(Cmd::Device(name.to_string())); }
    /// Tắt / bật tiếng: tắt thì nhớ mức cũ, bật lại về đúng mức đó (không nhớ được thì 50%).
    pub fn toggle_mute(&mut self) {
        if self.volume > 0.001 { self.mute_prev = self.volume; self.set_volume(0.0); } else { let v = if self.mute_prev > 0.02 { self.mute_prev } else { 0.5 }; self.set_volume(v); }
    }
    pub fn set_volume(&mut self, v: f32) { self.volume = v; let _ = self.tx.send(Cmd::Volume(if self.locked { 1.0 } else { v })); }
    /// v1.1.14: tỉ lệ đã phát cho thanh tua; chưa biết thời lượng thì 0 (không kẹt ở 100%).
    pub fn frac(&self) -> f32 { let d = self.dur(); if d > 1.0 { (self.pos / d).clamp(0.0, 1.0) } else { 0.0 } }
    pub fn dur(&self) -> f32 { self.cur.and_then(|i| self.tracks.get(i)).map(|t| t.dur).unwrap_or(0.0) }
    /// Đường dẫn bài kế đã gửi cho engine nối sẵn / chồng (Gapless / Crossfade); giao diện dùng để nạp sẵn ảnh bìa.
    pub fn preloaded_path(&self) -> Option<&Path> { self.preloaded.and_then(|j| self.tracks.get(j)).map(|t| t.path.as_path()) }
    pub fn cur_track(&self) -> Option<&Track> { self.cur.and_then(|i| self.tracks.get(i)) }
    /// Gapless / Crossfade: gần hết bài thì báo engine nối sẵn (10 giây) hoặc chồng (đúng số giây Crossfade) bài kế; chỉ một lần mỗi bài.
    fn maybe_preload(&mut self) {
        if self.playing && self.pos > 8.0 && self.warm_cur != self.cur { // v1.1.20: bài đang phát được vài giây thì tải sẵn đầu bài kế (Drive)
            self.warm_cur = self.cur;
            if let Some(j) = self.next_index(true) { if let Some(t) = self.tracks.get(j) { crate::library::gdrive::warm(&t.path); } }
        }
        let cf = if self.locked { 0.0 } else { self.crossfade };
        if self.preload_sent || !self.playing || (!self.gapless && cf <= 0.0) { return; }
        let d = self.dur();
        let left = d - self.pos;
        if d <= 0.0 || left > if cf > 0.0 { cf } else { 10.0 } { return; }
        if cf > 0.0 && d < cf * 2.0 { return; } // bài quá ngắn: không chồng
        self.preload_sent = true;
        if let Some(j) = self.next_index(true) {
            if let Some(t) = self.tracks.get(j) {
                let cmd = if cf > 0.0 { Cmd::Cross(t.path.clone(), left.clamp(0.5, cf)) } else { Cmd::Preload(t.path.clone()) };
                let _ = self.tx.send(cmd); self.preloaded = Some(j);
            }
        }
    }
    /// Nhận sự kiện từ luồng âm thanh (gọi mỗi khung hình, không chặn).
    pub fn poll(&mut self) {
        while let Ok(e) = self.rx.try_recv() {
            match e {
                Evt::Pos(p) => { self.pos = p; self.pos_text = fmt_time(p); self.maybe_preload(); }
                Evt::Advanced => if let Some(j) = self.preloaded.take() {
                    if let Some(c) = self.cur { if c != j { self.hist.push(c); if self.hist.len() > HIST_MAX { self.hist.remove(0); } } }
                    self.enter(j);
                },
                Evt::Ended => match self.next_index(true) {
                    Some(j) => self.play(j),
                    None => { self.playing = false; self.ended = true; self.pos = 0.0; self.pos_text = "0:00".into(); }
                },
                Evt::Note(s) => { self.out_note = s; }
                Evt::Error(s) => { self.error = Some(s); self.playing = false; }
            }
        }
    }
}
