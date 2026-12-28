use crate::settings::data_dir;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::borrow::Cow;
#[cfg(not(test))]
use std::fs;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManifestFile {
    pub archive_path: String,
    pub size: u64,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageManifest {
    pub id: String,
    pub version: String,
    pub payload_sha256: String,
    pub payload_size: u64,
    pub installed_size: u64,
    pub file_count: usize,
    #[serde(default)]
    pub string_count: Option<usize>,
    #[serde(default)]
    pub dialogue_count: Option<usize>,
    pub files: Vec<ManifestFile>,
}

/// Summary sent to the frontend for embedded packages.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PackageMeta {
    pub id: String,
    pub version: String,
    pub installed_size: u64,
    pub file_count: usize,
    pub string_count: Option<usize>,
    pub dialogue_count: Option<usize>,
}

// Embedded directly into Wiiz.exe — no external Resources/Mods folder needed.
const WIIZ_MENU_MANIFEST_JSON: &str =
    include_str!("../../packages/wiiz-menu/manifest.json");
const WIIZ_MENU_PAYLOAD_ZIP: &[u8] =
    include_bytes!("../../packages/wiiz-menu/payload.zip");

const WIIZ_LOC_MANIFEST_JSON: &str =
    include_str!("../../packages/wiiz-localization/manifest.json");
const WIIZ_LOC_PAYLOAD_ZIP: &[u8] =
    include_bytes!("../../packages/wiiz-localization/payload.zip");
pub const WIIZ_ARABIC_ASI_BYTES: &[u8] =
    include_bytes!("../../packages/wiiz-localization/WiizArabic.asi");

#[cfg(test)]
const WIIZ_CARS_MANIFEST_JSON: &str =
    include_str!("../../packages/wiiz-cars/manifest.json");
#[cfg(test)]
const WIIZ_CARS_PAYLOAD_ZIP: &[u8] =
    include_bytes!("../../packages/wiiz-cars/payload.zip");

const WIIZ_VISE_CORE_MANIFEST_JSON: &str =
    include_str!("../../packages/wiiz-vise-core/manifest.json");
const WIIZ_VISE_CORE_PAYLOAD_ZIP: &[u8] =
    include_bytes!("../../packages/wiiz-vise-core/payload.zip");

const WIIZ_HUSTLING_MANIFEST_JSON: &str =
    include_str!("../../packages/wiiz-hustling/manifest.json");
const WIIZ_HUSTLING_PAYLOAD_ZIP: &[u8] =
    include_bytes!("../../packages/wiiz-hustling/payload.zip");

const WIIZ_RENT_MANIFEST_JSON: &str =
    include_str!("../../packages/wiiz-rent/manifest.json");
const WIIZ_RENT_PAYLOAD_ZIP: &[u8] =
    include_bytes!("../../packages/wiiz-rent/payload.zip");

const WIIZ_CONTRACTOR_MANIFEST_JSON: &str =
    include_str!("../../packages/wiiz-contractor/manifest.json");
const WIIZ_CONTRACTOR_PAYLOAD_ZIP: &[u8] =
    include_bytes!("../../packages/wiiz-contractor/payload.zip");

const WIIZ_PANDAMART_MANIFEST_JSON: &str =
    include_str!("../../packages/wiiz-pandamart/manifest.json");
const WIIZ_PANDAMART_PAYLOAD_ZIP: &[u8] =
    include_bytes!("../../packages/wiiz-pandamart/payload.zip");

#[cfg(test)]
const WIIZ_POLICE_MANIFEST_JSON: &str =
    include_str!("../../packages/wiiz-police/manifest.json");
#[cfg(test)]
const WIIZ_POLICE_PAYLOAD_ZIP: &[u8] =
    include_bytes!("../../packages/wiiz-police/payload.zip");

const WIIZ_CHAR_EDITOR_MANIFEST_JSON: &str =
    include_str!("../../packages/wiiz-character-editor/manifest.json");
const WIIZ_CHAR_EDITOR_PAYLOAD_ZIP: &[u8] =
    include_bytes!("../../packages/wiiz-character-editor/payload.zip");

const WIIZ_DISCORD_RPC_MANIFEST_JSON: &str =
    include_str!("../../packages/wiiz-discord-rpc/manifest.json");
const WIIZ_DISCORD_RPC_PAYLOAD_ZIP: &[u8] =
    include_bytes!("../../packages/wiiz-discord-rpc/payload.zip");

const WIIZ_MAP_MANIFEST_JSON: &str =
    include_str!("../../packages/wiiz-map/manifest.json");
const WIIZ_MAP_PAYLOAD_ZIP: &[u8] =
    include_bytes!("../../packages/wiiz-map/payload.zip");

pub struct EmbeddedPackage {
    pub manifest: PackageManifest,
    pub payload_zip: Cow<'static, [u8]>,
}

pub fn remote_package_dir(id: &str) -> Result<PathBuf, String> {
    Ok(data_dir()?.join("remote_packages").join(id))
}

#[cfg(not(test))]
fn try_load_remote_override(id: &str, embedded_ver: &str) -> Option<EmbeddedPackage> {
    let dir = remote_package_dir(id).ok()?;
    let man_path = dir.join("manifest.json");
    let zip_path = dir.join("payload.zip");
    if !man_path.is_file() || !zip_path.is_file() {
        return None;
    }
    let raw_man = fs::read_to_string(&man_path).ok()?;
    let manifest: PackageManifest = serde_json::from_str(raw_man.trim_start_matches('\u{feff}')).ok()?;
    if !crate::updater::is_version_newer(&manifest.version, embedded_ver) {
        return None;
    }
    let bytes = fs::read(&zip_path).ok()?;
    if !sha256_bytes(&bytes).eq_ignore_ascii_case(&manifest.payload_sha256) {
        return None;
    }
    Some(EmbeddedPackage {
        manifest,
        payload_zip: Cow::Owned(bytes),
    })
}

#[cfg(test)]
fn try_load_remote_override(_id: &str, _embedded_ver: &str) -> Option<EmbeddedPackage> {
    None
}

pub fn get_embedded_package(id: &str) -> Result<EmbeddedPackage, String> {
    let embedded = match id {
        "wiiz-menu" => {
            let manifest: PackageManifest =
                serde_json::from_str(WIIZ_MENU_MANIFEST_JSON.trim_start_matches('\u{feff}'))
                    .map_err(|e| format!("Corrupted embedded menu manifest: {e}"))?;
            EmbeddedPackage {
                manifest,
                payload_zip: Cow::Borrowed(WIIZ_MENU_PAYLOAD_ZIP),
            }
        }
        "wiiz-localization" => {
            let manifest: PackageManifest =
                serde_json::from_str(WIIZ_LOC_MANIFEST_JSON.trim_start_matches('\u{feff}'))
                    .map_err(|e| format!("Corrupted embedded localization manifest: {e}"))?;
            EmbeddedPackage {
                manifest,
                payload_zip: Cow::Borrowed(WIIZ_LOC_PAYLOAD_ZIP),
            }
        }
        #[cfg(test)]
        "wiiz-cars" => {
            let manifest: PackageManifest =
                serde_json::from_str(WIIZ_CARS_MANIFEST_JSON.trim_start_matches('\u{feff}'))
                    .map_err(|e| format!("Corrupted embedded cars manifest: {e}"))?;
            EmbeddedPackage {
                manifest,
                payload_zip: Cow::Borrowed(WIIZ_CARS_PAYLOAD_ZIP),
            }
        }
        "wiiz-vise-core" => {
            let manifest: PackageManifest =
                serde_json::from_str(WIIZ_VISE_CORE_MANIFEST_JSON.trim_start_matches('\u{feff}'))
                    .map_err(|e| format!("Corrupted embedded VISE core manifest: {e}"))?;
            EmbeddedPackage {
                manifest,
                payload_zip: Cow::Borrowed(WIIZ_VISE_CORE_PAYLOAD_ZIP),
            }
        }
        "wiiz-hustling" => {
            let manifest: PackageManifest =
                serde_json::from_str(WIIZ_HUSTLING_MANIFEST_JSON.trim_start_matches('\u{feff}'))
                    .map_err(|e| format!("Corrupted embedded hustling manifest: {e}"))?;
            EmbeddedPackage {
                manifest,
                payload_zip: Cow::Borrowed(WIIZ_HUSTLING_PAYLOAD_ZIP),
            }
        }
        "wiiz-rent" => {
            let manifest: PackageManifest =
                serde_json::from_str(WIIZ_RENT_MANIFEST_JSON.trim_start_matches('\u{feff}'))
                    .map_err(|e| format!("Corrupted embedded rent manifest: {e}"))?;
            EmbeddedPackage {
                manifest,
                payload_zip: Cow::Borrowed(WIIZ_RENT_PAYLOAD_ZIP),
            }
        }
        "wiiz-contractor" => {
            let manifest: PackageManifest =
                serde_json::from_str(WIIZ_CONTRACTOR_MANIFEST_JSON.trim_start_matches('\u{feff}'))
                    .map_err(|e| format!("Corrupted embedded contractor manifest: {e}"))?;
            EmbeddedPackage {
                manifest,
                payload_zip: Cow::Borrowed(WIIZ_CONTRACTOR_PAYLOAD_ZIP),
            }
        }
        "wiiz-pandamart" => {
            let manifest: PackageManifest =
                serde_json::from_str(WIIZ_PANDAMART_MANIFEST_JSON.trim_start_matches('\u{feff}'))
                    .map_err(|e| format!("Corrupted embedded pandamart manifest: {e}"))?;
            EmbeddedPackage {
                manifest,
                payload_zip: Cow::Borrowed(WIIZ_PANDAMART_PAYLOAD_ZIP),
            }
        }
        #[cfg(test)]
        "wiiz-police" => {
            let manifest: PackageManifest =
                serde_json::from_str(WIIZ_POLICE_MANIFEST_JSON.trim_start_matches('\u{feff}'))
                    .map_err(|e| format!("Corrupted embedded police manifest: {e}"))?;
            EmbeddedPackage {
                manifest,
                payload_zip: Cow::Borrowed(WIIZ_POLICE_PAYLOAD_ZIP),
            }
        }
        "wiiz-character-editor" => {
            let manifest: PackageManifest = serde_json::from_str(
                WIIZ_CHAR_EDITOR_MANIFEST_JSON.trim_start_matches('\u{feff}'),
            )
            .map_err(|e| format!("Corrupted embedded character editor manifest: {e}"))?;
            EmbeddedPackage {
                manifest,
                payload_zip: Cow::Borrowed(WIIZ_CHAR_EDITOR_PAYLOAD_ZIP),
            }
        }
        "wiiz-discord-rpc" => {
            let manifest: PackageManifest = serde_json::from_str(
                WIIZ_DISCORD_RPC_MANIFEST_JSON.trim_start_matches('\u{feff}'),
            )
            .map_err(|e| format!("Corrupted embedded discord rpc manifest: {e}"))?;
            EmbeddedPackage {
                manifest,
                payload_zip: Cow::Borrowed(WIIZ_DISCORD_RPC_PAYLOAD_ZIP),
            }
        }
        "wiiz-map" => {
            let manifest: PackageManifest =
                serde_json::from_str(WIIZ_MAP_MANIFEST_JSON.trim_start_matches('\u{feff}'))
                    .map_err(|e| format!("Corrupted embedded interactive map manifest: {e}"))?;
            EmbeddedPackage {
                manifest,
                payload_zip: Cow::Borrowed(WIIZ_MAP_PAYLOAD_ZIP),
            }
        }
        _ => return Err(format!("Unknown package: {id}")),
    };
    if let Some(remote) = try_load_remote_override(id, &embedded.manifest.version) {
        return Ok(remote);
    }
    Ok(embedded)
}

pub fn list_embedded_packages() -> Vec<PackageMeta> {
    let mut out = Vec::new();
    for id in [
        "wiiz-menu",
        "wiiz-localization",
        "wiiz-hustling",
        "wiiz-rent",
        "wiiz-contractor",
        "wiiz-pandamart",
        "wiiz-character-editor",
        "wiiz-map",
        "wiiz-discord-rpc",
    ] {
        if let Ok(pkg) = get_embedded_package(id) {
            out.push(PackageMeta {
                id: pkg.manifest.id,
                version: pkg.manifest.version,
                installed_size: pkg.manifest.installed_size,
                file_count: pkg.manifest.file_count,
                string_count: pkg.manifest.string_count,
                dialogue_count: pkg.manifest.dialogue_count,
            });
        }
    }
    out
}

/// Extracts a single file from the embedded `wiiz-menu` archive (used to share `xinput1_4.dll`
/// and `ViceHook.dll` with `WiizArabic.asi` without duplicating binaries inside `Wiiz.exe`).
pub fn extract_embedded_menu_file(archive_path: &str) -> Result<Vec<u8>, String> {
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(WIIZ_MENU_PAYLOAD_ZIP))
        .map_err(|e| format!("Failed to open embedded loader archive: {e}"))?;
    let mut entry = archive
        .by_name(archive_path)
        .map_err(|_| format!("Missing embedded loader file: {archive_path}"))?;
    let mut buf = Vec::with_capacity(entry.size() as usize);
    entry
        .read_to_end(&mut buf)
        .map_err(|e| format!("Failed to read {archive_path}: {e}"))?;
    Ok(buf)
}

pub fn sha256_bytes(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}

pub fn sha256_file(path: &Path) -> Result<String, String> {
    let mut file = File::open(path).map_err(|e| format!("Failed to open file: {e}"))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|e| format!("Failed to read file: {e}"))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex::encode(hasher.finalize()))
}
