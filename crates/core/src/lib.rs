pub mod catalog;
pub mod detector;
pub mod github;
pub mod installer;
pub mod models;
pub mod storage;

use crate::catalog::{
    current_platform_key, is_update_available, load_bundled_catalog, match_asset_for_rule,
    platform_rule_for, synthesize_app_from_assets,
};
use crate::detector::detect_installed;
use crate::github::{find_gh_binary, GitHubClient};
use crate::models::{
    AppCategory, AppInstallStatus, AppView, AuthStatus, CatalogApp, HubSettings,
    InstallProgressEvent, InstalledRecord, PlatformInfo, ReleaseAsset, ReleaseInfo,
};
use crate::storage::HubStorage;
use futures_util::stream::{self, StreamExt};
use std::collections::HashSet;
use std::process::Command;

#[derive(Clone)]
pub struct HubService {
    storage: HubStorage,
}

impl HubService {
    pub fn new() -> Result<Self, storage::StorageError> {
        Ok(Self {
            storage: HubStorage::default_dir()?,
        })
    }

    pub fn with_storage(storage: HubStorage) -> Self {
        Self { storage }
    }

    pub fn storage(&self) -> &HubStorage {
        &self.storage
    }

    pub fn platform_info(&self) -> PlatformInfo {
        PlatformInfo {
            os: std::env::consts::OS.to_string(),
            arch: std::env::consts::ARCH.to_string(),
            platform_key: current_platform_key(),
            hub_dir: self.storage.base_dir().to_string_lossy().to_string(),
            gh_cli_available: find_gh_binary().is_some(),
        }
    }

    pub fn load_settings(&self) -> HubSettings {
        self.storage.load_settings().unwrap_or_default()
    }

    pub fn save_settings(&self, settings: &HubSettings) -> Result<(), storage::StorageError> {
        self.storage.save_settings(settings)
    }

    pub async fn check_auth(&self) -> AuthStatus {
        let settings = self.load_settings();
        let client = GitHubClient::from_settings(&settings);
        client.check_auth().await
    }

    /// Loads the catalog (public + custom + optionally discovered private repos),
    /// refreshes GitHub release metadata if `force_refresh` is true or cache is missing,
    /// and computes live installation status for every app.
    pub async fn get_app_views(&self, force_refresh: bool) -> Result<Vec<AppView>, String> {
        let settings = self.load_settings();
        let client = GitHubClient::from_settings(&settings);
        let mut cache = self.storage.load_cache().unwrap_or_default();
        let ledger = self.storage.load_installed().unwrap_or_default();
        let platform_key = current_platform_key();

        let bundled = load_bundled_catalog().map_err(|e| e.to_string())?;
        let mut apps: Vec<CatalogApp> = bundled.apps;
        let mut seen_repos: HashSet<String> =
            apps.iter().map(|a| a.repo.to_lowercase()).collect();

        // Add user custom repos
        for custom in &settings.custom_repos {
            let repo_lc = custom.repo.to_lowercase();
            if seen_repos.contains(&repo_lc) {
                continue;
            }
            let cached = cache.repos.get(&custom.repo).cloned();
            let entry = if force_refresh || cached.is_none() {
                match client.fetch_releases(&custom.repo, 5, cached.as_ref()).await {
                    Ok(e) => {
                        cache.repos.insert(custom.repo.clone(), e.clone());
                        Some(e)
                    }
                    Err(_) => cached,
                }
            } else {
                cached
            };
            let assets = entry
                .as_ref()
                .and_then(|e| e.releases.first())
                .map(|r| r.assets.as_slice())
                .unwrap_or(&[]);
            let mut synthesized = synthesize_app_from_assets(
                &custom.repo,
                None,
                assets,
                false,
                true,
                custom.category.clone(),
            );
            if let Some(custom_name) = &custom.name {
                synthesized.name = custom_name.clone();
            }
            seen_repos.insert(repo_lc);
            apps.push(synthesized);
        }

        // Optionally auto-discover private repos when authenticated
        if settings.include_private_repos {
            if let Ok(private_apps) = client.discover_private_apps(&mut cache).await {
                for pa in private_apps {
                    if seen_repos.insert(pa.repo.to_lowercase()) {
                        apps.push(pa);
                    }
                }
            }
        }

        // Fetch releases concurrently (up to 6 at a time) for any repo needing refresh
        let repos_to_fetch: Vec<String> = apps
            .iter()
            .filter(|a| force_refresh || !cache.repos.contains_key(&a.repo))
            .map(|a| a.repo.clone())
            .collect();

        if !repos_to_fetch.is_empty() {
            let fetched: Vec<(String, Option<models::CachedRepoRelease>)> =
                stream::iter(repos_to_fetch)
                    .map(|repo| {
                        let client = client.clone();
                        let existing = cache.repos.get(&repo).cloned();
                        async move {
                            match client.fetch_releases(&repo, 5, existing.as_ref()).await {
                                Ok(entry) => (repo, Some(entry)),
                                Err(_) => (repo, existing),
                            }
                        }
                    })
                    .buffer_unordered(6)
                    .collect()
                    .await;

            for (repo, entry) in fetched {
                if let Some(e) = entry {
                    cache.repos.insert(repo, e);
                }
            }
            let _ = self.storage.save_cache(&cache);
        }

        // Assemble AppView list
        let mut views = Vec::with_capacity(apps.len());
        for app in apps {
            let latest_release = cache
                .repos
                .get(&app.repo)
                .and_then(|c| c.releases.first())
                .cloned();

            let rule = platform_rule_for(&app, &platform_key).cloned();
            let recommended_asset = match (&latest_release, &rule) {
                (Some(rel), Some(r)) => match_asset_for_rule(&rel.assets, r),
                _ => None,
            };

            let installed = ledger
                .apps
                .get(&app.id)
                .cloned()
                .or_else(|| detect_installed(&app, &self.storage, &settings));

            let status = if app.category == AppCategory::AndroidQr {
                AppInstallStatus::QrOnly
            } else if rule.is_none() {
                AppInstallStatus::UnsupportedOs
            } else if let Some(inst) = &installed {
                if let Some(lat) = &latest_release {
                    if inst.version != "installed"
                        && is_update_available(&inst.version, &lat.tag_name)
                    {
                        AppInstallStatus::UpdateAvailable
                    } else {
                        AppInstallStatus::Installed
                    }
                } else {
                    AppInstallStatus::Installed
                }
            } else {
                AppInstallStatus::NotInstalled
            };

            let repo_url = format!("https://github.com/{}", app.repo);
            let releases_url = format!("https://github.com/{}/releases", app.repo);

            views.push(AppView {
                app,
                status,
                installed,
                latest_release,
                recommended_asset,
                current_platform_rule: rule,
                releases_url,
                repo_url,
            });
        }

        Ok(views)
    }

    pub async fn get_app_releases(
        &self,
        repo: &str,
        limit: usize,
    ) -> Result<Vec<ReleaseInfo>, String> {
        let settings = self.load_settings();
        let client = GitHubClient::from_settings(&settings);
        let mut cache = self.storage.load_cache().unwrap_or_default();
        let existing = cache.repos.get(repo).cloned();
        let entry = client
            .fetch_releases(repo, limit, existing.as_ref())
            .await
            .map_err(|e| e.to_string())?;
        let releases = entry.releases.clone();
        cache.repos.insert(repo.to_string(), entry);
        let _ = self.storage.save_cache(&cache);
        Ok(releases)
    }

    pub async fn install_app_by_id<F>(
        &self,
        app_id: &str,
        version: Option<&str>,
        asset_name: Option<&str>,
        on_progress: F,
    ) -> Result<InstalledRecord, String>
    where
        F: FnMut(InstallProgressEvent),
    {
        let views = self.get_app_views(false).await?;
        let view = views
            .into_iter()
            .find(|v| v.app.id == app_id)
            .ok_or_else(|| format!("App '{app_id}' not found in catalog"))?;

        let rule = view
            .current_platform_rule
            .ok_or_else(|| format!("'{}' is not supported on this OS", view.app.name))?;

        let release = if let Some(tag) = version {
            let all = self.get_app_releases(&view.app.repo, 15).await?;
            all.into_iter().find(|r| r.tag_name == tag)
        } else {
            view.latest_release
        };

        let asset_override: Option<ReleaseAsset> = match (asset_name, &release) {
            (Some(name), Some(rel)) => rel.assets.iter().find(|a| a.name == name).cloned(),
            _ => None,
        };

        let settings = self.load_settings();
        let client = GitHubClient::from_settings(&settings);

        installer::install_app(
            &view.app,
            &rule,
            release.as_ref(),
            asset_override.as_ref(),
            &client,
            &self.storage,
            &settings,
            on_progress,
        )
        .await
        .map_err(|e| e.to_string())
    }

    pub async fn uninstall_app_by_id(&self, app_id: &str) -> Result<String, String> {
        let views = self.get_app_views(false).await?;
        let view = views
            .into_iter()
            .find(|v| v.app.id == app_id)
            .ok_or_else(|| format!("App '{app_id}' not found"))?;
        let record = view
            .installed
            .ok_or_else(|| format!("'{}' is not currently installed", view.app.name))?;

        installer::uninstall_app(&view.app, &record, &self.storage).map_err(|e| e.to_string())
    }

    pub async fn download_specific_asset<F>(
        &self,
        app_id: &str,
        asset: &ReleaseAsset,
        on_progress: F,
    ) -> Result<String, String>
    where
        F: FnMut(InstallProgressEvent),
    {
        let settings = self.load_settings();
        let client = GitHubClient::from_settings(&settings);
        let base_dl = settings
            .download_dir
            .as_deref()
            .map(std::path::PathBuf::from)
            .or_else(|| dirs::download_dir().map(|d| d.join("AshkanHub")))
            .unwrap_or_else(|| self.storage.downloads_dir());
        let dest = base_dl.join(&asset.name);
        installer::download_asset_with_progress(&client, app_id, asset, &dest, on_progress)
            .await
            .map_err(|e| e.to_string())?;
        Ok(dest.to_string_lossy().to_string())
    }

    pub fn open_installed_app(&self, install_path: &str) -> Result<(), String> {
        #[cfg(target_os = "macos")]
        {
            Command::new("open")
                .arg(install_path)
                .spawn()
                .map_err(|e| e.to_string())?;
        }
        #[cfg(target_os = "windows")]
        {
            Command::new("cmd")
                .args(["/C", "start", "", install_path])
                .spawn()
                .map_err(|e| e.to_string())?;
        }
        #[cfg(target_os = "linux")]
        {
            Command::new("xdg-open")
                .arg(install_path)
                .spawn()
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}
