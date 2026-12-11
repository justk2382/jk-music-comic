//! Thuộc: âm thanh. Làm: đo độ lớn (LUFS + đỉnh thực bằng ebur128; RMS, đỉnh, dải động = đỉnh - RMS, số mẫu chạm đỉnh theo công thức Mornye) từng kênh và dựng phổ đồ, đọc cuốn chiếu cả file. Không làm: xác thực Hi-Res (hires), vẽ (ui/now/loud_view.rs), lưu (library/hirescache.rs).
use ebur128::{EbuR128, Mode};
use rodio::{Decoder, Source};
use std::{f64::consts::PI, fs::File, io::BufReader, path::Path};

pub const W: usize = 240;
pub const H: usize = 96;
const N: usize = 1024;

#[derive(Default)]
pub struct Loud { pub lufs: f32, pub tp: f32, pub dur: f32, pub rate: u32, pub ch: Vec<[f32; 4]>, pub gram: Vec<u8> } // ch = [đỉnh dB, RMS dB, DR dB, số mẫu vỡ]; gram = W x H (cột trước, tần thấp trước)

#[derive(Clone, Default)]
struct Ch { peak: f64, sum: f64, clip: u64 }

fn db(v: f64) -> f32 { (20.0 * v.max(1e-7).log10()) as f32 }

/// Biên độ phổ (dB) của một cửa sổ N mẫu, gộp về H dải.
fn column(buf: &[f64]) -> [f32; H] {
    let mut re: Vec<f64> = buf.iter().enumerate().map(|(i, v)| v * (0.5 - 0.5 * (2.0 * PI * i as f64 / N as f64).cos())).collect();
    let mut im = vec![0.0f64; N];
    let mut j = 0;
    for i in 1..N { let mut b = N >> 1; while j & b != 0 { j ^= b; b >>= 1; } j |= b; if i < j { re.swap(i, j); } }
    let mut len = 2;
    while len <= N {
        for s in (0..N).step_by(len) {
            for k in 0..len / 2 {
                let (sn, cs) = (-2.0 * PI * k as f64 / len as f64).sin_cos();
                let (a, b) = (s + k, s + k + len / 2);
                let (tr, ti) = (re[b] * cs - im[b] * sn, re[b] * sn + im[b] * cs);
                re[b] = re[a] - tr; im[b] = im[a] - ti; re[a] += tr; im[a] += ti;
            }
        }
        len <<= 1;
    }
    std::array::from_fn(|h| {
        let (a, b) = (h * (N / 2) / H, (h + 1) * (N / 2) / H);
        let m = (a..b.max(a + 1)).map(|i| re[i].hypot(im[i])).fold(0.0, f64::max);
        db(m / (N as f64 / 4.0))
    })
}

pub fn measure(path: &Path) -> Option<Loud> {
    let d = Decoder::new(BufReader::new(File::open(path).ok()?)).ok()?;
    let (n, rate) = (d.channels() as usize, d.sample_rate());
    if n == 0 || rate < 8000 { return None; }
    let mut meter = EbuR128::new(n as u32, rate, Mode::I | Mode::TRUE_PEAK).ok()?;
    let mut buf: Vec<i16> = Vec::with_capacity(n * 4096);
    let mut ch = vec![Ch::default(); n];
    let (mut c, mut frames, mut mono) = (0usize, 0usize, 0.0f64);
    let (mut win, mut cols) = (Vec::with_capacity(N), Vec::<[f32; H]>::new());
    let mut every = 4096usize; // một cột mỗi `every` khung; đầy thì gộp đôi
    for s in d {
        let x = s as f64 / 32768.0;
        let h = &mut ch[c];
        let a = x.abs();
        if a > h.peak { h.peak = a; h.clip = 1; } else if a == h.peak { h.clip += 1; }
        h.sum += x * x; mono += x;
        buf.push(s);
        if buf.len() == n * 4096 { meter.add_frames_i16(&buf).ok()?; buf.clear(); }
        c += 1;
        if c < n { continue; }
        c = 0;
        if frames % every < N { win.push(mono / n as f64); if win.len() == N { cols.push(column(&win)); win.clear(); } }
        mono = 0.0; frames += 1;
        if cols.len() >= W * 2 { cols = cols.chunks(2).map(|p| std::array::from_fn(|i| p[0][i].max(p[p.len() - 1][i]))).collect(); every *= 2; }
    }
    if frames == 0 || cols.is_empty() { return None; }
    buf.truncate(buf.len() / n * n);
    meter.add_frames_i16(&buf).ok()?;
    let tp = (0..n).filter_map(|i| meter.true_peak(i as u32).ok()).fold(0.0, f64::max);
    let ch = ch.into_iter().map(|h| {
        let (p, r) = (db(h.peak), db((h.sum / frames as f64).sqrt()));
        [p, r, p - r, h.clip as f32]
    }).collect();
    let gram = (0..W).flat_map(|x| { let col = cols[x * cols.len() / W]; col.into_iter().map(|v| ((v + 120.0).clamp(0.0, 120.0) * 255.0 / 120.0) as u8) }).collect();
    Some(Loud { lufs: meter.loudness_global().unwrap_or(-70.0).max(-70.0) as f32, tp: db(tp), dur: frames as f32 / rate as f32, rate, ch, gram })
}
