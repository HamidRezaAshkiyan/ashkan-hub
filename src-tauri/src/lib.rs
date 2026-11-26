mod commands;

use ashkan_hub_core::HubService;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "ashkan_hub=info".into()),
        )
        .init();

    let hub = HubService::new().expect("Failed to initialize Ashkan Hub storage");

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(hub)
        .invoke_handler(tauri::generate_handler![
            commands::get_platform_info,
            commands::get_catalog,
            commands::get_app_releases,
            commands::install_app,
            commands::uninstall_app,
            commands::download_asset,
            commands::open_app,
            commands::get_settings,
            commands::save_settings,
            commands::check_github_auth,
            commands::clear_cache,
            commands::add_custom_repo,
            commands::remove_custom_repo,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Ashkan Hub");
}
