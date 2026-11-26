use crate::models::{CatalogApp, HubSettings, InstallKind, InstalledRecord};
use crate::storage::HubStorage;
use chrono::Utc;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Attempts to detect if `app` is already installed on the local machine
/// even if it was installed outside of Ashkan Hub.
pub fn detect_installed(
    app: &CatalogApp,
    storage: &HubStorage,
    settings: &HubSettings,
) -> Option<InstalledRecord> {
    // 1. Check Obsidian plugin if vault path is configured
    if let (Some(plugin_id), Some(vault)) = (
        app.detect.obsidian_plugin_id.as_deref(),
        settings.obsidian_vault_path.as_deref(),
    ) {
        let plugin_dir = Path::new(vault)
            .join(".obsidian")
            .join("plugins")
            .join(plugin_id);
        let manifest_path = plugin_dir.join("manifest.json");
        if manifest_path.exists() {
            let version = std::fs::read_to_string(&manifest_path)
                .ok()
                .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
                .and_then(|v| v.get("version")?.as_str().map(|s| s.to_string()))
                .unwrap_or_else(|| "installed".to_string());
            return Some(InstalledRecord {
                app_id: app.id.clone(),
                version,
                install_kind: InstallKind::ObsidianPlugin,
                install_path: Some(plugin_dir.to_string_lossy().to_string()),
                installed_at: Utc::now(),
                uninstall_hint: None,
                detected_externally: true,
            });
        }
    }

    // 2. macOS .app bundle detection
    #[cfg(target_os = "macos")]
    if let Some(bundle_name) = app.detect.macos_app.as_deref() {
        let mut candidates = vec![PathBuf::from("/Applications").join(bundle_name)];
        if let Some(home) = dirs::home_dir() {
            candidates.push(home.join("Applications").join(bundle_name));
        }
        for path in candidates {
            if path.exists() {
                let version = read_macos_bundle_version(&path)
                    .unwrap_or_else(|| "installed".to_string());
                return Some(InstalledRecord {
                    app_id: app.id.clone(),
                    version,
                    install_kind: InstallKind::Dmg,
                    install_path: Some(path.to_string_lossy().to_string()),
                    installed_at: Utc::now(),
                    uninstall_hint: None,
                    detected_externally: true,
                });
            }
        }
    }

    // 3. Windows local app or portable install detection
    #[cfg(target_os = "windows")]
    {
        if let Some(exe_name) = app.detect.windows_exe.as_deref() {
            let hub_app_dir = storage.apps_dir().join(&app.id);
            let hub_bin = storage.bin_dir().join(exe_name);
            if hub_bin.exists() {
                return Some(InstalledRecord {
                    app_id: app.id.clone(),
                    version: "installed".to_string(),
                    install_kind: InstallKind::RawBin,
                    install_path: Some(hub_bin.to_string_lossy().to_string()),
                    installed_at: Utc::now(),
                    uninstall_hint: None,
                    detected_externally: true,
                });
            }
            if hub_app_dir.exists() {
                return Some(InstalledRecord {
                    app_id: app.id.clone(),
                    version: "installed".to_string(),
                    install_kind: InstallKind::PortableZip,
                    install_path: Some(hub_app_dir.to_string_lossy().to_string()),
                    installed_at: Utc::now(),
                    uninstall_hint: None,
                    detected_externally: true,
                });
            }
        }
    }

    // 4. Cross-platform CLI binary in PATH or ~/.local/bin or ~/.ashkan-hub/bin
    if let Some(bin_name) = app.detect.binary.as_deref() {
        let mut search_paths: Vec<PathBuf> = vec![storage.bin_dir().join(bin_name)];
        if let Some(home) = dirs::home_dir() {
            search_paths.push(home.join(".local/bin").join(bin_name));
            search_paths.push(home.join(".dotnet/tools").join(bin_name));
        }
        for path in search_paths {
            if path.exists() {
                let version = probe_binary_version(&path)
                    .unwrap_or_else(|| "installed".to_string());
                return Some(InstalledRecord {
                    app_id: app.id.clone(),
                    version,
                    install_kind: InstallKind::RawBin,
                    install_path: Some(path.to_string_lossy().to_string()),
                    installed_at: Utc::now(),
                    uninstall_hint: None,
                    detected_externally: true,
                });
            }
        }
        if let Some(found) = which_in_path(bin_name) {
            let version = probe_binary_version(&found).unwrap_or_else(|| "installed".to_string());
            return Some(InstalledRecord {
                app_id: app.id.clone(),
                version,
                install_kind: InstallKind::RawBin,
                install_path: Some(found.to_string_lossy().to_string()),
                installed_at: Utc::now(),
                uninstall_hint: None,
                detected_externally: true,
            });
        }
    }

    None
}

#[cfg(target_os = "macos")]
fn read_macos_bundle_version(app_path: &Path) -> Option<String> {
    let plist = app_path.join("Contents/Info.plist");
    if !plist.exists() {
        return None;
    }
    let out = Command::new("/usr/libexec/PlistBuddy")
        .args(["-c", "Print :CFBundleShortVersionString"])
        .arg(&plist)
        .output()
        .ok()?;
    if out.status.success() {
        let v = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if !v.is_empty() {
            return Some(v);
        }
    }
    None
}

fn probe_binary_version(path: &Path) -> Option<String> {
    let out = Command::new(path).arg("--version").output().ok()?;
    if !out.status.success() {
        return None;
    }
    let stdout = String::from_utf8_lossy(&out.stdout);
    let re = regex::Regex::new(r"v?(\d+\.\d+(?:\.\d+)?)").ok()?;
    re.captures(&stdout)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_string())
}

fn which_in_path(bin_name: &str) -> Option<PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(bin_name);
        if candidate.is_file() {
            return Some(candidate);
        }
        #[cfg(target_os = "windows")]
        {
            let exe_candidate = dir.join(format!("{bin_name}.exe"));
            if exe_candidate.is_file() {
                return Some(exe_candidate);
            }
        }
    }
    None
}
