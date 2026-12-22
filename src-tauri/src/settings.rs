use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub locale: String,
    pub port_path: Option<String>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            locale: "ar".to_string(),
            port_path: None,
        }
    }
}

/// Returns `%APPDATA%\Wiiz` (or `WIIZ_DATA_DIR` when overridden for isolated tests), creating it if necessary.
pub fn data_dir() -> Result<PathBuf, String> {
    let dir = if let Some(custom) = std::env::var_os("WIIZ_DATA_DIR").filter(|v| !v.is_empty()) {
        PathBuf::from(custom)
    } else {
        let base =
            dirs::config_dir().ok_or_else(|| "Could not resolve AppData directory".to_string())?;
        base.join("Wiiz")
    };
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create Wiiz data directory: {e}"))?;
    Ok(dir)
}

pub fn installs_dir() -> Result<PathBuf, String> {
    let dir = data_dir()?.join("installs");
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create installs directory: {e}"))?;
    Ok(dir)
}

pub fn backups_dir(mod_id: &str) -> Result<PathBuf, String> {
    let dir = data_dir()?.join("backups").join(mod_id);
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create backups directory: {e}"))?;
    Ok(dir)
}

/// Port-isolated backup directory: `%APPDATA%\Wiiz\backups\<port_key>\<mod_id>`.
pub fn port_backups_dir(port_key: &str, mod_id: &str) -> Result<PathBuf, String> {
    let dir = data_dir()?.join("backups").join(port_key).join(mod_id);
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create port backups directory: {e}"))?;
    Ok(dir)
}

pub fn custom_fonts_dir() -> Result<PathBuf, String> {
    let dir = data_dir()?.join("custom-fonts");
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create custom fonts directory: {e}"))?;
    Ok(dir)
}

pub fn logs_dir() -> Result<PathBuf, String> {
    let dir = data_dir()?.join("logs");
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create logs directory: {e}"))?;
    Ok(dir)
}

pub fn cache_dir(mod_id: &str) -> Result<PathBuf, String> {
    let dir = data_dir()?.join("cache").join(mod_id);
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create cache directory: {e}"))?;
    Ok(dir)
}

fn settings_file() -> Result<PathBuf, String> {
    Ok(data_dir()?.join("settings.json"))
}

pub fn load_settings() -> AppSettings {
    let Ok(path) = settings_file() else {
        return AppSettings::default();
    };
    let Ok(raw) = fs::read_to_string(&path) else {
        return AppSettings::default();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

pub fn save_settings(settings: &AppSettings) -> Result<(), String> {
    let path = settings_file()?;
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(settings)
        .map_err(|e| format!("Failed to serialize settings: {e}"))?;
    fs::write(&tmp, json).map_err(|e| format!("Failed to write settings: {e}"))?;
    fs::rename(&tmp, &path).map_err(|e| format!("Failed to save settings: {e}"))?;
    Ok(())
}
