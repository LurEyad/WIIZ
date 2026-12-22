use crate::port::PortInfo;
use crate::settings::data_dir;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

/// User-customizable options for Wiiz Menu, mapped directly to its `settings.ini`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MenuConfig {
    pub language: String,
    pub menu_key: String,
    pub menu_x: f32,
    pub menu_width: f32,
    pub show_logo: bool,
    pub show_hints: bool,
    pub styled_headings: bool,
}

impl Default for MenuConfig {
    fn default() -> Self {
        Self {
            language: "ar-SA".to_string(),
            menu_key: "F4".to_string(),
            menu_x: 0.03,
            menu_width: 0.25,
            show_logo: false,
            show_hints: false,
            styled_headings: true,
        }
    }
}

pub fn settings_ini_path(port: &PortInfo) -> PathBuf {
    Path::new(&port.mods_dir)
        .join("WiizMenu")
        .join("settings.ini")
}

fn menu_prefs_path() -> Result<PathBuf, String> {
    Ok(data_dir()?.join("menu_prefs.json"))
}

pub fn load_saved_menu_prefs() -> Option<MenuConfig> {
    let path = menu_prefs_path().ok()?;
    let raw = fs::read_to_string(path).ok()?;
    serde_json::from_str::<MenuConfig>(&raw).ok()
}

pub fn save_menu_prefs(cfg: &MenuConfig) -> Result<(), String> {
    let path = menu_prefs_path()?;
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(cfg)
        .map_err(|e| format!("Failed to serialize menu prefs: {e}"))?;
    fs::write(&tmp, json).map_err(|e| format!("Failed to write menu prefs: {e}"))?;
    fs::rename(&tmp, &path).map_err(|e| format!("Failed to save menu prefs: {e}"))?;
    Ok(())
}

pub fn load_menu_config(port: &PortInfo) -> MenuConfig {
    let path = settings_ini_path(port);
    let Ok(raw) = fs::read_to_string(&path) else {
        return load_saved_menu_prefs().unwrap_or_default();
    };
    let mut cfg = MenuConfig::default();

    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with(';') {
            continue;
        }
        let Some((k, v)) = trimmed.split_once('=') else {
            continue;
        };
        let key = k.trim();
        let val = v.trim();
        match key {
            "language" if !val.is_empty() => cfg.language = val.to_string(),
            "menu_key" if !val.is_empty() => cfg.menu_key = val.to_string(),
            "menu_x" => {
                if let Ok(n) = val.parse::<f32>() {
                    cfg.menu_x = n;
                }
            }
            "menu_width" => {
                if let Ok(n) = val.parse::<f32>() {
                    cfg.menu_width = n;
                }
            }
            "show_logo" => cfg.show_logo = val == "1" || val.eq_ignore_ascii_case("true"),
            "show_hints" => cfg.show_hints = val == "1" || val.eq_ignore_ascii_case("true"),
            "pricedown_headings" => {
                cfg.styled_headings = val == "1" || val.eq_ignore_ascii_case("true")
            }
            _ => {}
        }
    }
    cfg
}

/// Updates only the edited keys in `<port>/mods/WiizMenu/settings.ini` while keeping
/// all comments and other menu settings intact.
pub fn write_menu_settings_ini(port: &PortInfo, cfg: &MenuConfig) -> Result<(), String> {
    let path = settings_ini_path(port);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create menu config folder: {e}"))?;
    }

    let mut updates: HashMap<&str, String> = HashMap::new();
    updates.insert("language", cfg.language.clone());
    updates.insert("menu_key", cfg.menu_key.clone());
    updates.insert("menu_x", format!("{:.4}", cfg.menu_x));
    updates.insert("menu_width", format!("{:.4}", cfg.menu_width));
    updates.insert("show_logo", if cfg.show_logo { "1" } else { "0" }.to_string());
    updates.insert("show_hints", if cfg.show_hints { "1" } else { "0" }.to_string());
    updates.insert(
        "pricedown_headings",
        if cfg.styled_headings { "1" } else { "0" }.to_string(),
    );

    let mut out_lines: Vec<String> = Vec::new();
    let mut seen = std::collections::HashSet::new();

    if let Ok(existing) = fs::read_to_string(&path) {
        for line in existing.lines() {
            let trimmed = line.trim();
            if !trimmed.is_empty() && !trimmed.starts_with('#') && !trimmed.starts_with(';') {
                if let Some((k, _)) = trimmed.split_once('=') {
                    let key = k.trim();
                    if let Some(new_val) = updates.get(key) {
                        out_lines.push(format!("{key}={new_val}"));
                        seen.insert(key.to_string());
                        continue;
                    }
                }
            }
            out_lines.push(line.to_string());
        }
    } else {
        out_lines.push("# Wiiz Menu configuration".to_string());
    }

    let ordered_keys = [
        "language",
        "menu_key",
        "menu_x",
        "menu_width",
        "show_logo",
        "show_hints",
        "pricedown_headings",
    ];
    for key in ordered_keys {
        if !seen.contains(key) {
            if let Some(val) = updates.get(key) {
                out_lines.push(format!("{key}={val}"));
            }
        }
    }

    let content = format!("{}\r\n", out_lines.join("\r\n"));
    let tmp = path.with_extension("ini.tmp");
    fs::write(&tmp, content).map_err(|e| format!("Failed to write menu config: {e}"))?;
    fs::rename(&tmp, &path).map_err(|e| format!("Failed to save menu config: {e}"))?;
    Ok(())
}

/// Saves menu customization preferences to AppData, and writes `settings.ini` inside the port
/// ONLY if Mod Menu is already installed there (never drops stray files before installation).
pub fn save_menu_config(port: &PortInfo, cfg: &MenuConfig) -> Result<(), String> {
    save_menu_prefs(cfg)?;
    let mods_dir = Path::new(&port.mods_dir);
    let menu_installed = mods_dir.join("WiizMenu.asi").is_file()
        || mods_dir.join("WiizMenu").is_dir();
    if menu_installed {
        write_menu_settings_ini(port, cfg)?;
    }
    Ok(())
}

