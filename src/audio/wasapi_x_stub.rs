//! Thuộc: phát nhạc > đầu ra (hệ không phải Windows, ví dụ Android). Làm: thay chỗ wasapi_x.rs; `open` luôn báo lỗi để engine dùng đầu ra Shared (cpal). Không làm: phát âm thanh thật.
use rodio::Sink;

pub struct XOut { pub rate: u32, pub desc: String }

impl XOut {
    pub fn sink(&self) -> Sink { Sink::new_idle().0 }
}

pub fn open(_rate: u32) -> Result<XOut, String> { Err("WASAPI Exclusive chỉ có trên Windows".to_string()) }
