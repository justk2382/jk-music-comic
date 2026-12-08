//! Thuộc: Soi phổ lossless (tab Xem phổ). Làm: giải mã cả bài bằng symphonia (luồng nền), tính phổ đồ, đường cong phổ, cutoff, suy hao HF, entropy, DR, clipping, phân bổ bit, ReplayGain tag và kết luận (port rút gọn từ modules/lossless/lc_core.py + lc_spec.py của app cũ; CHƯA port: nhận diện upsample thô, "không nhất quán" giữa các đoạn). Không làm: vẽ (ui/now/spec_view.rs), phát nhạc.
use std::{f64::consts::PI, fs::File, path::Path};
use symphonia::core::{
    audio::SampleBuffer,
    codecs::{DecoderOptions, CODEC_TYPE_ALAC, CODEC_TYPE_FLAC, CODEC_TYPE_NULL},
    errors::Error as SErr,
    formats::FormatOptions,
    io::MediaSourceStream,
    meta::{MetadataOptions, StandardTagKey, Tag},
    probe::Hint,
};

/// Hệ số nghỉ của soi nền: nghỉ = hệ số x thời gian đã làm (2 = ~33% một lõi khi máy rảnh; app đặt 10 = ~9% khi đang phát nhạc). Nghỉ GỘP (>= 25 ms một lần) vì Windows làm tròn mỗi lần ngủ lên ~15 ms.
static BG_FACTOR: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(2);
pub fn set_bg_factor(k: u32) { BG_FACTOR.store(k.clamp(1, 60), std::sync::atomic::Ordering::Relaxed); }
/// Số lần soi "người dùng đang chờ" (không phải nền) đang chạy: soi nền tạm dừng để hai luồng không giành CPU (v0.5.0).
static FG: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
struct FgGuard;
impl FgGuard { fn new() -> Self { FG.fetch_add(1, std::sync::atomic::Ordering::Relaxed); Self } }
impl Drop for FgGuard { fn drop(&mut self) { FG.fetch_sub(1, std::sync::atomic::Ordering::Relaxed); } }
struct Pace { t0: std::time::Instant, owed: std::time::Duration }
impl Pace {
    fn new() -> Self { Self { t0: std::time::Instant::now(), owed: std::time::Duration::ZERO } }
    /// `bg` = soi nền (hệ số BG_FACTOR); không phải nền (người dùng bấm xem) vẫn nghỉ hệ số 1 (~50% một lõi, v0.4.20) để CPU không vọt lên chạy hết một lõi.
    fn rest(&mut self, bg: bool) {
        let mut waited = false;
        while bg && FG.load(std::sync::atomic::Ordering::Relaxed) > 0 { std::thread::sleep(std::time::Duration::from_millis(100)); waited = true; }
        if waited { self.t0 = std::time::Instant::now(); }
        let k = if bg { BG_FACTOR.load(std::sync::atomic::Ordering::Relaxed) } else { 1 };
        self.owed += self.t0.elapsed() * k;
        if self.owed >= std::time::Duration::from_millis(25) { std::thread::sleep(self.owed); self.owed = std::time::Duration::ZERO; }
        self.t0 = std::time::Instant::now();
    }
}

pub const DB_MIN: f32 = -120.0;
const FFT_CURVE: usize = 8192;
const FFT_SPG: usize = 2048;
const MAX_FRAMES: usize = 480 * 48000; // ngân sách mẫu như app cũ; vượt thì chỉ phân tích phần đầu bài
const SPG_W_MAX: usize = 1600;
const GATE: f32 = 0.000501; // 10^(-66/20)

#[derive(Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Verdict { Ok, Warn, Fake, Lossy, Err }

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Report {
    pub verdict: Verdict,
    pub label: String,
    pub reason: String,
    pub content: String,
    pub basis: String,
    pub adv: String,
    pub codec: String,
    pub sr: u32,
    pub ch: u16,
    pub bits: u32,
    pub dur: f32,
    pub size: u64,
    pub cutoff: f32,          // Hz
    pub reach: bool,          // phổ kéo tới gần Nyquist
    pub hf: Option<f32>,      // suy hao HF (dB)
    pub entropy: f32,
    pub dr: Option<f32>,
    pub clip: f32,            // % mẫu chạm trần
    pub floor: Option<f32>,   // nền nhiễu (dBFS), None khi phổ tới Nyquist
    pub nyq: f32,
    pub curve: Vec<f32>,      // dB so với đỉnh, 0..Nyquist
    #[serde(skip)] pub spg: Option<(usize, usize, Vec<u8>)>, // (rộng, cao, RGBA); lưu riêng thành PNG (library/speccache.rs)
    pub spg_dur: f32,
    pub bitdist: Option<Vec<f32>>, // 24 phần tử, [0] = bit 1
    pub bit_decl: u32,
    pub eff_bits: Option<u32>,
    pub rg_db: Option<f32>,
    pub rg_peak: Option<f32>,
    pub partial: bool,
}

impl Report {
    pub fn empty(codec: String, size: u64) -> Self {
        Self { verdict: Verdict::Err, label: "Không đọc được".into(), reason: String::new(), content: String::new(), basis: String::new(), adv: String::new(), codec, sr: 0, ch: 0, bits: 0, dur: 0.0, size, cutoff: 0.0, reach: false, hf: None, entropy: 0.0, dr: None, clip: 0.0, floor: None, nyq: 0.0, curve: vec![], spg: None, spg_dur: 0.0, bitdist: None, bit_decl: 0, eff_bits: None, rg_db: None, rg_peak: None, partial: false }
    }
    /// Cutoff hiển thị, ví dụ "22.1 kHz".
    pub fn cutoff_text(&self) -> String { format!("{:.1} kHz", self.cutoff / 1000.0) }
}

// ---------- FFT cơ số 2 ----------
struct Fft { n: usize, cos: Vec<f32>, sin: Vec<f32>, rev: Vec<u32> }
impl Fft {
    fn new(n: usize) -> Self {
        let bits = n.trailing_zeros();
        let rev = (0..n as u32).map(|i| i.reverse_bits() >> (32 - bits)).collect();
        let cos = (0..n / 2).map(|k| (2.0 * PI * k as f64 / n as f64).cos() as f32).collect();
        let sin = (0..n / 2).map(|k| (2.0 * PI * k as f64 / n as f64).sin() as f32).collect();
        Self { n, cos, sin, rev }
    }
    fn run(&self, re: &mut [f32], im: &mut [f32]) {
        let n = self.n;
        for i in 0..n { let j = self.rev[i] as usize; if j > i { re.swap(i, j); im.swap(i, j); } }
        let mut len = 2;
        while len <= n {
            let half = len / 2;
            let step = n / len;
            let mut s = 0;
            while s < n {
                for k in 0..half {
                    let (wr, wi) = (self.cos[k * step], self.sin[k * step]);
                    let (a, b) = (s + k, s + k + half);
                    let tr = re[b] * wr + im[b] * wi;
                    let ti = im[b] * wr - re[b] * wi;
                    re[b] = re[a] - tr; im[b] = im[a] - ti;
                    re[a] += tr; im[a] += ti;
                }
                s += len;
            }
            len <<= 1;
        }
    }
}

fn hann(n: usize) -> Vec<f32> { (0..n).map(|i| (0.5 - 0.5 * (2.0 * PI * i as f64 / (n - 1) as f64).cos()) as f32).collect() }

/// Công suất (|X|*2/sum(w))^2 của các bin 0..=n/2 cho khung `x` (đã nhân cửa sổ).
fn power(fft: &Fft, w: &[f32], sw: f32, x: &[f32], re: &mut [f32], im: &mut [f32], out: &mut [f64]) {
    for i in 0..fft.n { re[i] = x[i] * w[i]; im[i] = 0.0; }
    fft.run(re, im);
    let k = 2.0 / sw;
    for b in 0..=fft.n / 2 { let a = ((re[b] * re[b] + im[b] * im[b]).sqrt() * k) as f64; out[b] = a * a; }
}

// ---------- Thu thập mẫu khi giải mã ----------
struct Acc {
    mono: Vec<f32>, keep: bool, n_mono: usize, st: Stream, // mono chỉ giữ cả bài khi cần phổ đồ (want_img); phổ trung bình tính cuốn chiếu (v0.5.0: bớt 40-90 MB RAM / bài khi quét)
    clip: u64,
    total: u64,
    blk_len: usize, bn: usize, bsum: [f64; 2], bpk: [f32; 2], dr: [Vec<(f32, f32)>; 2],
    lr_max: f32, ch: usize,
    decl: u32, cnt: [u64; 24], cn: u64, orv: i64, tick: u32,
}
impl Acc {
    fn feed(&mut self, s: &[f32], ch: usize, sr: u32) {
        if ch == 0 { return; }
        self.ch = ch;
        if self.blk_len == 0 { self.blk_len = (3 * sr) as usize; }
        let scale = if self.decl > 0 { (1u64 << (self.decl - 1)) as f32 } else { 0.0 };
        for fr in s.chunks_exact(ch) {
            let mut sum = 0.0_f32;
            for c in 0..ch {
                let v = fr[c];
                sum += v;
                self.total += 1;
                if v.abs() >= 0.999 { self.clip += 1; }
                if c < 2 { self.bsum[c] += (v * v) as f64; if v.abs() > self.bpk[c] { self.bpk[c] = v.abs(); } }
            }
            let m = sum / ch as f32;
            self.n_mono += 1; self.st.push(m);
            if self.keep { self.mono.push(m); }
            if ch >= 2 { let d = (fr[0] - fr[1]).abs(); if d > self.lr_max { self.lr_max = d; } }
            self.bn += 1;
            if self.bn >= self.blk_len {
                for c in 0..ch.min(2) { self.dr[c].push(((2.0 * self.bsum[c] / self.bn as f64).sqrt() as f32, self.bpk[c])); }
                self.bn = 0; self.bsum = [0.0; 2]; self.bpk = [0.0; 2];
            }
            self.tick = self.tick.wrapping_add(1);
            if scale > 0.0 && self.tick % 8 == 0 && self.cn < 2_000_000 && fr[0].abs() > 1e-6 {
                let iv = (fr[0] * scale).round() as i64;
                let u = iv & ((1i64 << self.decl) - 1);
                for b in 0..self.decl as usize { self.cnt[b] += ((u >> b) & 1) as u64; }
                self.cn += 1;
                self.orv |= iv.abs();
            }
        }
    }
}

fn open(p: &Path) -> Result<symphonia::core::probe::ProbeResult, String> {
    let f = File::open(p).map_err(|e| e.to_string())?;
    let mss = MediaSourceStream::new(Box::new(f), Default::default());
    let mut hint = Hint::new();
    if let Some(e) = p.extension().and_then(|e| e.to_str()) { hint.with_extension(e); }
    symphonia::default::get_probe().format(&hint, mss, &FormatOptions::default(), &MetadataOptions::default()).map_err(|e| e.to_string())
}

fn parse_num(s: &str) -> Option<f32> {
    let t = s.trim().trim_end_matches("dB").trim_end_matches("db").trim();
    t.trim_start_matches('+').parse::<f32>().ok()
}

/// ReplayGain của bài (dB) và đỉnh (Peak) từ tag; không có thì None.
pub fn rg_tags(p: &Path) -> (Option<f32>, Option<f32>) {
    let Ok(mut probed) = open(p) else { return (None, None) };
    let scan = |tags: &[Tag]| -> (Option<f32>, Option<f32>) {
        let (mut g, mut pk) = (None, None);
        for t in tags {
            let k = t.key.to_lowercase();
            if t.std_key == Some(StandardTagKey::ReplayGainTrackGain) || k.contains("replaygain_track_gain") { g = g.or(parse_num(&t.value.to_string())); }
            if t.std_key == Some(StandardTagKey::ReplayGainTrackPeak) || k.contains("replaygain_track_peak") { pk = pk.or(parse_num(&t.value.to_string())); }
        }
        (g, pk)
    };
    let mut out = (None, None);
    if let Some(m) = probed.metadata.get() { if let Some(r) = m.current() { out = scan(r.tags()); } }
    if out.0.is_none() {
        let mut fmt = probed.format;
        if let Some(r) = fmt.metadata().current() { out = scan(r.tags()); }
    }
    out
}

fn median(v: &[f32]) -> f32 {
    if v.is_empty() { return 0.0; }
    let mut s = v.to_vec();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let n = s.len();
    if n % 2 == 1 { s[n / 2] } else { (s[n / 2 - 1] + s[n / 2]) * 0.5 }
}
fn mean(v: &[f32]) -> f32 { if v.is_empty() { 0.0 } else { v.iter().sum::<f32>() / v.len() as f32 } }

struct Cm { cut: f32, reach: bool, steep: Option<f32>, hf: Option<f32>, ent: f32, floor_eq: f32, db: Vec<f32> }

fn curve_metrics(p: &[f64], sr: f32) -> Cm {
    let n = p.len();
    let bw = sr / (2.0 * (n - 1) as f32);
    let nyq = sr / 2.0;
    let db: Vec<f32> = p.iter().map(|&v| (10.0 * (v + 1e-13).log10()) as f32).collect();
    // trung bình trượt 25 điểm, đệm mép
    let k = 25usize;
    let mut sm = vec![0.0_f32; n];
    for i in 0..n {
        let mut s = 0.0;
        for j in 0..k { let idx = (i + j) as isize - (k / 2) as isize; s += db[idx.clamp(0, n as isize - 1) as usize]; }
        sm[i] = s / k as f32;
    }
    let ix = |hz: f32| -> usize { if hz <= 0.0 { 0 } else { ((hz / bw) as usize).min(n - 1) } };
    let floor = median(&sm[((n as f32 * 0.97) as usize).min(n - 1)..]);
    let (a0, b0) = (ix(1000.0), (ix(1000.0) + 2).max(ix(8000.0)).min(n));
    let rf = median(&sm[a0..b0.max(a0 + 1).min(n)]);
    let thr = (floor + 12.0).max(rf - 75.0);
    let wd = 40usize;
    let (mut run, mut last): (usize, Option<usize>) = (0, None);
    for i in 0..n { if sm[i] > thr { run += 1; } else { run = 0; } if run >= wd { last = Some(i); } }
    let mut cut = last.map(|i| i as f32 * bw);
    let mut reach = cut.map_or(false, |c| c >= nyq * 0.965);
    if cut.is_none() || rf - floor < 18.0 { cut = Some(nyq); reach = true; } else if reach { cut = Some(nyq); }
    let cut = cut.unwrap_or(nyq);
    let mut steep = None;
    if !reach {
        let (a, b, c, d) = (ix(cut - 600.0), ix(cut - 100.0), ix(cut + 100.0), ix(cut + 600.0));
        if b > a && d > c && cut + 600.0 <= nyq { steep = Some(mean(&sm[a..b]) - mean(&sm[c..d])); }
    }
    let mut hf = None;
    if nyq >= 19500.0 {
        let (a, b, c, d) = (ix(11000.0), ix(15000.0), ix(16000.0), ix(19500.0));
        if b > a && d > c { hf = Some(mean(&sm[a..b]) - mean(&sm[c..d])); }
    }
    let pa: Vec<f64> = p.iter().map(|v| v.sqrt()).collect();
    let sa: f64 = pa.iter().sum::<f64>().max(1e-30);
    let ent = -pa.iter().map(|v| { let q = v / sa; q * (q + 1e-30).log2() }).sum::<f64>() as f32;
    let nn = ((n - 1) * 2) as f32;
    Cm { cut, reach, steep, hf, ent, floor_eq: floor + 10.0 * (nn / 6.0).log10(), db }
}

fn dr_of(blocks: &[Vec<(f32, f32)>; 2], ch: usize) -> Option<f32> {
    let mut vals = vec![];
    for c in 0..ch.min(2) {
        let b = &blocks[c];
        if b.len() < 3 { return None; }
        let mut rms: Vec<f32> = b.iter().map(|x| x.0).collect();
        let mut pk: Vec<f32> = b.iter().map(|x| x.1).collect();
        rms.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        pk.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let k = ((b.len() as f32 * 0.2).round() as usize).max(1);
        let r = (rms[rms.len() - k..].iter().map(|v| v * v).sum::<f32>() / k as f32).sqrt();
        let p2 = pk[pk.len() - 2];
        if r > 1e-6 && p2 > 1e-6 { vals.push(20.0 * (p2 / r).log10()); }
    }
    if vals.is_empty() { None } else { Some(mean(&vals)) }
}

// Bảng màu phổ đồ: sáng (0 dB) -> xanh lá -> xanh dương -> navy (-120 dB), như ảnh app cũ.
const STOPS: [(f32, [f32; 3]); 7] = [(0.0, [240.0, 250.0, 150.0]), (-18.0, [90.0, 200.0, 120.0]), (-40.0, [30.0, 130.0, 190.0]), (-62.0, [28.0, 80.0, 175.0]), (-84.0, [24.0, 45.0, 120.0]), (-102.0, [14.0, 22.0, 62.0]), (-120.0, [8.0, 10.0, 28.0])];
fn color_of(db: f32) -> [u8; 4] {
    let d = db.clamp(DB_MIN, 0.0);
    for w in STOPS.windows(2) {
        let (a, b) = (w[0], w[1]);
        if d <= a.0 && d >= b.0 {
            let t = (a.0 - d) / (a.0 - b.0);
            return [(a.1[0] + (b.1[0] - a.1[0]) * t) as u8, (a.1[1] + (b.1[1] - a.1[1]) * t) as u8, (a.1[2] + (b.1[2] - a.1[2]) * t) as u8, 255];
        }
    }
    [8, 10, 28, 255]
}
/// Màu thang dB cho thanh màu bên phải phổ đồ.
pub fn spg_color(db: f32) -> [u8; 4] { color_of(db) }

fn spectrogram(x: &[f32], bg: bool) -> (usize, usize, Vec<u8>) {
    let n = FFT_SPG;
    let h = n / 2;
    let fft = Fft::new(n);
    let w = hann(n);
    let sw: f32 = w.iter().sum();
    let mut buf: Vec<f32>;
    let xs: &[f32] = if x.len() < n { buf = x.to_vec(); buf.resize(n, 0.0); &buf } else { x };
    let nfr = (xs.len() - n) / h + 1;
    let g = ((nfr + SPG_W_MAX - 1) / SPG_W_MAX).max(1);
    let ncol = (nfr / g).max(1);
    let rows = n / 4;
    let (mut re, mut im, mut pw) = (vec![0.0_f32; n], vec![0.0_f32; n], vec![0.0_f64; n / 2 + 1]);
    let mut rgba = vec![0u8; ncol * rows * 4];
    let mut col = vec![0.0_f64; rows];
    let mut pace = Pace::new();
    for c in 0..ncol {
        if c % 8 == 7 { pace.rest(bg); }
        col.iter_mut().for_each(|v| *v = 0.0);
        for f in 0..g {
            let st = (c * g + f) * h;
            if st + n > xs.len() { break; }
            power(&fft, &w, sw, &xs[st..st + n], &mut re, &mut im, &mut pw);
            for r in 0..rows { col[r] += (pw[2 * r] + pw[2 * r + 1]) * 0.5; }
        }
        for r in 0..rows {
            let db = (10.0 * (col[r] / g as f64 + 1e-13).log10()) as f32;
            let y = rows - 1 - r; // hàng trên cùng = tần số cao nhất
            let px = color_of(db);
            let o = (y * ncol + c) * 4;
            rgba[o..o + 4].copy_from_slice(&px);
        }
    }
    (ncol, rows, rgba)
}

/// Phổ trung bình cuốn chiếu: nhận từng mẫu mono, đủ 8192 mẫu thì tính một khung (nhảy 4096), bỏ khung im (GATE). Cùng kết quả cách cũ (tính trên cả bài) nhưng không giữ cả bài trong RAM.
struct Stream { fft: Fft, w: Vec<f32>, sw: f32, buf: Vec<f32>, re: Vec<f32>, im: Vec<f32>, pw: Vec<f64>, acc: Vec<f64>, cnt: usize, fr: usize }
impl Stream {
    fn new() -> Self {
        let n = FFT_CURVE;
        let w = hann(n);
        let sw = w.iter().sum();
        Self { fft: Fft::new(n), w, sw, buf: Vec::with_capacity(n + n / 2), re: vec![0.0; n], im: vec![0.0; n], pw: vec![0.0; n / 2 + 1], acc: vec![0.0; n / 2 + 1], cnt: 0, fr: 0 }
    }
    fn frame(&mut self) {
        let n = FFT_CURVE;
        self.fr += 1;
        let rms = (self.buf[..n].iter().map(|v| v * v).sum::<f32>() / n as f32).sqrt();
        if rms <= GATE { return; }
        power(&self.fft, &self.w, self.sw, &self.buf[..n], &mut self.re, &mut self.im, &mut self.pw);
        for b in 0..self.acc.len() { self.acc[b] += self.pw[b]; }
        self.cnt += 1;
    }
    fn push(&mut self, v: f32) {
        self.buf.push(v);
        if self.buf.len() >= FFT_CURVE { self.frame(); self.buf.drain(..FFT_CURVE / 2); }
    }
    fn finish(mut self) -> Option<Vec<f64>> {
        if self.fr == 0 && !self.buf.is_empty() { self.buf.resize(FFT_CURVE, 0.0); self.frame(); } // bài ngắn hơn một khung: đệm 0 như cũ
        if self.cnt == 0 { return None; }
        let c = self.cnt as f64;
        self.acc.iter_mut().for_each(|v| *v /= c);
        Some(self.acc)
    }
}

fn guess_br(fc: f32) -> &'static str {
    if fc < 15500.0 { "≤ 96 kbps" } else if fc < 16800.0 { "~128 kbps (MP3/AAC)" } else if fc < 18000.0 { "~160 kbps" } else if fc < 19400.0 { "~192 kbps" } else { "~256–320 kbps" }
}

/// Phân tích một file (chạy ở luồng nền; có thể mất vài giây). Không bao giờ panic ra ngoài: lỗi trả Report verdict Err.
/// `bg` = soi nền: nghỉ vài mili giây giữa các gói giải mã để CPU luôn thấp (chậm hơn nhưng không làm giật nhạc / giao diện).
pub fn analyze(path: &Path, want_img: bool, bg: bool) -> Report {
    let _fg = if bg { None } else { Some(FgGuard::new()) };
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_uppercase();
    let size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    let mut r = Report::empty(ext.clone(), size);
    let probed = match open(path) { Ok(p) => p, Err(e) => { r.reason = e; return r; } };
    let mut fmt = probed.format;
    let Some(tr) = fmt.tracks().iter().find(|t| t.codec_params.codec != CODEC_TYPE_NULL) else { r.reason = "Không có luồng âm thanh".into(); return r; };
    let (tid, cp) = (tr.id, tr.codec_params.clone());
    let mut dec = match symphonia::default::get_codecs().make(&cp, &DecoderOptions::default()) { Ok(d) => d, Err(e) => { r.reason = e.to_string(); return r; } };
    let lossless = cp.codec == CODEC_TYPE_FLAC || cp.codec == CODEC_TYPE_ALAC || ext == "WAV";
    let declared = if lossless { cp.bits_per_sample.unwrap_or(16).clamp(8, 24) } else { 0 };
    let mut acc = Acc { mono: vec![], keep: want_img, n_mono: 0, st: Stream::new(), clip: 0, total: 0, blk_len: 0, bn: 0, bsum: [0.0; 2], bpk: [0.0; 2], dr: [vec![], vec![]], lr_max: 0.0, ch: 0, decl: declared, cnt: [0; 24], cn: 0, orv: 0, tick: 0 };
    let mut sb: Option<SampleBuffer<f32>> = None;
    let (mut sr, mut chn) = (cp.sample_rate.unwrap_or(0), cp.channels.map(|c| c.count()).unwrap_or(0));
    let mut t0 = Pace::new();
    loop {
        t0.rest(bg);
        let Ok(pkt) = fmt.next_packet() else { break };
        if pkt.track_id() != tid { continue; }
        match dec.decode(&pkt) {
            Ok(a) => {
                let spec = *a.spec();
                let need = a.capacity() * spec.channels.count();
                if sb.as_ref().map_or(true, |s| s.capacity() < need) { sb = Some(SampleBuffer::new(a.capacity() as u64, spec)); }
                if let Some(s) = sb.as_mut() {
                    s.copy_interleaved_ref(a);
                    sr = spec.rate; chn = spec.channels.count();
                    acc.feed(s.samples(), chn, sr);
                }
                if acc.n_mono >= MAX_FRAMES { r.partial = true; break; }
            }
            Err(SErr::DecodeError(_)) | Err(SErr::IoError(_)) => continue,
            Err(_) => break,
        }
    }
    drop(probed.metadata);
    if acc.n_mono < 4096 || sr == 0 { r.reason = "Không giải mã được dữ liệu âm thanh.".into(); return r; }
    let (rgd, rgp) = rg_tags(path);
    r.rg_db = rgd; r.rg_peak = rgp;
    r.sr = sr; r.ch = chn as u16; r.bits = if lossless { declared } else { 0 }; r.dur = acc.n_mono as f32 / sr as f32;
    r.nyq = sr as f32 / 2.0;
    r.clip = if acc.total > 0 { acc.clip as f32 * 100.0 / acc.total as f32 } else { 0.0 };
    r.dr = dr_of(&acc.dr, chn);
    let Some(p) = std::mem::replace(&mut acc.st, Stream::new()).finish() else { r.label = "Gần như im lặng".into(); r.reason = "Bài quá nhỏ hoặc im lặng, không đủ dữ liệu để phân tích phổ.".into(); return r; };
    let m = curve_metrics(&p, sr as f32);
    r.cutoff = m.cut; r.reach = m.reach; r.hf = m.hf; r.entropy = m.ent;
    r.floor = if m.reach { None } else { Some(m.floor_eq) };
    // đường cong: làm mượt 5 điểm, chuẩn về đỉnh = 0 dB
    let n = m.db.len();
    let sm5: Vec<f32> = (0..n).map(|i| { let mut s = 0.0; for j in 0..5 { s += m.db[((i + j) as isize - 2).clamp(0, n as isize - 1) as usize]; } s / 5.0 }).collect();
    let top = sm5.iter().cloned().fold(f32::MIN, f32::max);
    r.curve = m.db.iter().map(|v| v - top).collect();
    if want_img { let (w, h, px) = spectrogram(&acc.mono, bg); r.spg = Some((w, h, px)); r.spg_dur = r.dur; }
    let mut adv: Vec<String> = vec![];
    if chn == 2 && acc.lr_max < 1e-4 { adv.push("Hai kênh L = R (giả stereo, thực chất là mono).".into()); }
    if r.clip >= 0.5 { adv.push(format!("Clipping {:.2}% mẫu chạm trần 0 dBFS (bị cắt đỉnh).", r.clip)); }
    if r.partial { adv.push("Bài rất dài: chỉ phân tích phần đầu.".into()); }
    if !lossless {
        r.verdict = Verdict::Lossy; r.label = "ĐỊNH DẠNG LOSSY".into();
        r.reason = format!("{} là định dạng nén, không phải lossless.", ext);
        r.basis = format!("Định dạng {} nén mất dữ liệu", ext); r.content = "Không áp dụng".into(); r.adv = adv.join(" ");
        return r;
    }
    if declared > 0 && acc.cn > 2000 {
        r.bitdist = Some((0..24).map(|b| if b < declared as usize { acc.cnt[b] as f32 / acc.cn as f32 } else { 0.0 }).collect());
        r.bit_decl = declared;
        if declared > 16 && acc.orv != 0 { r.eff_bits = Some(declared - acc.orv.trailing_zeros()); } else if declared <= 16 { r.eff_bits = Some(declared); }
    }
    let (fc, nyq) = (m.cut, r.nyq);
    let (fk, nk) = (fc / 1000.0, nyq / 1000.0);
    let steep = m.steep;
    let cliff = steep.map_or(false, |s| s >= 18.0);
    let soft = steep.map_or(false, |s| s >= 10.0);
    let hfv = m.hf.unwrap_or(0.0);
    let v: Verdict; let lb: &str; let rs: String; let bs: String; let ct: &str;
    if sr >= 88200 && fc < 23000.0 && (cliff || !m.reach) {
        v = Verdict::Fake; lb = "HI-RES GIẢ (upsample)";
        rs = format!("Sample rate {:.1} kHz nhưng nội dung cắt ở {:.1} kHz → nguồn gốc 44.1/48 kHz được nâng lên.", sr as f32 / 1000.0, fk);
        bs = format!("Cutoff {:.1} kHz thấp hơn nhiều so với Nyquist {:.1} kHz của file hi-res", fk, nk); ct = "Phổ bị cắt (không khớp hi-res)";
    } else if m.reach || (fk >= 20.7 && !cliff) {
        v = Verdict::Ok; lb = "LOSSLESS";
        rs = format!("Phổ kéo tới ~{:.1} kHz, gần tần số Nyquist (bộ lọc chống alias bình thường).", fk);
        bs = format!("Cutoff {:.1} kHz gần tần số Nyquist {:.1} kHz", fk, nk); ct = "Phổ phù hợp";
    } else if cliff && fk >= 19.4 {
        v = Verdict::Warn; lb = "NGHI VẤN";
        rs = format!("Vách cắt sắc ở {:.1} kHz (tụt {:.0} dB) – giống MP3 ~256–320k nhưng cũng có thể là master lọc 20 kHz. Nên so thêm nguồn khác.", fk, steep.unwrap_or(0.0));
        bs = format!("Cutoff {:.1} kHz có vách cắt sắc, thấp hơn Nyquist {:.1} kHz", fk, nk); ct = "Phổ hơi bất thường";
    } else if cliff {
        v = Verdict::Fake; lb = "TRANSCODE TỪ LOSSY";
        rs = format!("Vách cắt ở {:.1} kHz (tụt {:.0} dB, phẳng phía trên) → nguồn {} (ước lượng).", fk, steep.unwrap_or(0.0), guess_br(fc));
        bs = format!("Cutoff {:.1} kHz với vách cắt {:.0} dB, đặc trưng bộ lọc MP3/AAC", fk, steep.unwrap_or(0.0)); ct = "Phổ bị cắt (không khớp lossless)";
    } else if (16.0..19.4).contains(&fk) && hfv >= 25.0 && soft {
        v = Verdict::Warn; lb = "NGHI VẤN";
        rs = format!("Phổ bị cắt mềm ở ~{:.1} kHz, tần số trên đó suy hao {:.0} dB — giống MP3/AAC {}, nhưng cũng có thể là bản thu cũ/băng từ. Nên so thêm nguồn khác.", fk, hfv, guess_br(fc));
        bs = format!("Cutoff {:.1} kHz, suy hao HF {:.1} dB (không có vách cắt gắt)", fk, hfv); ct = "Phổ hơi bất thường";
    } else if steep.map_or(true, |s| s < 7.0) {
        v = Verdict::Ok; lb = "LOSSLESS";
        rs = format!("Phổ dừng tự nhiên ở ~{:.1} kHz do giới hạn thiết bị thu âm hoặc băng từ cũ (nền nhiễu cao, suy giảm đều, không có vách cắt MP3/AAC).", fk);
        bs = format!("Nền nhiễu cao ({:.1} dBFS), phổ suy giảm tự nhiên không có vách cắt", m.floor_eq); ct = "Nền nhiễu cao (High floor)";
    } else if fk < 16.0 {
        v = Verdict::Warn; lb = "BĂNG THÔNG HẸP";
        rs = format!("Phổ tắt dần tự nhiên và dừng ở ~{:.1} kHz (không có vách cắt). Có thể là bản thu cũ/nguồn băng từ.", fk);
        bs = format!("Cutoff {:.1} kHz thấp nhưng không có vách cắt", fk); ct = "Phổ hẹp";
    } else {
        v = Verdict::Ok; lb = "LOSSLESS";
        rs = "Không có vách cắt đặc trưng của MP3/AAC; phổ suy giảm tự nhiên.".into();
        bs = format!("Cutoff {:.1} kHz, phổ suy giảm tự nhiên (không có vách cắt)", fk); ct = "Phổ phù hợp";
    }
    let (mut v, mut lb, mut rs, mut bs, mut ct) = (v, lb.to_string(), rs, bs, ct.to_string());
    if let (Some(e), true) = (r.eff_bits, declared > 16) {
        if e <= 16 && matches!(v, Verdict::Ok | Verdict::Warn) {
            v = Verdict::Warn; lb = "24-BIT GIẢ".into();
            rs = format!("File khai báo {}-bit nhưng dữ liệu chỉ dùng {}-bit thật (đệm bit 0).", declared, e);
            bs = format!("Bit thật {} < {} bit khai báo", e, declared); ct = "Bit depth bất thường".into();
        }
    }
    if adv.is_empty() { adv.push(if m.reach { "Không phát hiện bất thường.".to_string() } else { format!("Không phát hiện bất thường. Nền nhiễu {:.1} dBFS.", m.floor_eq) }); }
    r.verdict = v; r.label = lb; r.reason = rs; r.basis = bs; r.content = ct; r.adv = adv.join(" ");
    r
}
