export type AppCategory =
  | "desktop"
  | "cli"
  | "devtools"
  | "obsidian"
  | "android_qr"
  | "private";

export type InstallKind =
  | "dmg"
  | "pkg"
  | "app_zip"
  | "exe_installer"
  | "msi"
  | "msix"
  | "portable_zip"
  | "tar_gz_bin"
  | "raw_bin"
  | "qr_release"
  | "obsidian_plugin"
  | "dotnet_tool"
  | "pip_wheel"
  | "npm_package"
  | "script_url";

export type AppInstallStatus =
  | "installed"
  | "update_available"
  | "not_installed"
  | "unsupported_os"
  | "qr_only";

export interface InstallRule {
  kind: InstallKind;
  asset_pattern?: string | null;
  binary_name?: string | null;
  package_id?: string | null;
  script_url?: string | null;
}

export interface CatalogApp {
  id: string;
  name: string;
  tagline: string;
  description: string;
  category: AppCategory;
  repo: string;
  homepage?: string | null;
  platforms: string[];
  tags: string[];
  install_rules: Record<string, InstallRule>;
  is_private: boolean;
  is_custom: boolean;
}

export interface ReleaseAsset {
  name: string;
  download_url: string;
  size: number;
  content_type?: string | null;
  platform_hint?: string | null;
}

export interface ReleaseInfo {
  tag_name: string;
  name: string;
  body: string;
  html_url: string;
  published_at?: string | null;
  prerelease: boolean;
  assets: ReleaseAsset[];
}

export interface InstalledRecord {
  app_id: string;
  version: string;
  install_kind: InstallKind;
  install_path?: string | null;
  installed_at: string;
  uninstall_hint?: string | null;
  detected_externally: boolean;
}

export interface AppView {
  app: CatalogApp;
  status: AppInstallStatus;
  installed?: InstalledRecord | null;
  latest_release?: ReleaseInfo | null;
  recommended_asset?: ReleaseAsset | null;
  current_platform_rule?: InstallRule | null;
  releases_url: string;
  repo_url: string;
}

export type AuthMode = "none" | "gh_cli" | "token";

export interface CustomRepoEntry {
  repo: string;
  name?: string | null;
  category?: AppCategory | null;
}

export interface HubSettings {
  auth_mode: AuthMode;
  github_token?: string | null;
  include_private_repos: boolean;
  custom_repos: CustomRepoEntry[];
  obsidian_vault_path?: string | null;
  download_dir?: string | null;
  theme: string;
}

export interface AuthStatus {
  authenticated: boolean;
  source: string;
  username?: string | null;
  rate_limit_remaining?: number | null;
  rate_limit_total?: number | null;
  gh_cli_available: boolean;
}

export interface PlatformInfo {
  os: string;
  arch: string;
  platform_key: string;
  hub_dir: string;
  gh_cli_available: boolean;
}

export interface InstallProgressEvent {
  app_id: string;
  stage: string;
  message: string;
  downloaded_bytes: number;
  total_bytes?: number | null;
  percent?: number | null;
  done: boolean;
  error?: string | null;
}

export type NavSection =
  | "discover"
  | "installed"
  | "updates"
  | "desktop"
  | "cli"
  | "devtools"
  | "obsidian"
  | "android_qr"
  | "private"
  | "settings";

export interface ToastItem {
  id: string;
  type: "success" | "error" | "info";
  message: string;
}
