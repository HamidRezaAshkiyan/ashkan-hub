use crate::models::{
    AppCategory, CatalogApp, CatalogFile, InstallKind, InstallRule, ReleaseAsset,
};
use regex::Regex;
use std::collections::HashMap;

pub const BUNDLED_CATALOG_JSON: &str = include_str!("../../../catalog.json");

pub fn load_bundled_catalog() -> Result<CatalogFile, serde_json::Error> {
    serde_json::from_str(BUNDLED_CATALOG_JSON)
}

pub fn current_platform_key() -> String {
    let os = std::env::consts::OS;
    let arch = std::env::consts::ARCH;
    match (os, arch) {
        ("macos", "aarch64") => "macos-arm64".to_string(),
        ("macos", "x86_64") => "macos-x64".to_string(),
        ("windows", "x86_64") => "windows-x64".to_string(),
        ("windows", "aarch64") => "windows-arm64".to_string(),
        ("linux", "x86_64") => "linux-x64".to_string(),
        ("linux", "aarch64") => "linux-arm64".to_string(),
        _ => format!("{os}-{arch}"),
    }
}

pub fn platform_rule_for<'a>(app: &'a CatalogApp, platform_key: &str) -> Option<&'a InstallRule> {
    if let Some(rule) = app.install_rules.get(platform_key) {
        return Some(rule);
    }
    // Fallback: macos-arm64 can run macos-x64 via Rosetta if no arm64 rule exists
    if platform_key == "macos-arm64" {
        if let Some(rule) = app.install_rules.get("macos-x64") {
            return Some(rule);
        }
    }
    // Fallback: windows-arm64 can run windows-x64 via emulation
    if platform_key == "windows-arm64" {
        if let Some(rule) = app.install_rules.get("windows-x64") {
            return Some(rule);
        }
    }
    None
}

pub fn match_asset_for_rule(
    assets: &[ReleaseAsset],
    rule: &InstallRule,
) -> Option<ReleaseAsset> {
    if let Some(pattern) = &rule.asset_pattern {
        if let Ok(re) = Regex::new(pattern) {
            if let Some(found) = assets.iter().find(|a| re.is_match(&a.name)) {
                return Some(found.clone());
            }
        }
    }
    None
}

pub fn infer_platform_hint(filename: &str) -> Option<String> {
    let lower = filename.to_lowercase();
    if lower.ends_with(".apk") {
        return Some("Android".to_string());
    }
    if lower.ends_with(".dmg") || lower.ends_with(".pkg") || lower.contains("macos") || lower.contains("darwin") {
        if lower.contains("arm64") || lower.contains("aarch64") {
            return Some("macOS (Apple Silicon)".to_string());
        }
        if lower.contains("x86_64") || lower.contains("x64") || lower.contains("intel") {
            return Some("macOS (Intel)".to_string());
        }
        if lower.contains("universal") {
            return Some("macOS (Universal)".to_string());
        }
        return Some("macOS".to_string());
    }
    if lower.ends_with(".exe")
        || lower.ends_with(".msi")
        || lower.ends_with(".msix")
        || lower.contains("windows")
        || lower.contains("win-x64")
    {
        if lower.contains("arm64") {
            return Some("Windows (ARM64)".to_string());
        }
        return Some("Windows (x64)".to_string());
    }
    if lower.ends_with(".deb") || lower.ends_with(".appimage") || lower.contains("linux") {
        return Some("Linux".to_string());
    }
    if lower.ends_with(".whl") {
        return Some("Python Wheel".to_string());
    }
    None
}

/// Synthesizes a CatalogApp for a dynamically discovered private or custom GitHub repository
/// by inspecting its release assets.
pub fn synthesize_app_from_assets(
    repo_full_name: &str,
    description: Option<&str>,
    assets: &[ReleaseAsset],
    is_private: bool,
    is_custom: bool,
    category_override: Option<AppCategory>,
) -> CatalogApp {
    let short_name = repo_full_name
        .split('/')
        .last()
        .unwrap_or(repo_full_name)
        .to_string();
    let id = short_name.to_lowercase().replace('_', "-");

    let mut install_rules: HashMap<String, InstallRule> = HashMap::new();
    let mut platforms: Vec<String> = Vec::new();

    for asset in assets {
        let lower = asset.name.to_lowercase();
        if lower.ends_with(".dmg") && !install_rules.contains_key("macos-arm64") {
            install_rules.insert(
                "macos-arm64".to_string(),
                InstallRule {
                    kind: InstallKind::Dmg,
                    asset_pattern: Some("(?i)\\.dmg$".to_string()),
                    binary_name: None,
                    package_id: None,
                    script_url: None,
                },
            );
            platforms.push("macos-arm64".to_string());
        } else if (lower.ends_with("-setup.exe") || lower.ends_with("setup.exe"))
            && !install_rules.contains_key("windows-x64")
        {
            install_rules.insert(
                "windows-x64".to_string(),
                InstallRule {
                    kind: InstallKind::ExeInstaller,
                    asset_pattern: Some("(?i)setup\\.exe$".to_string()),
                    binary_name: None,
                    package_id: None,
                    script_url: None,
                },
            );
            platforms.push("windows-x64".to_string());
        } else if lower.ends_with(".msi") && !install_rules.contains_key("windows-x64") {
            install_rules.insert(
                "windows-x64".to_string(),
                InstallRule {
                    kind: InstallKind::Msi,
                    asset_pattern: Some("(?i)\\.msi$".to_string()),
                    binary_name: None,
                    package_id: None,
                    script_url: None,
                },
            );
            platforms.push("windows-x64".to_string());
        } else if lower.ends_with(".msix") && !install_rules.contains_key("windows-x64") {
            install_rules.insert(
                "windows-x64".to_string(),
                InstallRule {
                    kind: InstallKind::Msix,
                    asset_pattern: Some("(?i)\\.msix$".to_string()),
                    binary_name: None,
                    package_id: None,
                    script_url: None,
                },
            );
            platforms.push("windows-x64".to_string());
        } else if lower.ends_with(".zip") && !install_rules.contains_key("windows-x64") {
            if lower.contains("mac") || lower.contains("darwin") {
                if !install_rules.contains_key("macos-arm64") {
                    install_rules.insert(
                        "macos-arm64".to_string(),
                        InstallRule {
                            kind: InstallKind::AppZip,
                            asset_pattern: Some("(?i)(mac|darwin).*\\.zip$".to_string()),
                            binary_name: None,
                            package_id: None,
                            script_url: None,
                        },
                    );
                    platforms.push("macos-arm64".to_string());
                }
            } else {
                install_rules.insert(
                    "windows-x64".to_string(),
                    InstallRule {
                        kind: InstallKind::PortableZip,
                        asset_pattern: Some("(?i)\\.zip$".to_string()),
                        binary_name: None,
                        package_id: None,
                        script_url: None,
                    },
                );
                platforms.push("windows-x64".to_string());
            }
        }
    }

    let desc = description
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("GitHub release repository")
        .to_string();

    CatalogApp {
        id,
        name: short_name,
        tagline: desc.clone(),
        description: desc,
        category: category_override.unwrap_or(if is_private {
            AppCategory::Private
        } else {
            AppCategory::Desktop
        }),
        repo: repo_full_name.to_string(),
        homepage: None,
        platforms,
        tags: if is_private {
            vec!["private".to_string()]
        } else {
            vec!["custom".to_string()]
        },
        install_rules,
        detect: Default::default(),
        is_private,
        is_custom,
    }
}

pub fn normalize_version(v: &str) -> Option<semver::Version> {
    let trimmed = v.trim().trim_start_matches('v').trim_start_matches('V');
    if let Ok(parsed) = semver::Version::parse(trimmed) {
        return Some(parsed);
    }
    // Handle two-part versions like "2.1" -> "2.1.0"
    let parts: Vec<&str> = trimmed.split('.').collect();
    if parts.len() == 2 {
        let padded = format!("{}.{}.0", parts[0], parts[1]);
        if let Ok(parsed) = semver::Version::parse(&padded) {
            return Some(parsed);
        }
    }
    None
}

pub fn is_update_available(installed: &str, latest: &str) -> bool {
    match (normalize_version(installed), normalize_version(latest)) {
        (Some(inst), Some(lat)) => lat > inst,
        _ => installed.trim().trim_start_matches('v') != latest.trim().trim_start_matches('v'),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_catalog_is_valid_and_has_valid_regexes() {
        let catalog = load_bundled_catalog().expect("catalog.json must parse");
        assert!(catalog.apps.len() >= 15);
        for app in &catalog.apps {
            assert!(!app.is_private, "public catalog must never contain private repos");
            for rule in app.install_rules.values() {
                if let Some(pat) = &rule.asset_pattern {
                    Regex::new(pat).unwrap_or_else(|e| panic!("Invalid regex in {}: {}", app.id, e));
                }
            }
        }
    }

    #[test]
    fn asset_matching_and_semver_comparison_work() {
        let catalog = load_bundled_catalog().unwrap();
        let aegis = catalog.apps.iter().find(|a| a.id == "aegis").unwrap();
        let rule = platform_rule_for(aegis, "macos-arm64").unwrap();
        let assets = vec![
            ReleaseAsset {
                name: "Aegis-macos-arm64.dmg".to_string(),
                download_url: "https://example.com/aegis.dmg".to_string(),
                size: 1024,
                content_type: None,
                platform_hint: None,
            },
            ReleaseAsset {
                name: "Aegis-windows-x86_64.exe".to_string(),
                download_url: "https://example.com/aegis.exe".to_string(),
                size: 1024,
                content_type: None,
                platform_hint: None,
            },
        ];
        let matched = match_asset_for_rule(&assets, rule).unwrap();
        assert_eq!(matched.name, "Aegis-macos-arm64.dmg");

        assert!(is_update_available("v0.2.1", "v0.2.2"));
        assert!(!is_update_available("v0.2.2", "0.2.2"));
        assert!(is_update_available("2.0", "v2.1"));
    }
}
