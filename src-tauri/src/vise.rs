use crate::customize;
use crate::installer::{other_mods_protected_paths, ModStatusReport, OwnedFile, ProgressEvent, VerifyReport};
use crate::packages::{get_embedded_package, sha256_bytes, sha256_file};
use crate::port::{PortInfo, PortKind};
use crate::settings::{backups_dir, data_dir, installs_dir};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{Cursor, Read};
use std::path::{Component, Path, PathBuf};
use tauri::{AppHandle, Emitter};

pub const VISE_CORE_MOD_ID: &str = "wiiz-vise-core";
pub const HUSTLING_MOD_ID: &str = "wiiz-hustling";
pub const RENT_MOD_ID: &str = "wiiz-rent";
pub const CONTRACTOR_MOD_ID: &str = "wiiz-contractor";
pub const PANDAMART_MOD_ID: &str = "wiiz-pandamart";
pub const CHARACTER_EDITOR_MOD_ID: &str = "wiiz-character-editor";
pub const MAP_MOD_ID: &str = "wiiz-map";

/// All gameplay mods managed on top of the shared VISE Core runtime.
pub const VISE_GAMEPLAY_MOD_IDS: &[&str] = &[
    HUSTLING_MOD_ID,
    RENT_MOD_ID,
    CONTRACTOR_MOD_ID,
    PANDAMART_MOD_ID,
    CHARACTER_EDITOR_MOD_ID,
    MAP_MOD_ID,
];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RentConfig {
    pub language: String,      // "ar" | "en"
    pub gang_takeovers: bool,  // default true
    pub rent_multiplier: f64,  // 1.0 | 1.5 | 2.0 | 3.0
    pub editor_enabled: bool,  // default false (avoids F8 clash with WiizCars)
}

impl Default for RentConfig {
    fn default() -> Self {
        Self {
            language: "ar".to_string(),
            gang_takeovers: true,
            rent_multiplier: 1.0,
            editor_enabled: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContractorConfig {
    pub language: String,      // "ar" | "en"
    pub hud_enabled: bool,     // default true
    pub pay_to_buckme: bool,   // default true
    pub gps_route: bool,       // default true
    pub key_anywhere: String,  // default "F2"
}

impl Default for ContractorConfig {
    fn default() -> Self {
        Self {
            language: "ar".to_string(),
            hud_enabled: true,
            pay_to_buckme: true,
            gps_route: true,
            key_anywhere: "F2".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PandaMartConfig {
    pub language: String, // "ar" | "en"
}

impl Default for PandaMartConfig {
    fn default() -> Self {
        Self {
            language: "ar".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapConfig {
    pub language: String, // "ar" | "en"
    pub key_open: String, // default "N"
    pub key_mark: String, // default "J"
    pub key_gps: String,  // default "G"
    #[serde(default = "default_true")]
    pub pad_open: bool,   // default true (L1 + D-Pad Right)
    #[serde(default)]
    pub range_m: i32,     // 0 | 3000 | 1500 | 500
    #[serde(default = "default_true")]
    pub hide_found: bool, // default true
}

impl Default for MapConfig {
    fn default() -> Self {
        Self {
            language: "ar".to_string(),
            key_open: "N".to_string(),
            key_mark: "J".to_string(),
            key_gps: "G".to_string(),
            pad_open: true,
            range_m: 0,
            hide_found: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CharacterEditorConfig {
    pub language: String,   // "ar" | "en"
    pub editor_key: String, // "F5" | "F6" | "F7" | "F8" | "F9" | "F10" | "HOME" | "END"
    pub pad_open: String,   // "RB+RIGHT" | "LB+RIGHT" | "RB+DOWN" | "off"
    #[serde(default = "default_true")]
    pub hollow_fix: bool,   // default true (prevents missing face/head/body in story outfits)
    #[serde(default = "default_true")]
    pub ui3: bool,          // default true (modern 0.41 editor UI)
}

impl Default for CharacterEditorConfig {
    fn default() -> Self {
        Self {
            language: "ar".to_string(),
            editor_key: "F6".to_string(),
            pad_open: "R1+Right".to_string(),
            hollow_fix: true,
            ui3: true,
        }
    }
}

fn default_true() -> bool {
    true
}

fn default_false() -> bool {
    false
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HustlingConfig {
    pub language: String,      // "ar" | "en"
    pub key_menu: String,      // default "O" (close app / Ctrl+key toggle dealing)
    pub key_use: String,       // default "U" (select / Plug menu)
    pub key_yes: String,       // default "Y" (accept / hand over)
    pub key_no: String,        // default "N" (decline / cancel)
    pub key_later: String,     // default "H" (book for later)
    pub key_admin: String,     // default "F3" (test menu)
    pub admin_enabled: bool,   // default false
    pub wallpaper_enabled: bool, // default true
    #[serde(default = "default_false")]
    pub show_bag: bool,        // permanently off by default (no backpack/straps clashing with Wardrobe)
}

impl Default for HustlingConfig {
    fn default() -> Self {
        Self {
            language: "ar".to_string(),
            key_menu: "O".to_string(),
            key_use: "U".to_string(),
            key_yes: "Y".to_string(),
            key_no: "N".to_string(),
            key_later: "H".to_string(),
            key_admin: "F3".to_string(),
            admin_enabled: false,
            wallpaper_enabled: true,
            show_bag: false,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ViseConflictWarning {
    pub code: String,
    pub severity: String, // "info" | "warn" | "error"
    pub message_en: String,
    pub message_ar: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HustlingStateReport {
    pub status: ModStatusReport,
    pub config: HustlingConfig,
    pub vise_ready: bool,
    pub menu_key_in_use: String,
    pub conflicts: Vec<ViseConflictWarning>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ViseInstallRecord {
    mod_id: String,
    version: String,
    port_root: String,
    mods_dir: String,
    vise_root: String,
    owned_files: Vec<OwnedFile>,
    backups: HashMap<String, String>,
    #[serde(default)]
    neutralized_files: HashMap<String, String>,
    #[serde(default)]
    created_files: Vec<String>,
    #[serde(default)]
    shared_files: Vec<String>,
}

pub fn is_vise_mod(mod_id: &str) -> bool {
    VISE_GAMEPLAY_MOD_IDS.contains(&mod_id)
}

pub fn vise_root_for(port: &PortInfo) -> PathBuf {
    if let Some(ref dir) = port.loader_dir {
        PathBuf::from(dir)
    } else if port.kind == PortKind::Shadder {
        Path::new(&port.mods_dir)
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from(&port.root_path))
    } else {
        PathBuf::from(&port.root_path)
    }
}

pub fn port_supports_vise(port: &PortInfo) -> bool {
    port.valid
        && matches!(
            port.kind,
            PortKind::Vodka
                | PortKind::Tequila
                | PortKind::Darner
                | PortKind::Whiskey
                | PortKind::Larp
                | PortKind::LarpMoreBetter
                | PortKind::Shadder
                | PortKind::Nerr
                | PortKind::Bandaid
                | PortKind::Minixs
                | PortKind::Victory
                | PortKind::Mandy
                | PortKind::Kelvaroq
                | PortKind::Custom
        )
}

fn record_path_for(port: &PortInfo, mod_id: &str) -> Result<PathBuf, String> {
    Ok(installs_dir()?.join(format!("{}__{mod_id}.json", port.port_key)))
}

fn load_record(port: &PortInfo, mod_id: &str) -> Option<ViseInstallRecord> {
    let path = record_path_for(port, mod_id).ok()?;
    let raw = fs::read_to_string(path).ok()?;
    serde_json::from_str::<ViseInstallRecord>(&raw).ok()
}

fn save_record(port: &PortInfo, rec: &ViseInstallRecord) -> Result<(), String> {
    let path = record_path_for(port, &rec.mod_id)?;
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(rec)
        .map_err(|e| format!("Failed to serialize VISE record: {e}"))?;
    fs::write(&tmp, json).map_err(|e| format!("Failed to write VISE record: {e}"))?;
    fs::rename(&tmp, &path).map_err(|e| format!("Failed to commit VISE record: {e}"))?;
    Ok(())
}

fn hustling_prefs_path() -> Result<PathBuf, String> {
    Ok(data_dir()?.join("hustling_prefs.json"))
}

pub fn load_hustling_config() -> HustlingConfig {
    let Ok(path) = hustling_prefs_path() else {
        return HustlingConfig::default();
    };
    let Ok(raw) = fs::read_to_string(path) else {
        return HustlingConfig::default();
    };
    serde_json::from_str::<HustlingConfig>(&raw).unwrap_or_default()
}

pub fn save_hustling_prefs(cfg: &HustlingConfig) -> Result<(), String> {
    let path = hustling_prefs_path()?;
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(cfg)
        .map_err(|e| format!("Failed to serialize hustling prefs: {e}"))?;
    fs::write(&tmp, json).map_err(|e| format!("Failed to write hustling prefs: {e}"))?;
    fs::rename(&tmp, &path).map_err(|e| format!("Failed to save hustling prefs: {e}"))?;
    Ok(())
}

pub fn key_name_to_vk(name: &str) -> u32 {
    let up = name.trim().to_ascii_uppercase();
    if up.len() == 1 {
        let b = up.as_bytes()[0];
        if (b'A'..=b'Z').contains(&b) || (b'0'..=b'9').contains(&b) {
            return b as u32;
        }
    }
    match up.as_str() {
        "F1" => 0x70,
        "F2" => 0x71,
        "F3" => 0x72,
        "F4" => 0x73,
        "F5" => 0x74,
        "F6" => 0x75,
        "F7" => 0x76,
        "F8" => 0x77,
        "F9" => 0x78,
        "F10" => 0x79,
        "F11" => 0x7A,
        "F12" => 0x7B,
        "SPACE" => 0x20,
        "TAB" => 0x09,
        "ENTER" => 0x0D,
        "INSERT" => 0x2D,
        "DELETE" => 0x2E,
        "HOME" => 0x24,
        "END" => 0x23,
        "PAGEUP" => 0x21,
        "PAGEDOWN" => 0x22,
        "BACKSPACE" => 0x08,
        _ => 0x4F, // safe fallback: O
    }
}

pub fn render_hustling_cfg_luau(cfg: &HustlingConfig) -> String {
    let lang = if cfg.language.eq_ignore_ascii_case("en") {
        "en"
    } else {
        "ar"
    };
    let key_menu = key_name_to_vk(&cfg.key_menu);
    let key_use = key_name_to_vk(&cfg.key_use);
    let key_yes = key_name_to_vk(&cfg.key_yes);
    let key_no = key_name_to_vk(&cfg.key_no);
    let key_later = key_name_to_vk(&cfg.key_later);
    let key_admin = key_name_to_vk(&cfg.key_admin);
    let admin = if cfg.admin_enabled { "true" } else { "false" };
    let wallpaper = if cfg.wallpaper_enabled { "true" } else { "false" };
    let show_bag = "false";

    format!(
        "-- Managed by Wiiz Launcher (live hot-reloadable)\n\
return {{\n\
\tlang = \"{lang}\",\n\
\tkey_menu = 0x{key_menu:02X},\n\
\tkey_back = 0x{key_menu:02X},\n\
\tkey_dealing = 0x{key_menu:02X},\n\
\tkey_use = 0x{key_use:02X},\n\
\tkey_yes = 0x{key_yes:02X},\n\
\tkey_no = 0x{key_no:02X},\n\
\tkey_later = 0x{key_later:02X},\n\
\tkey_admin = 0x{key_admin:02X},\n\
\tadmin = {admin},\n\
\twallpaper = {wallpaper},\n\
\tshow_bag = {show_bag},\n\
}}\n"
    )
}

pub fn write_hustling_cfg(port: &PortInfo, cfg: &HustlingConfig) -> Result<PathBuf, String> {
    let lib_dir = vise_root_for(port).join("scripts").join("lib");
    fs::create_dir_all(&lib_dir)
        .map_err(|e| format!("Failed to create scripts/lib folder: {e}"))?;
    let cfg_path = lib_dir.join("wiiz_hustling_cfg.luau");
    fs::write(&cfg_path, render_hustling_cfg_luau(cfg))
        .map_err(|e| format!("Failed to write wiiz_hustling_cfg.luau: {e}"))?;
    Ok(cfg_path)
}

fn load_json_prefs<T: serde::de::DeserializeOwned + Default>(filename: &str) -> T {
    let Ok(dir) = data_dir() else {
        return T::default();
    };
    let Ok(raw) = fs::read_to_string(dir.join(filename)) else {
        return T::default();
    };
    serde_json::from_str::<T>(&raw).unwrap_or_default()
}

fn save_json_prefs<T: Serialize>(filename: &str, val: &T) -> Result<(), String> {
    let path = data_dir()?.join(filename);
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(val)
        .map_err(|e| format!("Failed to serialize {filename}: {e}"))?;
    fs::write(&tmp, json).map_err(|e| format!("Failed to write {filename}: {e}"))?;
    fs::rename(&tmp, &path).map_err(|e| format!("Failed to save {filename}: {e}"))?;
    Ok(())
}

pub fn load_rent_config() -> RentConfig {
    load_json_prefs("rent_prefs.json")
}
pub fn load_contractor_config() -> ContractorConfig {
    load_json_prefs("contractor_prefs.json")
}
pub fn load_pandamart_config() -> PandaMartConfig {
    load_json_prefs("pandamart_prefs.json")
}
pub fn load_character_editor_config() -> CharacterEditorConfig {
    load_json_prefs("wardrobe_prefs.json")
}
pub fn load_map_config() -> MapConfig {
    load_json_prefs("map_prefs.json")
}

#[allow(dead_code)]
pub fn character_editor_ini_path(port: &PortInfo) -> PathBuf {
    PathBuf::from(&port.mods_dir).join("WiizWardrobe.toml")
}

fn normalize_wardrobe_key(raw: &str) -> String {
    let up = raw.trim().to_ascii_uppercase();
    match up.as_str() {
        "F1" | "F2" | "F3" | "F4" | "F5" | "F6" | "F7" | "F8" | "F9" | "F10" | "F11" | "F12" => up,
        "HOME" => "Home".to_string(),
        "END" => "End".to_string(),
        "INSERT" => "Insert".to_string(),
        _ => "F6".to_string(),
    }
}

/// Removes legacy Character Editor (`modmee`) files when upgrading to or uninstalling Wiiz Wardrobe.
fn cleanup_legacy_modmee(port: &PortInfo) {
    let plugins_dir = vise_root_for(port).join("plugins");
    for old in [
        "modmee.asi",
        "modmee.ini",
        "modmee.log",
        "modmee_diagnostics.txt",
        "modmee_language.ar.tsv",
        "modmee_controls_default.txt",
        "modmee_controls_default_072b3ff4.txt",
        "modmee_people.txt",
        "modmee_src_shape.txt",
    ] {
        let p = plugins_dir.join(old);
        if p.is_file() {
            let _ = fs::remove_file(&p);
        }
    }
    let core_dir = plugins_dir.join("modmee_core");
    if core_dir.is_dir() {
        let _ = fs::remove_dir_all(&core_dir);
    }
}

fn normalize_wardrobe_pad(raw: &str) -> String {
    let t = raw.trim();
    if t.eq_ignore_ascii_case("off") || t.is_empty() {
        return "off".to_string();
    }
    match t.to_ascii_uppercase().as_str() {
        "VIEW+DPADDOWN" | "SHARE+DOWN" | "CREATE+DOWN" | "BACK+DOWN" => "View+DPadDown".to_string(),
        "RB+RIGHT" | "R1+RIGHT" => "R1+Right".to_string(),
        "LB+RIGHT" | "L1+RIGHT" => "L1+Right".to_string(),
        "RB+DOWN" | "R1+DOWN" => "R1+Down".to_string(),
        "L3+R3" => "L3+R3".to_string(),
        _ => "R1+Right".to_string(),
    }
}

/// Writes `<port.mods_dir>/WiizWardrobe.toml` with the user's chosen keyboard & controller shortcuts.
pub fn write_character_editor_ini(
    port: &PortInfo,
    cfg: &CharacterEditorConfig,
) -> Result<PathBuf, String> {
    let mods_dir = PathBuf::from(&port.mods_dir);
    fs::create_dir_all(&mods_dir)
        .map_err(|e| format!("Failed to create mods directory: {e}"))?;
    let toml_path = mods_dir.join("WiizWardrobe.toml");
    let menu_key = normalize_wardrobe_key(&cfg.editor_key);
    let pad_chord = normalize_wardrobe_pad(&cfg.pad_open);
    let pad_section = if pad_chord == "off" {
        "[viper]\npad_menu = false\n".to_string()
    } else {
        format!("[viper]\npad_menu = true\npad_menu_chord = \"{pad_chord}\"\npad_menu_hold_ms = 0\n")
    };
    let rendered = format!(
        "# Managed by Wiiz Launcher (Wiiz Wardrobe)\n\
{pad_section}\n\
[keys]\n\
menu = \"{menu_key}\"\n"
    );
    let tmp = toml_path.with_extension("toml.wiiz_tmp");
    fs::write(&tmp, rendered)
        .and_then(|_| fs::rename(&tmp, &toml_path))
        .map_err(|e| format!("Failed to write mods/WiizWardrobe.toml: {e}"))?;
    Ok(toml_path)
}

pub fn save_character_editor_settings(
    port: Option<&PortInfo>,
    cfg: &CharacterEditorConfig,
) -> Result<CharacterEditorConfig, String> {
    let mut norm = cfg.clone();
    norm.language = "ar".to_string();
    norm.editor_key = normalize_wardrobe_key(&cfg.editor_key);
    norm.pad_open = normalize_wardrobe_pad(&cfg.pad_open);
    save_json_prefs("wardrobe_prefs.json", &norm)?;
    if let Some(p) = port {
        if let Ok(st) = inspect_vise_mod_status(p, CHARACTER_EDITOR_MOD_ID) {
            if st.status == "installed" || st.status == "update_available" {
                write_character_editor_ini(p, &norm)?;
            }
        }
    }
    Ok(norm)
}

/// Removes `%LOCALAPPDATA%\WiizWardrobe` (runtime store, saved looks, settings & logs)
/// when Outfit Editor is uninstalled from the last port that had it installed.
fn cleanup_wardrobe_appdata_if_unused() {
    #[cfg(test)]
    {
        return;
    }
    #[cfg(not(test))]
    {
        if let Ok(dir) = installs_dir() {
            if let Ok(entries) = fs::read_dir(&dir) {
                let still_used = entries.flatten().any(|e| {
                    e.file_name()
                        .to_string_lossy()
                        .to_ascii_lowercase()
                        .ends_with(&format!("__{CHARACTER_EDITOR_MOD_ID}.json"))
                });
                if still_used {
                    return;
                }
            }
        }
        if let Some(local) = dirs::data_local_dir() {
            let dir = local.join("WiizWardrobe");
            if dir.is_dir() {
                let _ = fs::remove_dir_all(&dir);
            }
        }
    }
}

pub fn write_rent_cfg(port: &PortInfo, cfg: &RentConfig) -> Result<PathBuf, String> {
    let lib_dir = vise_root_for(port).join("scripts").join("lib");
    fs::create_dir_all(&lib_dir).map_err(|e| format!("Failed to create scripts/lib: {e}"))?;
    let lang = if cfg.language.eq_ignore_ascii_case("en") { "en" } else { "ar" };
    let mult = cfg.rent_multiplier.clamp(0.5, 5.0);
    let lua = format!(
        "-- Managed by Wiiz Launcher (Rent Mod settings)\n\
return {{\n\
\tlang = \"{lang}\",\n\
\tgang_takeovers = {},\n\
\trent_multiplier = {mult:.2},\n\
\teditor_enabled = {},\n\
}}\n",
        cfg.gang_takeovers, cfg.editor_enabled
    );
    let p = lib_dir.join("wiiz_rent_cfg.luau");
    fs::write(&p, lua).map_err(|e| format!("Failed to write wiiz_rent_cfg.luau: {e}"))?;
    Ok(p)
}

pub fn write_contractor_cfg(port: &PortInfo, cfg: &ContractorConfig) -> Result<PathBuf, String> {
    let lib_dir = vise_root_for(port).join("scripts").join("lib");
    fs::create_dir_all(&lib_dir).map_err(|e| format!("Failed to create scripts/lib: {e}"))?;
    let lang = if cfg.language.eq_ignore_ascii_case("en") { "en" } else { "ar" };
    let vk = key_name_to_vk(&cfg.key_anywhere);
    let lua = format!(
        "-- Managed by Wiiz Launcher (The Contractor settings)\n\
return {{\n\
\tlang = \"{lang}\",\n\
\thud = {},\n\
\tpay_to_buckme = {},\n\
\troute = {},\n\
\tkey_anywhere = 0x{vk:02X},\n\
}}\n",
        cfg.hud_enabled, cfg.pay_to_buckme, cfg.gps_route
    );
    let p = lib_dir.join("wiiz_contractor_cfg.luau");
    fs::write(&p, lua).map_err(|e| format!("Failed to write wiiz_contractor_cfg.luau: {e}"))?;
    Ok(p)
}

pub fn apply_pandamart_cfg(port: &PortInfo, cfg: &PandaMartConfig) -> Result<(), String> {
    let plugins_dir = vise_root_for(port).join("plugins");
    let lang_dir = plugins_dir.join("lang");
    fs::create_dir_all(&lang_dir).map_err(|e| format!("Failed to create plugins/lang: {e}"))?;
    let ini_path = plugins_dir.join("phonemod.ini");
    fs::write(
        &ini_path,
        "# Managed by Wiiz Launcher (Haraj & IKEA v8)\nLARP_PANDAMART_LANG=en-US\n",
    )
    .map_err(|e| format!("Failed to write plugins/phonemod.ini: {e}"))?;
    // Remove legacy DLL versions from mods/ so only the v8 plugin in plugins/phonemod.asi is ever loaded.
    // Never touch mods/phonemod-saves (v8 reads existing saves there automatically).
    let mods_dir = Path::new(&port.mods_dir);
    for old_file in [
        "phonemod-v6.5.dll",
        "phonemod-v6.6.dll",
        "phonemod-v6.7.dll",
        "phonemod-v7.dll",
        "phonemod.ini",
    ] {
        let p = mods_dir.join(old_file);
        if p.is_file() {
            let _ = fs::remove_file(&p);
        }
    }

    let active_tsv = lang_dir.join("en-US.tsv");
    let ar_tpl = lang_dir.join("wiiz_ar.tsv");
    if cfg.language.eq_ignore_ascii_case("en") {
        if active_tsv.is_file() {
            let _ = fs::remove_file(&active_tsv);
        }
    } else if ar_tpl.is_file() {
        fs::copy(&ar_tpl, &active_tsv)
            .map_err(|e| format!("Failed to enable Haraj Arabic catalog: {e}"))?;
    }
    Ok(())
}

pub fn save_rent_settings(port: Option<&PortInfo>, cfg: &RentConfig) -> Result<RentConfig, String> {
    save_json_prefs("rent_prefs.json", cfg)?;
    if let Some(p) = port {
        if let Ok(st) = inspect_vise_mod_status(p, RENT_MOD_ID) {
            if st.status == "installed" || st.status == "update_available" {
                write_rent_cfg(p, cfg)?;
            }
        }
    }
    Ok(cfg.clone())
}

pub fn save_contractor_settings(
    port: Option<&PortInfo>,
    cfg: &ContractorConfig,
) -> Result<ContractorConfig, String> {
    save_json_prefs("contractor_prefs.json", cfg)?;
    if let Some(p) = port {
        if let Ok(st) = inspect_vise_mod_status(p, CONTRACTOR_MOD_ID) {
            if st.status == "installed" || st.status == "update_available" {
                write_contractor_cfg(p, cfg)?;
            }
        }
    }
    Ok(cfg.clone())
}

pub fn save_pandamart_settings(
    port: Option<&PortInfo>,
    cfg: &PandaMartConfig,
) -> Result<PandaMartConfig, String> {
    save_json_prefs("pandamart_prefs.json", cfg)?;
    if let Some(p) = port {
        if let Ok(st) = inspect_vise_mod_status(p, PANDAMART_MOD_ID) {
            if st.status == "installed" || st.status == "update_available" {
                apply_pandamart_cfg(p, cfg)?;
            }
        }
    }
    Ok(cfg.clone())
}

pub fn write_map_cfg(port: &PortInfo, cfg: &MapConfig) -> Result<PathBuf, String> {
    let lib_dir = vise_root_for(port).join("scripts").join("lib");
    fs::create_dir_all(&lib_dir).map_err(|e| format!("Failed to create scripts/lib: {e}"))?;
    let lang = if cfg.language.eq_ignore_ascii_case("en") { "en" } else { "ar" };
    let vk_open = key_name_to_vk(&cfg.key_open);
    let vk_mark = key_name_to_vk(&cfg.key_mark);
    let vk_gps = key_name_to_vk(&cfg.key_gps);
    let range_m = match cfg.range_m {
        3000 | 1500 | 500 => cfg.range_m,
        _ => 0,
    };
    let lua = format!(
        "-- Managed by Wiiz Launcher (Wiiz Interactive Map settings)\n\
return {{\n\
\tlang = \"{lang}\",\n\
\tkey_open = 0x{vk_open:02X},\n\
\tkey_mark = 0x{vk_mark:02X},\n\
\tkey_gps = 0x{vk_gps:02X},\n\
\tpad_open = {},\n\
\trange_m = {range_m},\n\
\thide_found = {},\n\
}}\n",
        cfg.pad_open, cfg.hide_found
    );
    let p = lib_dir.join("wiiz_map_cfg.luau");
    fs::write(&p, lua).map_err(|e| format!("Failed to write wiiz_map_cfg.luau: {e}"))?;
    Ok(p)
}

pub fn save_map_settings(port: Option<&PortInfo>, cfg: &MapConfig) -> Result<MapConfig, String> {
    let mut norm = cfg.clone();
    norm.language = if cfg.language.eq_ignore_ascii_case("en") {
        "en".to_string()
    } else {
        "ar".to_string()
    };
    norm.range_m = match cfg.range_m {
        3000 | 1500 | 500 => cfg.range_m,
        _ => 0,
    };
    save_json_prefs("map_prefs.json", &norm)?;
    if let Some(p) = port {
        if let Ok(st) = inspect_vise_mod_status(p, MAP_MOD_ID) {
            if st.status == "installed" || st.status == "update_available" {
                write_map_cfg(p, &norm)?;
            }
        }
    }
    Ok(norm)
}

fn is_mutable_config_file(archive_path: &str) -> bool {
    archive_path.ends_with("_cfg.luau")
        || archive_path.eq_ignore_ascii_case("plugins/phonemod.ini")
        || archive_path.eq_ignore_ascii_case("plugins/lang/en-US.tsv")
        || archive_path.eq_ignore_ascii_case("mods/phonemod.ini")
        || archive_path.eq_ignore_ascii_case("mods/lang/en-US.tsv")
        || archive_path.eq_ignore_ascii_case("plugins/modmee.ini")
        || archive_path.eq_ignore_ascii_case("mods/WiizWardrobe.toml")
}

fn safe_join(base: &Path, rel: &str) -> Result<PathBuf, String> {
    let mut out = base.to_path_buf();
    for comp in Path::new(rel).components() {
        match comp {
            Component::Normal(part) => out.push(part),
            _ => return Err(format!("Unsafe archive path: {rel}")),
        }
    }
    Ok(out)
}

fn map_vise_target(port: &PortInfo, archive_path: &str) -> Result<PathBuf, String> {
    if let Some(rest) = archive_path.strip_prefix("mods/") {
        return safe_join(Path::new(&port.mods_dir), rest);
    }
    safe_join(&vise_root_for(port), archive_path)
}

fn backup_file_once(
    backup_root: &Path,
    target: &Path,
    rel_tag: &str,
    backups: &mut HashMap<String, String>,
) -> Result<(), String> {
    let key = target.to_string_lossy().to_string();
    if backups.contains_key(&key) || !target.is_file() {
        return Ok(());
    }
    let safe_name = rel_tag.replace(['/', '\\', ':'], "__");
    let bak = backup_root.join(safe_name);
    if let Some(parent) = bak.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Failed to create backup dir: {e}"))?;
    }
    fs::copy(target, &bak)
        .map_err(|e| format!("Failed to back up {}: {e}", target.display()))?;
    backups.insert(key, bak.to_string_lossy().to_string());
    Ok(())
}

fn write_atomic(target: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create folder {}: {e}", parent.display()))?;
    }
    let tmp = target.with_extension("wiiz_tmp");
    fs::write(&tmp, bytes)
        .and_then(|_| fs::rename(&tmp, target))
        .map_err(|e| {
            let _ = fs::remove_file(&tmp);
            format!(
                "Could not write {} (close the game if it is currently running): {e}",
                target.display()
            )
        })
}

fn rollback_written(
    written: &[PathBuf],
    session_backups: &HashMap<String, String>,
    previously_owned: &HashSet<String>,
) {
    for tp in written.iter().rev() {
        let k = tp.to_string_lossy().to_string();
        if let Some(bak) = session_backups.get(&k) {
            let bp = Path::new(bak);
            if bp.is_file() {
                if let Some(parent) = tp.parent() {
                    let _ = fs::create_dir_all(parent);
                }
                let _ = fs::copy(bp, tp);
                let _ = fs::remove_file(bp);
            }
        } else if !previously_owned.contains(&k.to_ascii_lowercase()) {
            let _ = fs::remove_file(tp);
        }
    }
}

fn write_merged_vise_ini(
    port: &PortInfo,
    backup_root: &Path,
    backups: &mut HashMap<String, String>,
    created_files: &mut Vec<String>,
) -> Result<(), String> {
    let ini_path = vise_root_for(port).join("vise.ini");
    let key = ini_path.to_string_lossy().to_string();
    let wiiz_created = created_files.iter().any(|p| p.eq_ignore_ascii_case(&key));
    if ini_path.is_file() && !wiiz_created {
        backup_file_once(backup_root, &ini_path, "vise.ini", backups)?;
    } else if !wiiz_created {
        created_files.push(key);
    }

    // Unified settings compatible with all Wiiz VISE mods (overlay ON for Arabic & HUD,
    // max_source_bytes raised for large scripts, live Luau watch ON for instant Wiiz customize).
    let content = "\
# Managed by Wiiz Launcher — unified VISE runtime config\n\
[vise]\n\
tick_hz = 60\n\
game_tick = frame\n\
log_level = info\n\
enable_overlay = true\n\
enable_luau_watch = true\n\
update_reminder = false\n\
max_source_bytes = 262144\n";

    write_atomic(&ini_path, content.as_bytes())
}

/// Ensures the shared Arabic-enabled VISE Core runtime is installed cleanly alongside
/// WiizMenu / WiizArabic / DLSS 5 / WiizCars with zero loader clashes.
pub fn ensure_vise_core_installed(port: &PortInfo) -> Result<(), String> {
    if !port_supports_vise(port) {
        return Err("Selected port does not support VISE script mods.".to_string());
    }
    crate::port::ensure_port_dirs(port)?;
    let pkg = get_embedded_package(VISE_CORE_MOD_ID)?;
    let existing = load_record(port, VISE_CORE_MOD_ID);
    let vise_root = vise_root_for(port);
    let backup_root = backups_dir(&format!("{}__{VISE_CORE_MOD_ID}", port.port_key))?;
    let protected = other_mods_protected_paths(port, VISE_CORE_MOD_ID);

    let mut backups = existing
        .as_ref()
        .map(|r| r.backups.clone())
        .unwrap_or_default();
    let mut neutralized = existing
        .as_ref()
        .map(|r| r.neutralized_files.clone())
        .unwrap_or_default();
    let mut created_files = existing
        .as_ref()
        .map(|r| r.created_files.clone())
        .unwrap_or_default();
    let previously_owned: HashSet<String> = existing
        .as_ref()
        .map(|r| {
            r.owned_files
                .iter()
                .map(|o| o.target_path.to_ascii_lowercase())
                .collect()
        })
        .unwrap_or_default();

    let mut archive = zip::ZipArchive::new(Cursor::new(pkg.payload_zip.as_ref()))
        .map_err(|e| format!("Corrupted embedded VISE core archive: {e}"))?;
    let mut owned_files = Vec::with_capacity(pkg.manifest.files.len());
    let shared_files: Vec<String> = Vec::new();
    let mut written_this_run: Vec<PathBuf> = Vec::new();
    let mut session_backups: HashMap<String, String> = HashMap::new();

    for entry in &pkg.manifest.files {
        let target = map_vise_target(port, &entry.archive_path)?;
        let target_key = target.to_string_lossy().to_string();
        let target_lc = target_key.to_ascii_lowercase();

        // CRITICAL COEXISTENCE RULE:
        // - On native-mods ports (`loader_dir.is_none()`, e.g. Darner / Victory / MiniXS / SHADDER),
        //   `mods/ViseLoader.dll` is loaded natively by the port, so NEVER drop `xinput1_4.dll`.
        // - If `xinput1_4.dll` already exists on disk and is NOT owned by VISE (for example,
        //   owned by WiizMenu / WiizArabic ViceHook loader), NEVER overwrite it. When the last
        //   ViceHook mod is uninstalled, `ensure_vise_loader_after_other_uninstall` automatically
        //   swaps in VISE's own `xinput1_4.dll` and adds it to `wiiz-vise-core.owned_files`.
        if entry.archive_path.eq_ignore_ascii_case("xinput1_4.dll")
            && (port.loader_dir.is_none()
                || protected.contains(&target_lc)
                || (target.is_file() && !previously_owned.contains(&target_lc)))
        {
            continue;
        }

        let step: Result<String, String> = (|| {
            let mut zf = archive
                .by_name(&entry.archive_path)
                .map_err(|_| format!("Missing {} in VISE core archive", entry.archive_path))?;
            let mut bytes = Vec::with_capacity(zf.size() as usize);
            zf.read_to_end(&mut bytes)
                .map_err(|e| format!("Failed reading {}: {e}", entry.archive_path))?;

            let digest = sha256_bytes(&bytes);
            if !digest.eq_ignore_ascii_case(&entry.sha256) {
                return Err(format!("Checksum mismatch for VISE file {}", entry.archive_path));
            }

            if target.is_file() && !previously_owned.contains(&target_lc) {
                let had = backups.contains_key(&target_key);
                backup_file_once(&backup_root, &target, &entry.archive_path, &mut backups)?;
                if !had {
                    if let Some(b) = backups.get(&target_key) {
                        session_backups.insert(target_key.clone(), b.clone());
                    }
                }
            }

            write_atomic(&target, &bytes)?;
            Ok(digest)
        })();

        match step {
            Ok(digest) => {
                written_this_run.push(target);
                owned_files.push(OwnedFile {
                    archive_path: entry.archive_path.clone(),
                    target_path: target_key,
                    sha256: digest,
                });
            }
            Err(err) => {
                rollback_written(&written_this_run, &session_backups, &previously_owned);
                return Err(err);
            }
        }
    }

    // Automatically neutralize known conflicting VISE plugins if the user had installed
    // stock VISE manually earlier:
    // - `plugins/vise-mnk.asi`: creates a fake virtual controller that breaks real gamepads in VICEHUSTLING.
    // - `plugins/vise-menu.asi`: VISE's built-in trainer menu that conflicts with Wiiz Menu.
    for bad_rel in ["plugins/vise-mnk.asi", "plugins/vise-menu.asi"] {
        let bad_path = vise_root.join(bad_rel);
        if bad_path.is_file() {
            let key = bad_path.to_string_lossy().to_string();
            let bak = backup_root.join(format!(
                "neutralized__{}",
                bad_rel.replace(['/', '\\'], "__")
            ));
            if let Some(parent) = bak.parent() {
                let _ = fs::create_dir_all(parent);
            }
            if !bak.is_file() {
                let _ = fs::copy(&bad_path, &bak);
            }
            if fs::remove_file(&bad_path).is_ok() {
                neutralized.insert(key, bak.to_string_lossy().to_string());
            }
        }
    }

    // Remove legacy Ayla interactive map test plugin if present from an older local build.
    let ayla_asi = vise_root.join("plugins").join("Ayla.asi");
    if ayla_asi.is_file() {
        let _ = fs::remove_file(&ayla_asi);
    }
    let ayla_dir = vise_root.join("plugins").join("Ayla");
    if ayla_dir.is_dir() {
        let _ = fs::remove_dir_all(&ayla_dir);
    }

    if let Err(e) = write_merged_vise_ini(port, &backup_root, &mut backups, &mut created_files) {
        rollback_written(&written_this_run, &session_backups, &previously_owned);
        return Err(e);
    }

    // Ensure port-level mod loading (`DARNER_MODS=1` / `LARP_NO_MODS=0`) via centralized config manager.
    if let Err(e) = crate::installer::ensure_port_mods_enabled(port) {
        rollback_written(&written_this_run, &session_backups, &previously_owned);
        return Err(e);
    }

    // Clean up any stale files owned by an older version of wiiz-vise-core.
    if let Some(ref prev_rec) = existing {
        let new_set: HashSet<String> = owned_files
            .iter()
            .map(|f| f.target_path.to_ascii_lowercase())
            .collect();
        let mut stale = Vec::new();
        for old_f in &prev_rec.owned_files {
            let lc = old_f.target_path.to_ascii_lowercase();
            if !new_set.contains(&lc) && !protected.contains(&lc) {
                let p = PathBuf::from(&old_f.target_path);
                if p.is_file() {
                    let _ = fs::remove_file(&p);
                }
                stale.push(p);
            }
        }
        if !stale.is_empty() {
            prune_empty_dirs(&stale, &vise_root);
            prune_empty_dirs(&stale, Path::new(&port.mods_dir));
        }
    }

    let rec = ViseInstallRecord {
        mod_id: VISE_CORE_MOD_ID.to_string(),
        version: pkg.manifest.version,
        port_root: port.root_path.clone(),
        mods_dir: port.mods_dir.clone(),
        vise_root: vise_root.to_string_lossy().to_string(),
        owned_files,
        backups,
        neutralized_files: neutralized,
        created_files,
        shared_files,
    };
    save_record(port, &rec)?;
    Ok(())
}

/// Called after another non-VISE mod (e.g. Wiiz Menu or Localization) is uninstalled.
/// If VISE Core is still active on a loader port (`VODKA` / `Tequila` / `LARP`) and
/// `xinput1_4.dll` was just removed, immediately deploys VISE's `xinput1_4.dll` so
/// remaining VISE mods keep working seamlessly.
pub(crate) fn ensure_vise_loader_after_other_uninstall(port: &PortInfo) -> Result<(), String> {
    let Some(ref loader_dir) = port.loader_dir else {
        return Ok(());
    };
    let Some(mut rec) = load_record(port, VISE_CORE_MOD_ID) else {
        return Ok(());
    };
    let xi_path = Path::new(loader_dir).join("xinput1_4.dll");
    if xi_path.is_file() {
        return Ok(());
    }
    let pkg = get_embedded_package(VISE_CORE_MOD_ID)?;
    let Some(entry) = pkg
        .manifest
        .files
        .iter()
        .find(|e| e.archive_path.eq_ignore_ascii_case("xinput1_4.dll"))
    else {
        return Ok(());
    };
    let mut archive = zip::ZipArchive::new(Cursor::new(pkg.payload_zip.as_ref()))
        .map_err(|e| format!("Corrupted VISE core archive: {e}"))?;
    let mut zf = archive
        .by_name(&entry.archive_path)
        .map_err(|_| "Missing xinput1_4.dll in VISE core archive".to_string())?;
    let mut bytes = Vec::with_capacity(zf.size() as usize);
    zf.read_to_end(&mut bytes)
        .map_err(|e| format!("Failed reading xinput1_4.dll: {e}"))?;
    let digest = sha256_bytes(&bytes);
    if !digest.eq_ignore_ascii_case(&entry.sha256) {
        return Err("Checksum mismatch for VISE xinput1_4.dll".to_string());
    }
    write_atomic(&xi_path, &bytes)?;
    let xi_str = xi_path.to_string_lossy().to_string();
    if !rec
        .owned_files
        .iter()
        .any(|f| f.target_path.eq_ignore_ascii_case(&xi_str))
    {
        rec.owned_files.push(OwnedFile {
            archive_path: entry.archive_path.clone(),
            target_path: xi_str.clone(),
            sha256: digest,
        });
    }
    rec.shared_files
        .retain(|p| !p.eq_ignore_ascii_case(&xi_str));
    save_record(port, &rec)?;
    Ok(())
}

fn any_other_vise_mod_installed(port: &PortInfo, exclude_mod_id: &str) -> bool {
    VISE_GAMEPLAY_MOD_IDS
        .iter()
        .filter(|&&id| id != exclude_mod_id)
        .any(|&id| load_record(port, id).is_some())
}

fn prune_empty_dirs(paths: &[PathBuf], stop_root: &Path) {
    let mut dirs: Vec<PathBuf> = Vec::new();
    for p in paths {
        let Some(mut cur) = p.parent() else {
            continue;
        };
        while cur != stop_root && cur.starts_with(stop_root) {
            dirs.push(cur.to_path_buf());
            match cur.parent() {
                Some(next) => cur = next,
                None => break,
            }
        }
    }
    dirs.sort_by_key(|d| std::cmp::Reverse(d.components().count()));
    dirs.dedup();
    for d in dirs {
        if let Ok(mut it) = fs::read_dir(&d) {
            if it.next().is_none() {
                let _ = fs::remove_dir(&d);
            }
        }
    }
}

pub(crate) fn uninstall_vise_core_if_unused(port: &PortInfo, exclude_mod_id: &str) -> Result<(), String> {
    if any_other_vise_mod_installed(port, exclude_mod_id) {
        return Ok(());
    }
    let Some(rec) = load_record(port, VISE_CORE_MOD_ID) else {
        return Ok(());
    };
    let protected = other_mods_protected_paths(port, VISE_CORE_MOD_ID);
    let mut touched = Vec::new();

    for owned in &rec.owned_files {
        let tp = PathBuf::from(&owned.target_path);
        let lc = owned.target_path.to_ascii_lowercase();
        if protected.contains(&lc) {
            continue;
        }
        if let Some(bak) = rec.backups.get(&owned.target_path) {
            let bp = Path::new(bak);
            if bp.is_file() {
                if let Some(parent) = tp.parent() {
                    let _ = fs::create_dir_all(parent);
                }
                let _ = fs::copy(bp, &tp);
                let _ = fs::remove_file(bp);
                continue;
            }
        }
        if tp.is_file() {
            let _ = fs::remove_file(&tp);
            touched.push(tp);
        }
    }

    // Restore vise.ini backup or remove Wiiz-created vise.ini
    let vise_root = PathBuf::from(&rec.vise_root);
    let ini_path = vise_root.join("vise.ini");
    let ini_key = ini_path.to_string_lossy().to_string();
    if let Some(bak) = rec.backups.get(&ini_key) {
        let bp = Path::new(bak);
        if bp.is_file() {
            let _ = fs::copy(bp, &ini_path);
            let _ = fs::remove_file(bp);
        }
    } else if rec
        .created_files
        .iter()
        .any(|p| p.eq_ignore_ascii_case(&ini_key))
        && ini_path.is_file()
    {
        let _ = fs::remove_file(&ini_path);
        touched.push(ini_path);
    }

    // Remove Wiiz-generated phone folder config and VISE runtime logs when VISE Core is fully removed
    let folder_cfg = vise_root.join("scripts").join("lib").join("wiiz_folder_cfg.luau");
    if folder_cfg.is_file() {
        let _ = fs::remove_file(&folder_cfg);
        touched.push(folder_cfg);
    }
    for log_name in ["vise.log", "vise_core.log", "vise.old.log"] {
        let lp = vise_root.join(log_name);
        if lp.is_file() {
            let _ = fs::remove_file(&lp);
            touched.push(lp);
        }
    }

    // Restore any legacy darner-settings.txt / Play-*.cmd backups if no other mods remain
    let others_remain =
        crate::installer::any_other_mod_installed_on_port(port, &[VISE_CORE_MOD_ID, exclude_mod_id]);
    if !others_remain {
        for (target_str, bak_str) in &rec.backups {
            let lc = target_str.to_ascii_lowercase();
            if lc.ends_with("darner-settings.txt") || lc.ends_with(".cmd") || lc.ends_with(".bat") {
                let bp = Path::new(bak_str);
                let tp = Path::new(target_str);
                if bp.is_file() {
                    let _ = fs::copy(bp, tp);
                    let _ = fs::remove_file(bp);
                }
            }
        }
        for created in &rec.created_files {
            if created.to_ascii_lowercase().ends_with("darner-settings.txt") {
                let p = Path::new(created);
                if p.is_file() {
                    let _ = fs::remove_file(p);
                }
            }
        }
    }

    // Restore any neutralized files (e.g. pre-existing user vise-mnk.asi / vise-menu.asi)
    for (orig, bak) in &rec.neutralized_files {
        let bp = Path::new(bak);
        let op = Path::new(orig);
        if bp.is_file() && !op.is_file() {
            if let Some(parent) = op.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let _ = fs::copy(bp, op);
            let _ = fs::remove_file(bp);
        }
    }

    prune_empty_dirs(&touched, &vise_root);
    prune_empty_dirs(&touched, Path::new(&rec.mods_dir));
    if let Ok(rp) = record_path_for(port, VISE_CORE_MOD_ID) {
        let _ = fs::remove_file(rp);
    }
    if let Ok(bdir) = backups_dir(&format!("{}__{VISE_CORE_MOD_ID}", port.port_key)) {
        let _ = fs::remove_dir_all(bdir);
    }
    let _ = crate::installer::maybe_restore_port_mods_config(
        port,
        &[VISE_CORE_MOD_ID, exclude_mod_id],
    );
    Ok(())
}

pub fn inspect_vise_mod_status(port: &PortInfo, mod_id: &str) -> Result<ModStatusReport, String> {
    let pkg = get_embedded_package(mod_id)?;
    let rec = load_record(port, mod_id);
    let mut total = 0usize;
    let mut present = 0usize;
    for entry in &pkg.manifest.files {
        if is_mutable_config_file(&entry.archive_path) {
            continue;
        }
        total += 1;
        if let Ok(target) = map_vise_target(port, &entry.archive_path) {
            if target.is_file() {
                present += 1;
            }
        }
    }

    let vise_root = vise_root_for(port);
    let loader_ready = port
        .loader_dir
        .as_deref()
        .map(|ld| Path::new(ld).join("xinput1_4.dll").is_file())
        .unwrap_or(true);
    let core_ready = vise_root.join("vise_core.dll").is_file()
        && vise_root.join("plugins").join("vise-luau.asi").is_file()
        && Path::new(&port.mods_dir).join("ViseLoader.dll").is_file()
        && loader_ready;

    let mut status = if present == 0 && rec.is_none() {
        "not_installed"
    } else if present == 0 {
        "not_installed"
    } else if present == total && core_ready {
        "installed"
    } else {
        "broken"
    };

    let core_outdated = load_record(port, VISE_CORE_MOD_ID)
        .zip(get_embedded_package(VISE_CORE_MOD_ID).ok())
        .is_some_and(|(r, p)| r.version != p.manifest.version);

    let mod_outdated = rec
        .as_ref()
        .is_some_and(|r| r.version != pkg.manifest.version);

    // If an embedded update added new files to this VISE mod, existing intact installs
    // should show "update_available" instead of red "broken".
    let prev_owned_intact = rec.as_ref().is_some_and(|r| {
        !r.owned_files.is_empty()
            && r.owned_files
                .iter()
                .all(|f| is_mutable_config_file(&f.archive_path) || Path::new(&f.target_path).is_file())
    });

    if (status == "installed" || (status == "broken" && core_ready && prev_owned_intact))
        && (mod_outdated || core_outdated)
    {
        status = "update_available";
    }

    Ok(ModStatusReport {
        mod_id: mod_id.to_string(),
        status: status.to_string(),
        installed_version: if status == "not_installed" {
            None
        } else {
            Some(
                rec.as_ref()
                    .map(|r| r.version.clone())
                    .unwrap_or_else(|| pkg.manifest.version.clone()),
            )
        },
        managed_by_wiiz: rec.is_some(),
        file_count: total,
        present_count: if status == "not_installed" { 0 } else { present },
    })
}

pub fn verify_vise_mod(port: &PortInfo, mod_id: &str) -> Result<VerifyReport, String> {
    let pkg = get_embedded_package(mod_id)?;
    let mut total = 0usize;
    let mut ok = 0usize;
    let mut missing = 0usize;
    let mut modified = 0usize;

    for entry in &pkg.manifest.files {
        if is_mutable_config_file(&entry.archive_path) {
            continue;
        }
        total += 1;
        let target = map_vise_target(port, &entry.archive_path)?;
        if !target.is_file() {
            missing += 1;
            continue;
        }
        match sha256_file(&target) {
            Ok(hash) if hash.eq_ignore_ascii_case(&entry.sha256) => ok += 1,
            _ => modified += 1,
        }
    }

    // Also verify critical shared VISE Core runtime files so damaged core DLLs are caught immediately.
    if let Ok(core_pkg) = get_embedded_package(VISE_CORE_MOD_ID) {
        let critical_core = [
            "vise_core.dll",
            "mods/ViseLoader.dll",
            "plugins/vise-luau.asi",
            "plugins/vise-textures.asi",
            "plugins/vise-vfs.asi",
            "scripts/wiiz_hud_renderer.luau",
        ];
        for entry in &core_pkg.manifest.files {
            if !critical_core
                .iter()
                .any(|c| entry.archive_path.eq_ignore_ascii_case(c))
            {
                continue;
            }
            total += 1;
            let target = map_vise_target(port, &entry.archive_path)?;
            if !target.is_file() {
                missing += 1;
                continue;
            }
            match sha256_file(&target) {
                Ok(hash) if hash.eq_ignore_ascii_case(&entry.sha256) => ok += 1,
                _ => modified += 1,
            }
        }
    }

    Ok(VerifyReport {
        mod_id: mod_id.to_string(),
        total,
        ok,
        missing,
        modified,
        intact: missing == 0 && modified == 0,
    })
}

pub fn detect_hustling_conflicts(port: &PortInfo, cfg: &HustlingConfig) -> Vec<ViseConflictWarning> {
    let mut out = Vec::new();
    if !port_supports_vise(port) {
        out.push(ViseConflictWarning {
            code: "unsupported_port".to_string(),
            severity: "error".to_string(),
            message_en: "This port layout does not support VISE script mods. Use VODKA, Darner, WHISKEY, LARP, or VICTORY.".to_string(),
            message_ar: "هذا البورت لا يدعم محرك VISE. استخدم VODKA أو Darner أو WHISKEY أو LARP أو VICTORY.".to_string(),
        });
    }

    let menu_cfg = customize::load_menu_config(port);
    let menu_key = menu_cfg.menu_key.trim().to_ascii_uppercase();
    let keys = [
        ("keyMenu", &cfg.key_menu),
        ("keyUse", &cfg.key_use),
        ("keyYes", &cfg.key_yes),
        ("keyNo", &cfg.key_no),
        ("keyLater", &cfg.key_later),
        ("keyAdmin", &cfg.key_admin),
    ];

    for (_, val) in &keys {
        let k = val.trim().to_ascii_uppercase();
        if k == menu_key {
            out.push(ViseConflictWarning {
                code: "menu_key_conflict".to_string(),
                severity: "warn".to_string(),
                message_en: format!("Key {k} matches Wiiz Menu's open key ({menu_key}). Change one of them to avoid overlap."),
                message_ar: format!("الزر {k} مطابق لزر فتح المنيو ({menu_key}). غيّر أحدهما لتجنب التعارض."),
            });
            break;
        }
        if k == "INSERT" {
            out.push(ViseConflictWarning {
                code: "dlss5_key_conflict".to_string(),
                severity: "warn".to_string(),
                message_en: "Key Insert is used by DLSS 5 overlay. Pick another key to avoid overlap.".to_string(),
                message_ar: "زر Insert مستخدم لفتح قائمة DLSS 5. اختر زراً آخر لتجنب التعارض.".to_string(),
            });
            break;
        }
    }

    // Check if user manually dropped vise-mnk.asi
    let mnk = vise_root_for(port).join("plugins").join("vise-mnk.asi");
    if mnk.is_file() {
        out.push(ViseConflictWarning {
            code: "vise_mnk_detected".to_string(),
            severity: "info".to_string(),
            message_en: "Found plugins/vise-mnk.asi (virtual gamepad plugin that breaks real controllers). Wiiz will safely disable it on install.".to_string(),
            message_ar: "تم رصد ملف vise-mnk.asi (إضافة الكنترولر الوهمي التي تعطل اليد الحقيقية). سيقوم Wiiz بتعطيلها تلقائياً عند التثبيت.".to_string(),
        });
    }

    out
}

pub fn get_hustling_state(port: Option<&PortInfo>) -> HustlingStateReport {
    let cfg = load_hustling_config();
    if let Some(p) = port {
        let status = inspect_vise_mod_status(p, HUSTLING_MOD_ID).unwrap_or(ModStatusReport {
            mod_id: HUSTLING_MOD_ID.to_string(),
            status: "not_installed".to_string(),
            installed_version: None,
            managed_by_wiiz: false,
            file_count: 0,
            present_count: 0,
        });
        let vise_ready = vise_root_for(p).join("vise_core.dll").is_file()
            && vise_root_for(p).join("plugins").join("vise-luau.asi").is_file();
        let menu_key = customize::load_menu_config(p).menu_key;
        let conflicts = detect_hustling_conflicts(p, &cfg);
        HustlingStateReport {
            status,
            config: cfg,
            vise_ready,
            menu_key_in_use: menu_key,
            conflicts,
        }
    } else {
        HustlingStateReport {
            status: ModStatusReport {
                mod_id: HUSTLING_MOD_ID.to_string(),
                status: "not_installed".to_string(),
                installed_version: None,
                managed_by_wiiz: false,
                file_count: 0,
                present_count: 0,
            },
            config: cfg,
            vise_ready: false,
            menu_key_in_use: "F4".to_string(),
            conflicts: Vec::new(),
        }
    }
}

pub fn save_hustling_settings(
    port: Option<&PortInfo>,
    cfg: &HustlingConfig,
) -> Result<HustlingStateReport, String> {
    save_hustling_prefs(cfg)?;
    if let Some(p) = port {
        if let Ok(st) = inspect_vise_mod_status(p, HUSTLING_MOD_ID) {
            if st.status == "installed" || st.status == "update_available" {
                let _ = write_hustling_cfg(p, cfg)?;
            }
        }
    }
    Ok(get_hustling_state(port))
}

pub fn install_vise_mod(
    app: Option<&AppHandle>,
    port: &PortInfo,
    mod_id: &str,
) -> Result<ModStatusReport, String> {
    if !port_supports_vise(port) {
        return Err("Selected port does not support VISE script mods.".to_string());
    }

    // Step 1: Ensure shared VISE Core + Arabic engine is installed cleanly first.
    ensure_vise_core_installed(port)?;

    let pkg = get_embedded_package(mod_id)?;
    let existing = load_record(port, mod_id);
    let backup_root = backups_dir(&format!("{}__{mod_id}", port.port_key))?;
    let mut backups = existing
        .as_ref()
        .map(|r| r.backups.clone())
        .unwrap_or_default();
    let mut created_files = existing
        .as_ref()
        .map(|r| r.created_files.clone())
        .unwrap_or_default();
    let previously_owned: HashSet<String> = existing
        .as_ref()
        .map(|r| {
            r.owned_files
                .iter()
                .map(|o| o.target_path.to_ascii_lowercase())
                .collect()
        })
        .unwrap_or_default();

    let mut archive = zip::ZipArchive::new(Cursor::new(pkg.payload_zip.as_ref()))
        .map_err(|e| format!("Corrupted embedded archive for {mod_id}: {e}"))?;

    let total = pkg.manifest.files.len().max(1);
    let mut owned_files = Vec::with_capacity(pkg.manifest.files.len());
    let mut written_this_run: Vec<PathBuf> = Vec::new();
    let mut session_backups: HashMap<String, String> = HashMap::new();

    for (idx, entry) in pkg.manifest.files.iter().enumerate() {
        let target = map_vise_target(port, &entry.archive_path)?;
        let target_key = target.to_string_lossy().to_string();
        let target_lc = target_key.to_ascii_lowercase();

        let write_result: Result<String, String> = (|| {
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("Failed to create dir {}: {e}", parent.display()))?;
            }
            let mut zf = archive
                .by_name(&entry.archive_path)
                .map_err(|_| format!("Missing {} in {mod_id} package", entry.archive_path))?;
            let mut bytes = Vec::with_capacity(zf.size() as usize);
            zf.read_to_end(&mut bytes)
                .map_err(|e| format!("Failed reading {}: {e}", entry.archive_path))?;
            let digest = sha256_bytes(&bytes);
            if !digest.eq_ignore_ascii_case(&entry.sha256) {
                return Err(format!("Checksum mismatch on {}", entry.archive_path));
            }
            if target.is_file() && !previously_owned.contains(&target_lc) {
                let had_backup = backups.contains_key(&target_key);
                backup_file_once(&backup_root, &target, &entry.archive_path, &mut backups)?;
                if !had_backup {
                    if let Some(b) = backups.get(&target_key) {
                        session_backups.insert(target_key.clone(), b.clone());
                    }
                }
            }
            write_atomic(&target, &bytes)?;
            Ok(digest)
        })();

        match write_result {
            Ok(digest) => {
                written_this_run.push(target);
                owned_files.push(OwnedFile {
                    archive_path: entry.archive_path.clone(),
                    target_path: target_key,
                    sha256: digest,
                });
            }
            Err(err) => {
                // Rollback partial install cleanly
                rollback_written(&written_this_run, &session_backups, &previously_owned);
                let _ = uninstall_vise_core_if_unused(port, mod_id);
                return Err(err);
            }
        }

        if let Some(handle) = app {
            let pct = (((idx + 1) * 100) / total).min(100) as u8;
            let _ = handle.emit(
                "wiiz://progress",
                ProgressEvent {
                    mod_id: mod_id.to_string(),
                    percent: pct,
                    current: idx + 1,
                    total,
                },
            );
        }
    }

    let shared_files: Vec<String> = Vec::new();
    let vise_root = vise_root_for(port);

    // Write live mod configuration (language + hotkeys + options) and track generated files
    let push_created = |list: &mut Vec<String>, p: &Path| {
        let s = p.to_string_lossy().to_string();
        if !list.iter().any(|x| x.eq_ignore_ascii_case(&s)) {
            list.push(s);
        }
    };

    match mod_id {
        HUSTLING_MOD_ID => {
            let cfg = load_hustling_config();
            let cfg_path = write_hustling_cfg(port, &cfg)?;
            push_created(&mut created_files, &cfg_path);
        }
        RENT_MOD_ID => {
            let cfg = load_rent_config();
            if let Ok(cfg_path) = write_rent_cfg(port, &cfg) {
                push_created(&mut created_files, &cfg_path);
            }
        }
        CONTRACTOR_MOD_ID => {
            let cfg = load_contractor_config();
            if let Ok(cfg_path) = write_contractor_cfg(port, &cfg) {
                push_created(&mut created_files, &cfg_path);
            }
        }
        PANDAMART_MOD_ID => {
            let cfg = load_pandamart_config();
            apply_pandamart_cfg(port, &cfg)?;
            push_created(&mut created_files, &vise_root.join("plugins").join("phonemod.ini"));
            push_created(
                &mut created_files,
                &vise_root.join("plugins").join("lang").join("en-US.tsv"),
            );
        }
        CHARACTER_EDITOR_MOD_ID => {
            cleanup_legacy_modmee(port);
            // Ensure mods/ViceHook.dll is available so WiizWardrobe.asi works even standalone
            // without WiizMenu or Localization installed!
            let mods_vh = Path::new(&port.mods_dir).join("ViceHook.dll");
            if !mods_vh.is_file() {
                if let Ok(vh_bytes) = crate::packages::extract_embedded_menu_file("mods/ViceHook.dll") {
                    if write_atomic(&mods_vh, &vh_bytes).is_ok() {
                        owned_files.push(OwnedFile {
                            archive_path: "mods/ViceHook.dll".to_string(),
                            target_path: mods_vh.to_string_lossy().to_string(),
                            sha256: sha256_bytes(&vh_bytes),
                        });
                    }
                }
            } else if let Ok(live_hash) = sha256_file(&mods_vh) {
                owned_files.push(OwnedFile {
                    archive_path: "mods/ViceHook.dll".to_string(),
                    target_path: mods_vh.to_string_lossy().to_string(),
                    sha256: live_hash,
                });
            }
            let cfg = load_character_editor_config();
            let _ = write_character_editor_ini(port, &cfg)?;
        }
        MAP_MOD_ID => {
            // Remove stray build_map_data.py from an older local build if present
            for dir in [&vise_root, Path::new(&port.root_path)] {
                let stray = dir.join("build_map_data.py");
                if stray.is_file() {
                    let _ = fs::remove_file(&stray);
                }
            }
            let cfg = load_map_config();
            if let Ok(cfg_path) = write_map_cfg(port, &cfg) {
                push_created(&mut created_files, &cfg_path);
            }
        }
        _ => {}
    }

    // Clean up any stale files from an older version of this same VISE mod (orphan scripts/assets).
    if let Some(ref prev_rec) = existing {
        let new_set: HashSet<String> = owned_files
            .iter()
            .map(|f| f.target_path.to_ascii_lowercase())
            .collect();
        let protected = other_mods_protected_paths(port, mod_id);
        let mut stale = Vec::new();
        for old_f in &prev_rec.owned_files {
            let lc = old_f.target_path.to_ascii_lowercase();
            if !new_set.contains(&lc) && !protected.contains(&lc) {
                let p = PathBuf::from(&old_f.target_path);
                if p.is_file() {
                    let _ = fs::remove_file(&p);
                }
                stale.push(p);
            }
        }
        if !stale.is_empty() {
            prune_empty_dirs(&stale, &vise_root);
            prune_empty_dirs(&stale, Path::new(&port.mods_dir));
        }
    }

    let rec = ViseInstallRecord {
        mod_id: mod_id.to_string(),
        version: pkg.manifest.version,
        port_root: port.root_path.clone(),
        mods_dir: port.mods_dir.clone(),
        vise_root: vise_root.to_string_lossy().to_string(),
        owned_files,
        backups,
        neutralized_files: HashMap::new(),
        created_files,
        shared_files,
    };
    save_record(port, &rec)?;
    let _ = sync_phone_folder_cfg(port);

    inspect_vise_mod_status(port, mod_id)
}

/// Keeps `scripts/lib/wiiz_folder_cfg.luau` with `enabled = false` so all installed Wiiz
/// phone apps register directly on the native multi-page phone home screen (powered by
/// `vise_core.dll` `phone_grid_v1`) with zero custom folder render-target black screens.
pub fn sync_phone_folder_cfg(port: &PortInfo) -> Result<(), String> {
    if load_record(port, VISE_CORE_MOD_ID).is_none() {
        return Ok(());
    }
    let has_hustling = load_record(port, HUSTLING_MOD_ID).is_some();
    let has_contractor = load_record(port, CONTRACTOR_MOD_ID).is_some();
    let has_rent = load_record(port, RENT_MOD_ID).is_some();
    let has_pandamart = load_record(port, PANDAMART_MOD_ID).is_some();
    let enabled = false;
    let locale = crate::settings::load_settings().locale;
    let lang = if locale.eq_ignore_ascii_case("en") { "en" } else { "ar" };
    let lib_dir = vise_root_for(port).join("scripts").join("lib");
    fs::create_dir_all(&lib_dir).map_err(|e| format!("Failed to create scripts/lib: {e}"))?;
    let lua = format!(
        "-- Managed automatically by Wiiz Launcher (Native Multi-Page Phone Home Grid)\n\
return {{\n\
\tenabled = {enabled},\n\
\tlang = \"{lang}\",\n\
\thustling = {has_hustling},\n\
\tcontractor = {has_contractor},\n\
\trent = {has_rent},\n\
\tpandamart = {has_pandamart},\n\
}}\n"
    );
    fs::write(lib_dir.join("wiiz_folder_cfg.luau"), lua)
        .map_err(|e| format!("Failed to write wiiz_folder_cfg.luau: {e}"))?;
    Ok(())
}

pub fn uninstall_vise_mod(port: &PortInfo, mod_id: &str) -> Result<ModStatusReport, String> {
    let protected = other_mods_protected_paths(port, mod_id);
    let rec = load_record(port, mod_id);
    let mut touched = Vec::new();
    let vise_root = vise_root_for(port);

    if let Some(ref r) = rec {
        for owned in &r.owned_files {
            let tp = PathBuf::from(&owned.target_path);
            let lc = owned.target_path.to_ascii_lowercase();
            if protected.contains(&lc) {
                continue;
            }
            if let Some(bak) = r.backups.get(&owned.target_path) {
                let bp = Path::new(bak);
                if bp.is_file() {
                    if let Some(parent) = tp.parent() {
                        let _ = fs::create_dir_all(parent);
                    }
                    let _ = fs::copy(bp, &tp);
                    let _ = fs::remove_file(bp);
                    continue;
                }
            }
            if tp.is_file() {
                let _ = fs::remove_file(&tp);
                touched.push(tp);
            }
        }
        for created in &r.created_files {
            let cp = PathBuf::from(created);
            if !protected.contains(&created.to_ascii_lowercase()) && cp.is_file() {
                let _ = fs::remove_file(&cp);
                touched.push(cp);
            }
        }
    } else if let Ok(pkg) = get_embedded_package(mod_id) {
        // Fallback cleanup if installed externally without record
        for entry in &pkg.manifest.files {
            if let Ok(tp) = map_vise_target(port, &entry.archive_path) {
                let lc = tp.to_string_lossy().to_ascii_lowercase();
                if !protected.contains(&lc) && tp.is_file() {
                    let _ = fs::remove_file(&tp);
                    touched.push(tp);
                }
            }
        }
        if mod_id == HUSTLING_MOD_ID {
            let cfg = vise_root
                .join("scripts")
                .join("lib")
                .join("wiiz_hustling_cfg.luau");
            if cfg.is_file() {
                let _ = fs::remove_file(&cfg);
                touched.push(cfg);
            }
        }
    }

    if mod_id == CHARACTER_EDITOR_MOD_ID {
        cleanup_legacy_modmee(port);
    }
    if mod_id == MAP_MOD_ID {
        for dir in [&vise_root, Path::new(&port.root_path)] {
            let stray = dir.join("build_map_data.py");
            if stray.is_file() {
                let _ = fs::remove_file(&stray);
            }
        }
    }

    prune_empty_dirs(&touched, &vise_root);
    prune_empty_dirs(&touched, Path::new(&port.mods_dir));

    if let Ok(rp) = record_path_for(port, mod_id) {
        let _ = fs::remove_file(rp);
    }
    if let Ok(bdir) = backups_dir(&format!("{}__{mod_id}", port.port_key)) {
        let _ = fs::remove_dir_all(bdir);
    }

    // When Outfit Editor is removed and no other port still has it installed, clean up
    // its runtime AppData store (`%LOCALAPPDATA%\WiizWardrobe`) so re-installing starts 100% clean.
    if mod_id == CHARACTER_EDITOR_MOD_ID {
        cleanup_wardrobe_appdata_if_unused();
    }

    // Cleanly uninstall shared VISE Core if no other VISE gameplay mods remain!
    uninstall_vise_core_if_unused(port, mod_id)?;
    let _ = sync_phone_folder_cfg(port);

    // Ensure port launch configs are restored if this was the very last Wiiz mod on the port.
    let _ = crate::installer::maybe_restore_port_mods_config(port, &[mod_id, VISE_CORE_MOD_ID]);

    inspect_vise_mod_status(port, mod_id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vk_mapping_handles_letters_and_function_keys() {
        assert_eq!(key_name_to_vk("O"), 0x4F);
        assert_eq!(key_name_to_vk("f3"), 0x72);
        assert_eq!(key_name_to_vk("F4"), 0x73);
        assert_eq!(key_name_to_vk("Space"), 0x20);
        assert_eq!(key_name_to_vk("Insert"), 0x2D);
    }

    #[test]
    fn rendered_hustling_cfg_is_valid_luau_table() {
        let cfg = HustlingConfig {
            language: "ar".to_string(),
            key_menu: "P".to_string(),
            key_admin: "F6".to_string(),
            admin_enabled: true,
            ..Default::default()
        };
        let lua = render_hustling_cfg_luau(&cfg);
        assert!(lua.contains("lang = \"ar\""));
        assert!(lua.contains("key_menu = 0x50"));
        assert!(lua.contains("key_admin = 0x75"));
        assert!(lua.contains("admin = true"));
    }

    #[test]
    fn full_install_coexistence_customize_and_clean_uninstall() {
        let tmp_root = std::env::temp_dir().join(format!(
            "wiiz_vise_test_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mods_dir = tmp_root.join("mods");
        let plugins_dir = tmp_root.join("plugins");
        fs::create_dir_all(&mods_dir).unwrap();
        fs::create_dir_all(&plugins_dir).unwrap();

        // Simulate existing ViceHook xinput1_4.dll, pre-existing vise.ini, and conflicting vise-mnk.asi
        let orig_xinput = b"ORIGINAL_VICEHOOK_XINPUT";
        let orig_ini = b"[vise]\ntick_hz = 60\n";
        let orig_mnk = b"FAKE_CONTROLLER_PLUGIN";
        fs::write(tmp_root.join("xinput1_4.dll"), orig_xinput).unwrap();
        fs::write(tmp_root.join("vise.ini"), orig_ini).unwrap();
        fs::write(plugins_dir.join("vise-mnk.asi"), orig_mnk).unwrap();

        let port = PortInfo {
            kind: PortKind::Vodka,
            label: "VODKA".to_string(),
            port_key: format!(
                "test_vise_{}",
                tmp_root.file_name().unwrap().to_string_lossy()
            ),
            root_path: tmp_root.to_string_lossy().to_string(),
            loader_dir: Some(tmp_root.to_string_lossy().to_string()),
            mods_dir: mods_dir.to_string_lossy().to_string(),
            darner_home: None,
            open_key: "F4".to_string(),
            source_layout: None,
            has_native_arabic_hook: false,
            valid: true,
        };

        // 1. Install wiiz-hustling (auto-installs wiiz-vise-core)
        let st = install_vise_mod(None, &port, HUSTLING_MOD_ID).expect("install should succeed");
        assert_eq!(st.status, "installed");
        assert_eq!(st.present_count, st.file_count);
        assert!(st.file_count >= 38);

        // 2. Coexistence guarantees
        assert_eq!(
            fs::read(tmp_root.join("xinput1_4.dll")).unwrap(),
            orig_xinput,
            "must NOT overwrite existing ViceHook xinput1_4.dll"
        );
        assert!(
            !plugins_dir.join("vise-mnk.asi").exists(),
            "must auto-neutralize conflicting vise-mnk.asi"
        );
        assert!(mods_dir.join("ViseLoader.dll").is_file());
        assert!(tmp_root.join("vise_core.dll").is_file());
        assert!(tmp_root.join("scripts/lib/wiiz_arabic.luau").is_file());
        assert!(tmp_root.join("scripts/lib/wiiz_hustling_i18n.luau").is_file());
        assert!(tmp_root.join("scripts/lib/wiiz_hustling_cfg.luau").is_file());
        assert!(tmp_root.join("scripts/fonts/Almarai-Bold.ttf").is_file());

        // 3. SHA-256 verification
        let ver = verify_vise_mod(&port, HUSTLING_MOD_ID).expect("verify should succeed");
        assert!(ver.intact);
        assert_eq!(ver.missing, 0);
        assert_eq!(ver.modified, 0);

        // 4. Live config update (AR -> EN + custom key)
        let custom_cfg = HustlingConfig {
            language: "en".to_string(),
            key_menu: "P".to_string(),
            ..Default::default()
        };
        let cfg_path = write_hustling_cfg(&port, &custom_cfg).unwrap();
        let cfg_raw = fs::read_to_string(&cfg_path).unwrap();
        assert!(cfg_raw.contains("lang = \"en\""));
        assert!(cfg_raw.contains("key_menu = 0x50"));

        // 5. Clean uninstall restores everything & cleans VISE Core
        let after = uninstall_vise_mod(&port, HUSTLING_MOD_ID).expect("uninstall should succeed");
        assert_eq!(after.status, "not_installed");
        assert!(!tmp_root.join("vise_core.dll").exists());
        assert!(!mods_dir.join("ViseLoader.dll").exists());
        assert!(!tmp_root.join("scripts/lib/wiiz_hustling_cfg.luau").exists());
        assert_eq!(fs::read(tmp_root.join("xinput1_4.dll")).unwrap(), orig_xinput);
        assert_eq!(fs::read(tmp_root.join("vise.ini")).unwrap(), orig_ini);
        assert_eq!(fs::read(plugins_dir.join("vise-mnk.asi")).unwrap(), orig_mnk);

        let _ = fs::remove_dir_all(&tmp_root);
    }

    #[test]
    fn all_four_gameplay_mods_coexist_customize_and_cleanly_uninstall() {
        let tmp_root = std::env::temp_dir().join(format!(
            "wiiz_vise_4mod_test_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mods_dir = tmp_root.join("mods");
        fs::create_dir_all(&mods_dir).unwrap();

        let orig_xinput = b"ORIGINAL_VICEHOOK_XINPUT_4MOD";
        fs::write(tmp_root.join("xinput1_4.dll"), orig_xinput).unwrap();

        let port = PortInfo {
            kind: PortKind::Vodka,
            label: "VODKA".to_string(),
            port_key: format!(
                "test_4mod_{}",
                tmp_root.file_name().unwrap().to_string_lossy()
            ),
            root_path: tmp_root.to_string_lossy().to_string(),
            loader_dir: Some(tmp_root.to_string_lossy().to_string()),
            mods_dir: mods_dir.to_string_lossy().to_string(),
            darner_home: None,
            open_key: "F4".to_string(),
            source_layout: None,
            has_native_arabic_hook: false,
            valid: true,
        };

        // 1. Install all 6 VISE gameplay mods simultaneously
        assert_eq!(VISE_GAMEPLAY_MOD_IDS.len(), 6);
        for &mid in VISE_GAMEPLAY_MOD_IDS {
            let st = install_vise_mod(None, &port, mid)
                .unwrap_or_else(|e| panic!("install {mid} failed: {e}"));
            assert_eq!(st.status, "installed", "{mid} should be installed");
            assert_eq!(st.present_count, st.file_count, "{mid} file count mismatch");
        }

        // Wiiz Interactive Map scripts + config checks
        assert!(tmp_root.join("scripts/wiiz_map.luau").is_file());
        assert!(tmp_root.join("scripts/lib/wiiz_map_meta.luau").is_file());
        assert!(tmp_root.join("scripts/lib/wiiz_map_cfg.luau").is_file());
        let map_cfg_raw = fs::read_to_string(tmp_root.join("scripts/lib/wiiz_map_cfg.luau")).unwrap();
        assert!(map_cfg_raw.contains("key_open = 0x4E"));

        // Wiiz Wardrobe binary + WiizWardrobe.toml checks
        assert!(mods_dir.join("WiizWardrobe.asi").is_file());
        assert!(mods_dir.join("WiizWardrobe.toml").is_file());
        let ce_toml = fs::read_to_string(character_editor_ini_path(&port)).unwrap();
        assert!(ce_toml.contains("menu = \"F6\""));

        // Original ViceHook xinput1_4.dll must remain untouched
        assert_eq!(fs::read(tmp_root.join("xinput1_4.dll")).unwrap(), orig_xinput);
        assert!(tmp_root.join("vise_core.dll").is_file());
        assert!(tmp_root.join("scripts/wiiz_ar_phone_atlas.png").is_file());
        assert!(tmp_root.join("scripts/wiiz_phone_folder.luau").is_file());
        assert!(tmp_root.join("scripts/wiiz_folder_icon.png").is_file());
        assert!(tmp_root.join("plugins/phonemod.asi").is_file());
        assert!(tmp_root.join("plugins/lang/en-US.tsv").is_file());

        // Native multi-page phone home grid must be active (legacy folder disabled)
        let folder_cfg = fs::read_to_string(tmp_root.join("scripts/lib/wiiz_folder_cfg.luau")).unwrap();
        assert!(folder_cfg.contains("enabled = false"));
        assert!(folder_cfg.contains("hustling = true"));
        assert!(folder_cfg.contains("contractor = true"));
        assert!(folder_cfg.contains("rent = true"));
        assert!(folder_cfg.contains("pandamart = true"));

        // 2. Verify all 4 mods pass SHA-256 verification cleanly
        for &mid in VISE_GAMEPLAY_MOD_IDS {
            let ver = verify_vise_mod(&port, mid)
                .unwrap_or_else(|e| panic!("verify {mid} failed: {e}"));
            assert!(ver.intact, "{mid} verify failed: missing={} modified={}", ver.missing, ver.modified);
        }

        // 3. Live customization (toggle EN -> AR) must NOT break status or verification
        let rent_en = RentConfig {
            language: "en".to_string(),
            gang_takeovers: false,
            rent_multiplier: 2.0,
            editor_enabled: true,
        };
        write_rent_cfg(&port, &rent_en).unwrap();
        let rent_raw = fs::read_to_string(tmp_root.join("scripts/lib/wiiz_rent_cfg.luau")).unwrap();
        assert!(rent_raw.contains("lang = \"en\""));
        assert!(rent_raw.contains("rent_multiplier = 2.00"));
        assert!(rent_raw.contains("editor_enabled = true"));

        let contractor_en = ContractorConfig {
            language: "en".to_string(),
            hud_enabled: false,
            pay_to_buckme: false,
            gps_route: false,
            key_anywhere: "F7".to_string(),
        };
        write_contractor_cfg(&port, &contractor_en).unwrap();
        let contractor_raw =
            fs::read_to_string(tmp_root.join("scripts/lib/wiiz_contractor_cfg.luau")).unwrap();
        assert!(contractor_raw.contains("lang = \"en\""));
        assert!(contractor_raw.contains("key_anywhere = 0x76"));

        // PandaMart EN removes en-US.tsv, AR restores it from wiiz_ar.tsv
        apply_pandamart_cfg(&port, &PandaMartConfig { language: "en".to_string() }).unwrap();
        assert!(!tmp_root.join("plugins/lang/en-US.tsv").exists());
        assert_eq!(inspect_vise_mod_status(&port, PANDAMART_MOD_ID).unwrap().status, "installed");
        assert!(verify_vise_mod(&port, PANDAMART_MOD_ID).unwrap().intact);

        apply_pandamart_cfg(&port, &PandaMartConfig { language: "ar".to_string() }).unwrap();
        assert!(tmp_root.join("plugins/lang/en-US.tsv").is_file());

        // All 4 still report installed & intact after config edits
        for &mid in VISE_GAMEPLAY_MOD_IDS {
            assert_eq!(inspect_vise_mod_status(&port, mid).unwrap().status, "installed");
            assert!(verify_vise_mod(&port, mid).unwrap().intact);
        }

        // 4. Customize Wiiz Wardrobe hotkey (F7) and verify TOML + integrity
        let ce_custom = CharacterEditorConfig {
            language: "ar".to_string(),
            editor_key: "F7".to_string(),
            pad_open: "off".to_string(),
            hollow_fix: true,
            ui3: true,
        };
        write_character_editor_ini(&port, &ce_custom).unwrap();
        let ce_toml2 = fs::read_to_string(character_editor_ini_path(&port)).unwrap();
        assert!(ce_toml2.contains("menu = \"F7\""));
        assert_eq!(inspect_vise_mod_status(&port, CHARACTER_EDITOR_MOD_ID).unwrap().status, "installed");
        assert!(verify_vise_mod(&port, CHARACTER_EDITOR_MOD_ID).unwrap().intact);

        // 4b. Customize Wiiz Interactive Map hotkey (M) + range (1500m) and verify integrity
        let map_custom = MapConfig {
            language: "en".to_string(),
            key_open: "M".to_string(),
            key_mark: "K".to_string(),
            key_gps: "G".to_string(),
            pad_open: false,
            range_m: 1500,
            hide_found: false,
        };
        write_map_cfg(&port, &map_custom).unwrap();
        let map_cfg2 = fs::read_to_string(tmp_root.join("scripts/lib/wiiz_map_cfg.luau")).unwrap();
        assert!(map_cfg2.contains("lang = \"en\""));
        assert!(map_cfg2.contains("key_open = 0x4D"));
        assert!(map_cfg2.contains("range_m = 1500"));
        assert_eq!(inspect_vise_mod_status(&port, MAP_MOD_ID).unwrap().status, "installed");
        assert!(verify_vise_mod(&port, MAP_MOD_ID).unwrap().intact);

        // 5. Uninstall first 5 mods -> shared VISE Core must STILL stay for the 6th mod!
        let last_idx = VISE_GAMEPLAY_MOD_IDS.len() - 1;
        for &mid in &VISE_GAMEPLAY_MOD_IDS[..last_idx] {
            let st = uninstall_vise_mod(&port, mid).unwrap();
            assert_eq!(st.status, "not_installed");
            assert!(
                tmp_root.join("vise_core.dll").is_file(),
                "vise_core.dll must remain while {} is still installed",
                VISE_GAMEPLAY_MOD_IDS[last_idx]
            );
        }

        // 6. Uninstall the 6th mod -> shared VISE Core + all mod files cleanly removed!
        let last = uninstall_vise_mod(&port, VISE_GAMEPLAY_MOD_IDS[last_idx]).unwrap();
        assert_eq!(last.status, "not_installed");
        assert!(!tmp_root.join("vise_core.dll").exists());
        assert!(!tmp_root.join("scripts/wiiz_map.luau").exists());
        assert!(!tmp_root.join("scripts/lib/wiiz_map_cfg.luau").exists());
        assert!(!mods_dir.join("WiizWardrobe.asi").exists());
        assert!(!mods_dir.join("WiizWardrobe.toml").exists());
        assert!(!tmp_root.join("scripts/wiiz_phone_folder.luau").exists());
        assert!(!mods_dir.join("ViseLoader.dll").exists());
        assert!(!tmp_root.join("plugins/phonemod.asi").exists());
        assert!(!tmp_root.join("plugins/lang/en-US.tsv").exists());
        assert_eq!(fs::read(tmp_root.join("xinput1_4.dll")).unwrap(), orig_xinput);

        let _ = fs::remove_dir_all(&tmp_root);
    }

    #[test]
    fn darner_supports_vise_skips_xinput_and_enables_darner_mods() {
        let tmp_home = std::env::temp_dir().join(format!(
            "wiiz_darner_vise_test_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mods_dir = tmp_home.join("mods");
        fs::create_dir_all(&mods_dir).unwrap();

        let port = PortInfo {
            kind: PortKind::Darner,
            label: "DARNER".to_string(),
            port_key: format!(
                "test_darner_{}",
                tmp_home.file_name().unwrap().to_string_lossy()
            ),
            root_path: tmp_home.to_string_lossy().to_string(),
            loader_dir: None,
            mods_dir: mods_dir.to_string_lossy().to_string(),
            darner_home: Some(tmp_home.to_string_lossy().to_string()),
            open_key: "F6".to_string(),
            source_layout: None,
            has_native_arabic_hook: false,
            valid: true,
        };

        assert!(port_supports_vise(&port));
        let st = install_vise_mod(None, &port, HUSTLING_MOD_ID).expect("Darner VISE install should succeed");
        assert_eq!(st.status, "installed");
        assert!(mods_dir.join("ViseLoader.dll").is_file());
        assert!(tmp_home.join("vise_core.dll").is_file());
        assert!(
            !tmp_home.join("xinput1_4.dll").exists(),
            "Darner must NOT drop xinput1_4.dll"
        );
        let ds_txt = fs::read_to_string(tmp_home.join("darner-settings.txt"))
            .expect("DARNER_MODS=1 must be written automatically");
        assert!(ds_txt.contains("DARNER_MODS=1"));
        assert!(verify_vise_mod(&port, HUSTLING_MOD_ID).unwrap().intact);

        let after = uninstall_vise_mod(&port, HUSTLING_MOD_ID).expect("Darner VISE uninstall should succeed");
        assert_eq!(after.status, "not_installed");
        assert!(!tmp_home.join("vise_core.dll").exists());
        assert!(!mods_dir.join("ViseLoader.dll").exists());
        assert!(
            !tmp_home.join("darner-settings.txt").exists(),
            "Wiiz-created darner-settings.txt must be cleaned up when last mod is removed"
        );

        let _ = fs::remove_dir_all(&tmp_home);
    }

    #[test]
    fn darner_full_9_mods_partial_uninstall_full_restore_and_reinstall() {
        let tmp_home = std::env::temp_dir().join(format!(
            "wiiz_darner_9mod_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mods_dir = tmp_home.join("mods");
        fs::create_dir_all(&mods_dir).unwrap();
        let orig_ds = "DARNER_MENU_SETTINGS_VERSION=3\r\nDARNER_VSYNC=1\r\n";
        fs::write(tmp_home.join("darner-settings.txt"), orig_ds).unwrap();

        let port = PortInfo::from_root(&tmp_home, PortKind::Darner);

        // 1. Install ALL 9 active mods
        assert_eq!(
            crate::installer::install_mod_core(None, &port, "wiiz-menu")
                .unwrap()
                .status,
            "installed"
        );
        assert_eq!(
            crate::localization::install_localization_core(
                None,
                &port,
                &crate::localization::LocalizationConfig::default(),
                None,
                None,
            )
            .unwrap()
            .status,
            "installed"
        );
        assert_eq!(
            crate::installer::install_mod_core(None, &port, crate::discord_rpc::DISCORD_RPC_MOD_ID)
                .unwrap()
                .status,
            "installed"
        );
        for &mid in VISE_GAMEPLAY_MOD_IDS {
            assert_eq!(
                install_vise_mod(None, &port, mid).unwrap().status,
                "installed",
                "{mid} failed on Darner"
            );
        }

        // Verify Darner cleanliness & DARNER_MODS=1
        assert!(!tmp_home.join("xinput1_4.dll").exists());
        assert!(!tmp_home.join("build_map_data.py").exists());
        assert!(fs::read_to_string(tmp_home.join("darner-settings.txt"))
            .unwrap()
            .contains("DARNER_MODS=1"));

        // 2. Partial uninstall: remove Menu -> Localization, Discord RPC, and all 6 VISE mods MUST remain healthy!
        crate::installer::uninstall_mod(&port, "wiiz-menu").unwrap();
        assert!(
            fs::read_to_string(tmp_home.join("darner-settings.txt"))
                .unwrap()
                .contains("DARNER_MODS=1"),
            "DARNER_MODS=1 must stay active while other mods remain"
        );
        assert!(
            mods_dir.join("ViceHook.dll").is_file(),
            "shared ViceHook.dll must stay for Localization / Discord RPC / Wardrobe"
        );
        assert!(crate::localization::verify_localization(&port).unwrap().intact);
        assert!(
            crate::installer::verify_mod(&port, crate::discord_rpc::DISCORD_RPC_MOD_ID)
                .unwrap()
                .intact
        );
        for &mid in VISE_GAMEPLAY_MOD_IDS {
            assert_eq!(inspect_vise_mod_status(&port, mid).unwrap().status, "installed");
            assert!(verify_vise_mod(&port, mid).unwrap().intact);
        }

        // 3. Remove Localization -> Discord RPC & Wardrobe still keep ViceHook.dll + DARNER_MODS=1
        crate::localization::uninstall_localization(&port).unwrap();
        assert!(mods_dir.join("ViceHook.dll").is_file());
        assert!(fs::read_to_string(tmp_home.join("darner-settings.txt"))
            .unwrap()
            .contains("DARNER_MODS=1"));

        // 4. Full uninstall: remove Discord RPC + all 6 VISE mods -> port restored 1:1!
        crate::installer::uninstall_mod(&port, crate::discord_rpc::DISCORD_RPC_MOD_ID).unwrap();
        for &mid in VISE_GAMEPLAY_MOD_IDS {
            uninstall_vise_mod(&port, mid).unwrap();
        }
        assert_eq!(
            fs::read_to_string(tmp_home.join("darner-settings.txt")).unwrap(),
            orig_ds,
            "darner-settings.txt must restore byte-for-byte after all mods are removed"
        );
        assert!(!tmp_home.join("vise_core.dll").exists());
        assert!(!tmp_home.join("vise.ini").exists());
        assert!(!tmp_home.join("scripts/lib/wiiz_folder_cfg.luau").exists());
        assert!(!tmp_home.join("wiiz-arabic").exists());
        assert!(!mods_dir.join("ViseLoader.dll").exists());
        assert!(!mods_dir.join("ViceHook.dll").exists());

        // 5. Reinstall after full clean removal works cleanly again!
        assert_eq!(
            crate::localization::install_localization_core(
                None,
                &port,
                &crate::localization::LocalizationConfig::default(),
                None,
                None,
            )
            .unwrap()
            .status,
            "installed"
        );
        assert_eq!(install_vise_mod(None, &port, MAP_MOD_ID).unwrap().status, "installed");
        assert!(fs::read_to_string(tmp_home.join("darner-settings.txt"))
            .unwrap()
            .contains("DARNER_MODS=1"));
        assert!(verify_vise_mod(&port, MAP_MOD_ID).unwrap().intact);

        // Clean up test records
        crate::localization::uninstall_localization(&port).unwrap();
        uninstall_vise_mod(&port, MAP_MOD_ID).unwrap();
        let _ = fs::remove_dir_all(&tmp_home);
    }

    #[test]
    fn vodka_tequila_larp_coexistence_loader_handoff_and_clean_restore() {
        let cases = [
            ("vodka", PortKind::Vodka, false, "vodka.exe", "Play-Vodka.cmd"),
            ("tequila", PortKind::Tequila, true, "tequila.exe", "Play-Tequila.cmd"),
            ("larp", PortKind::Larp, true, "larp.exe", "Play-Larp.cmd"),
        ];

        for (tag, kind, use_bin, exe_name, cmd_name) in cases {
            let tmp_root = std::env::temp_dir().join(format!(
                "wiiz_port_matrix_{tag}_{}",
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ));
            fs::create_dir_all(&tmp_root).unwrap();
            let exe_dir = if use_bin { tmp_root.join("bin") } else { tmp_root.clone() };
            fs::create_dir_all(&exe_dir).unwrap();
            fs::write(exe_dir.join(exe_name), b"FAKE_RUNNER").unwrap();
            let orig_cmd = "@echo off\r\nset LARP_NO_MODS=1\r\nstart \"\" runner.exe\r\n";
            fs::write(tmp_root.join(cmd_name), orig_cmd).unwrap();

            let port = PortInfo::from_root(&tmp_root, kind);
            assert_eq!(
                port.loader_dir.as_deref(),
                Some(exe_dir.to_string_lossy().as_ref()),
                "{tag} loader_dir mismatch"
            );

            // Install Menu -> Discord RPC -> Map -> Localization
            assert_eq!(
                crate::installer::install_mod_core(None, &port, "wiiz-menu")
                    .unwrap()
                    .status,
                "installed"
            );
            assert_eq!(
                crate::installer::install_mod_core(
                    None,
                    &port,
                    crate::discord_rpc::DISCORD_RPC_MOD_ID,
                )
                .unwrap()
                .status,
                "installed"
            );
            assert_eq!(install_vise_mod(None, &port, MAP_MOD_ID).unwrap().status, "installed");
            assert_eq!(
                crate::localization::install_localization_core(
                    None,
                    &port,
                    &crate::localization::LocalizationConfig::default(),
                    None,
                    None,
                )
                .unwrap()
                .status,
                "installed"
            );

            assert!(fs::read_to_string(tmp_root.join(cmd_name))
                .unwrap()
                .contains("LARP_NO_MODS=0"));
            assert!(exe_dir.join("xinput1_4.dll").is_file());
            assert!(exe_dir.join("vise_core.dll").is_file());

            // Remove Menu -> remaining mods MUST stay healthy and LARP_NO_MODS=0 preserved!
            crate::installer::uninstall_mod(&port, "wiiz-menu").unwrap();
            assert!(exe_dir.join("xinput1_4.dll").is_file());
            assert!(tmp_root.join("mods").join("ViceHook.dll").is_file());
            assert!(fs::read_to_string(tmp_root.join(cmd_name))
                .unwrap()
                .contains("LARP_NO_MODS=0"));

            // Remove Localization + Discord RPC -> VISE loader handoff MUST ensure xinput1_4.dll stays present for Map!
            crate::localization::uninstall_localization(&port).unwrap();
            crate::installer::uninstall_mod(&port, crate::discord_rpc::DISCORD_RPC_MOD_ID).unwrap();
            assert!(
                exe_dir.join("xinput1_4.dll").is_file(),
                "{tag}: xinput1_4.dll must remain present for remaining VISE mod after ViceHook mods removed"
            );
            assert_eq!(inspect_vise_mod_status(&port, MAP_MOD_ID).unwrap().status, "installed");
            assert!(verify_vise_mod(&port, MAP_MOD_ID).unwrap().intact);

            // Remove Map (last mod) -> Play-*.cmd restored 1:1 and zero leftover loader/VISE files!
            uninstall_vise_mod(&port, MAP_MOD_ID).unwrap();
            assert_eq!(
                fs::read_to_string(tmp_root.join(cmd_name)).unwrap(),
                orig_cmd,
                "{tag}: {cmd_name} must restore 1:1 after removing all mods"
            );
            assert!(!exe_dir.join("xinput1_4.dll").exists());
            assert!(!exe_dir.join("vise_core.dll").exists());
            assert!(!tmp_root.join("wiiz-arabic").exists());

            let _ = fs::remove_dir_all(&tmp_root);
        }
    }

    #[test]
    fn old_user_vise_update_shows_update_not_broken_and_cleans_stale_files() {
        let tmp_root = std::env::temp_dir().join(format!(
            "wiiz_vise_upgrade_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(tmp_root.join("mods")).unwrap();
        fs::write(tmp_root.join("vodka.exe"), b"VODKA").unwrap();
        let port = PortInfo::from_root(&tmp_root, PortKind::Vodka);

        // Install v1.5.1 first, then rewrite the saved record to simulate an older version
        // with a removed legacy script + fewer files (simulating new files added in v1.5.1).
        install_vise_mod(None, &port, MAP_MOD_ID).unwrap();
        let stale_script = tmp_root.join("scripts").join("old_map_legacy.luau");
        fs::write(&stale_script, b"-- legacy script").unwrap();
        let stray_py = tmp_root.join("build_map_data.py");
        fs::write(&stray_py, b"# stray").unwrap();
        let legacy_ayla = tmp_root.join("plugins").join("Ayla.asi");
        fs::write(&legacy_ayla, b"OLD_AYLA").unwrap();

        let mut old_rec = load_record(&port, MAP_MOD_ID).unwrap();
        old_rec.version = "1.0.0-old".to_string();
        // Remove one file from disk + from old_rec to simulate a file newly added in the update
        let removed_new_file = old_rec
            .owned_files
            .iter()
            .find(|f| f.archive_path.ends_with("wiiz_map_d3.luau"))
            .unwrap()
            .target_path
            .clone();
        fs::remove_file(&removed_new_file).unwrap();
        old_rec
            .owned_files
            .retain(|f| f.target_path != removed_new_file);
        old_rec.owned_files.push(OwnedFile {
            archive_path: "scripts/old_map_legacy.luau".to_string(),
            target_path: stale_script.to_string_lossy().to_string(),
            sha256: sha256_bytes(b"-- legacy script"),
        });
        save_record(&port, &old_rec).unwrap();

        // Must report "update_available", NOT red "broken"!
        let st = inspect_vise_mod_status(&port, MAP_MOD_ID).unwrap();
        assert_eq!(st.status, "update_available");

        // Updating must clean up stale script, stray build_map_data.py, and legacy Ayla.asi
        let updated = install_vise_mod(None, &port, MAP_MOD_ID).unwrap();
        assert_eq!(updated.status, "installed");
        assert!(!stale_script.exists(), "stale script from old version must be deleted");
        assert!(!stray_py.exists(), "stray build_map_data.py must be deleted");
        assert!(!legacy_ayla.exists(), "legacy Ayla.asi must be deleted");
        assert!(verify_vise_mod(&port, MAP_MOD_ID).unwrap().intact);

        uninstall_vise_mod(&port, MAP_MOD_ID).unwrap();
        let _ = fs::remove_dir_all(&tmp_root);
    }

    #[test]
    fn multi_port_backups_stay_isolated_across_vodka_and_darner() {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let vodka_dir = std::env::temp_dir().join(format!("wiiz_iso_vodka_{now}"));
        let darner_dir = std::env::temp_dir().join(format!("wiiz_iso_darner_{now}"));
        fs::create_dir_all(vodka_dir.join("mods")).unwrap();
        fs::create_dir_all(darner_dir.join("mods")).unwrap();
        fs::write(vodka_dir.join("vodka.exe"), b"VODKA").unwrap();
        fs::write(darner_dir.join("darner-settings.txt"), "DARNER_MENU_SETTINGS_VERSION=3\r\n").unwrap();

        let orig_vodka_vh = b"VODKA_ORIGINAL_VICEHOOK";
        let orig_darner_vh = b"DARNER_ORIGINAL_VICEHOOK";
        fs::write(vodka_dir.join("mods").join("ViceHook.dll"), orig_vodka_vh).unwrap();
        fs::write(darner_dir.join("mods").join("ViceHook.dll"), orig_darner_vh).unwrap();

        let vodka = PortInfo::from_root(&vodka_dir, PortKind::Vodka);
        let darner = PortInfo::from_root(&darner_dir, PortKind::Darner);

        crate::installer::install_mod_core(None, &vodka, "wiiz-menu").unwrap();
        crate::installer::install_mod_core(None, &darner, "wiiz-menu").unwrap();

        // Uninstall VODKA first -> VODKA restores its own ViceHook.dll, MUST NOT touch Darner's backup!
        crate::installer::uninstall_mod(&vodka, "wiiz-menu").unwrap();
        assert_eq!(fs::read(vodka_dir.join("mods").join("ViceHook.dll")).unwrap(), orig_vodka_vh);

        // Now uninstall Darner -> Darner restores its own original ViceHook.dll 1:1!
        crate::installer::uninstall_mod(&darner, "wiiz-menu").unwrap();
        assert_eq!(fs::read(darner_dir.join("mods").join("ViceHook.dll")).unwrap(), orig_darner_vh);

        let _ = fs::remove_dir_all(&vodka_dir);
        let _ = fs::remove_dir_all(&darner_dir);
    }
}
