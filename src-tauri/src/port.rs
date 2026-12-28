use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PortKind {
    Vodka,
    Tequila,
    Whiskey,
    Larp,
    LarpMoreBetter,
    Shadder,
    Nerr,
    Bandaid,
    Minixs,
    Victory,
    Darner,
    Mandy,
    Kelvaroq,
    Custom,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PortInfo {
    pub kind: PortKind,
    pub label: String,
    /// Stable short hash of `root_path` so manifests & backups are strictly isolated per port.
    pub port_key: String,
    pub root_path: String,
    /// Where `xinput1_4.dll` lives, or `None` when the port loads mods natively.
    pub loader_dir: Option<String>,
    pub mods_dir: String,
    /// Optional `darner-settings.txt` directory for `PortKind::Darner`.
    pub darner_home: Option<String>,
    /// Default keyboard key for opening Mod Menu under this port.
    pub open_key: String,
    /// Whether this folder contains Rust port source code (`larp_hle` or `leonida_hle`).
    pub source_layout: Option<String>,
    /// Whether the port's compiled executable already has `VICTORY_ARABIC_PACK` compiled in.
    pub has_native_arabic_hook: bool,
    pub valid: bool,
}

fn local_appdata() -> Option<PathBuf> {
    dirs::data_local_dir()
}

fn roaming_appdata() -> Option<PathBuf> {
    dirs::config_dir()
}

/// Reads `DARNER_HOME_PICKED=<path>` from `%LOCALAPPDATA%\darner\folders.txt` (if present).
fn read_darner_home_picked(default_darner_dir: &Path) -> Option<PathBuf> {
    let folders_txt = default_darner_dir.join("folders.txt");
    let raw = fs::read_to_string(&folders_txt).ok()?;
    for line in raw.lines() {
        let trimmed = line.trim();
        if let Some((k, v)) = trimmed.split_once('=') {
            if k.trim().eq_ignore_ascii_case("DARNER_HOME_PICKED") {
                let val = v.trim().trim_matches('"').trim_matches('\'').trim();
                if !val.is_empty() {
                    return Some(PathBuf::from(val));
                }
            }
        }
    }
    None
}

/// Resolves Darner's effective home directory following Darner's own exact precedence:
/// `DARNER_HOME` env var -> `%LOCALAPPDATA%\darner\folders.txt` (`DARNER_HOME_PICKED`) -> `%LOCALAPPDATA%\darner`.
pub fn resolve_darner_home() -> Option<PathBuf> {
    if let Ok(env_home) = std::env::var("DARNER_HOME") {
        let trimmed = env_home.trim().trim_matches('"').trim();
        if !trimmed.is_empty() {
            return Some(PathBuf::from(trimmed));
        }
    }
    let default_dir = local_appdata()?.join("darner");
    if let Some(picked) = read_darner_home_picked(&default_dir) {
        return Some(picked);
    }
    Some(default_dir)
}

/// Resolves Darner's effective mods directory (`DARNER_MODS_DIR` env var -> `<darner_home>\mods`).
pub fn resolve_darner_mods_dir(dar_home: &Path) -> PathBuf {
    if let Ok(env_mods) = std::env::var("DARNER_MODS_DIR") {
        let trimmed = env_mods.trim().trim_matches('"').trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed);
        }
    }
    dar_home.join("mods")
}

/// Recognizes `%LOCALAPPDATA%` emulator homes (including custom `DARNER_HOME`) even before
/// the user has launched the port for the first time and created those folders on disk.
fn match_known_appdata_home(path: &Path) -> Option<PortKind> {
    let low = path
        .to_string_lossy()
        .trim_end_matches(['\\', '/'])
        .to_ascii_lowercase();
    if let Some(dar) = resolve_darner_home() {
        let dar_low = dar
            .to_string_lossy()
            .trim_end_matches(['\\', '/'])
            .to_ascii_lowercase();
        if low == dar_low || low == format!("{dar_low}\\mods") {
            return Some(PortKind::Darner);
        }
    }
    if let Some(local) = local_appdata() {
        let dar_def = local
            .join("darner")
            .to_string_lossy()
            .to_ascii_lowercase();
        let vic = local
            .join("victory")
            .to_string_lossy()
            .to_ascii_lowercase();
        let larp = local.join("larp").to_string_lossy().to_ascii_lowercase();
        let larp_mods = format!("{larp}\\mods");
        if low == dar_def || low == format!("{dar_def}\\mods") {
            return Some(PortKind::Darner);
        }
        if low == vic || low == format!("{vic}\\mods") {
            return Some(PortKind::Victory);
        }
        if low == larp || low == larp_mods {
            return Some(PortKind::Minixs);
        }
    }
    None
}

/// Ensures the port's home, mods, and loader directories exist before installing mods.
/// Fixes fresh installs on Darner / Victory / MiniXS where `%LOCALAPPDATA%\<port>` has not
/// been created yet because the user hasn't launched the port once before installing mods.
pub fn ensure_port_dirs(port: &PortInfo) -> Result<(), String> {
    if !port.valid {
        return Err("Selected port folder does not exist".to_string());
    }
    let root = Path::new(&port.root_path);
    if !root.is_dir() {
        fs::create_dir_all(root)
            .map_err(|e| format!("Failed to create port folder {}: {e}", root.display()))?;
    }
    let mods = Path::new(&port.mods_dir);
    if !mods.is_dir() {
        fs::create_dir_all(mods)
            .map_err(|e| format!("Failed to create mods folder {}: {e}", mods.display()))?;
    }
    if let Some(ref home) = port.darner_home {
        let hp = Path::new(home);
        if !hp.is_dir() {
            fs::create_dir_all(hp)
                .map_err(|e| format!("Failed to create darner home {}: {e}", hp.display()))?;
        }
    }
    if let Some(ref loader) = port.loader_dir {
        let lp = Path::new(loader);
        if !lp.is_dir() {
            fs::create_dir_all(lp)
                .map_err(|e| format!("Failed to create loader folder {}: {e}", lp.display()))?;
        }
    }
    Ok(())
}

pub fn compute_port_key(root: &Path) -> String {
    let norm = root.to_string_lossy().to_ascii_lowercase();
    let mut h = Sha256::new();
    h.update(norm.as_bytes());
    hex::encode(h.finalize())[..12].to_string()
}

/// Detects whether a port folder contains patchable Rust source code (`larp_hle` or `leonida_hle`).
pub fn detect_source_layout(root: &Path) -> Option<String> {
    if root
        .join("crates")
        .join("larp-hle")
        .join("src")
        .join("modules")
        .join("mod.rs")
        .is_file()
        && root
            .join("crates")
            .join("larp-hle")
            .join("src")
            .join("modules")
            .join("dstorage.rs")
            .is_file()
        && root.join("apps").join("larp").join("src").join("run.rs").is_file()
    {
        return Some("larp_hle".to_string());
    }
    if root
        .join("d3d12")
        .join("crates")
        .join("leonida-hle")
        .join("src")
        .join("modules")
        .join("mod.rs")
        .is_file()
        && root
            .join("d3d12")
            .join("crates")
            .join("leonida-hle")
            .join("src")
            .join("modules")
            .join("dstorage.rs")
            .is_file()
        && root
            .join("d3d12")
            .join("apps")
            .join("leonida")
            .join("src")
            .join("run.rs")
            .is_file()
    {
        return Some("leonida_hle".to_string());
    }
    None
}

fn binary_contains_marker(path: &Path, marker: &[u8]) -> bool {
    let Ok(meta) = fs::metadata(path) else {
        return false;
    };
    // Guard against huge non-binary files; port executables are ~10-60 MB.
    if meta.len() == 0 || meta.len() > 120 * 1024 * 1024 {
        return false;
    }
    let Ok(bytes) = fs::read(path) else {
        return false;
    };
    bytes.windows(marker.len()).any(|w| w == marker)
}

/// Inspects the port's main executable(s) to check if `VICTORY_ARABIC_PACK` is compiled in.
pub fn detect_native_arabic_hook(root: &Path) -> bool {
    const MARKER: &[u8] = b"VICTORY_ARABIC_PACK";
    let candidates = [
        root.join("vodka.exe"),
        root.join("target").join("release").join("vodka.exe"),
        root.join("tequila.exe"),
        root.join("bin").join("tequila.exe"),
        root.join("target").join("release").join("tequila.exe"),
        root.join("whiskey.exe"),
        root.join("target").join("release").join("whiskey.exe"),
        root.join("larp.exe"),
        root.join("bin").join("larp.exe"),
        root.join("target").join("release").join("larp.exe"),
        root.join("runtime").join("bin").join("larp.exe"),
        root.join("kelvaroq.exe"),
        root.join("target").join("release").join("kelvaroq.exe"),
        root.join("victory.exe"),
        root.join("target").join("release").join("victory.exe"),
        root.join("d3d12").join("target").join("diag").join("leonida.exe"),
        root.join("d3d12").join("target").join("release").join("leonida.exe"),
        root.join("bandaid.exe"),
        root.join("target").join("release").join("bandaid.exe"),
        root.join("engine").join("shadder-v10-engine.exe"),
    ];
    candidates.iter().any(|p| p.is_file() && binary_contains_marker(p, MARKER))
}

impl PortInfo {
    pub fn from_root(root: &Path, kind: PortKind) -> Self {
        let mut info = match kind {
            PortKind::Vodka => {
                let exe_dir = if root.join("vodka.exe").is_file()
                    || root.join("vodka-launcher.exe").is_file()
                    || root.join("crates").join("larp-hle").is_dir()
                {
                    root.to_path_buf()
                } else if root.join("bin").join("vodka.exe").is_file() {
                    root.join("bin")
                } else {
                    root.to_path_buf()
                };
                let is_rdna = fs::read_to_string(exe_dir.join("README.md"))
                    .map(|s| s.trim_start().to_ascii_lowercase().starts_with("# vodka-rdna"))
                    .unwrap_or(false)
                    || exe_dir
                        .file_name()
                        .and_then(|n| n.to_str())
                        .map(|s| s.to_ascii_lowercase().contains("rdna"))
                        .unwrap_or(false);
                Self {
                    kind,
                    label: if is_rdna { "VODKA-RDNA" } else { "VODKA" }.to_string(),
                    port_key: compute_port_key(&exe_dir),
                    root_path: exe_dir.to_string_lossy().to_string(),
                    loader_dir: Some(exe_dir.to_string_lossy().to_string()),
                    mods_dir: exe_dir.join("mods").to_string_lossy().to_string(),
                    darner_home: None,
                    open_key: "F4".to_string(),
                    source_layout: None,
                    has_native_arabic_hook: false,
                    valid: exe_dir.is_dir(),
                }
            }
            PortKind::Tequila => {
                let loader = if root.join("tequila.exe").is_file()
                    || root.join("tequila-launcher.exe").is_file()
                    || has_exe_matching(root, "tequila")
                {
                    root.to_path_buf()
                } else if root.join("bin").join("tequila.exe").is_file()
                    || has_exe_matching(&root.join("bin"), "tequila")
                {
                    root.join("bin")
                } else {
                    root.to_path_buf()
                };
                Self {
                    kind,
                    label: "TEQUILA".to_string(),
                    port_key: compute_port_key(root),
                    root_path: root.to_string_lossy().to_string(),
                    loader_dir: Some(loader.to_string_lossy().to_string()),
                    mods_dir: root.join("mods").to_string_lossy().to_string(),
                    darner_home: None,
                    open_key: "F4".to_string(),
                    source_layout: None,
                    has_native_arabic_hook: false,
                    valid: root.is_dir(),
                }
            }
            PortKind::Whiskey => {
                let exe_dir = if root.join("whiskey.exe").is_file()
                    || root.join("whiskey-launcher.exe").is_file()
                {
                    root.to_path_buf()
                } else if root.join("bin").join("whiskey.exe").is_file() {
                    root.join("bin")
                } else {
                    root.to_path_buf()
                };
                Self {
                    kind,
                    label: "WHISKEY".to_string(),
                    port_key: compute_port_key(&exe_dir),
                    root_path: exe_dir.to_string_lossy().to_string(),
                    loader_dir: Some(exe_dir.to_string_lossy().to_string()),
                    mods_dir: exe_dir.join("mods").to_string_lossy().to_string(),
                    darner_home: None,
                    open_key: "F4".to_string(),
                    source_layout: None,
                    has_native_arabic_hook: false,
                    valid: exe_dir.is_dir(),
                }
            }
            PortKind::Larp => {
                let bin_dir = root.join("bin");
                let has_root_larp = root.join("larp.exe").is_file()
                    || has_exe_matching(root, "larp");
                let has_bin_any_exe = bin_dir.is_dir()
                    && fs::read_dir(&bin_dir)
                        .ok()
                        .into_iter()
                        .flatten()
                        .flatten()
                        .any(|e| {
                            e.path()
                                .extension()
                                .and_then(|s| s.to_str())
                                .map(|s| s.eq_ignore_ascii_case("exe"))
                                .unwrap_or(false)
                        });
                let has_bin_larp = bin_dir.is_dir()
                    && (bin_dir.join("larp.exe").is_file()
                        || has_exe_matching(&bin_dir, "larp")
                        || (!has_root_larp && has_bin_any_exe));
                let loader = if has_bin_larp {
                    bin_dir
                } else {
                    root.to_path_buf()
                };
                let label = if root.join("play.cmd").is_file() {
                    "GIMZZY"
                } else if root.join(".larp-root").is_file()
                    || root.join("Play-SeriesX.cmd").is_file()
                {
                    "LARPCITY"
                } else {
                    "LARP"
                };
                Self {
                    kind,
                    label: label.to_string(),
                    port_key: compute_port_key(root),
                    root_path: root.to_string_lossy().to_string(),
                    loader_dir: Some(loader.to_string_lossy().to_string()),
                    mods_dir: root.join("mods").to_string_lossy().to_string(),
                    darner_home: None,
                    open_key: "F4".to_string(),
                    source_layout: None,
                    has_native_arabic_hook: false,
                    valid: root.is_dir(),
                }
            }
            PortKind::LarpMoreBetter => {
                // larp-more-better loads mods\ViceHook.dll natively without xinput1_4.dll.
                Self {
                    kind,
                    label: "LARP-MORE-BETTER".to_string(),
                    port_key: compute_port_key(root),
                    root_path: root.to_string_lossy().to_string(),
                    loader_dir: None,
                    mods_dir: root.join("mods").to_string_lossy().to_string(),
                    darner_home: None,
                    open_key: "F4".to_string(),
                    source_layout: None,
                    has_native_arabic_hook: false,
                    valid: root.is_dir(),
                }
            }
            PortKind::Shadder => {
                // SHADDER loads engine\mods\ViceHook.dll natively without xinput1_4.dll.
                Self {
                    kind,
                    label: "SHADDER".to_string(),
                    port_key: compute_port_key(root),
                    root_path: root.to_string_lossy().to_string(),
                    loader_dir: None,
                    mods_dir: root.join("engine").join("mods").to_string_lossy().to_string(),
                    darner_home: None,
                    open_key: "F4".to_string(),
                    source_layout: None,
                    has_native_arabic_hook: false,
                    valid: root.is_dir(),
                }
            }
            PortKind::Nerr => {
                let runtime = root.join("runtime");
                Self {
                    kind,
                    label: "NERR".to_string(),
                    port_key: compute_port_key(root),
                    root_path: root.to_string_lossy().to_string(),
                    loader_dir: Some(runtime.join("bin").to_string_lossy().to_string()),
                    mods_dir: runtime.join("mods").to_string_lossy().to_string(),
                    darner_home: None,
                    open_key: "F5".to_string(),
                    source_layout: None,
                    has_native_arabic_hook: false,
                    valid: root.is_dir(),
                }
            }
            PortKind::Bandaid => {
                let rel = if root.join("target").join("release").join("bandaid.exe").is_file() {
                    root.join("target").join("release")
                } else {
                    root.to_path_buf()
                };
                Self {
                    kind,
                    label: "BANDAID".to_string(),
                    port_key: compute_port_key(&rel),
                    root_path: rel.to_string_lossy().to_string(),
                    loader_dir: Some(rel.to_string_lossy().to_string()),
                    mods_dir: rel.join("mods").to_string_lossy().to_string(),
                    darner_home: None,
                    open_key: "F4".to_string(),
                    source_layout: None,
                    has_native_arabic_hook: false,
                    valid: rel.is_dir(),
                }
            }
            PortKind::Minixs => {
                let mods = local_appdata()
                    .map(|d| d.join("larp").join("mods"))
                    .unwrap_or_else(|| root.join("mods"));
                let display_root =
                    if root.to_string_lossy().to_ascii_lowercase().ends_with("\\larp\\mods") {
                        mods.clone()
                    } else {
                        root.to_path_buf()
                    };
                Self {
                    kind,
                    label: "MINIXS".to_string(),
                    port_key: compute_port_key(&display_root),
                    root_path: display_root.to_string_lossy().to_string(),
                    loader_dir: None,
                    mods_dir: mods.to_string_lossy().to_string(),
                    darner_home: None,
                    open_key: "F4".to_string(),
                    source_layout: None,
                    has_native_arabic_hook: false,
                    valid: display_root.is_dir()
                        || mods.parent().map(|p| p.is_dir()).unwrap_or(false)
                        || match_known_appdata_home(&display_root).is_some(),
                }
            }
            PortKind::Victory => {
                let vic_home = local_appdata()
                    .map(|d| d.join("victory"))
                    .unwrap_or_else(|| root.to_path_buf());
                let mods = vic_home.join("mods");
                let display_root = if root.join("scripts").is_dir()
                    || root.join("victory.exe").is_file()
                    || root.join("foxhound.exe").is_file()
                    || root.join("OceanDrive.exe").is_file()
                {
                    root.to_path_buf()
                } else {
                    vic_home
                };
                Self {
                    kind,
                    label: "VICTORY".to_string(),
                    port_key: compute_port_key(&display_root),
                    root_path: display_root.to_string_lossy().to_string(),
                    loader_dir: None,
                    mods_dir: mods.to_string_lossy().to_string(),
                    darner_home: None,
                    open_key: "F7".to_string(),
                    source_layout: None,
                    has_native_arabic_hook: false,
                    valid: display_root.is_dir()
                        || match_known_appdata_home(&display_root).is_some(),
                }
            }
            PortKind::Darner => {
                // If user pointed directly at a custom darner home folder containing darner-settings.txt,
                // honor that folder; otherwise follow Darner's own DARNER_HOME -> folders.txt -> %LOCALAPPDATA%\darner.
                let dar_home = if root.join("darner-settings.txt").is_file()
                    || root.join("folders.txt").is_file()
                {
                    root.to_path_buf()
                } else {
                    resolve_darner_home().unwrap_or_else(|| root.to_path_buf())
                };
                let mods = resolve_darner_mods_dir(&dar_home);
                Self {
                    kind,
                    label: "DARNER".to_string(),
                    port_key: compute_port_key(&dar_home),
                    root_path: dar_home.to_string_lossy().to_string(),
                    loader_dir: None,
                    mods_dir: mods.to_string_lossy().to_string(),
                    darner_home: Some(dar_home.to_string_lossy().to_string()),
                    open_key: "F6".to_string(),
                    source_layout: None,
                    has_native_arabic_hook: false,
                    valid: dar_home.is_dir()
                        || root.is_dir()
                        || match_known_appdata_home(&dar_home).is_some(),
                }
            }
            PortKind::Mandy => {
                let vic_mods = local_appdata()
                    .map(|d| d.join("victory").join("mods"))
                    .unwrap_or_else(|| root.join("mods"));
                Self {
                    kind,
                    label: "MANDY".to_string(),
                    port_key: compute_port_key(root),
                    root_path: root.to_string_lossy().to_string(),
                    loader_dir: None,
                    mods_dir: vic_mods.to_string_lossy().to_string(),
                    darner_home: None,
                    open_key: "F7".to_string(),
                    source_layout: None,
                    has_native_arabic_hook: false,
                    valid: root.is_dir(),
                }
            }
            PortKind::Kelvaroq => {
                let vic_mods = local_appdata()
                    .map(|d| d.join("victory").join("mods"))
                    .unwrap_or_else(|| root.join("mods"));
                Self {
                    kind,
                    label: "KELVAROQ".to_string(),
                    port_key: compute_port_key(root),
                    root_path: root.to_string_lossy().to_string(),
                    loader_dir: None,
                    mods_dir: vic_mods.to_string_lossy().to_string(),
                    darner_home: None,
                    open_key: "F7".to_string(),
                    source_layout: None,
                    has_native_arabic_hook: false,
                    valid: root.is_dir(),
                }
            }
            PortKind::Custom => {
                let loader = if root.join("bin").is_dir() {
                    root.join("bin")
                } else {
                    root.to_path_buf()
                };
                let label = root
                    .file_name()
                    .and_then(|n| n.to_str())
                    .map(|s| s.trim().to_ascii_uppercase())
                    .filter(|s| !s.is_empty() && s.len() <= 20)
                    .unwrap_or_else(|| "CUSTOM".to_string());
                Self {
                    kind,
                    label,
                    port_key: compute_port_key(root),
                    root_path: root.to_string_lossy().to_string(),
                    loader_dir: Some(loader.to_string_lossy().to_string()),
                    mods_dir: root.join("mods").to_string_lossy().to_string(),
                    darner_home: None,
                    open_key: "F4".to_string(),
                    source_layout: None,
                    has_native_arabic_hook: false,
                    valid: root.is_dir(),
                }
            }
        };

        let root_p = Path::new(&info.root_path);
        info.source_layout = detect_source_layout(root_p);
        info.has_native_arabic_hook = detect_native_arabic_hook(root_p);
        info
    }

    #[allow(dead_code)]
    pub fn needs_loader(&self) -> bool {
        self.loader_dir.is_some()
    }

    /// Per v0.11.1 (#108): never inject `SDL3.dll` so DualSense adaptive triggers & light bar keep working.
    pub fn supports_optional_sdl3(&self) -> bool {
        false
    }
}

fn has_exe_matching(dir: &Path, prefix: &str) -> bool {
    let Ok(entries) = fs::read_dir(dir) else {
        return false;
    };
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().to_ascii_lowercase();
        if name.starts_with(prefix) && name.ends_with(".exe") && e.path().is_file() {
            return true;
        }
    }
    false
}

fn has_cmd_matching(dir: &Path, prefix: &str) -> bool {
    let Ok(entries) = fs::read_dir(dir) else {
        return false;
    };
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().to_ascii_lowercase();
        if name.starts_with(prefix) && (name.ends_with(".cmd") || name.ends_with(".bat")) && e.path().is_file() {
            return true;
        }
    }
    false
}

fn dir_has_darner(dir: &Path) -> bool {
    dir.join("darner.exe").is_file()
        || dir.join("darner-native.exe").is_file()
        || dir.join("darner-launcher.exe").is_file()
        || dir.join("darner_native.dll").is_file()
        || dir.join("darner-settings.txt").is_file()
        || has_exe_matching(dir, "darner")
        || has_exe_matching(&dir.join("native"), "darner")
        || dir.join("native").join("darner_native.dll").is_file()
}

fn dir_has_tequila(dir: &Path) -> bool {
    dir.join("tequila.exe").is_file()
        || dir.join("tequila-launcher.exe").is_file()
        || dir.join("Play-Tequila.cmd").is_file()
        || has_exe_matching(dir, "tequila")
        || has_exe_matching(&dir.join("bin"), "tequila")
        || has_cmd_matching(dir, "play-tequila")
        || dir.join("target").join("release").join("tequila.exe").is_file()
}

/// Classifies a directory into one of the officially supported ports.
pub fn classify_folder(dir: &Path) -> Option<PortKind> {
    if !dir.is_dir() {
        return None;
    }

    // 1. VODKA (binary or source repo)
    if dir.join("vodka.exe").is_file()
        || dir.join("vodka-launcher.exe").is_file()
        || dir.join("Play-Vodka.cmd").is_file()
        || dir.join("bin").join("vodka.exe").is_file()
        || dir.join("target").join("release").join("vodka.exe").is_file()
        || fs::read_to_string(dir.join("apps").join("larp").join("Cargo.toml"))
            .map(|s| s.contains("name = \"vodka\""))
            .unwrap_or(false)
    {
        return Some(PortKind::Vodka);
    }

    // 1a. TEQUILA (VODKA/LARP-derived port)
    if dir_has_tequila(dir) {
        return Some(PortKind::Tequila);
    }

    // 1b. WHISKEY (VODKA v0.7.0-based fork)
    if dir.join("whiskey.exe").is_file()
        || dir.join("whiskey-launcher.exe").is_file()
        || dir.join("Play-Whiskey.cmd").is_file()
        || dir.join("bin").join("whiskey.exe").is_file()
        || dir.join("target").join("release").join("whiskey.exe").is_file()
    {
        return Some(PortKind::Whiskey);
    }

    // 2. Mandy / Leonida D3D12
    if dir
        .join("d3d12")
        .join("crates")
        .join("leonida-hle")
        .join("src")
        .join("modules")
        .join("mod.rs")
        .is_file()
        || dir.join("scripts").join("play-d3d12.ps1").is_file()
    {
        return Some(PortKind::Mandy);
    }

    // 3. Kelvaroq
    if dir.join("kelvaroq.exe").is_file()
        || dir.join("target").join("release").join("kelvaroq.exe").is_file()
    {
        return Some(PortKind::Kelvaroq);
    }

    // 4. Nerr
    if dir.join("Nerr Launcher.exe").is_file()
        || dir.join("runtime").join("bin").join("larp.exe").is_file()
        || has_exe_matching(&dir.join("runtime").join("bin"), "larp")
    {
        return Some(PortKind::Nerr);
    }

    // 5. bandaid
    if dir.join("bandaid.exe").is_file()
        || dir.join("bandaid-launcher.exe").is_file()
        || dir.join("target").join("release").join("bandaid.exe").is_file()
    {
        return Some(PortKind::Bandaid);
    }

    // 6. MiniXS
    if dir.join("MiniXS.exe").is_file() || dir.join("minixs.exe").is_file() {
        return Some(PortKind::Minixs);
    }

    // 7. VIctory / foxhound / Ocean Drive
    if dir.join("victory.exe").is_file()
        || dir.join("foxhound.exe").is_file()
        || dir.join("OceanDrive.exe").is_file()
        || dir.join("Play-VIctory.cmd").is_file()
        || dir.join("scripts").join("play-foxhound.ps1").is_file()
    {
        return Some(PortKind::Victory);
    }

    // 8. darner (root darner*.exe, darner_native.dll, native\darner*.exe, or darner-settings.txt)
    if dir_has_darner(dir) {
        return Some(PortKind::Darner);
    }

    // 8b. SHADDER (Shadder.exe or engine\shadder*-engine.exe)
    if dir.join("Shadder.exe").is_file()
        || dir.join("shadder.exe").is_file()
        || has_exe_matching(&dir.join("engine"), "shadder")
    {
        return Some(PortKind::Shadder);
    }

    // 9. larp-more-better & LarpCity / GIMZZY / larp-amd / larp-dilih
    if dir.join("bin").join("larp.exe").is_file()
        || has_exe_matching(&dir.join("bin"), "larp")
        || dir.join("larp-launcher.exe").is_file()
        || dir.join("larp.exe").is_file()
        || dir.join(".larp-root").is_file()
        || dir.join("Play-SeriesX.cmd").is_file()
        || dir.join("target").join("release").join("larp.exe").is_file()
        || dir.join("crates").join("larp-hle").join("src").join("modules").join("mod.rs").is_file()
    {
        let is_lmb = fs::read_to_string(dir.join("BUILD.txt"))
            .map(|s| s.trim_start().to_ascii_lowercase().starts_with("larp-more-better"))
            .unwrap_or(false)
            || fs::read_to_string(dir.join("README.md"))
                .map(|s| s.trim_start().to_ascii_lowercase().starts_with("# larp-more-better"))
                .unwrap_or(false)
            || dir
                .file_name()
                .and_then(|n| n.to_str())
                .map(|s| {
                    let low = s.to_ascii_lowercase();
                    low.contains("larp-more-better") || low.contains("larp more better")
                })
                .unwrap_or(false);
        return Some(if is_lmb {
            PortKind::LarpMoreBetter
        } else {
            PortKind::Larp
        });
    }

    // 10. `%LOCALAPPDATA%` / custom Darner emulator homes directly selected
    if let Some(kind) = match_known_appdata_home(dir) {
        return Some(kind);
    }

    // 11. Generic future-proof detector for any VODKA / LARP engine fork
    // (contains D3D12 + shader-replace + dlss folders alongside an .exe)
    if dir.join("D3D12").is_dir()
        && dir.join("shader-replace").is_dir()
        && dir.join("dlss").is_dir()
        && has_exe_matching(dir, "")
    {
        return Some(PortKind::Custom);
    }

    None
}

/// Detects EVERY port installed inside a single folder (for users who drop VODKA, Darner,
/// Tequila, and/or LARP into the same GTA VI game folder).
pub fn detect_all_ports_in_folder(dir: &Path) -> Vec<PortInfo> {
    let mut found = Vec::new();
    let Some(primary) = classify_folder(dir) else {
        return found;
    };
    found.push(PortInfo::from_root(dir, primary));

    if primary != PortKind::Darner && dir_has_darner(dir) {
        found.push(PortInfo::from_root(dir, PortKind::Darner));
    }
    if primary != PortKind::Tequila && dir_has_tequila(dir) {
        found.push(PortInfo::from_root(dir, PortKind::Tequila));
    }
    if primary != PortKind::Whiskey
        && (dir.join("whiskey.exe").is_file() || dir.join("whiskey-launcher.exe").is_file())
    {
        found.push(PortInfo::from_root(dir, PortKind::Whiskey));
    }
    if primary != PortKind::Larp
        && primary != PortKind::LarpMoreBetter
        && (dir.join("bin").join("larp.exe").is_file() || dir.join("larp.exe").is_file())
    {
        found.push(PortInfo::from_root(dir, PortKind::Larp));
    }
    found
}

/// Resolves a user-picked `.exe` or folder to its exact `PortInfo`.
pub fn resolve_port(input: &Path) -> Result<PortInfo, String> {
    if input.is_file() {
        let fname = input
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let parent = input
            .parent()
            .ok_or_else(|| "Selected file has no parent folder".to_string())?;

        if fname == "vodka.exe" || fname == "vodka-launcher.exe" || fname.starts_with("play-vodka") {
            // If user picked `target\release\vodka.exe` in a source repo, step up to repo root.
            if let Some(gp) = parent.parent().and_then(|p| p.parent()) {
                if detect_source_layout(gp).is_some() {
                    return Ok(PortInfo::from_root(gp, PortKind::Vodka));
                }
            }
            return Ok(PortInfo::from_root(parent, PortKind::Vodka));
        }
        if (fname.starts_with("tequila") && fname.ends_with(".exe"))
            || (fname.starts_with("play-tequila") && (fname.ends_with(".cmd") || fname.ends_with(".bat")))
        {
            let parent_name = parent.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if parent_name.eq_ignore_ascii_case("bin") {
                if let Some(gp) = parent.parent() {
                    return Ok(PortInfo::from_root(gp, PortKind::Tequila));
                }
            }
            return Ok(PortInfo::from_root(parent, PortKind::Tequila));
        }
        if fname == "whiskey.exe" || fname == "whiskey-launcher.exe" {
            return Ok(PortInfo::from_root(parent, PortKind::Whiskey));
        }
        if fname == "kelvaroq.exe" {
            return Ok(PortInfo::from_root(parent, PortKind::Kelvaroq));
        }
        if fname == "leonida.exe" {
            if let Some(mandy_root) = parent
                .ancestors()
                .find(|a| detect_source_layout(a).as_deref() == Some("leonida_hle"))
            {
                return Ok(PortInfo::from_root(mandy_root, PortKind::Mandy));
            }
            return Ok(PortInfo::from_root(parent, PortKind::Mandy));
        }
        if fname == "minixs.exe" {
            return Ok(PortInfo::from_root(parent, PortKind::Minixs));
        }
        if fname == "victory.exe" || fname == "foxhound.exe" || fname == "oceandrive.exe" {
            return Ok(PortInfo::from_root(parent, PortKind::Victory));
        }
        if (fname.starts_with("darner") && fname.ends_with(".exe")) || fname == "darner_native.dll" {
            return Ok(PortInfo::from_root(parent, PortKind::Darner));
        }
        if fname == "bandaid.exe" || fname == "bandaid-launcher.exe" {
            return Ok(PortInfo::from_root(parent, PortKind::Bandaid));
        }
        if fname == "nerr launcher.exe" {
            return Ok(PortInfo::from_root(parent, PortKind::Nerr));
        }
        if fname == "shadder.exe" {
            return Ok(PortInfo::from_root(parent, PortKind::Shadder));
        }
        if fname.starts_with("shadder") && fname.ends_with(".exe") {
            let parent_name = parent.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if parent_name.eq_ignore_ascii_case("engine") {
                if let Some(gp) = parent.parent() {
                    return Ok(PortInfo::from_root(gp, PortKind::Shadder));
                }
            }
            return Ok(PortInfo::from_root(parent, PortKind::Shadder));
        }
        if fname.starts_with("larp") && fname.ends_with(".exe") {
            let parent_name = parent.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if parent_name.eq_ignore_ascii_case("bin") {
                if let Some(gp) = parent.parent() {
                    if gp
                        .file_name()
                        .and_then(|n| n.to_str())
                        .map(|s| s.eq_ignore_ascii_case("runtime"))
                        .unwrap_or(false)
                    {
                        if let Some(nerr_root) = gp.parent() {
                            return Ok(PortInfo::from_root(nerr_root, PortKind::Nerr));
                        }
                    }
                    let kind = classify_folder(gp).unwrap_or(PortKind::Larp);
                    return Ok(PortInfo::from_root(gp, kind));
                }
            }
            if parent.join("vodka-launcher.exe").is_file() {
                return Ok(PortInfo::from_root(parent, PortKind::Vodka));
            }
            let kind = classify_folder(parent).unwrap_or(PortKind::Larp);
            return Ok(PortInfo::from_root(parent, kind));
        }

        let kind = classify_folder(parent).unwrap_or(PortKind::Custom);
        return Ok(PortInfo::from_root(parent, kind));
    }

    if input.is_dir() {
        let dir_name = input.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if dir_name.eq_ignore_ascii_case("native")
            && (has_exe_matching(input, "darner") || input.join("darner_native.dll").is_file())
        {
            return Ok(PortInfo::from_root(input, PortKind::Darner));
        }
        if dir_name.eq_ignore_ascii_case("bin") && has_exe_matching(input, "tequila") {
            if let Some(parent) = input.parent() {
                return Ok(PortInfo::from_root(parent, PortKind::Tequila));
            }
        }
        if dir_name.eq_ignore_ascii_case("bin") && has_exe_matching(input, "larp") {
            if let Some(parent) = input.parent() {
                if parent
                    .file_name()
                    .and_then(|n| n.to_str())
                    .map(|s| s.eq_ignore_ascii_case("runtime"))
                    .unwrap_or(false)
                {
                    if let Some(nerr_root) = parent.parent() {
                        return Ok(PortInfo::from_root(nerr_root, PortKind::Nerr));
                    }
                }
                let kind = classify_folder(parent).unwrap_or(PortKind::Larp);
                return Ok(PortInfo::from_root(parent, kind));
            }
        }
        if dir_name.eq_ignore_ascii_case("engine") && has_exe_matching(input, "shadder") {
            if let Some(parent) = input.parent() {
                return Ok(PortInfo::from_root(parent, PortKind::Shadder));
            }
        }
        if dir_name.eq_ignore_ascii_case("runtime")
            && has_exe_matching(&input.join("bin"), "larp")
        {
            if let Some(nerr_root) = input.parent() {
                return Ok(PortInfo::from_root(nerr_root, PortKind::Nerr));
            }
        }

        let kind = classify_folder(input).unwrap_or(PortKind::Custom);
        return Ok(PortInfo::from_root(input, kind));
    }

    // Handle fresh Darner / Victory / MiniXS installs where `%LOCALAPPDATA%\<port>` was saved
    // as `root_path` before the user launched the port once to create that directory.
    if let Some(kind) = match_known_appdata_home(input) {
        return Ok(PortInfo::from_root(input, kind));
    }

    Err("Selected path does not exist".to_string())
}

fn detect_from_vodka_config() -> Vec<PortInfo> {
    let mut out = Vec::new();
    let Some(roaming) = roaming_appdata() else {
        return out;
    };
    let Ok(entries) = fs::read_dir(&roaming) else {
        return out;
    };
    for entry in entries.flatten() {
        let cfg = entry.path().join("launcher-config.json");
        if !cfg.is_file() {
            continue;
        }
        let Ok(raw) = fs::read_to_string(&cfg) else {
            continue;
        };
        let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) else {
            continue;
        };
        if let Some(exe) = val
            .get("paths")
            .and_then(|p| p.get("larpExe"))
            .and_then(|v| v.as_str())
        {
            if !exe.trim().is_empty() {
                if let Ok(info) = resolve_port(Path::new(exe)) {
                    if info.valid {
                        out.push(info);
                    }
                }
            }
        }
    }
    out
}

fn detect_local_appdata_ports() -> Vec<PortInfo> {
    let mut out = Vec::new();
    let Some(local) = local_appdata() else {
        return out;
    };

    let vic = local.join("victory");
    if vic.is_dir() {
        out.push(PortInfo::from_root(&vic, PortKind::Victory));
    }
    if let Some(dar) = resolve_darner_home() {
        if dar.is_dir() {
            out.push(PortInfo::from_root(&dar, PortKind::Darner));
        }
    }
    let dar_default = local.join("darner");
    if dar_default.is_dir() {
        out.push(PortInfo::from_root(&dar_default, PortKind::Darner));
    }
    let minixs_mods = local.join("larp").join("mods");
    if minixs_mods.is_dir() {
        out.push(PortInfo::from_root(&minixs_mods, PortKind::Minixs));
    }
    out
}

fn should_descend(folder_name: &str) -> bool {
    let n = folder_name.to_ascii_lowercase();
    const SKIP: &[&str] = &[
        "windows",
        "programdata",
        "$recycle.bin",
        "system volume information",
        "recovery",
        "perflogs",
        "msocache",
        "node_modules",
        ".git",
        "appdata",
    ];
    if SKIP.iter().any(|s| n == *s) {
        return false;
    }
    const HINTS: &[&str] = &[
        "gta", "game", "vodka", "tequila", "rdna", "whiskey", "bourbon", "larp", "shadder", "nerr",
        "minixs", "bandaid", "victory", "foxhound", "ocean", "darner", "mandy", "leonida",
        "kelvaroq", "gimzzy", "emu", "port", "play", "mod",
    ];
    HINTS.iter().any(|h| n.contains(h))
}

fn scan_dir_recursive(dir: &Path, depth: u8, out: &mut Vec<PortInfo>) {
    let here = detect_all_ports_in_folder(dir);
    if !here.is_empty() {
        out.extend(here);
        return;
    }
    if depth == 0 {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if !p.is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        let sub = detect_all_ports_in_folder(&p);
        if !sub.is_empty() {
            out.extend(sub);
        } else if depth > 1 && should_descend(&name) {
            scan_dir_recursive(&p, depth - 1, out);
        }
    }
}

pub fn auto_detect_ports() -> Vec<PortInfo> {
    let mut raw: Vec<PortInfo> = Vec::new();
    raw.extend(detect_from_vodka_config());
    raw.extend(detect_local_appdata_ports());

    for dir_opt in [dirs::desktop_dir(), dirs::download_dir(), dirs::document_dir()] {
        if let Some(dir) = dir_opt {
            scan_dir_recursive(&dir, 2, &mut raw);
        }
    }

    for letter in b'C'..=b'Z' {
        let root_str = format!("{}:\\", letter as char);
        let root = Path::new(&root_str);
        if !root.exists() {
            continue;
        }
        scan_dir_recursive(root, 3, &mut raw);
    }

    let mut seen: HashSet<String> = HashSet::new();
    let mut unique: Vec<PortInfo> = Vec::new();
    for p in raw {
        if !p.valid {
            continue;
        }
        let key = format!("{:?}|{}", p.kind, p.port_key);
        if seen.insert(key) {
            unique.push(p);
        }
    }

    unique.sort_by_key(|p| match p.kind {
        PortKind::Vodka => 0,
        PortKind::Darner => 1,
        PortKind::Tequila => 2,
        PortKind::Whiskey => 3,
        PortKind::LarpMoreBetter => 4,
        PortKind::Shadder => 5,
        PortKind::Larp => 6,
        PortKind::Mandy => 7,
        PortKind::Nerr => 8,
        PortKind::Bandaid => 9,
        PortKind::Minixs => 10,
        PortKind::Victory => 11,
        PortKind::Kelvaroq => 12,
        PortKind::Custom => 13,
    });
    unique
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_whiskey_and_generic_vodka_forks() {
        let base = std::env::temp_dir().join("wiiz_port_whiskey_test");
        let _ = fs::remove_dir_all(&base);
        let whiskey = base.join("WHISKEY");
        fs::create_dir_all(&whiskey).unwrap();
        fs::write(whiskey.join("whiskey.exe"), b"MZ").unwrap();
        fs::write(whiskey.join("whiskey-launcher.exe"), b"MZ").unwrap();

        assert_eq!(classify_folder(&whiskey), Some(PortKind::Whiskey));
        let info = resolve_port(&whiskey.join("whiskey.exe")).unwrap();
        assert_eq!(info.kind, PortKind::Whiskey);
        assert_eq!(info.label, "WHISKEY");
        assert!(info.loader_dir.is_some());

        // Generic future VODKA-like fork without hardcoded name
        let future_fork = base.join("BOURBON");
        fs::create_dir_all(future_fork.join("D3D12")).unwrap();
        fs::create_dir_all(future_fork.join("shader-replace")).unwrap();
        fs::create_dir_all(future_fork.join("dlss")).unwrap();
        fs::write(future_fork.join("bourbon.exe"), b"MZ").unwrap();
        assert_eq!(classify_folder(&future_fork), Some(PortKind::Custom));
        let f_info = PortInfo::from_root(&future_fork, PortKind::Custom);
        assert_eq!(f_info.label, "BOURBON");

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn detects_shadder_larp_more_better_and_vodka_rdna() {
        let base = std::env::temp_dir().join("wiiz_port_0131_test");
        let _ = fs::remove_dir_all(&base);

        // 1. SHADDER (no xinput1_4 loader, mods under engine\mods)
        let shadder = base.join("SHADDER-v10");
        fs::create_dir_all(shadder.join("engine")).unwrap();
        fs::write(shadder.join("Shadder.exe"), b"MZ").unwrap();
        fs::write(shadder.join("engine").join("shadder-v10-engine.exe"), b"MZ").unwrap();
        assert_eq!(classify_folder(&shadder), Some(PortKind::Shadder));
        let s_info = resolve_port(&shadder.join("engine").join("shadder-v10-engine.exe")).unwrap();
        assert_eq!(s_info.kind, PortKind::Shadder);
        assert_eq!(s_info.label, "SHADDER");
        assert!(s_info.loader_dir.is_none());
        assert!(s_info.mods_dir.ends_with("engine\\mods"));

        // 2. larp-more-better (no xinput1_4 loader, mods under mods)
        let lmb = base.join("LARP MORE BETTER");
        fs::create_dir_all(lmb.join("bin")).unwrap();
        fs::write(lmb.join("bin").join("larp.exe"), b"MZ").unwrap();
        fs::write(lmb.join("BUILD.txt"), "larp-more-better build\n").unwrap();
        assert_eq!(classify_folder(&lmb), Some(PortKind::LarpMoreBetter));
        let l_info = resolve_port(&lmb.join("bin").join("larp.exe")).unwrap();
        assert_eq!(l_info.kind, PortKind::LarpMoreBetter);
        assert_eq!(l_info.label, "LARP-MORE-BETTER");
        assert!(l_info.loader_dir.is_none());

        // 3. vodka-rdna (VODKA layout + VODKA-RDNA label)
        let rdna = base.join("vodka-rdna");
        fs::create_dir_all(&rdna).unwrap();
        fs::write(rdna.join("vodka.exe"), b"MZ").unwrap();
        fs::write(rdna.join("README.md"), "# vodka-rdna\n").unwrap();
        assert_eq!(classify_folder(&rdna), Some(PortKind::Vodka));
        let r_info = PortInfo::from_root(&rdna, PortKind::Vodka);
        assert_eq!(r_info.label, "VODKA-RDNA");
        assert!(r_info.loader_dir.is_some());

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn detects_darner_variants_tequila_and_mixed_port_folders() {
        let base = std::env::temp_dir().join("wiiz_port_multiport_test");
        let _ = fs::remove_dir_all(&base);

        // 1. Darner with native\darner-native.exe & darner_native.dll (no root darner.exe)
        let dar_game = base.join("GTA6-Darner");
        fs::create_dir_all(dar_game.join("native")).unwrap();
        fs::write(dar_game.join("native").join("darner-native.exe"), b"MZ").unwrap();
        fs::write(dar_game.join("native").join("darner_native.dll"), b"MZ").unwrap();
        assert_eq!(classify_folder(&dar_game), Some(PortKind::Darner));
        let dn = resolve_port(&dar_game.join("native").join("darner-native.exe")).unwrap();
        assert_eq!(dn.kind, PortKind::Darner);
        assert!(dn.loader_dir.is_none());
        assert!(dn.darner_home.is_some());
        assert!(dn.valid);
        let dn_dir = resolve_port(&dar_game.join("native")).unwrap();
        assert_eq!(dn_dir.kind, PortKind::Darner);

        // 2. Tequila (both root tequila.exe and bin\tequila.exe + Play-Tequila-3070.cmd)
        let teq = base.join("GTA6-Tequila");
        fs::create_dir_all(&teq).unwrap();
        fs::write(teq.join("tequila.exe"), b"MZ").unwrap();
        fs::write(teq.join("Play-Tequila-3070.cmd"), "set LARP_NO_MODS=1\r\ntequila.exe\r\n").unwrap();
        assert_eq!(classify_folder(&teq), Some(PortKind::Tequila));
        let ti = resolve_port(&teq.join("tequila.exe")).unwrap();
        assert_eq!(ti.kind, PortKind::Tequila);
        assert_eq!(ti.label, "TEQUILA");
        assert_eq!(ti.loader_dir.as_deref(), Some(teq.to_string_lossy().as_ref()));
        let ti_cmd = resolve_port(&teq.join("Play-Tequila-3070.cmd")).unwrap();
        assert_eq!(ti_cmd.kind, PortKind::Tequila);

        let teq_bin = base.join("GTA6-Tequila-Bin");
        fs::create_dir_all(teq_bin.join("bin")).unwrap();
        fs::write(teq_bin.join("bin").join("tequila.exe"), b"MZ").unwrap();
        let tib = resolve_port(&teq_bin.join("bin").join("tequila.exe")).unwrap();
        assert_eq!(tib.kind, PortKind::Tequila);
        assert_eq!(tib.root_path, teq_bin.to_string_lossy());
        assert_eq!(tib.loader_dir.as_deref(), Some(teq_bin.join("bin").to_string_lossy().as_ref()));

        // 3. Mixed folder containing VODKA + Darner (native) + Tequila + LARP
        let mixed = base.join("GTA6-Mixed");
        fs::create_dir_all(mixed.join("native")).unwrap();
        fs::create_dir_all(mixed.join("bin")).unwrap();
        fs::write(mixed.join("vodka.exe"), b"MZ").unwrap();
        fs::write(mixed.join("native").join("darner-native.exe"), b"MZ").unwrap();
        fs::write(mixed.join("tequila.exe"), b"MZ").unwrap();
        fs::write(mixed.join("bin").join("larp.exe"), b"MZ").unwrap();
        let all = detect_all_ports_in_folder(&mixed);
        let kinds: Vec<PortKind> = all.iter().map(|p| p.kind).collect();
        assert!(kinds.contains(&PortKind::Vodka));
        assert!(kinds.contains(&PortKind::Darner));
        assert!(kinds.contains(&PortKind::Tequila));
        assert!(kinds.contains(&PortKind::Larp));

        // 4. Custom DARNER_HOME_PICKED in folders.txt parser
        let fake_dar = base.join("fake_local_darner");
        let custom_home = base.join("MyCustomDarnerHome");
        fs::create_dir_all(&fake_dar).unwrap();
        fs::write(
            fake_dar.join("folders.txt"),
            format!("DARNER_HOME_PICKED=\"{}\"\r\n", custom_home.display()),
        )
        .unwrap();
        assert_eq!(read_darner_home_picked(&fake_dar), Some(custom_home));

        let _ = fs::remove_dir_all(&base);
    }
}
