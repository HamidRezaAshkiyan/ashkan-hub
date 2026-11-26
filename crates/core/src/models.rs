use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AppCategory {
    Desktop,
    Cli,
    Devtools,
    Obsidian,
    AndroidQr,
    Private,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum InstallKind {
    Dmg,
    Pkg,
    AppZip,
    ExeInstaller,
    Msi,
    Msix,
    PortableZip,
    TarGzBin,
    RawBin,
    QrRelease,
    ObsidianPlugin,
    DotnetTool,
    PipWheel,
    NpmPackage,
    ScriptUrl,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstallRule {
    pub kind: InstallKind,
    #[serde(default)]
    pub asset_pattern: Option<String>,
    #[serde(default)]
    pub binary_name: Option<String>,
    #[serde(default)]
    pub package_id: Option<String>,
    #[serde(default)]
    pub script_url: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DetectHints {
    #[serde(default)]
    pub macos_app: Option<String>,
    #[serde(default)]
    pub binary: Option<String>,
    #[serde(default)]
    pub windows_exe: Option<String>,
    #[serde(default)]
    pub msix_name: Option<String>,
    #[serde(default)]
    pub obsidian_plugin_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogApp {
    pub id: String,
    pub name: String,
    pub tagline: String,
    pub description: String,
    pub category: AppCategory,
    pub repo: String,
    #[serde(default)]
    pub homepage: Option<String>,
    #[serde(default)]
    pub platforms: Vec<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub install_rules: HashMap<String, InstallRule>,
    #[serde(default)]
    pub detect: DetectHints,
    #[serde(default)]
    pub is_private: bool,
    #[serde(default)]
    pub is_custom: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogFile {
    pub schema_version: u32,
    pub owner: String,
    pub apps: Vec<CatalogApp>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseAsset {
    pub name: String,
    pub download_url: String,
    pub size: u64,
    #[serde(default)]
    pub content_type: Option<String>,
    #[serde(default)]
    pub platform_hint: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseInfo {
    pub tag_name: String,
    pub name: String,
    pub body: String,
    pub html_url: String,
    pub published_at: Option<String>,
    pub prerelease: bool,
    pub assets: Vec<ReleaseAsset>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AppInstallStatus {
    Installed,
    UpdateAvailable,
    NotInstalled,
    UnsupportedOs,
    QrOnly,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstalledRecord {
    pub app_id: String,
    pub version: String,
    pub install_kind: InstallKind,
    pub install_path: Option<String>,
    pub installed_at: DateTime<Utc>,
    #[serde(default)]
    pub uninstall_hint: Option<String>,
    #[serde(default)]
    pub detected_externally: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppView {
    pub app: CatalogApp,
    pub status: AppInstallStatus,
    pub installed: Option<InstalledRecord>,
    pub latest_release: Option<ReleaseInfo>,
    pub recommended_asset: Option<ReleaseAsset>,
    pub current_platform_rule: Option<InstallRule>,
    pub releases_url: String,
    pub repo_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuthMode {
    None,
    GhCli,
    Token,
}

impl Default for AuthMode {
    fn default() -> Self {
        Self::GhCli
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomRepoEntry {
    pub repo: String,
    pub name: Option<String>,
    pub category: Option<AppCategory>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HubSettings {
    #[serde(default)]
    pub auth_mode: AuthMode,
    #[serde(default)]
    pub github_token: Option<String>,
    #[serde(default)]
    pub include_private_repos: bool,
    #[serde(default)]
    pub custom_repos: Vec<CustomRepoEntry>,
    #[serde(default)]
    pub obsidian_vault_path: Option<String>,
    #[serde(default)]
    pub download_dir: Option<String>,
    #[serde(default = "default_theme")]
    pub theme: String,
}

fn default_theme() -> String {
    "system".to_string()
}

impl Default for HubSettings {
    fn default() -> Self {
        Self {
            auth_mode: AuthMode::GhCli,
            github_token: None,
            include_private_repos: false,
            custom_repos: Vec::new(),
            obsidian_vault_path: None,
            download_dir: None,
            theme: default_theme(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthStatus {
    pub authenticated: bool,
    pub source: String,
    pub username: Option<String>,
    pub rate_limit_remaining: Option<u32>,
    pub rate_limit_total: Option<u32>,
    pub gh_cli_available: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlatformInfo {
    pub os: String,
    pub arch: String,
    pub platform_key: String,
    pub hub_dir: String,
    pub gh_cli_available: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstallProgressEvent {
    pub app_id: String,
    pub stage: String,
    pub message: String,
    pub downloaded_bytes: u64,
    pub total_bytes: Option<u64>,
    pub percent: Option<f32>,
    pub done: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CachedRepoRelease {
    pub etag: Option<String>,
    pub fetched_at: DateTime<Utc>,
    pub releases: Vec<ReleaseInfo>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReleaseCache {
    pub repos: HashMap<String, CachedRepoRelease>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InstalledLedger {
    pub apps: HashMap<String, InstalledRecord>,
}
