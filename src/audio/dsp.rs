//! Thuộc: phát nhạc. Làm: Equalizer 10 băng + preamp (bộ lọc biquad, bọc ngoài nguồn âm), Crossfeed (trộn nhẹ hai kênh cho tai nghe, theo công thức app cũ sp_dsp.py), đọc ReplayGain từ tag. Không làm: thiết bị / hàng đợi (engine.rs), giao diện Cài đặt (app.rs).
use rodio::{source::SeekError, Source};
use std::{
    fs::File,
    path::Path,
    sync::{atomic::{AtomicBool, AtomicI32, AtomicU32, Ordering}, Arc},
    time::Duration,
};
use symphonia::core::{formats::FormatOptions, io::MediaSourceStream, meta::{MetadataOptions, StandardTagKey, Tag}, probe::Hint};

/// Tần số 10 băng (Hz).
pub const BANDS: [f32; 10] = [31.0, 62.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0];
const MAX_CH: usize = 8;
const CHECK_EVERY: u32 = 2048; // số mẫu giữa hai lần kiểm tra thay đổi cài đặt

/// Cài đặt EQ dùng chung giữa luồng giao diện / engine và nguồn âm (độ lợi tính bằng dB).
pub struct EqShared { on: AtomicBool, cf: AtomicBool, gains: [AtomicI32; 10], pre: AtomicI32, ver: AtomicU32 }
impl EqShared {
    pub fn new() -> Self { Self { on: AtomicBool::new(false), cf: AtomicBool::new(false), gains: std::array::from_fn(|_| AtomicI32::new(0)), pre: AtomicI32::new(0), ver: AtomicU32::new(1) } }
    pub fn set_cf(&self, on: bool) { self.cf.store(on, Ordering::Relaxed); self.ver.fetch_add(1, Ordering::Release); }
    pub fn set(&self, on: bool, g: [i32; 10], pre: i32) {
        self.on.store(on, Ordering::Relaxed);
        for (a, v) in self.gains.iter().zip(g) { a.store(v.clamp(-12, 12), Ordering::Relaxed); }
        self.pre.store(pre.clamp(-12, 12), Ordering::Relaxed);
        self.ver.fetch_add(1, Ordering::Release);
    }
}

/// Hệ số biquad dạng peaking (RBJ), đã chuẩn hóa: [b0, b1, b2, a1, a2].
fn peaking(f: f32, db: f32, sr: f32) -> [f32; 5] {
    let a = 10f32.powf(db / 40.0);
    let w = 2.0 * std::f32::consts::PI * f.min(sr * 0.45) / sr;
    let (s, c) = (w.sin(), w.cos());
    let al = s / (2.0 * 1.2);
    let a0 = 1.0 + al / a;
    [(1.0 + al * a) / a0, (-2.0 * c) / a0, (1.0 - al * a) / a0, (-2.0 * c) / a0, (1.0 - al / a) / a0]
}

pub struct EqSource<S: Source<Item = i16>> {
    inner: S,
    sh: Arc<EqShared>,
    coef: [[f32; 5]; 10],
    used: [bool; 10],
    st: [[[f32; 2]; 10]; MAX_CH],
    pre: f32,
    active: bool,
    cf: bool,           // Crossfeed đang bật (chỉ có tác dụng với nhạc stereo)
    lp: [f32; 2],       // trạng thái lọc thông thấp 700 Hz của hai kênh
    lpa: f32,           // hệ số lọc thông thấp
    pend: Option<i16>,  // mẫu kênh phải đã tính sẵn, trả ở lần gọi kế tiếp
    ver: u32,
    ch: usize,
    nch: usize,
    count: u32,
}

impl<S: Source<Item = i16>> EqSource<S> {
    pub fn new(inner: S, sh: Arc<EqShared>) -> Self {
        let mut e = Self { inner, sh, coef: [[0.0; 5]; 10], used: [false; 10], st: [[[0.0; 2]; 10]; MAX_CH], pre: 1.0, active: false, cf: false, lp: [0.0; 2], lpa: 0.0, pend: None, ver: 0, ch: 0, nch: 1, count: 0 };
        e.reload();
        e
    }
    fn reload(&mut self) {
        self.ver = self.sh.ver.load(Ordering::Acquire);
        self.nch = (self.inner.channels() as usize).clamp(1, MAX_CH);
        let sr = self.inner.sample_rate().max(8000) as f32;
        let eq_on = self.sh.on.load(Ordering::Relaxed);
        let pre_db = if eq_on { self.sh.pre.load(Ordering::Relaxed) } else { 0 };
        let mut any = pre_db != 0;
        for k in 0..10 {
            let g = if eq_on { self.sh.gains[k].load(Ordering::Relaxed) } else { 0 };
            self.used[k] = g != 0;
            if g != 0 { self.coef[k] = peaking(BANDS[k], g as f32, sr); any = true; }
        }
        self.pre = 10f32.powf(pre_db as f32 / 20.0);
        self.cf = self.sh.cf.load(Ordering::Relaxed) && self.nch == 2;
        let fc = (sr * 0.20).min(700.0);
        self.lpa = 1.0 - (-2.0 * std::f32::consts::PI * fc / sr).exp();
        self.active = any || self.cf;
    }
    /// Một mẫu qua preamp + EQ của kênh `c`, trả về số thực (-1..1).
    fn eq_ch(&mut self, c: usize, s: i16) -> f32 {
        let mut x = s as f32 / 32768.0 * self.pre;
        for k in 0..10 {
            if !self.used[k] { continue; }
            let [b0, b1, b2, a1, a2] = self.coef[k];
            let z = &mut self.st[c][k];
            let y = b0 * x + z[0];
            z[0] = b1 * x - a1 * y + z[1];
            z[1] = b2 * x - a2 * y;
            x = y;
        }
        x
    }
}

fn to_i16(x: f32) -> i16 { (x * 32768.0).clamp(-32768.0, 32767.0) as i16 }

impl<S: Source<Item = i16>> Iterator for EqSource<S> {
    type Item = i16;
    fn next(&mut self) -> Option<i16> {
        if let Some(v) = self.pend.take() { return Some(v); }
        let s = self.inner.next()?;
        self.count += 1;
        if self.count >= CHECK_EVERY {
            self.count = 0;
            if self.sh.ver.load(Ordering::Acquire) != self.ver { self.reload(); }
        }
        if !self.active { return Some(s); }
        // Crossfeed (stereo): trộn 12% kênh bên kia đã lọc thông thấp 700 Hz, chừa 1,5 dB headroom (như app cũ).
        if self.cf && self.ch == 0 {
            if let Some(s2) = self.inner.next() {
                let (l, r) = (self.eq_ch(0, s), self.eq_ch(1, s2));
                self.lp[0] += self.lpa * (l - self.lp[0]);
                self.lp[1] += self.lpa * (r - self.lp[1]);
                let hr = 10f32.powf(-1.5 / 20.0);
                self.pend = Some(to_i16((r + 0.12 * self.lp[0]) * hr));
                return Some(to_i16((l + 0.12 * self.lp[1]) * hr));
            }
        }
        let c = self.ch;
        self.ch = if c + 1 >= self.nch { 0 } else { c + 1 };
        let x = self.eq_ch(c, s);
        Some(to_i16(x))
    }
}

impl<S: Source<Item = i16>> Source for EqSource<S> {
    fn current_frame_len(&self) -> Option<usize> { self.inner.current_frame_len() }
    fn channels(&self) -> u16 { self.inner.channels() }
    fn sample_rate(&self) -> u32 { self.inner.sample_rate() }
    fn total_duration(&self) -> Option<Duration> { self.inner.total_duration() }
    fn try_seek(&mut self, pos: Duration) -> Result<(), SeekError> {
        self.st = [[[0.0; 2]; 10]; MAX_CH];
        self.ch = 0;
        self.lp = [0.0; 2];
        self.pend = None;
        self.inner.try_seek(pos)
    }
}

/// Cài đặt ReplayGain (theo app cũ rg_core.py): chế độ 0 Track / 1 Album / 2 Auto, mức mục tiêu LUFS, pre-amp dB, chống vỡ tiếng.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct RgCfg { pub on: bool, pub mode: u8, pub target: i32, pub pre: f32, pub clip: bool }

/// 4 thẻ ReplayGain của bài (gain dB, peak tuyến tính).
#[derive(Default)]
struct RgTags { tg: Option<f32>, tp: Option<f32>, ag: Option<f32>, ap: Option<f32> }

fn read_rg(p: &Path) -> RgTags {
    let mut o = RgTags::default();
    let Ok(f) = File::open(p) else { return o };
    let mss = MediaSourceStream::new(Box::new(f), Default::default());
    let mut hint = Hint::new();
    if let Some(e) = p.extension().and_then(|e| e.to_str()) { hint.with_extension(e); }
    let Ok(mut probed) = symphonia::default::get_probe().format(&hint, mss, &FormatOptions::default(), &MetadataOptions::default()) else { return o };
    let mut take = |tags: &[Tag]| for t in tags {
        let k = t.key.to_lowercase();
        let v = parse_db(&t.value.to_string());
        if t.std_key == Some(StandardTagKey::ReplayGainTrackGain) || k.contains("replaygain_track_gain") { o.tg = o.tg.or(v); }
        else if t.std_key == Some(StandardTagKey::ReplayGainTrackPeak) || k.contains("replaygain_track_peak") { o.tp = o.tp.or(v); }
        else if t.std_key == Some(StandardTagKey::ReplayGainAlbumGain) || k.contains("replaygain_album_gain") { o.ag = o.ag.or(v); }
        else if t.std_key == Some(StandardTagKey::ReplayGainAlbumPeak) || k.contains("replaygain_album_peak") { o.ap = o.ap.or(v); }
    };
    if let Some(m) = probed.metadata.get() { if let Some(r) = m.current() { take(r.tags()); } }
    let mut fmt = probed.format;
    if let Some(r) = fmt.metadata().current() { take(r.tags()); }
    o
}

/// Dòng chữ ReplayGain của bài (cho tab Thông tin).
pub fn rg_text(p: &Path) -> String {
    match read_rg(p).tg { Some(g) => format!("{g:.2} dB"), None => "Chưa có tag ReplayGain".into() }
}

fn parse_db(s: &str) -> Option<f32> {
    s.trim().trim_end_matches(|c: char| c.is_alphabetic() || c.is_whitespace()).trim().parse::<f32>().ok()
}

/// Hệ số nhân âm lượng cho bài theo cài đặt ReplayGain; 1.0 nếu tắt hoặc bài chưa có thẻ. Gọi ở luồng âm thanh khi bắt đầu bài.
/// Công thức như app cũ effective(): dB = gain thẻ + pre-amp + (mục tiêu + 18); chống vỡ tiếng thì dB <= -20*log10(peak). Auto: có Album thì Album, không thì Track (chưa phân biệt Trộn bài).
pub fn replaygain_lin(p: &Path, c: &RgCfg) -> f32 {
    if !c.on { return 1.0; }
    let d = read_rg(p);
    let album = c.mode == 1 || c.mode == 2;
    let (g, pk) = if album && d.ag.is_some() { (d.ag, d.ap) } else { (d.tg, d.tp) };
    let Some(g) = g else { return 1.0 };
    let mut db = g + c.pre + (c.target + 18) as f32;
    if c.clip { if let Some(pk) = pk { if pk > 0.0 { db = db.min(-20.0 * pk.log10()); } } }
    10f32.powf(db.clamp(-24.0, 12.0) / 20.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rodio::buffer::SamplesBuffer;
    #[test]
    fn flat_is_identity() {
        let sh = Arc::new(EqShared::new());
        sh.set(true, [0; 10], 0);
        let v: Vec<i16> = (0..5000).map(|i| ((i * 37) % 2000) as i16 - 1000).collect();
        let out: Vec<i16> = EqSource::new(SamplesBuffer::new(1, 44100, v.clone()), sh).collect();
        assert_eq!(out, v);
    }
    #[test]
    fn crossfeed_keeps_length() {
        let sh = Arc::new(EqShared::new());
        sh.set_cf(true);
        let v: Vec<i16> = (0..4000).map(|i| ((i * 91) % 3000) as i16 - 1500).collect();
        let out: Vec<i16> = EqSource::new(SamplesBuffer::new(2, 44100, v.clone()), sh).collect();
        assert_eq!(out.len(), v.len());
    }
    #[test]
    fn parse_gain() {
        assert_eq!(parse_db("-6.50 dB"), Some(-6.5));
        assert_eq!(parse_db("+3.1 dB"), Some(3.1));
    }
}
