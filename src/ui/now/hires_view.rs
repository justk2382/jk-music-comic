//! Thuộc: trang Đang phát > tab Thông tin. Làm: thẻ "Xác thực Hi-Res" của bài đang phát: tự kiểm tra khi mở tab, phân tích sẵn bài đang phát, thông tin tệp, phổ trung bình, hiện kết luận tiếng Việt + chi tiết (toàn vẹn MD5, bit thật, cắt tần, dấu vết lossy); kết quả nhớ ra đĩa (library/hirescache.rs). Không làm: thuật toán (audio/hires, chép Mornye).
use crate::library::hirescache::{self, Sum};
use crate::ui::common::theme::Palette;
use egui::{RichText, Ui};
use std::{path::{Path, PathBuf}, sync::{atomic::{AtomicBool, AtomicU32, Ordering::Relaxed}, Mutex}};


#[derive(Default)]
struct St { path: Option<PathBuf>, res: Option<Sum>, busy: bool, wait: bool }
static ST: Mutex<Option<St>> = Mutex::new(None);
static FLY: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new()); // file đang được phân tích (tránh làm hai lần)
static CUR: Mutex<Option<PathBuf>> = Mutex::new(None); // bài đang phát đã được lo phân tích sẵn

fn flying(f: &Path) -> bool { FLY.lock().unwrap_or_else(|e| e.into_inner()).iter().any(|x| x == f) }

/// Bài vừa chuyển sang: phân tích sẵn ngầm (sau 3 giây nếu vẫn là bài này, bài đã nhớ thì bỏ qua) để mở tab Thông tin là có kết quả ngay.
pub fn prefetch(path: &Path, ctx: &egui::Context) {
    {
        let mut c = CUR.lock().unwrap_or_else(|e| e.into_inner());
        if c.as_deref() == Some(path) { return; }
        *c = Some(path.to_path_buf());
    }
    let Some(f) = real(path) else { return };
    if known(path, &f).is_some() { return; }
    let (p, ctx) = (path.to_path_buf(), ctx.clone());
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(3)); // bấm Next liên tục thì chỉ làm bài dừng lại cuối cùng
        if CUR.lock().unwrap_or_else(|e| e.into_inner()).as_deref() != Some(p.as_path()) { return; }
        { let mut g = FLY.lock().unwrap_or_else(|e| e.into_inner()); if g.contains(&f) { return; } g.push(f.clone()); }
        crate::platform::shell::low_priority();
        if hirescache::get(&f).is_none() { hirescache::put(&f, analyze(&f)); }
        FLY.lock().unwrap_or_else(|e| e.into_inner()).retain(|x| x != &f);
        ctx.request_repaint();
    });
}

/// Kết quả đã nhớ; điện thoại chưa có thì lấy kết quả PC gửi kèm danh mục.
fn known(p: &Path, f: &Path) -> Option<Sum> {
    if let Some(s) = hirescache::get(f) { return Some(s); }
    if !cfg!(target_os = "android") { return None; }
    let s = crate::library::musiccat::quality(p, std::fs::metadata(f).ok()?.len())?;
    hirescache::put(f, s.clone());
    Some(s)
}

static SEEN: AtomicU32 = AtomicU32::new(u32::MAX);
static PLAYING: AtomicBool = AtomicBool::new(false);
static SCAN: Mutex<String> = Mutex::new(String::new());
fn say(t: String) { *SCAN.lock().unwrap_or_else(|e| e.into_inner()) = t; }
/// Dòng trạng thái quét thư viện (hiện ở Cài đặt > Thư viện nhạc).
pub fn scan_status() -> String { SCAN.lock().unwrap_or_else(|e| e.into_inner()).clone() }
pub fn scan_again() { SEEN.store(u32::MAX, Relaxed); }

/// PC: phân tích MỘT lần mỗi bài chưa có kết quả (đã lưu thì bỏ qua), tạm nghỉ khi đang phát; xong thì gửi lại danh mục cho điện thoại.
pub fn background(ver: u32, playing: bool, list: impl FnOnce() -> Vec<PathBuf>) {
    PLAYING.store(playing, Relaxed);
    if cfg!(target_os = "android") || SEEN.swap(ver, Relaxed) == ver { return; }
    let list = list();
    std::thread::spawn(move || {
        crate::platform::shell::low_priority();
        let todo: Vec<PathBuf> = list.iter().filter_map(|p| real(p)).filter(|f| hirescache::get(f).is_none()).collect();
        let n = todo.len();
        for (i, f) in todo.into_iter().enumerate() {
            while PLAYING.load(Relaxed) && SEEN.load(Relaxed) == ver { say(format!("Đang chờ ngừng phát nhạc để quét tiếp: {i} / {n} bài")); std::thread::sleep(std::time::Duration::from_secs(2)); }
            if SEEN.load(Relaxed) != ver { return; }
            say(format!("Đang quét chất lượng: {i} / {n} bài"));
            if !flying(&f) && hirescache::get(&f).is_none() { hirescache::put(&f, analyze(&f)); }
            std::thread::sleep(std::time::Duration::from_millis(500));
        }
        say(if n == 0 { "Mọi bài đã có kết quả".into() } else { format!("Đã quét xong {n} bài") });
        if n > 0 { crate::library::musiccat::force(); }
    });
}

/// File thật trên máy (bài Drive đã lưu về cũng tính).
fn real(p: &Path) -> Option<PathBuf> {
    let s = p.to_string_lossy();
    match s.strip_prefix("gd:") {
        Some(x) => crate::library::offline::local(x.trim_start_matches('/').split('/').next()?),
        None => p.exists().then(|| p.to_path_buf()),
    }
}

fn analyze(path: &Path) -> Sum {
    let mut s = check(path);
    if let Ok(Some(l)) = std::panic::catch_unwind(|| crate::audio::loud::measure(path)) {
        hirescache::put_gram(path, &l.gram);
        s.tp = l.tp;
        if s.grade == "basic" { s.cutoff_hz = est_cut(&l.gram, l.rate); }
        (s.lufs, s.dur, s.gram_rate, s.ch) = (l.lufs, l.dur, l.rate, l.ch);
    }
    s
}

/// File không phải FLAC / WAV (ALAC, AAC, MP3...): chỉ đọc thông số khai báo (codec, tần số, bit), chưa kiểm tra sâu.
fn basic(path: &Path) -> Result<Sum, String> {
    use symphonia::core::{codecs::*, formats::FormatOptions, io::MediaSourceStream, meta::MetadataOptions, probe::Hint};
    let f = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut hint = Hint::new();
    if let Some(e) = path.extension().and_then(|e| e.to_str()) { hint.with_extension(e); }
    let p = symphonia::default::get_probe().format(&hint, MediaSourceStream::new(Box::new(f), Default::default()), &FormatOptions::default(), &MetadataOptions::default()).map_err(|e| e.to_string())?;
    let t = p.format.default_track().ok_or("Không đọc được thông tin âm thanh.")?;
    let c = &t.codec_params;
    let codec = if c.codec == CODEC_TYPE_ALAC { "ALAC" } else if c.codec == CODEC_TYPE_AAC { "AAC" } else if c.codec == CODEC_TYPE_MP3 { "MP3" } else if c.codec == CODEC_TYPE_VORBIS { "Vorbis" } else if c.codec == CODEC_TYPE_OPUS { "Opus" } else if c.codec == CODEC_TYPE_FLAC { "FLAC" } else { "" };
    let mut bits = c.bits_per_sample.or(c.bits_per_coded_sample).unwrap_or(0);
    if bits == 0 && codec == "ALAC" { if let Some(e) = c.extra_data.as_ref().filter(|e| e.len() >= 24) { let b = e[e.len() - 24 + 5] as u32; if matches!(b, 16 | 20 | 24 | 32) { bits = b; } } }
    let lossy = matches!(codec, "AAC" | "MP3" | "Vorbis" | "Opus");
    Ok(Sum { grade: "basic".into(), codec: codec.into(), rate: c.sample_rate.unwrap_or(0), bits, lossy: if lossy { "found".into() } else { String::new() }, lossy_family: if lossy { codec.into() } else { String::new() }, ..Default::default() })
}

/// Ước tính tần số cắt từ phổ đồ: dải cao nhất còn tín hiệu rõ so với nền (0 = không thấy điểm cắt).
fn est_cut(g: &[u8], rate: u32) -> f64 {
    let h = crate::audio::loud::H;
    if g.is_empty() || g.len() % h != 0 || rate == 0 { return 0.0; }
    let w = g.len() / h;
    let avg: Vec<f32> = (0..h).map(|y| (0..w).map(|x| g[x * h + y] as f32).sum::<f32>() / w as f32).collect();
    let lo = avg.iter().cloned().fold(f32::MAX, f32::min);
    let hi = avg.iter().cloned().fold(0.0, f32::max);
    if hi - lo < 20.0 { return 0.0; }
    let th = lo + (hi - lo) * 0.15;
    match (0..h).rev().find(|&y| avg[y] > th) { Some(y) if y + 1 < h => (y + 1) as f64 / h as f64 * rate as f64 / 2.0, _ => 0.0 }
}

fn check(path: &Path) -> Sum {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            use crate::audio::hires::{inspect_file, HiResCheckError, HiResCheckOptions};
            let f = std::fs::File::open(path).map_err(|e| e.to_string())?;
            match inspect_file(f, &path.to_string_lossy(), &HiResCheckOptions::default(), &|| Ok(())) {
                Ok(i) => { let (c, r) = (&i.check, &i.report); Ok(Sum { grade: r.grade.clone(), verdict: c.verdict.clone(), reason: c.reason.clone(), rate: c.declared_sample_rate, bits: c.declared_bit_depth, used_bits: r.bit_depth.used, res_bits: r.bit_depth.resolution_bits, bit_status: r.bit_depth.status.clone(), integrity: r.integrity.status.clone(), lowpass_hz: r.bandwidth.lowpass_hz, lowpass_class: r.bandwidth.lowpass_class.clone(), cutoff_hz: c.cutoff_frequency_hz, lossy: r.lossy.status.clone(), lossy_family: r.lossy.family.clone(), md5: r.integrity.computed_md5.clone(), score: r.lossy.score, step_hz: r.spectrum.step_hz, spec: r.spectrum.db.iter().map(|v| *v as f32).collect(), ..Default::default() }) }
                Err(HiResCheckError::Unsupported) => basic(path),
                Err(HiResCheckError::Failed(m)) => Err(m),
            }
        }));
        let s = match r { Ok(Ok(s)) => s, Ok(Err(e)) => Sum { err: e, ..Default::default() }, Err(_) => Sum { err: "Bộ kiểm tra bị lỗi với file này.".into(), ..Default::default() } };
        s
}

fn run(path: PathBuf, file: PathBuf, ctx: egui::Context) {
    std::thread::spawn(move || {
        crate::platform::shell::low_priority();
        FLY.lock().unwrap_or_else(|e| e.into_inner()).push(file.clone());
        let s = analyze(&file);
        hirescache::put(&file, s.clone()); // lỗi cũng nhớ, khỏi đọc lại
        FLY.lock().unwrap_or_else(|e| e.into_inner()).retain(|x| x != &file);
        if let Ok(mut g) = ST.lock() { if let Some(st) = g.as_mut() { if st.path.as_deref() == Some(path.as_path()) { st.res = Some(s); st.busy = false; } } }
        ctx.request_repaint();
    });
}

/// Vẽ thẻ cho bài `path` (None = chưa phát).
pub fn show(ui: &mut Ui, pal: &Palette, path: Option<&Path>) {
    let Some(path) = path else { return };
    let mut g = ST.lock().unwrap_or_else(|e| e.into_inner());
    let st = g.get_or_insert_with(St::default);
    let file = real(path);
    if st.path.as_deref() != Some(path) {
        *st = St { path: Some(path.to_path_buf()), res: file.as_deref().and_then(|f| known(path, f)), busy: false, wait: false };
        if st.res.is_none() { if let Some(f) = file.clone() { st.busy = true; if flying(&f) { st.wait = true; } else { run(path.to_path_buf(), f, ui.ctx().clone()); } } } // đang được phân tích sẵn thì chờ kết quả, không làm lại
    }
    let Some(f) = file else { ui.label(RichText::new("Bài chưa lưu về máy nên chưa phân tích được.").color(pal.dim)); return };
    if st.wait && st.res.is_none() { if let Some(r) = hirescache::get(&f) { st.res = Some(r); st.busy = false; st.wait = false; } else { ui.ctx().request_repaint_after(std::time::Duration::from_millis(500)); } }
    if st.busy { ui.horizontal(|ui| { ui.spinner(); ui.label(RichText::new("Đang đọc cả file...").color(pal.dim)); }); }
    if let Some(r) = st.res.as_ref() {
        if super::loud_view::show(ui, pal, &f, r) { st.busy = true; st.wait = false; st.res = None; run(path.to_path_buf(), f, ui.ctx().clone()); }
    }
}
