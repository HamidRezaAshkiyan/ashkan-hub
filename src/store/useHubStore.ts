import { create } from "zustand";
import { api } from "../lib/tauri";
import type {
  AppView,
  AuthStatus,
  HubSettings,
  InstallProgressEvent,
  NavSection,
  PlatformInfo,
  ReleaseAsset,
  ToastItem,
} from "../types";

interface HubState {
  apps: AppView[];
  loading: boolean;
  refreshing: boolean;
  platform: PlatformInfo | null;
  settings: HubSettings | null;
  authStatus: AuthStatus | null;
  activeNav: NavSection;
  searchQuery: string;
  showOtherOs: boolean;
  selectedAppId: string | null;
  progressByApp: Record<string, InstallProgressEvent>;
  busyApps: Record<string, boolean>;
  toasts: ToastItem[];

  init: () => Promise<void>;
  refreshCatalog: (force?: boolean) => Promise<void>;
  setActiveNav: (nav: NavSection) => void;
  setSearchQuery: (q: string) => void;
  setShowOtherOs: (v: boolean) => void;
  selectApp: (id: string | null) => void;
  handleProgress: (ev: InstallProgressEvent) => void;
  installApp: (appId: string, version?: string, assetName?: string) => Promise<void>;
  uninstallApp: (appId: string) => Promise<void>;
  updateAllOutdated: () => Promise<void>;
  downloadAsset: (appId: string, asset: ReleaseAsset) => Promise<void>;
  saveSettings: (next: HubSettings) => Promise<void>;
  refreshAuth: () => Promise<void>;
  addToast: (type: ToastItem["type"], message: string) => void;
  dismissToast: (id: string) => void;
}

export const useHubStore = create<HubState>((set, get) => ({
  apps: [],
  loading: true,
  refreshing: false,
  platform: null,
  settings: null,
  authStatus: null,
  activeNav: "discover",
  searchQuery: "",
  showOtherOs: false,
  selectedAppId: null,
  progressByApp: {},
  busyApps: {},
  toasts: [],

  init: async () => {
    set({ loading: true });
    try {
      const [platform, settings, authStatus, apps] = await Promise.all([
        api.getPlatformInfo(),
        api.getSettings(),
        api.checkGithubAuth(),
        api.getCatalog(false),
      ]);
      set({ platform, settings, authStatus, apps, loading: false });
    } catch (err) {
      set({ loading: false });
      get().addToast("error", `Failed to initialize: ${String(err)}`);
    }
  },

  refreshCatalog: async (force = true) => {
    set({ refreshing: true });
    try {
      const apps = await api.getCatalog(force);
      set({ apps, refreshing: false });
      if (force) {
        get().addToast("info", `Synced ${apps.length} apps from GitHub`);
      }
    } catch (err) {
      set({ refreshing: false });
      get().addToast("error", `Sync failed: ${String(err)}`);
    }
  },

  setActiveNav: (activeNav) => set({ activeNav }),
  setSearchQuery: (searchQuery) => set({ searchQuery }),
  setShowOtherOs: (showOtherOs) => set({ showOtherOs }),
  selectApp: (selectedAppId) => set({ selectedAppId }),

  handleProgress: (ev) =>
    set((s) => ({
      progressByApp: { ...s.progressByApp, [ev.app_id]: ev },
    })),

  installApp: async (appId, version, assetName) => {
    set((s) => ({ busyApps: { ...s.busyApps, [appId]: true } }));
    try {
      const rec = await api.installApp(appId, version, assetName);
      get().addToast("success", `Installed ${rec.app_id} (${rec.version})`);
      const apps = await api.getCatalog(false);
      set({ apps });
    } catch (err) {
      get().addToast("error", `Install failed: ${String(err)}`);
    } finally {
      set((s) => {
        const nextBusy = { ...s.busyApps };
        delete nextBusy[appId];
        const nextProg = { ...s.progressByApp };
        delete nextProg[appId];
        return { busyApps: nextBusy, progressByApp: nextProg };
      });
    }
  },

  uninstallApp: async (appId) => {
    set((s) => ({ busyApps: { ...s.busyApps, [appId]: true } }));
    try {
      const msg = await api.uninstallApp(appId);
      get().addToast("success", msg);
      const apps = await api.getCatalog(false);
      set({ apps });
    } catch (err) {
      get().addToast("error", `Uninstall failed: ${String(err)}`);
    } finally {
      set((s) => {
        const nextBusy = { ...s.busyApps };
        delete nextBusy[appId];
        return { busyApps: nextBusy };
      });
    }
  },

  updateAllOutdated: async () => {
    const outdated = get().apps.filter((a) => a.status === "update_available");
    if (outdated.length === 0) {
      get().addToast("info", "All installed apps are already up to date.");
      return;
    }
    for (const item of outdated) {
      await get().installApp(item.app.id);
    }
  },

  downloadAsset: async (appId, asset) => {
    set((s) => ({ busyApps: { ...s.busyApps, [appId]: true } }));
    try {
      const dest = await api.downloadAsset(appId, asset);
      get().addToast("success", `Downloaded to ${dest}`);
    } catch (err) {
      get().addToast("error", `Download failed: ${String(err)}`);
    } finally {
      set((s) => {
        const nextBusy = { ...s.busyApps };
        delete nextBusy[appId];
        const nextProg = { ...s.progressByApp };
        delete nextProg[appId];
        return { busyApps: nextBusy, progressByApp: nextProg };
      });
    }
  },

  saveSettings: async (next) => {
    try {
      await api.saveSettings(next);
      set({ settings: next });
      const authStatus = await api.checkGithubAuth();
      set({ authStatus });
      get().addToast("success", "Settings saved");
      await get().refreshCatalog(true);
    } catch (err) {
      get().addToast("error", `Failed to save settings: ${String(err)}`);
    }
  },

  refreshAuth: async () => {
    const authStatus = await api.checkGithubAuth();
    set({ authStatus });
  },

  addToast: (type, message) => {
    const id = `${Date.now()}-${Math.random().toString(36).slice(2, 7)}`;
    set((s) => ({ toasts: [...s.toasts, { id, type, message }] }));
    setTimeout(() => get().dismissToast(id), 4500);
  },

  dismissToast: (id) =>
    set((s) => ({ toasts: s.toasts.filter((t) => t.id !== id) })),
}));
