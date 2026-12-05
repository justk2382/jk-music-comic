//! Thuộc: cấu hình. Làm: đọc/ghi justk_rs.json. Không làm: giá trị mặc định (defaults.rs), vẽ UI.
use super::{defaults, paths};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Config {
    pub theme: String,
    pub ui_scale: f32,
    pub page: usize,
}
impl Default for Config {
    fn default() -> Self {
        Self { theme: defaults::THEME.into(), ui_scale: defaults::UI_SCALE, page: defaults::PAGE }
    }
}
impl Config {
    pub fn load() -> Self { Self::load_from(&paths::config_file()) }
    pub fn load_from(p: &Path) -> Self {
        std::fs::read_to_string(p).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
    }
    pub fn save(&self) { let _ = self.save_to(&paths::config_file()); }
    pub fn save_to(&self, p: &Path) -> std::io::Result<()> {
        if let Some(d) = p.parent() { std::fs::create_dir_all(d)?; }
        std::fs::write(p, serde_json::to_string_pretty(self).unwrap_or_default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip_and_default() {
        let p = std::env::temp_dir().join("justk_rs_test_cfg.json");
        let mut c = Config::default();
        c.theme = "toi".into();
        c.save_to(&p).unwrap();
        assert_eq!(Config::load_from(&p), c);
        std::fs::write(&p, "{hong").unwrap();
        assert_eq!(Config::load_from(&p), Config::default());
        let _ = std::fs::remove_file(&p);
    }
}
