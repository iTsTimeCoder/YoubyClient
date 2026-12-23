//! الإعدادات والمسارات (نفس مجلد وملف نسخة Python)
use std::{fs, path::PathBuf};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Settings { pub username: String, pub version: String, pub max_ram: u64 }

impl Default for Settings {
    fn default() -> Self { Self { username: String::new(), version: "1.21.1".into(), max_ram: 0 } }
}

pub fn game_dir() -> anyhow::Result<PathBuf> {
    let var = if cfg!(windows) { "APPDATA" } else { "HOME" };
    let base = std::env::var_os(var).ok_or_else(|| anyhow::anyhow!("{var} is not set"))?;
    let base = PathBuf::from(base);
    let (dir, old) = (base.join(".youbyclient"), base.join(".mylauncher"));
    // Move data from the previous launcher once, so worlds and settings are kept
    if !dir.exists() && old.is_dir() { fs::rename(&old, &dir)?; }
    fs::create_dir_all(dir.join("logs"))?;
    Ok(dir)
}

impl Settings {
    pub fn load(dir: &std::path::Path) -> Self {
        fs::read_to_string(dir.join("launcher_config.json")).ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }
    pub fn save(&self, dir: &std::path::Path) -> anyhow::Result<()> {
        fs::write(dir.join("launcher_config.json"), serde_json::to_string_pretty(self)?)?;
        Ok(())
    }
}
