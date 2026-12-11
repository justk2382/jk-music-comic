//! Thuộc: âm thanh. Làm: đọc cả file một lần để lấy đường cong phổ trung bình (FFT 8192) và tỉ lệ mẫu dùng từng bit (tối đa 24). Không làm: vẽ (ui/now/loud_tabs.rs), lưu ra đĩa (chỉ giữ trong RAM cho bài đang xem).
use std::{f64::consts::PI, path::Path};
use symphonia::core::{audio::SampleBuffer, codecs::DecoderOptions, errors::Error, formats::FormatOptions, io::MediaSourceStream, meta::MetadataOptions, probe::Hint};

const N: usize = 8192;

pub struct Specx {
    pub curve: Vec<f32>, // dB so với đỉnh cao nhất, từ 0 Hz đến Nyquist
    pub rate: u32,
    pub bits: u32,       // độ sâu khai báo (0 = định dạng không có, ví dụ MP3 / AAC)
    pub share: [f32; 24], // % mẫu có bit i bằng 1 (i = 0 là bit thấp nhất)
}

fn fft(re: &mut [f64], im: &mut [f64], tw: &[(f64, f64)]) {
    let mut j = 0;
    for i in 1..N { let mut b = N >> 1; while j & b != 0 { j ^= b; b >>= 1; } j |= b; if i < j { re.swap(i, j); im.swap(i, j); } }
    let mut len = 2;
    while len <= N {
        for s in (0..N).step_by(len) {
            for k in 0..len / 2 {
                let (cs, sn) = tw[k * (N / len)];
                let (a, b) = (s + k, s + k + len / 2);
                let (tr, ti) = (re[b] * cs - im[b] * sn, re[b] * sn + im[b] * cs);
                re[b] = re[a] - tr; im[b] = im[a] - ti; re[a] += tr; im[a] += ti;
            }
        }
        len <<= 1;
    }
}

/// `bits_hint`: độ sâu bit đã đọc được từ trước (dùng khi bộ giải mã không báo, ví dụ vài file ALAC).
pub fn measure(path: &Path, bits_hint: u32) -> Option<Specx> {
    let file = std::fs::File::open(path).ok()?;
    let mut hint = Hint::new();
    if let Some(e) = path.extension().and_then(|e| e.to_str()) { hint.with_extension(e); }
    let mut fmt = symphonia::default::get_probe().format(&hint, MediaSourceStream::new(Box::new(file), Default::default()), &FormatOptions::default(), &MetadataOptions::default()).ok()?.format;
    let track = fmt.default_track()?;
    let (id, params) = (track.id, track.codec_params.clone());
    let mut dec = symphonia::default::get_codecs().make(&params, &DecoderOptions::default()).ok()?;
    let bits = params.bits_per_sample.unwrap_or(bits_hint).min(32);
    let shown = bits.min(24);
    let tw: Vec<(f64, f64)> = (0..N / 2).map(|k| { let (s, c) = (-2.0 * PI * k as f64 / N as f64).sin_cos(); (c, s) }).collect();
    let win: Vec<f64> = (0..N).map(|i| 0.5 - 0.5 * (2.0 * PI * i as f64 / N as f64).cos()).collect();
    let (mut pow, mut frames) = (vec![0.0f64; N / 2], 0u64);
    let (mut ones, mut total, mut rate) = ([0u64; 24], 0u64, 0u32);
    let mut mono: Vec<f64> = Vec::with_capacity(N);
    let (mut re, mut im) = (vec![0.0; N], vec![0.0; N]);
    loop {
        let Ok(pk) = fmt.next_packet() else { break };
        if pk.track_id() != id { continue; }
        let buf = match dec.decode(&pk) { Ok(b) => b, Err(Error::DecodeError(_)) => continue, Err(_) => break };
        let spec = *buf.spec();
        let n = spec.channels.count();
        if n == 0 { break; }
        rate = spec.rate;
        let mut sb = SampleBuffer::<i32>::new(buf.capacity() as u64, spec);
        sb.copy_interleaved_ref(buf);
        for f in sb.samples().chunks_exact(n) {
            if shown > 0 {
                for &s in f {
                    let v = (s >> (32 - shown)) as u32;
                    for (i, o) in ones.iter_mut().enumerate().take(shown as usize) { *o += ((v >> i) & 1) as u64; }
                }
                total += n as u64;
            }
            mono.push(f.iter().map(|&s| s as f64 / 2147483648.0).sum::<f64>() / n as f64);
            if mono.len() == N {
                for i in 0..N { re[i] = mono[i] * win[i]; im[i] = 0.0; }
                fft(&mut re, &mut im, &tw);
                for (i, p) in pow.iter_mut().enumerate() { *p += re[i] * re[i] + im[i] * im[i]; }
                frames += 1; mono.clear();
            }
        }
    }
    if frames == 0 || rate == 0 { return None; }
    let top = pow.iter().cloned().fold(1e-30, f64::max);
    let curve = pow.iter().map(|p| (10.0 * (p / top).max(1e-14).log10()) as f32).collect();
    let share = std::array::from_fn(|i| if total > 0 { (ones[i] as f64 * 100.0 / total as f64) as f32 } else { 0.0 });
    Some(Specx { curve, rate, bits, share })
}
