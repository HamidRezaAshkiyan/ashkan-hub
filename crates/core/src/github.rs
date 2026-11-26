use crate::catalog::{infer_platform_hint, synthesize_app_from_assets};
use crate::models::{
    AuthMode, AuthStatus, CachedRepoRelease, CatalogApp, HubSettings, ReleaseAsset, ReleaseCache,
    ReleaseInfo,
};
use chrono::Utc;
use reqwest::header::{ACCEPT, AUTHORIZATION, ETAG, IF_NONE_MATCH, USER_AGENT};
use serde::Deserialize;
use std::process::Command;
use thiserror::Error;

const APP_USER_AGENT: &str = "ashkan-hub/0.1.0";

#[derive(Debug, Error)]
pub enum GitHubError {
    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),
    #[error("GitHub API error ({status}): {message}")]
    Api { status: u16, message: String },
}

#[derive(Debug, Deserialize)]
struct GhReleaseRaw {
    tag_name: String,
    name: Option<String>,
    body: Option<String>,
    html_url: String,
    published_at: Option<String>,
    prerelease: bool,
    draft: bool,
    assets: Vec<GhAssetRaw>,
}

#[derive(Debug, Deserialize)]
struct GhAssetRaw {
    name: String,
    browser_download_url: String,
    size: u64,
    content_type: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GhRepoRaw {
    full_name: String,
    description: Option<String>,
    private: bool,
    archived: bool,
}

#[derive(Debug, Deserialize)]
struct GhUserRaw {
    login: String,
}

pub fn find_gh_binary() -> Option<String> {
    let candidates = [
        "gh",
        "/opt/homebrew/bin/gh",
        "/usr/local/bin/gh",
        "C:\\Program Files\\GitHub CLI\\gh.exe",
    ];
    for c in candidates {
        if Command::new(c).arg("--version").output().is_ok() {
            return Some(c.to_string());
        }
    }
    None
}

pub fn resolve_token(settings: &HubSettings) -> (Option<String>, String) {
    match settings.auth_mode {
        AuthMode::None => (None, "none".to_string()),
        AuthMode::Token => {
            if let Some(tok) = settings
                .github_token
                .as_ref()
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
            {
                return (Some(tok.to_string()), "token".to_string());
            }
            if let Ok(env_tok) = std::env::var("GITHUB_TOKEN") {
                if !env_tok.trim().is_empty() {
                    return (Some(env_tok.trim().to_string()), "env".to_string());
                }
            }
            (None, "none".to_string())
        }
        AuthMode::GhCli => {
            if let Some(gh) = find_gh_binary() {
                if let Ok(out) = Command::new(gh).args(["auth", "token"]).output() {
                    if out.status.success() {
                        let tok = String::from_utf8_lossy(&out.stdout).trim().to_string();
                        if !tok.is_empty() {
                            return (Some(tok), "gh_cli".to_string());
                        }
                    }
                }
            }
            if let Ok(env_tok) = std::env::var("GITHUB_TOKEN") {
                if !env_tok.trim().is_empty() {
                    return (Some(env_tok.trim().to_string()), "env".to_string());
                }
            }
            (None, "none".to_string())
        }
    }
}

#[derive(Clone)]
pub struct GitHubClient {
    http: reqwest::Client,
    token: Option<String>,
    token_source: String,
}

impl GitHubClient {
    pub fn from_settings(settings: &HubSettings) -> Self {
        let (token, token_source) = resolve_token(settings);
        let http = reqwest::Client::builder()
            .user_agent(APP_USER_AGENT)
            .build()
            .expect("reqwest client build");
        Self {
            http,
            token,
            token_source,
        }
    }

    pub fn token(&self) -> Option<&str> {
        self.token.as_deref()
    }

    pub fn http(&self) -> &reqwest::Client {
        &self.http
    }

    fn apply_headers(&self, mut req: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        req = req
            .header(USER_AGENT, APP_USER_AGENT)
            .header(ACCEPT, "application/vnd.github+json");
        if let Some(tok) = &self.token {
            req = req.header(AUTHORIZATION, format!("Bearer {tok}"));
        }
        req
    }

    pub async fn check_auth(&self) -> AuthStatus {
        let gh_cli_available = find_gh_binary().is_some();
        let req = self.apply_headers(self.http.get("https://api.github.com/user"));
        match req.send().await {
            Ok(resp) => {
                let remaining = resp
                    .headers()
                    .get("x-ratelimit-remaining")
                    .and_then(|v| v.to_str().ok())
                    .and_then(|s| s.parse::<u32>().ok());
                let total = resp
                    .headers()
                    .get("x-ratelimit-limit")
                    .and_then(|v| v.to_str().ok())
                    .and_then(|s| s.parse::<u32>().ok());
                if resp.status().is_success() {
                    let user = resp.json::<GhUserRaw>().await.ok();
                    AuthStatus {
                        authenticated: true,
                        source: self.token_source.clone(),
                        username: user.map(|u| u.login),
                        rate_limit_remaining: remaining,
                        rate_limit_total: total,
                        gh_cli_available,
                    }
                } else {
                    AuthStatus {
                        authenticated: false,
                        source: self.token_source.clone(),
                        username: None,
                        rate_limit_remaining: remaining,
                        rate_limit_total: total,
                        gh_cli_available,
                    }
                }
            }
            Err(_) => AuthStatus {
                authenticated: false,
                source: self.token_source.clone(),
                username: None,
                rate_limit_remaining: None,
                rate_limit_total: None,
                gh_cli_available,
            },
        }
    }

    pub async fn fetch_releases(
        &self,
        repo: &str,
        per_page: usize,
        cache: Option<&CachedRepoRelease>,
    ) -> Result<CachedRepoRelease, GitHubError> {
        let url = format!(
            "https://api.github.com/repos/{repo}/releases?per_page={per_page}"
        );
        let mut req = self.apply_headers(self.http.get(&url));
        if let Some(cached) = cache {
            if let Some(etag) = &cached.etag {
                req = req.header(IF_NONE_MATCH, etag);
            }
        }

        let resp = req.send().await?;
        if resp.status() == reqwest::StatusCode::NOT_MODIFIED {
            if let Some(cached) = cache {
                let mut refreshed = cached.clone();
                refreshed.fetched_at = Utc::now();
                return Ok(refreshed);
            }
        }

        if resp.status() == reqwest::StatusCode::NOT_FOUND {
            return Ok(CachedRepoRelease {
                etag: None,
                fetched_at: Utc::now(),
                releases: Vec::new(),
            });
        }

        if !resp.status().is_success() {
            let status = resp.status().as_u16();
            let message = resp.text().await.unwrap_or_default();
            return Err(GitHubError::Api { status, message });
        }

        let etag = resp
            .headers()
            .get(ETAG)
            .and_then(|v| v.to_str().ok())
            .map(|s| s.to_string());

        let raw_list: Vec<GhReleaseRaw> = resp.json().await?;
        let releases = raw_list
            .into_iter()
            .filter(|r| !r.draft)
            .map(|r| ReleaseInfo {
                tag_name: r.tag_name.clone(),
                name: r
                    .name
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or(r.tag_name),
                body: r.body.unwrap_or_default(),
                html_url: r.html_url,
                published_at: r.published_at,
                prerelease: r.prerelease,
                assets: r
                    .assets
                    .into_iter()
                    .map(|a| {
                        let hint = infer_platform_hint(&a.name);
                        ReleaseAsset {
                            name: a.name,
                            download_url: a.browser_download_url,
                            size: a.size,
                            content_type: a.content_type,
                            platform_hint: hint,
                        }
                    })
                    .collect(),
            })
            .collect();

        Ok(CachedRepoRelease {
            etag,
            fetched_at: Utc::now(),
            releases,
        })
    }

    /// Dynamically discovers private repos owned by the authenticated user that have GitHub Releases.
    pub async fn discover_private_apps(
        &self,
        cache: &mut ReleaseCache,
    ) -> Result<Vec<CatalogApp>, GitHubError> {
        if self.token.is_none() {
            return Ok(Vec::new());
        }
        let url = "https://api.github.com/user/repos?affiliation=owner&visibility=private&per_page=100&sort=updated";
        let resp = self.apply_headers(self.http.get(url)).send().await?;
        if !resp.status().is_success() {
            return Ok(Vec::new());
        }
        let repos: Vec<GhRepoRaw> = resp.json().await.unwrap_or_default();
        let mut discovered = Vec::new();
        for repo in repos.into_iter().filter(|r| r.private && !r.archived) {
            let cached = cache.repos.get(&repo.full_name).cloned();
            if let Ok(entry) = self.fetch_releases(&repo.full_name, 5, cached.as_ref()).await {
                if let Some(latest) = entry.releases.first() {
                    if !latest.assets.is_empty() {
                        let app = synthesize_app_from_assets(
                            &repo.full_name,
                            repo.description.as_deref(),
                            &latest.assets,
                            true,
                            false,
                            None,
                        );
                        discovered.push(app);
                    }
                }
                cache.repos.insert(repo.full_name.clone(), entry);
            }
        }
        Ok(discovered)
    }

    pub async fn fetch_text(&self, url: &str) -> Result<String, GitHubError> {
        let resp = self.apply_headers(self.http.get(url)).send().await?;
        if !resp.status().is_success() {
            return Err(GitHubError::Api {
                status: resp.status().as_u16(),
                message: resp.text().await.unwrap_or_default(),
            });
        }
        Ok(resp.text().await?)
    }
}

pub fn parse_sha256_for_asset(checksums_text: &str, asset_name: &str) -> Option<String> {
    for line in checksums_text.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 2 {
            let hash = parts[0].trim();
            let file = parts[1].trim().trim_start_matches('*');
            if hash.len() == 64 && (file == asset_name || file.ends_with(&format!("/{asset_name}"))) {
                return Some(hash.to_lowercase());
            }
        } else if parts.len() == 1 && parts[0].len() == 64 {
            return Some(parts[0].to_lowercase());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sha256_sums_formats() {
        let content = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  folio-macos-universal.app.zip\n\
                       aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa *clop-rs.dmg\n";
        assert_eq!(
            parse_sha256_for_asset(content, "folio-macos-universal.app.zip").as_deref(),
            Some("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855")
        );
        assert_eq!(
            parse_sha256_for_asset(content, "clop-rs.dmg").as_deref(),
            Some("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")
        );
        assert!(parse_sha256_for_asset(content, "missing.zip").is_none());
    }
}
