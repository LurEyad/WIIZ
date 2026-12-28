use crate::installer::OwnedFile;
use crate::packages::{extract_embedded_menu_file, sha256_bytes};
use crate::port::PortInfo;
use std::fs;
use std::path::{Path, PathBuf};

pub const DISCORD_RPC_MOD_ID: &str = "wiiz-discord-rpc";

pub fn port_rpc_toml_path(port: &PortInfo) -> PathBuf {
    PathBuf::from(&port.mods_dir).join("vi_rpc.toml")
}

/// Writes `mods/vi_rpc.toml` with `auto_update = off` and `auto_update_rc = off`
/// so Discord Rich Presence never downloads updates behind Wiiz Launcher's back.
pub fn write_rpc_toml(port: &PortInfo) -> Result<(), String> {
    let mods_dir = PathBuf::from(&port.mods_dir);
    fs::create_dir_all(&mods_dir)
        .map_err(|e| format!("Failed to create mods folder for Discord RPC: {e}"))?;
    let toml_path = port_rpc_toml_path(port);
    let content = "\
# Managed by Wiiz Launcher — updates are controlled exclusively by Wiiz\n\
auto_update = off\n\
auto_update_rc = off\n";
    let tmp = toml_path.with_extension("toml.wiiz_tmp");
    fs::write(&tmp, content)
        .and_then(|_| fs::rename(&tmp, &toml_path))
        .map_err(|e| format!("Failed to write vi_rpc.toml: {e}"))
}

/// Ensures ViceHook.dll (and xinput1_4.dll on loader ports) is present when Discord RPC
/// is installed standalone, and registers shared ownership even when already present on disk
/// so uninstalling Menu or Localization never breaks Discord RPC.
pub fn ensure_shared_runtime_on_install(
    port: &PortInfo,
    owned_files: &mut Vec<OwnedFile>,
) -> Result<(), String> {
    let mods_dir = PathBuf::from(&port.mods_dir);
    let root_dir = PathBuf::from(&port.root_path);
    let mods_vh = mods_dir.join("ViceHook.dll");
    let root_vh = root_dir.join("ViceHook.dll");

    if !mods_vh.is_file() && !root_vh.is_file() {
        if let Ok(vh_bytes) = extract_embedded_menu_file("mods/ViceHook.dll") {
            fs::create_dir_all(&mods_dir)
                .map_err(|e| format!("Failed to create mods folder: {e}"))?;
            let tmp = mods_vh.with_extension("wiiz_tmp");
            fs::write(&tmp, &vh_bytes)
                .and_then(|_| fs::rename(&tmp, &mods_vh))
                .map_err(|e| format!("Failed to deploy shared ViceHook.dll: {e}"))?;
            owned_files.push(OwnedFile {
                archive_path: "mods/ViceHook.dll".to_string(),
                target_path: mods_vh.to_string_lossy().to_string(),
                sha256: sha256_bytes(&vh_bytes),
            });
        }
    } else if mods_vh.is_file() {
        if let Ok(live_hash) = crate::packages::sha256_file(&mods_vh) {
            owned_files.push(OwnedFile {
                archive_path: "mods/ViceHook.dll".to_string(),
                target_path: mods_vh.to_string_lossy().to_string(),
                sha256: live_hash,
            });
        }
    }

    if let Some(ref loader_dir) = port.loader_dir {
        let loader_xi = Path::new(loader_dir).join("xinput1_4.dll");
        if !loader_xi.is_file() {
            if let Ok(xi_bytes) = extract_embedded_menu_file("loader/xinput1_4.dll") {
                let tmp = loader_xi.with_extension("wiiz_tmp");
                fs::write(&tmp, &xi_bytes)
                    .and_then(|_| fs::rename(&tmp, &loader_xi))
                    .map_err(|e| format!("Failed to deploy shared xinput1_4.dll: {e}"))?;
                owned_files.push(OwnedFile {
                    archive_path: "loader/xinput1_4.dll".to_string(),
                    target_path: loader_xi.to_string_lossy().to_string(),
                    sha256: sha256_bytes(&xi_bytes),
                });
            }
        } else if let Ok(live_hash) = crate::packages::sha256_file(&loader_xi) {
            owned_files.push(OwnedFile {
                archive_path: "loader/xinput1_4.dll".to_string(),
                target_path: loader_xi.to_string_lossy().to_string(),
                sha256: live_hash,
            });
        }
    }

    Ok(())
}

pub fn sync_to_port_on_install(port: &PortInfo) -> Result<(), String> {
    write_rpc_toml(port)
}

/// Removes `vi_rpc.toml` and any runtime logs/updater artifacts next to `vi_rpc.asi`.
pub fn cleanup_port_on_uninstall(port: &PortInfo) {
    let mods_dir = PathBuf::from(&port.mods_dir);
    for name in [
        "vi_rpc.toml",
        "vi_rpc.log",
        "vi_rpc.old.log",
        "vi_rpc_update.txt",
        "vi_rpc.asi.old",
        "vi_rpc.asi.new",
        "vi_rpc.asi.bad",
    ] {
        let p = mods_dir.join(name);
        if p.is_file() {
            let _ = fs::remove_file(&p);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::installer;
    use crate::port::{PortInfo, PortKind};

    #[test]
    fn discord_rpc_install_verify_coexist_and_clean_uninstall() {
        let temp = std::env::temp_dir().join(format!(
            "wiiz_discord_rpc_test_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = fs::remove_dir_all(&temp);
        fs::create_dir_all(temp.join("mods")).unwrap();
        fs::write(temp.join("vodka.exe"), b"VODKA_EXE").unwrap();

        let port = PortInfo::from_root(&temp, PortKind::Vodka);

        // 1. Install standalone: deploys mods/vi_rpc.asi + mods/vi_rpc.toml + shared ViceHook + xinput1_4
        let st = installer::install_mod_core(None, &port, DISCORD_RPC_MOD_ID).unwrap();
        assert_eq!(st.status, "installed");
        assert!(temp.join("mods").join("vi_rpc.asi").is_file());
        assert!(temp.join("mods").join("vi_rpc.toml").is_file());
        assert!(temp.join("mods").join("ViceHook.dll").is_file());
        assert!(temp.join("xinput1_4.dll").is_file());

        let toml = fs::read_to_string(port_rpc_toml_path(&port)).unwrap();
        assert!(toml.contains("auto_update = off"));
        assert!(toml.contains("auto_update_rc = off"));

        // 2. SHA-256 verify passes cleanly
        let ver = installer::verify_mod(&port, DISCORD_RPC_MOD_ID).unwrap();
        assert!(ver.intact);
        assert_eq!(ver.ok, 1);

        // 3. Simulate runtime logs and clean uninstall
        fs::write(temp.join("mods").join("vi_rpc.log"), b"rpc log").unwrap();
        fs::write(temp.join("mods").join("vi_rpc.old.log"), b"old log").unwrap();

        let after = installer::uninstall_mod(&port, DISCORD_RPC_MOD_ID).unwrap();
        assert_eq!(after.status, "not_installed");
        assert!(!temp.join("mods").join("vi_rpc.asi").exists());
        assert!(!temp.join("mods").join("vi_rpc.toml").exists());
        assert!(!temp.join("mods").join("vi_rpc.log").exists());
        assert!(!temp.join("mods").join("vi_rpc.old.log").exists());
        assert!(!temp.join("mods").join("ViceHook.dll").exists());
        assert!(!temp.join("xinput1_4.dll").exists());
        assert!(temp.join("vodka.exe").is_file());

        let _ = fs::remove_dir_all(&temp);
    }
}

