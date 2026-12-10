//! Thuộc: phát nhạc (Android). Làm: tự mở luồng ra cpal với bộ đệm nhỏ (~0,2 giây) và dừng / chạy được NGAY cả luồng (rodio không cho chạm vào luồng), để bấm Dừng / tua không còn phát trễ. Không làm: giải mã, lệnh phát (engine.rs).
use rodio::cpal::{self, traits::{DeviceTrait, HostTrait, StreamTrait}};
use rodio::{dynamic_mixer::{self, DynamicMixerController}, Sink};
use std::{cell::Cell, sync::Arc};

pub struct AOut { stream: cpal::Stream, mixer: Arc<DynamicMixerController<f32>>, held: Cell<bool> }

impl AOut {
    pub fn sink(&self) -> Sink { let (s, out) = Sink::new_idle(); self.mixer.add(out); s }
    /// true = đứng luồng tại chỗ (tiếng tắt ngay, phần đệm được giữ); false = chạy tiếp.
    pub fn hold(&self, on: bool) {
        if self.held.get() == on { return; }
        let ok = if on { self.stream.pause().is_ok() } else { self.stream.play().is_ok() };
        if ok { self.held.set(on); }
    }
    pub fn held(&self) -> bool { self.held.get() }
}

pub fn open() -> Result<AOut, String> {
    let dev = cpal::default_host().default_output_device().ok_or("không có thiết bị")?;
    let sup = dev.default_output_config().map_err(|e| e.to_string())?;
    let (ch, rate, fmt) = (sup.channels(), sup.sample_rate().0, sup.sample_format());
    // Thử bộ đệm nhỏ trước; máy không nhận thì dùng mặc định.
    let mut last = String::new();
    for size in [cpal::BufferSize::Fixed(rate / 5), cpal::BufferSize::Default] {
        let mut cfg = sup.config();
        cfg.buffer_size = size;
        let (mixer, mut rx) = dynamic_mixer::mixer::<f32>(ch, rate);
        let err = |e: cpal::StreamError| eprintln!("luồng âm thanh lỗi: {e}");
        let built = match fmt {
            cpal::SampleFormat::F32 => dev.build_output_stream::<f32, _, _>(&cfg, move |d, _| d.iter_mut().for_each(|x| *x = rx.next().unwrap_or(0.0)), err, None),
            cpal::SampleFormat::I16 => dev.build_output_stream::<i16, _, _>(&cfg, move |d, _| d.iter_mut().for_each(|x| *x = (rx.next().unwrap_or(0.0).clamp(-1.0, 1.0) * 32767.0) as i16), err, None),
            _ => return Err("định dạng không hỗ trợ".into()),
        };
        match built {
            Ok(stream) => match stream.play() { Ok(()) => return Ok(AOut { stream, mixer, held: Cell::new(false) }), Err(e) => last = e.to_string() },
            Err(e) => last = e.to_string(),
        }
    }
    Err(last)
}
