import { useEffect, useMemo } from "react";
import { listen } from "@tauri-apps/api/event";
import { Search, ArrowUpCircle, Loader2, Eye } from "lucide-react";
import { useHubStore } from "./store/useHubStore";
import { Sidebar } from "./components/Sidebar";
import { AppCard } from "./components/AppCard";
import { AppDetailModal } from "./components/AppDetailModal";
import { SettingsView } from "./components/SettingsView";
import { ToastContainer } from "./components/ToastContainer";
import type { InstallProgressEvent } from "./types";

export default function App() {
  const {
    apps,
    loading,
    activeNav,
    searchQuery,
    setSearchQuery,
    showOtherOs,
    setShowOtherOs,
    init,
    handleProgress,
    updateAllOutdated,
  } = useHubStore();

  useEffect(() => {
    init();
    const unlistenPromise = listen<InstallProgressEvent>(
      "install-progress",
      (event) => {
        handleProgress(event.payload);
      }
    );
    return () => {
      unlistenPromise.then((unlisten) => unlisten());
    };
  }, []);

  const updatesCount = useMemo(
    () => apps.filter((a) => a.status === "update_available").length,
    [apps]
  );

  const filteredApps = useMemo(() => {
    const q = searchQuery.trim().toLowerCase();
    return apps.filter((item) => {
      const { app, status } = item;

      // Section filtering
      if (activeNav === "discover") {
        if (app.category === "android_qr") return false;
        if (!showOtherOs && status === "unsupported_os") return false;
      } else if (activeNav === "installed") {
        if (status !== "installed" && status !== "update_available") return false;
      } else if (activeNav === "updates") {
        if (status !== "update_available") return false;
      } else if (activeNav === "private") {
        if (!app.is_private) return false;
      } else if (activeNav !== "settings") {
        if (app.category !== activeNav) return false;
        if (
          activeNav !== "android_qr" &&
          !showOtherOs &&
          status === "unsupported_os"
        ) {
          return false;
        }
      }

      if (!q) return true;
      return (
        app.name.toLowerCase().includes(q) ||
        app.id.toLowerCase().includes(q) ||
        app.tagline.toLowerCase().includes(q) ||
        app.tags.some((t) => t.toLowerCase().includes(q))
      );
    });
  }, [apps, activeNav, searchQuery, showOtherOs]);

  const titleMap: Record<string, string> = {
    discover: "Discover Windows & macOS Apps",
    installed: "Installed Apps",
    updates: "Available Updates",
    desktop: "Desktop Apps",
    cli: "CLI Tools",
    devtools: "DevTools & Scripts",
    obsidian: "Obsidian Plugins",
    android_qr: "Android Apps (Scan QR to Download)",
    private: "Private Releases",
    settings: "Settings",
  };

  return (
    <div className="h-screen w-screen flex bg-zinc-950 text-zinc-100 overflow-hidden">
      <Sidebar />

      <main className="flex-1 flex flex-col min-w-0 overflow-hidden">
        {activeNav !== "settings" && (
          <header className="px-6 py-4 border-b border-zinc-800/80 flex items-center justify-between gap-4 shrink-0">
            <div>
              <h1 className="text-base font-bold text-zinc-100">
                {titleMap[activeNav]}
              </h1>
              <p className="text-xs text-zinc-400">
                {filteredApps.length}{" "}
                {filteredApps.length === 1 ? "app" : "apps"}
              </p>
            </div>

            <div className="flex items-center gap-3">
              {activeNav !== "android_qr" &&
                activeNav !== "installed" &&
                activeNav !== "updates" && (
                  <button
                    onClick={() => setShowOtherOs(!showOtherOs)}
                    className={`px-3 py-1.5 rounded-lg text-xs font-medium border flex items-center gap-1.5 transition cursor-pointer ${
                      showOtherOs
                        ? "bg-indigo-500/15 border-indigo-500/40 text-indigo-300"
                        : "bg-zinc-900 border-zinc-800 text-zinc-400 hover:text-zinc-200"
                    }`}
                  >
                    <Eye className="w-3.5 h-3.5" />
                    {showOtherOs ? "Showing All OS" : "This OS Only"}
                  </button>
                )}

              {updatesCount > 0 && (
                <button
                  onClick={updateAllOutdated}
                  className="px-3.5 py-1.5 rounded-lg bg-amber-500 hover:bg-amber-400 text-zinc-950 text-xs font-semibold flex items-center gap-1.5 cursor-pointer"
                >
                  <ArrowUpCircle className="w-3.5 h-3.5" />
                  Update All ({updatesCount})
                </button>
              )}

              <div className="relative w-60">
                <Search className="w-3.5 h-3.5 text-zinc-500 absolute left-3 top-1/2 -translate-y-1/2" />
                <input
                  type="text"
                  value={searchQuery}
                  onChange={(e) => setSearchQuery(e.target.value)}
                  placeholder="Search apps, tags..."
                  className="w-full pl-8 pr-3 py-1.5 rounded-lg bg-zinc-900 border border-zinc-800 text-xs text-zinc-100 placeholder:text-zinc-500 focus:outline-none focus:border-indigo-500"
                />
              </div>
            </div>
          </header>
        )}

        <div className="flex-1 overflow-y-auto p-6">
          {activeNav === "settings" ? (
            <SettingsView />
          ) : loading ? (
            <div className="h-full flex flex-col items-center justify-center gap-2 text-zinc-400 text-xs">
              <Loader2 className="w-6 h-6 animate-spin text-indigo-400" />
              Loading catalog and checking latest GitHub releases...
            </div>
          ) : filteredApps.length === 0 ? (
            <div className="h-full flex flex-col items-center justify-center text-center text-zinc-400 space-y-2">
              <p className="text-sm font-medium text-zinc-300">
                No apps match this view
              </p>
              <p className="text-xs max-w-sm">
                {activeNav === "updates"
                  ? "All your installed apps are up to date!"
                  : 'Try clearing your search or enabling "Showing All OS" to browse Windows & macOS installers.'}
              </p>
            </div>
          ) : (
            <div className="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-4">
              {filteredApps.map((item) => (
                <AppCard key={item.app.id} item={item} />
              ))}
            </div>
          )}
        </div>
      </main>

      <AppDetailModal />
      <ToastContainer />
    </div>
  );
}
