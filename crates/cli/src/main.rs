use ashkan_hub_core::models::{AppCategory, AppInstallStatus, AuthMode};
use ashkan_hub_core::HubService;
use clap::{Parser, Subcommand};
use colored::Colorize;
use comfy_table::{presets::UTF8_FULL_CONDENSED, Cell, Color, Table};
use indicatif::{ProgressBar, ProgressStyle};

#[derive(Parser)]
#[command(
    name = "ashkan-hub",
    version,
    about = "Unified Windows & macOS App Manager, Installer & Changelog Viewer for HamidRezaAshkiyan apps"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// List apps in the catalog with installation and update status
    List {
        /// Show only installed apps
        #[arg(long)]
        installed: bool,
        /// Show only apps with updates available
        #[arg(long)]
        updates: bool,
        /// Filter by category (desktop, cli, devtools, obsidian, android_qr, private)
        #[arg(long)]
        category: Option<String>,
        /// Include apps for other operating systems (and Android QR)
        #[arg(long)]
        all_os: bool,
        /// Force refresh from GitHub API
        #[arg(long)]
        refresh: bool,
    },
    /// Show detailed info and all release installers for an app
    Info {
        app_id: String,
    },
    /// Show release changelogs for an app
    Changelog {
        app_id: String,
        #[arg(long, default_value_t = 5)]
        limit: usize,
    },
    /// Install an app on this machine
    Install {
        app_id: String,
        #[arg(long)]
        version: Option<String>,
        #[arg(long)]
        asset: Option<String>,
    },
    /// Uninstall an installed app
    Uninstall {
        app_id: String,
    },
    /// Update one app or all outdated apps
    Update {
        app_id: Option<String>,
        #[arg(long)]
        all: bool,
    },
    /// Refresh GitHub release metadata and clear stale cache
    Sync {
        #[arg(long)]
        clear_cache: bool,
    },
    /// Manage GitHub authentication (for higher rate limits & private repos)
    Auth {
        #[command(subcommand)]
        action: AuthAction,
    },
}

#[derive(Subcommand)]
enum AuthAction {
    /// Show current GitHub authentication & rate limit status
    Status,
    /// Use GitHub CLI (`gh auth token`) automatically
    UseGh,
    /// Save a GitHub Personal Access Token
    SetToken { token: String },
    /// Toggle private GitHub repo auto-discovery
    Private {
        #[arg(action = clap::ArgAction::Set)]
        enabled: bool,
    },
    /// Disable GitHub authentication
    Logout,
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    let hub = match HubService::new() {
        Ok(h) => h,
        Err(e) => {
            eprintln!("{} {e}", "Error:".red().bold());
            std::process::exit(1);
        }
    };

    let res = match cli.command {
        Commands::List {
            installed,
            updates,
            category,
            all_os,
            refresh,
        } => cmd_list(&hub, installed, updates, category, all_os, refresh).await,
        Commands::Info { app_id } => cmd_info(&hub, &app_id).await,
        Commands::Changelog { app_id, limit } => cmd_changelog(&hub, &app_id, limit).await,
        Commands::Install {
            app_id,
            version,
            asset,
        } => cmd_install(&hub, &app_id, version.as_deref(), asset.as_deref()).await,
        Commands::Uninstall { app_id } => cmd_uninstall(&hub, &app_id).await,
        Commands::Update { app_id, all } => cmd_update(&hub, app_id.as_deref(), all).await,
        Commands::Sync { clear_cache } => cmd_sync(&hub, clear_cache).await,
        Commands::Auth { action } => cmd_auth(&hub, action).await,
    };

    if let Err(e) = res {
        eprintln!("{} {e}", "Error:".red().bold());
        std::process::exit(1);
    }
}

async fn cmd_list(
    hub: &HubService,
    only_installed: bool,
    only_updates: bool,
    category: Option<String>,
    all_os: bool,
    refresh: bool,
) -> Result<(), String> {
    let views = hub.get_app_views(refresh).await?;
    let mut table = Table::new();
    table.load_preset(UTF8_FULL_CONDENSED);
    table.set_header(vec!["ID", "Name", "Category", "Installed", "Latest", "Status"]);

    let mut count = 0usize;
    for v in views {
        if !all_os
            && matches!(
                v.status,
                AppInstallStatus::UnsupportedOs | AppInstallStatus::QrOnly
            )
            && category.is_none()
        {
            continue;
        }
        if only_installed
            && !matches!(
                v.status,
                AppInstallStatus::Installed | AppInstallStatus::UpdateAvailable
            )
        {
            continue;
        }
        if only_updates && v.status != AppInstallStatus::UpdateAvailable {
            continue;
        }
        if let Some(cat) = &category {
            let app_cat = format!("{:?}", v.app.category).to_lowercase();
            let normalized = cat.replace('_', "").to_lowercase();
            if app_cat != normalized {
                continue;
            }
        }

        let inst_ver = v
            .installed
            .as_ref()
            .map(|i| i.version.clone())
            .unwrap_or_else(|| "—".to_string());
        let latest_ver = v
            .latest_release
            .as_ref()
            .map(|r| r.tag_name.clone())
            .unwrap_or_else(|| "—".to_string());

        let (status_label, status_color) = match v.status {
            AppInstallStatus::Installed => ("Installed", Color::Green),
            AppInstallStatus::UpdateAvailable => ("Update Available", Color::Yellow),
            AppInstallStatus::NotInstalled => ("Available", Color::Cyan),
            AppInstallStatus::UnsupportedOs => ("Other OS", Color::DarkGrey),
            AppInstallStatus::QrOnly => ("Android (QR)", Color::Magenta),
        };

        let cat_label = match v.app.category {
            AppCategory::Desktop => "Desktop",
            AppCategory::Cli => "CLI",
            AppCategory::Devtools => "DevTools",
            AppCategory::Obsidian => "Obsidian",
            AppCategory::AndroidQr => "Android QR",
            AppCategory::Private => "Private",
        };

        table.add_row(vec![
            Cell::new(&v.app.id),
            Cell::new(&v.app.name),
            Cell::new(cat_label),
            Cell::new(inst_ver),
            Cell::new(latest_ver),
            Cell::new(status_label).fg(status_color),
        ]);
        count += 1;
    }

    let info = hub.platform_info();
    println!(
        "{} ({} • {count} apps shown)",
        "Ashkan Hub".bold().cyan(),
        info.platform_key.dimmed()
    );
    println!("{table}");
    Ok(())
}

async fn cmd_info(hub: &HubService, app_id: &str) -> Result<(), String> {
    let views = hub.get_app_views(false).await?;
    let v = views
        .into_iter()
        .find(|v| v.app.id.eq_ignore_ascii_case(app_id))
        .ok_or_else(|| format!("App '{app_id}' not found"))?;

    println!("{} ({})", v.app.name.bold().cyan(), v.app.id.dimmed());
    println!("{}", v.app.description);
    println!("Repo:      {}", v.repo_url);
    println!("Releases:  {}", v.releases_url);
    println!("Platforms: {}", v.app.platforms.join(", "));
    if let Some(inst) = &v.installed {
        println!(
            "Installed: {} ({})",
            inst.version.green(),
            inst.install_path.as_deref().unwrap_or("system")
        );
    }
    if let Some(rel) = &v.latest_release {
        println!("Latest:    {}", rel.tag_name.yellow());
        if !rel.assets.is_empty() {
            println!("\n{}", "Release Installers & Assets:".bold());
            for a in &rel.assets {
                let mb = a.size as f64 / (1024.0 * 1024.0);
                let hint = a.platform_hint.as_deref().unwrap_or("File");
                println!("  • {:45} {:>6.1} MB  [{}]", a.name, mb, hint.dimmed());
            }
        }
    }
    Ok(())
}

async fn cmd_changelog(hub: &HubService, app_id: &str, limit: usize) -> Result<(), String> {
    let views = hub.get_app_views(false).await?;
    let v = views
        .into_iter()
        .find(|v| v.app.id.eq_ignore_ascii_case(app_id))
        .ok_or_else(|| format!("App '{app_id}' not found"))?;

    let releases = hub.get_app_releases(&v.app.repo, limit).await?;
    if releases.is_empty() {
        println!("No GitHub releases found for {}.", v.app.name);
        return Ok(());
    }

    println!("{} — Changelog\n", v.app.name.bold().cyan());
    for rel in releases {
        let date = rel
            .published_at
            .as_deref()
            .and_then(|s| s.split('T').next())
            .unwrap_or("");
        println!("{}  {}", rel.tag_name.bold().yellow(), date.dimmed());
        println!("{}", "─".repeat(60).dimmed());
        if rel.body.trim().is_empty() {
            println!("{}\n", "(No release notes)".dimmed());
        } else {
            println!("{}\n", rel.body.trim());
        }
    }
    Ok(())
}

async fn cmd_install(
    hub: &HubService,
    app_id: &str,
    version: Option<&str>,
    asset: Option<&str>,
) -> Result<(), String> {
    let pb = ProgressBar::new(100);
    pb.set_style(
        ProgressStyle::with_template("{spinner:.cyan} [{bar:30.cyan/blue}] {msg}")
            .unwrap()
            .progress_chars("=> "),
    );

    let record = hub
        .install_app_by_id(app_id, version, asset, |ev| {
            if let Some(pct) = ev.percent {
                pb.set_position(pct as u64);
            }
            pb.set_message(ev.message);
        })
        .await?;

    pb.finish_with_message(format!(
        "Installed {} ({})",
        record.app_id, record.version
    ));
    if let Some(p) = record.install_path {
        println!("{} {p}", "Location:".green().bold());
    }
    Ok(())
}

async fn cmd_uninstall(hub: &HubService, app_id: &str) -> Result<(), String> {
    let msg = hub.uninstall_app_by_id(app_id).await?;
    println!("{} {msg}", "✓".green().bold());
    Ok(())
}

async fn cmd_update(hub: &HubService, app_id: Option<&str>, all: bool) -> Result<(), String> {
    if let Some(id) = app_id {
        return cmd_install(hub, id, None, None).await;
    }
    if !all {
        return Err("Specify an <app_id> or pass --all to update all outdated apps.".to_string());
    }
    let views = hub.get_app_views(true).await?;
    let outdated: Vec<String> = views
        .into_iter()
        .filter(|v| v.status == AppInstallStatus::UpdateAvailable)
        .map(|v| v.app.id)
        .collect();
    if outdated.is_empty() {
        println!("{}", "All installed apps are up to date!".green());
        return Ok(());
    }
    for id in outdated {
        println!("Updating {}...", id.cyan());
        cmd_install(hub, &id, None, None).await?;
    }
    Ok(())
}

async fn cmd_sync(hub: &HubService, clear_cache: bool) -> Result<(), String> {
    if clear_cache {
        let _ = hub.storage().clear_cache();
    }
    let views = hub.get_app_views(true).await?;
    let updates = views
        .iter()
        .filter(|v| v.status == AppInstallStatus::UpdateAvailable)
        .count();
    println!(
        "{} Synced {} apps ({} updates available).",
        "✓".green().bold(),
        views.len(),
        updates
    );
    Ok(())
}

async fn cmd_auth(hub: &HubService, action: AuthAction) -> Result<(), String> {
    let mut settings = hub.load_settings();
    match action {
        AuthAction::Status => {
            let st = hub.check_auth().await;
            println!("Authenticated:  {}", st.authenticated);
            println!("Source:         {}", st.source);
            println!(
                "User:           {}",
                st.username.as_deref().unwrap_or("—")
            );
            println!("Private repos:  {}", settings.include_private_repos);
            if let (Some(rem), Some(tot)) = (st.rate_limit_remaining, st.rate_limit_total) {
                println!("Rate limit:     {rem}/{tot}");
            }
            return Ok(());
        }
        AuthAction::UseGh => {
            settings.auth_mode = AuthMode::GhCli;
            hub.save_settings(&settings).map_err(|e| e.to_string())?;
            println!("{} Switched to GitHub CLI (`gh auth token`).", "✓".green());
        }
        AuthAction::SetToken { token } => {
            settings.auth_mode = AuthMode::Token;
            settings.github_token = Some(token);
            hub.save_settings(&settings).map_err(|e| e.to_string())?;
            println!("{} Saved GitHub Personal Access Token.", "✓".green());
        }
        AuthAction::Private { enabled } => {
            settings.include_private_repos = enabled;
            hub.save_settings(&settings).map_err(|e| e.to_string())?;
            println!(
                "{} Private GitHub repo discovery set to {}.",
                "✓".green(),
                enabled
            );
        }
        AuthAction::Logout => {
            settings.auth_mode = AuthMode::None;
            settings.github_token = None;
            hub.save_settings(&settings).map_err(|e| e.to_string())?;
            println!("{} Cleared GitHub authentication.", "✓".green());
        }
    }
    Ok(())
}
