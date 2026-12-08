//! Thuộc: âm thanh (Trung tâm âm thanh + menu chuột phải). Làm: các việc đổi thiết bị, Crossfade, Gapless, ReplayGain, Equalizer, lưu vào cấu hình và báo cho Player. Không làm: vẽ UI, phát nhạc (player.rs).
use crate::core::config::Config;
use crate::player::Player;

pub fn set_device(cfg: &mut Config, p: &mut Player, name: &str) { cfg.device = name.to_string(); p.set_device(name); }
pub fn rg_cfg(cfg: &Config) -> crate::audio::dsp::RgCfg { crate::audio::dsp::RgCfg { on: cfg.replaygain, mode: cfg.rg_mode, target: cfg.rg_target, pre: cfg.rg_pre, clip: cfg.rg_clip } }
pub fn set_replaygain(cfg: &mut Config, p: &mut Player, on: bool) { cfg.replaygain = on; p.set_replaygain(rg_cfg(cfg)); }
/// Đổi chế độ / mục tiêu / pre-amp / chống vỡ (cfg đã sửa sẵn), báo cho bộ phát; áp dụng từ bài kế tiếp.
pub fn apply_rg(cfg: &Config, p: &Player) { p.set_replaygain(rg_cfg(cfg)); }
pub fn set_gapless(cfg: &mut Config, p: &mut Player, on: bool) { cfg.gapless = on; p.gapless = on; }
pub fn set_crossfeed(cfg: &mut Config, p: &Player, on: bool) { cfg.crossfeed = on; p.set_crossfeed(on); }
pub fn set_eq(cfg: &Config, p: &Player) { p.set_eq(cfg.eq_on, cfg.eq_gains, cfg.eq_pre); }

/// Bật / tắt Crossfade: tắt thì nhớ số giây để lần bật sau dùng lại.
pub fn set_crossfade(cfg: &mut Config, p: &mut Player, on: bool) {
    if on { cfg.crossfade = cfg.cf_len.clamp(1, 12); } else { if cfg.crossfade > 0 { cfg.cf_len = cfg.crossfade; } cfg.crossfade = 0; }
    p.crossfade = cfg.crossfade as f32;
}
pub fn set_crossfade_len(cfg: &mut Config, p: &mut Player, secs: u8) {
    let s = secs.clamp(1, 12); cfg.cf_len = s; cfg.crossfade = s; p.crossfade = s as f32;
}

/// Đổi chế độ đầu ra (0 Bit-Perfect, 1 Exclusive + DSP, 2 Shared). Bit-Perfect khóa DSP; áp dụng lại EQ / Crossfeed / ReplayGain / âm lượng ngay (ReplayGain từ bài kế tiếp).
pub fn set_mode(cfg: &mut Config, p: &mut Player, m: u8) {
    cfg.audio_mode = m.min(2); p.locked = cfg.audio_mode == 0;
    p.set_eq(cfg.eq_on, cfg.eq_gains, cfg.eq_pre); p.set_crossfeed(cfg.crossfeed); p.set_replaygain(rg_cfg(cfg));
    p.set_out_exclusive(cfg.audio_mode < 2);
    let v = p.volume; p.set_volume(v);
}
