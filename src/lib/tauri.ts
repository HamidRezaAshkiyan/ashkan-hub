import { invoke } from "@tauri-apps/api/core";
import { openUrl } from "@tauri-apps/plugin-opener";
import { open } from "@tauri-apps/plugin-dialog";
import type {
  AppView,
  AuthStatus,
  CustomRepoEntry,
  HubSettings,
  InstalledRecord,
  PlatformInfo,
  ReleaseAsset,
  ReleaseInfo,
} from "../types";

export const api = {
  getPlatformInfo: () => invoke<PlatformInfo>("get_platform_info"),
  getCatalog: (forceRefresh: boolean) =>
    invoke<AppView[]>("get_catalog", { forceRefresh }),
  getAppReleases: (repo: string, limit = 10) =>
    invoke<ReleaseInfo[]>("get_app_releases", { repo, limit }),
  installApp: (appId: string, version?: string, assetName?: string) =>
    invoke<InstalledRecord>("install_app", {
      appId,
      version: version ?? null,
      assetName: assetName ?? null,
    }),
  uninstallApp: (appId: string) => invoke<string>("uninstall_app", { appId }),
  downloadAsset: (appId: string, asset: ReleaseAsset) =>
    invoke<string>("download_asset", { appId, asset }),
  openApp: (installPath: string) => invoke<void>("open_app", { installPath }),
  getSettings: () => invoke<HubSettings>("get_settings"),
  saveSettings: (settings: HubSettings) =>
    invoke<void>("save_settings", { settings }),
  checkGithubAuth: () => invoke<AuthStatus>("check_github_auth"),
  clearCache: () => invoke<void>("clear_cache"),
  addCustomRepo: (entry: CustomRepoEntry) =>
    invoke<HubSettings>("add_custom_repo", { entry }),
  removeCustomRepo: (repo: string) =>
    invoke<HubSettings>("remove_custom_repo", { repo }),
  openExternalUrl: (url: string) => openUrl(url),
  pickDirectory: async (): Promise<string | null> => {
    const selected = await open({ directory: true, multiple: false });
    return typeof selected === "string" ? selected : null;
  },
};
