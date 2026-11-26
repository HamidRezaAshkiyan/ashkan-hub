use crate::github::{parse_sha256_for_asset, GitHubClient};
use crate::models::{
    CatalogApp, HubSettings, InstallKind, InstallProgressEvent, InstallRule, InstalledRecord,
    ReleaseAsset, ReleaseInfo,
};
use crate::storage::HubStorage;
use chrono::Utc;
use futures_util::StreamExt;
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum InstallError {
    #[error("No compatible installer rule for this OS/architecture")]
    UnsupportedPlatform,
    #[error("No matching release asset found for {0}")]
    AssetNotFound(String),
    #[error("Obsidian vault path is not configured in Settings")]
    ObsidianVaultNotSet,
    #[error("Download failed: {0}")]
    Download(String),
    #[error("SHA256 mismatch: expected {expected}, got {actual}")]
    ChecksumMismatch { expected: String, actual: String },
    #[error("Installation command failed: {0}")]
    CommandFailed(String),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Archive error: {0}")]
    Archive(String),
    #[error("Storage error: {0}")]
    Storage(#[from] crate::storage::StorageError),
}

pub async fn download_asset_with_progress<F>(
    client: &GitHubClient,
    app_id: &str,
    asset: &ReleaseAsset,
    dest_path: &Path,
    mut on_progress: F,
) -> Result<String, InstallError>
where
    F: FnMut(InstallProgressEvent),
{
    if let Some(parent) = dest_path.parent() {
        fs::create_dir_all(parent)?;
    }

    on_progress(InstallProgressEvent {
        app_id: app_id.to_string(),
        stage: "downloading".to_string(),
        message: format!("Downloading {}...", asset.name),
        downloaded_bytes: 0,
        total_bytes: Some(asset.size),
        percent: Some(0.0),
        done: false,
        error: None,
    });

    let mut req = client.http().get(&asset.download_url);
    if let Some(tok) = client.token() {
        req = req.header(reqwest::header::AUTHORIZATION, format!("Bearer {tok}"));
    }

    let resp = req
        .send()
        .await
        .map_err(|e| InstallError::Download(e.to_string()))?;

    if !resp.status().is_success() {
        return Err(InstallError::Download(format!(
            "HTTP {} while downloading {}",
            resp.status(),
            asset.name
        )));
    }

    let total = resp.content_length().or(Some(asset.size));
    let mut file = File::create(dest_path)?;
    let mut hasher = Sha256::new();
    let mut downloaded: u64 = 0;
    let mut stream = resp.bytes_stream();

    while let Some(chunk) = stream.next().await {
        let bytes = chunk.map_err(|e| InstallError::Download(e.to_string()))?;
        file.write_all(&bytes)?;
        hasher.update(&bytes);
        downloaded += bytes.len() as u64;
        let percent = total
            .filter(|t| *t > 0)
            .map(|t| ((downloaded as f32 / t as f32) * 100.0).min(100.0));
        on_progress(InstallProgressEvent {
            app_id: app_id.to_string(),
            stage: "downloading".to_string(),
            message: format!("Downloading {}...", asset.name),
            downloaded_bytes: downloaded,
            total_bytes: total,
            percent,
            done: false,
            error: None,
        });
    }

    file.flush()?;
    let sha256_hex = hex::encode(hasher.finalize());
    Ok(sha256_hex)
}

async fn verify_checksum_if_available(
    client: &GitHubClient,
    release: &ReleaseInfo,
    asset_name: &str,
    actual_sha256: &str,
) -> Result<(), InstallError> {
    let checksum_asset = release.assets.iter().find(|a| {
        let lower = a.name.to_lowercase();
        lower == "sha256sums.txt"
            || lower == "checksums.txt"
            || lower == format!("{}.sha256", asset_name.to_lowercase())
    });

    if let Some(cs) = checksum_asset {
        if let Ok(text) = client.fetch_text(&cs.download_url).await {
            if let Some(expected) = parse_sha256_for_asset(&text, asset_name) {
                if expected != actual_sha256.to_lowercase() {
                    return Err(InstallError::ChecksumMismatch {
                        expected,
                        actual: actual_sha256.to_string(),
                    });
                }
            }
        }
    }
    Ok(())
}

pub async fn install_app<F>(
    app: &CatalogApp,
    rule: &InstallRule,
    release: Option<&ReleaseInfo>,
    asset_override: Option<&ReleaseAsset>,
    client: &GitHubClient,
    storage: &HubStorage,
    settings: &HubSettings,
    mut on_progress: F,
) -> Result<InstalledRecord, InstallError>
where
    F: FnMut(InstallProgressEvent),
{
    let version = release
        .map(|r| r.tag_name.clone())
        .unwrap_or_else(|| "latest".to_string());

    match &rule.kind {
        InstallKind::QrRelease => {
            return Err(InstallError::UnsupportedPlatform);
        }
        InstallKind::DotnetTool => {
            let pkg = rule
                .package_id
                .as_deref()
                .ok_or_else(|| InstallError::AssetNotFound("dotnet package_id".to_string()))?;
            on_progress(progress_stage(&app.id, "installing", format!("Installing .NET tool {pkg}...")));
            let status = Command::new("dotnet")
                .args(["tool", "update", "-g", pkg])
                .status()
                .map_err(|e| InstallError::CommandFailed(format!("dotnet not found: {e}")))?;
            if !status.success() {
                return Err(InstallError::CommandFailed(format!(
                    "dotnet tool update -g {pkg} exited with {status}"
                )));
            }
            let record = InstalledRecord {
                app_id: app.id.clone(),
                version,
                install_kind: InstallKind::DotnetTool,
                install_path: Some(pkg.to_string()),
                installed_at: Utc::now(),
                uninstall_hint: Some(pkg.to_string()),
                detected_externally: false,
            };
            storage.record_install(record.clone())?;
            on_progress(progress_done(&app.id, format!("Installed {}", app.name)));
            return Ok(record);
        }
        InstallKind::NpmPackage => {
            let pkg = rule
                .package_id
                .as_deref()
                .ok_or_else(|| InstallError::AssetNotFound("npm package_id".to_string()))?;
            on_progress(progress_stage(&app.id, "installing", format!("Installing npm package {pkg}...")));
            let npm_bin = if cfg!(target_os = "windows") { "npm.cmd" } else { "npm" };
            let status = Command::new(npm_bin)
                .args(["install", "-g", pkg])
                .status()
                .map_err(|e| InstallError::CommandFailed(format!("npm not found: {e}")))?;
            if !status.success() {
                return Err(InstallError::CommandFailed(format!(
                    "npm install -g {pkg} exited with {status}"
                )));
            }
            let record = InstalledRecord {
                app_id: app.id.clone(),
                version,
                install_kind: InstallKind::NpmPackage,
                install_path: Some(pkg.to_string()),
                installed_at: Utc::now(),
                uninstall_hint: Some(app.detect.binary.clone().unwrap_or_else(|| pkg.to_string())),
                detected_externally: false,
            };
            storage.record_install(record.clone())?;
            on_progress(progress_done(&app.id, format!("Installed {}", app.name)));
            return Ok(record);
        }
        InstallKind::ScriptUrl => {
            let url = rule
                .script_url
                .as_deref()
                .ok_or_else(|| InstallError::AssetNotFound("script_url".to_string()))?;
            let filename = url.split('/').last().unwrap_or("install.sh");
            let script_path = storage.downloads_dir().join(&app.id).join(filename);
            if let Some(p) = script_path.parent() {
                fs::create_dir_all(p)?;
            }
            on_progress(progress_stage(&app.id, "downloading", format!("Fetching {filename}...")));
            let content = client
                .fetch_text(url)
                .await
                .map_err(|e| InstallError::Download(e.to_string()))?;
            fs::write(&script_path, content)?;

            on_progress(progress_stage(
                &app.id,
                "installing",
                format!("Downloaded script to {}", script_path.display()),
            ));
            let record = InstalledRecord {
                app_id: app.id.clone(),
                version,
                install_kind: InstallKind::ScriptUrl,
                install_path: Some(script_path.to_string_lossy().to_string()),
                installed_at: Utc::now(),
                uninstall_hint: None,
                detected_externally: false,
            };
            storage.record_install(record.clone())?;
            on_progress(progress_done(
                &app.id,
                format!("Downloaded installer script for {}", app.name),
            ));
            return Ok(record);
        }
        InstallKind::ObsidianPlugin => {
            let vault = settings
                .obsidian_vault_path
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .ok_or(InstallError::ObsidianVaultNotSet)?;
            let plugin_id = rule
                .package_id
                .as_deref()
                .unwrap_or(&app.id);
            let rel = release.ok_or_else(|| InstallError::AssetNotFound(app.name.clone()))?;
            let plugin_dir = Path::new(vault)
                .join(".obsidian")
                .join("plugins")
                .join(plugin_id);
            fs::create_dir_all(&plugin_dir)?;

            for filename in ["main.js", "manifest.json", "styles.css"] {
                if let Some(asset) = rel.assets.iter().find(|a| a.name == filename) {
                    let dest = plugin_dir.join(filename);
                    download_asset_with_progress(client, &app.id, asset, &dest, &mut on_progress)
                        .await?;
                }
            }
            let record = InstalledRecord {
                app_id: app.id.clone(),
                version,
                install_kind: InstallKind::ObsidianPlugin,
                install_path: Some(plugin_dir.to_string_lossy().to_string()),
                installed_at: Utc::now(),
                uninstall_hint: None,
                detected_externally: false,
            };
            storage.record_install(record.clone())?;
            on_progress(progress_done(
                &app.id,
                format!("Installed Obsidian plugin into {}", plugin_dir.display()),
            ));
            return Ok(record);
        }
        _ => {}
    }

    // Asset-backed installation
    let rel = release.ok_or_else(|| InstallError::AssetNotFound(app.name.clone()))?;
    let asset = if let Some(ov) = asset_override {
        ov.clone()
    } else {
        crate::catalog::match_asset_for_rule(&rel.assets, rule)
            .ok_or_else(|| InstallError::AssetNotFound(app.name.clone()))?
    };

    let download_dest = storage
        .downloads_dir()
        .join(&app.id)
        .join(&version)
        .join(&asset.name);

    let sha256 =
        download_asset_with_progress(client, &app.id, &asset, &download_dest, &mut on_progress)
            .await?;

    on_progress(progress_stage(&app.id, "verifying", "Verifying checksum...".to_string()));
    verify_checksum_if_available(client, rel, &asset.name, &sha256).await?;

    on_progress(progress_stage(
        &app.id,
        "installing",
        format!("Installing {}...", asset.name),
    ));

    let install_path = match rule.kind {
        InstallKind::Dmg => install_macos_dmg(&download_dest)?,
        InstallKind::AppZip => install_macos_app_zip(&download_dest)?,
        InstallKind::Pkg => install_macos_pkg(&download_dest)?,
        InstallKind::RawBin => install_raw_binary(
            &download_dest,
            rule.binary_name.as_deref().unwrap_or(&app.id),
            storage,
        )?,
        InstallKind::TarGzBin => install_tar_gz_bin(
            &download_dest,
            rule.binary_name.as_deref().unwrap_or(&app.id),
            storage,
        )?,
        InstallKind::PortableZip => install_portable_zip(&download_dest, &app.id, storage)?,
        InstallKind::ExeInstaller => install_windows_exe(&download_dest)?,
        InstallKind::Msi => install_windows_msi(&download_dest)?,
        InstallKind::Msix => install_windows_msix(&download_dest)?,
        InstallKind::PipWheel => install_pip_wheel(&download_dest)?,
        _ => download_dest.to_string_lossy().to_string(),
    };

    let record = InstalledRecord {
        app_id: app.id.clone(),
        version,
        install_kind: rule.kind.clone(),
        install_path: Some(install_path),
        installed_at: Utc::now(),
        uninstall_hint: rule.package_id.clone(),
        detected_externally: false,
    };
    storage.record_install(record.clone())?;
    on_progress(progress_done(&app.id, format!("Successfully installed {}", app.name)));
    Ok(record)
}

pub fn uninstall_app(
    app: &CatalogApp,
    record: &InstalledRecord,
    storage: &HubStorage,
) -> Result<String, InstallError> {
    match record.install_kind {
        InstallKind::DotnetTool => {
            let pkg = record
                .uninstall_hint
                .as_deref()
                .or(record.install_path.as_deref())
                .unwrap_or(&app.id);
            let status = Command::new("dotnet")
                .args(["tool", "uninstall", "-g", pkg])
                .status()
                .map_err(|e| InstallError::CommandFailed(e.to_string()))?;
            if !status.success() {
                return Err(InstallError::CommandFailed(format!(
                    "dotnet tool uninstall -g {pkg} failed"
                )));
            }
        }
        InstallKind::NpmPackage => {
            let pkg = record
                .uninstall_hint
                .as_deref()
                .unwrap_or(&app.id);
            let npm_bin = if cfg!(target_os = "windows") { "npm.cmd" } else { "npm" };
            let status = Command::new(npm_bin)
                .args(["uninstall", "-g", pkg])
                .status()
                .map_err(|e| InstallError::CommandFailed(e.to_string()))?;
            if !status.success() {
                return Err(InstallError::CommandFailed(format!(
                    "npm uninstall -g {pkg} failed"
                )));
            }
        }
        InstallKind::PipWheel => {
            let pkg = record.uninstall_hint.as_deref().unwrap_or(&app.id);
            let pip = if cfg!(target_os = "windows") { "pip" } else { "pip3" };
            let status = Command::new(pip)
                .args(["uninstall", "-y", pkg])
                .status()
                .map_err(|e| InstallError::CommandFailed(e.to_string()))?;
            if !status.success() {
                return Err(InstallError::CommandFailed(format!(
                    "{pip} uninstall -y {pkg} failed"
                )));
            }
        }
        InstallKind::Msix => {
            #[cfg(target_os = "windows")]
            if let Some(name) = app.detect.msix_name.as_deref() {
                let cmd = format!("Get-AppxPackage *{name}* | Remove-AppxPackage");
                let _ = Command::new("pwsh").args(["-Command", &cmd]).status();
            }
        }
        _ => {
            if let Some(path_str) = &record.install_path {
                let path = Path::new(path_str);
                if path.exists() {
                    if path.is_dir() {
                        fs::remove_dir_all(path)?;
                    } else {
                        fs::remove_file(path)?;
                    }
                }
            }
        }
    }

    storage.remove_install(&app.id)?;
    Ok(format!("Uninstalled {}", app.name))
}

fn progress_stage(app_id: &str, stage: &str, message: String) -> InstallProgressEvent {
    InstallProgressEvent {
        app_id: app_id.to_string(),
        stage: stage.to_string(),
        message,
        downloaded_bytes: 0,
        total_bytes: None,
        percent: None,
        done: false,
        error: None,
    }
}

fn progress_done(app_id: &str, message: String) -> InstallProgressEvent {
    InstallProgressEvent {
        app_id: app_id.to_string(),
        stage: "done".to_string(),
        message,
        downloaded_bytes: 0,
        total_bytes: None,
        percent: Some(100.0),
        done: true,
        error: None,
    }
}

fn install_macos_dmg(dmg_path: &Path) -> Result<String, InstallError> {
    let mount_dir = tempfile::tempdir()?;
    let attach = Command::new("hdiutil")
        .args([
            "attach",
            "-nobrowse",
            "-quiet",
            "-mountpoint",
            mount_dir.path().to_str().unwrap_or("/tmp"),
        ])
        .arg(dmg_path)
        .status()
        .map_err(|e| InstallError::CommandFailed(format!("hdiutil attach failed: {e}")))?;

    if !attach.success() {
        return Err(InstallError::CommandFailed(
            "Failed to mount .dmg image".to_string(),
        ));
    }

    let result = (|| -> Result<String, InstallError> {
        let app_entry = fs::read_dir(mount_dir.path())?
            .filter_map(|e| e.ok())
            .find(|e| {
                e.path()
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .map(|ext| ext.eq_ignore_ascii_case("app"))
                    .unwrap_or(false)
            })
            .ok_or_else(|| InstallError::Archive("No .app bundle found inside .dmg".to_string()))?;

        let app_name = app_entry.file_name();
        let target_dir = preferred_macos_apps_dir();
        fs::create_dir_all(&target_dir)?;
        let dest_app = target_dir.join(&app_name);
        if dest_app.exists() {
            fs::remove_dir_all(&dest_app)?;
        }

        let cp = Command::new("ditto")
            .arg(app_entry.path())
            .arg(&dest_app)
            .status()
            .map_err(|e| InstallError::CommandFailed(format!("ditto failed: {e}")))?;
        if !cp.success() {
            return Err(InstallError::CommandFailed(
                "Failed to copy .app bundle to Applications".to_string(),
            ));
        }

        // Clear quarantine flag on downloaded app bundle
        let _ = Command::new("xattr")
            .args(["-dr", "com.apple.quarantine"])
            .arg(&dest_app)
            .status();

        Ok(dest_app.to_string_lossy().to_string())
    })();

    let _ = Command::new("hdiutil")
        .args(["detach", "-quiet"])
        .arg(mount_dir.path())
        .status();

    result
}

fn install_macos_app_zip(zip_path: &Path) -> Result<String, InstallError> {
    let tmp = tempfile::tempdir()?;
    let unzip = Command::new("ditto")
        .args(["-xk"])
        .arg(zip_path)
        .arg(tmp.path())
        .status()
        .map_err(|e| InstallError::CommandFailed(format!("ditto -xk failed: {e}")))?;
    if !unzip.success() {
        return Err(InstallError::Archive("Failed to extract .app.zip".to_string()));
    }

    let app_bundle = find_app_bundle_recursive(tmp.path())
        .ok_or_else(|| InstallError::Archive("No .app bundle found in archive".to_string()))?;

    let app_name = app_bundle.file_name().unwrap();
    let target_dir = preferred_macos_apps_dir();
    fs::create_dir_all(&target_dir)?;
    let dest_app = target_dir.join(app_name);
    if dest_app.exists() {
        fs::remove_dir_all(&dest_app)?;
    }

    let cp = Command::new("ditto")
        .arg(&app_bundle)
        .arg(&dest_app)
        .status()
        .map_err(|e| InstallError::CommandFailed(format!("ditto failed: {e}")))?;
    if !cp.success() {
        return Err(InstallError::CommandFailed(
            "Failed to copy .app to Applications".to_string(),
        ));
    }

    let _ = Command::new("xattr")
        .args(["-dr", "com.apple.quarantine"])
        .arg(&dest_app)
        .status();

    Ok(dest_app.to_string_lossy().to_string())
}

fn install_macos_pkg(pkg_path: &Path) -> Result<String, InstallError> {
    let status = Command::new("open")
        .arg(pkg_path)
        .status()
        .map_err(|e| InstallError::CommandFailed(e.to_string()))?;
    if !status.success() {
        return Err(InstallError::CommandFailed("Failed to open .pkg installer".to_string()));
    }
    Ok(pkg_path.to_string_lossy().to_string())
}

fn preferred_macos_apps_dir() -> PathBuf {
    let sys_apps = PathBuf::from("/Applications");
    // Test writeability to /Applications, else fall back to ~/Applications
    let probe = sys_apps.join(".ashkan_hub_write_probe");
    if fs::write(&probe, b"").is_ok() {
        let _ = fs::remove_file(&probe);
        return sys_apps;
    }
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("/tmp"))
        .join("Applications")
}

fn find_app_bundle_recursive(dir: &Path) -> Option<PathBuf> {
    for entry in fs::read_dir(dir).ok()?.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if path
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.eq_ignore_ascii_case("app"))
                .unwrap_or(false)
            {
                return Some(path);
            }
            if let Some(found) = find_app_bundle_recursive(&path) {
                return Some(found);
            }
        }
    }
    None
}

fn install_raw_binary(
    downloaded: &Path,
    binary_name: &str,
    storage: &HubStorage,
) -> Result<String, InstallError> {
    let dest_dir = if cfg!(target_os = "windows") {
        storage.bin_dir()
    } else {
        dirs::home_dir()
            .map(|h| h.join(".local/bin"))
            .unwrap_or_else(|| storage.bin_dir())
    };
    fs::create_dir_all(&dest_dir)?;
    let dest = dest_dir.join(binary_name);
    fs::copy(downloaded, &dest)?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = fs::metadata(&dest)?.permissions();
        perms.set_mode(0o755);
        fs::set_permissions(&dest, perms)?;
    }

    Ok(dest.to_string_lossy().to_string())
}

fn install_tar_gz_bin(
    archive_path: &Path,
    binary_name: &str,
    storage: &HubStorage,
) -> Result<String, InstallError> {
    let file = File::open(archive_path)?;
    let gz = flate2::read::GzDecoder::new(file);
    let mut archive = tar::Archive::new(gz);
    let tmp = tempfile::tempdir()?;
    archive
        .unpack(tmp.path())
        .map_err(|e| InstallError::Archive(e.to_string()))?;

    let found = find_file_by_name(tmp.path(), binary_name)
        .ok_or_else(|| InstallError::Archive(format!("Binary {binary_name} not found in tar.gz")))?;
    install_raw_binary(&found, binary_name, storage)
}

fn install_portable_zip(
    zip_path: &Path,
    app_id: &str,
    storage: &HubStorage,
) -> Result<String, InstallError> {
    let dest_dir = storage.apps_dir().join(app_id);
    if dest_dir.exists() {
        fs::remove_dir_all(&dest_dir)?;
    }
    fs::create_dir_all(&dest_dir)?;

    let file = File::open(zip_path)?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| InstallError::Archive(e.to_string()))?;
    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| InstallError::Archive(e.to_string()))?;
        let Some(rel_path) = entry.enclosed_name().map(|p| p.to_path_buf()) else {
            continue;
        };
        let out_path = dest_dir.join(rel_path);
        if entry.is_dir() {
            fs::create_dir_all(&out_path)?;
        } else {
            if let Some(parent) = out_path.parent() {
                fs::create_dir_all(parent)?;
            }
            let mut out_file = File::create(&out_path)?;
            let mut buf = Vec::new();
            entry.read_to_end(&mut buf)?;
            out_file.write_all(&buf)?;
        }
    }

    Ok(dest_dir.to_string_lossy().to_string())
}

fn install_windows_exe(exe_path: &Path) -> Result<String, InstallError> {
    let status = Command::new(exe_path)
        .status()
        .map_err(|e| InstallError::CommandFailed(e.to_string()))?;
    if !status.success() {
        return Err(InstallError::CommandFailed(format!(
            "Installer exited with {status}"
        )));
    }
    Ok(exe_path.to_string_lossy().to_string())
}

fn install_windows_msi(msi_path: &Path) -> Result<String, InstallError> {
    let status = Command::new("msiexec")
        .args(["/i", msi_path.to_str().unwrap_or(""), "/passive"])
        .status()
        .map_err(|e| InstallError::CommandFailed(e.to_string()))?;
    if !status.success() {
        return Err(InstallError::CommandFailed(format!(
            "msiexec exited with {status}"
        )));
    }
    Ok(msi_path.to_string_lossy().to_string())
}

fn install_windows_msix(msix_path: &Path) -> Result<String, InstallError> {
    let cmd = format!("Add-AppxPackage -Path '{}'", msix_path.display());
    let status = Command::new("pwsh")
        .args(["-Command", &cmd])
        .status()
        .map_err(|e| InstallError::CommandFailed(format!("pwsh Add-AppxPackage failed: {e}")))?;
    if !status.success() {
        return Err(InstallError::CommandFailed(
            "Add-AppxPackage failed".to_string(),
        ));
    }
    Ok(msix_path.to_string_lossy().to_string())
}

fn install_pip_wheel(whl_path: &Path) -> Result<String, InstallError> {
    let pip = if cfg!(target_os = "windows") { "pip" } else { "pip3" };
    let status = Command::new(pip)
        .args(["install", "--upgrade", "--force-reinstall"])
        .arg(whl_path)
        .status()
        .map_err(|e| InstallError::CommandFailed(format!("{pip} not found: {e}")))?;
    if !status.success() {
        return Err(InstallError::CommandFailed(format!(
            "{pip} install failed with {status}"
        )));
    }
    Ok(whl_path.to_string_lossy().to_string())
}

fn find_file_by_name(dir: &Path, name: &str) -> Option<PathBuf> {
    for entry in fs::read_dir(dir).ok()?.flatten() {
        let path = entry.path();
        if path.is_file() && path.file_name().and_then(|n| n.to_str()) == Some(name) {
            return Some(path);
        }
        if path.is_dir() {
            if let Some(found) = find_file_by_name(&path, name) {
                return Some(found);
            }
        }
    }
    None
}
