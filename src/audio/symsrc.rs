//! Thuộc: phát nhạc. Làm: nguồn âm dự phòng dùng symphonia trực tiếp (khi bộ giải mã của rodio báo lỗi / panic), có tua. Không làm: thiết bị âm thanh, hàng đợi (engine.rs, player.rs).
use rodio::{source::SeekError, Source};
use std::{path::Path, time::Duration};
use symphonia::core::{
    audio::SampleBuffer,
    codecs::{Decoder, DecoderOptions, CODEC_TYPE_NULL},
    errors::Error as SErr,
    formats::{FormatOptions, FormatReader, SeekMode, SeekTo},
    io::MediaSourceStream,
    meta::MetadataOptions,
    probe::Hint,
    units::Time,
};

pub struct SymSource {
    fmt: Box<dyn FormatReader>,
    dec: Box<dyn Decoder>,
    tid: u32,
    sb: Option<SampleBuffer<i16>>,
    buf: Vec<i16>,
    idx: usize,
    ch: u16,
    sr: u32,
    dur: Option<Duration>,
}

impl SymSource {
    /// Giải mã gói kế tiếp vào `buf`; false = hết bài / lỗi không cứu được.
    fn fill(&mut self) -> bool {
        loop {
            let pkt = match self.fmt.next_packet() { Ok(p) => p, Err(_) => return false };
            if pkt.track_id() != self.tid { continue; }
            match self.dec.decode(&pkt) {
                Ok(a) => {
                    let spec = *a.spec();
                    let need = a.capacity() * spec.channels.count();
                    if self.sb.as_ref().map_or(true, |s| s.capacity() < need) { self.sb = Some(SampleBuffer::new(a.capacity() as u64, spec)); }
                    if let Some(sb) = self.sb.as_mut() {
                        sb.copy_interleaved_ref(a);
                        self.buf.clear();
                        self.buf.extend_from_slice(sb.samples());
                    }
                    self.ch = spec.channels.count() as u16;
                    self.sr = spec.rate;
                    self.idx = 0;
                    if self.buf.is_empty() { continue; }
                    return true;
                }
                Err(SErr::DecodeError(_)) | Err(SErr::IoError(_)) => continue, // bỏ qua gói hỏng
                Err(_) => return false,
            }
        }
    }
}

impl Iterator for SymSource {
    type Item = i16;
    fn next(&mut self) -> Option<i16> {
        if self.idx >= self.buf.len() && !self.fill() { return None; }
        let v = self.buf[self.idx];
        self.idx += 1;
        Some(v)
    }
}

impl Source for SymSource {
    fn current_frame_len(&self) -> Option<usize> { None }
    fn channels(&self) -> u16 { self.ch.max(1) }
    fn sample_rate(&self) -> u32 { self.sr.max(1) }
    fn total_duration(&self) -> Option<Duration> { self.dur }
    fn try_seek(&mut self, pos: Duration) -> Result<(), SeekError> {
        let to = SeekTo::Time { time: Time::from(pos.as_secs_f64()), track_id: Some(self.tid) };
        match self.fmt.seek(SeekMode::Coarse, to) {
            Ok(_) => { self.dec.reset(); self.buf.clear(); self.idx = 0; Ok(()) }
            Err(_) => Err(SeekError::NotSupported { underlying_source: "SymSource" }),
        }
    }
}

pub fn open(p: &Path) -> Result<SymSource, String> {
    let f = crate::library::gdrive::open_media(p, false).map_err(|e| e.to_string())?;
    let mss = MediaSourceStream::new(f, Default::default());
    let mut hint = Hint::new();
    if let Some(e) = p.extension().and_then(|e| e.to_str()) { hint.with_extension(e); }
    let probed = symphonia::default::get_probe().format(&hint, mss, &FormatOptions::default(), &MetadataOptions::default()).map_err(|e| e.to_string())?;
    let fmt = probed.format;
    let (tid, params) = {
        let t = fmt.tracks().iter().find(|t| t.codec_params.codec != CODEC_TYPE_NULL).ok_or("không có luồng âm thanh")?;
        (t.id, t.codec_params.clone())
    };
    let dec = symphonia::default::get_codecs().make(&params, &DecoderOptions::default()).map_err(|e| e.to_string())?;
    let dur = match (params.n_frames, params.sample_rate) {
        (Some(n), Some(r)) if r > 0 => Some(Duration::from_secs_f64(n as f64 / r as f64)),
        _ => None,
    };
    let mut s = SymSource { fmt, dec, tid, sb: None, buf: vec![], idx: 0, ch: 2, sr: 44100, dur };
    if !s.fill() { return Err("không đọc được dữ liệu âm thanh".into()); }
    Ok(s)
}
