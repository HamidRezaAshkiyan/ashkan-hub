use ashkan_hub_core::models::{
    AppView, AuthStatus, CustomRepoEntry, HubSettings, InstalledRecord, PlatformInfo, ReleaseAsset,
    ReleaseInfo,
};
use ashkan_hub_core::HubService;
use tauri::{AppHandle, Emitter, State};

#[tauri::command]
pub fn get_platform_info(hub: State<'_, HubService>) -> PlatformInfo {
    hub.platform_info()
}

#[tauri::command]
pub async fn get_catalog(
    force_refresh: bool,
    hub: State<'_, HubService>,
) -> Result<Vec<AppView>, String> {
    hub.get_app_views(force_refresh).await
}

#[tauri::command]
pub async fn get_app_releases(
    repo: String,
    limit: Option<usize>,
    hub: State<'_, HubService>,
) -> Result<Vec<ReleaseInfo>, String> {
    hub.get_app_releases(&repo, limit.unwrap_or(10)).await
}

#[tauri::command]
pub async fn install_app(
    app_id: String,
    version: Option<String>,
    asset_name: Option<String>,
    app_handle: AppHandle,
    hub: State<'_, HubService>,
) -> Result<InstalledRecord, String> {
    let handle = app_handle.clone();
    hub.install_app_by_id(
        &app_id,
        version.as_deref(),
        asset_name.as_deref(),
        move |ev| {
            let _ = handle.emit("install-progress", &ev);
        },
    )
    .await
}

#[tauri::command]
pub async fn uninstall_app(
    app_id: String,
    hub: State<'_, HubService>,
) -> Result<String, String> {
    hub.uninstall_app_by_id(&app_id).await
}

#[tauri::command]
pub async fn download_asset(
    app_id: String,
    asset: ReleaseAsset,
    app_handle: AppHandle,
    hub: State<'_, HubService>,
) -> Result<String, String> {
    let handle = app_handle.clone();
    hub.download_specific_asset(&app_id, &asset, move |ev| {
        let _ = handle.emit("install-progress", &ev);
    })
    .await
}

#[tauri::command]
pub fn open_app(install_path: String, hub: State<'_, HubService>) -> Result<(), String> {
    hub.open_installed_app(&install_path)
}

#[tauri::command]
pub fn get_settings(hub: State<'_, HubService>) -> HubSettings {
    hub.load_settings()
}

#[tauri::command]
pub fn save_settings(
    settings: HubSettings,
    hub: State<'_, HubService>,
) -> Result<(), String> {
    hub.save_settings(&settings).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn check_github_auth(hub: State<'_, HubService>) -> Result<AuthStatus, String> {
    Ok(hub.check_auth().await)
}

#[tauri::command]
pub fn clear_cache(hub: State<'_, HubService>) -> Result<(), String> {
    hub.storage().clear_cache().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn add_custom_repo(
    entry: CustomRepoEntry,
    hub: State<'_, HubService>,
) -> Result<HubSettings, String> {
    let mut settings = hub.load_settings();
    if !settings
        .custom_repos
        .iter()
        .any(|r| r.repo.eq_ignore_ascii_case(&entry.repo))
    {
        settings.custom_repos.push(entry);
        hub.save_settings(&settings).map_err(|e| e.to_string())?;
    }
    Ok(settings)
}

#[tauri::command]
pub fn remove_custom_repo(
    repo: String,
    hub: State<'_, HubService>,
) -> Result<HubSettings, String> {
    let mut settings = hub.load_settings();
    settings
        .custom_repos
        .retain(|r| !r.repo.eq_ignore_ascii_case(&repo));
    hub.save_settings(&settings).map_err(|e| e.to_string())?;
    Ok(settings)
}
