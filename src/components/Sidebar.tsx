import {
  Compass,
  Download,
  ArrowUpCircle,
  Monitor,
  Terminal,
  Wrench,
  BookOpen,
  QrCode,
  Lock,
  Settings,
  RefreshCw,
} from "lucide-react";
import clsx from "clsx";
import { useHubStore } from "../store/useHubStore";
import type { NavSection } from "../types";

export function Sidebar() {
  const {
    apps,
    activeNav,
    setActiveNav,
    platform,
    authStatus,
    refreshing,
    refreshCatalog,
  } = useHubStore();

  const installedCount = apps.filter(
    (a) => a.status === "installed" || a.status === "update_available"
  ).length;
  const updatesCount = apps.filter(
    (a) => a.status === "update_available"
  ).length;
  const privateCount = apps.filter((a) => a.app.is_private).length;
  const qrCount = apps.filter((a) => a.app.category === "android_qr").length;

  const primaryItems: {
    id: NavSection;
    label: string;
    icon: React.ComponentType<{ className?: string }>;
    badge?: number;
    badgeTone?: "indigo" | "amber";
  }[] = [
    { id: "discover", label: "Discover", icon: Compass },
    {
      id: "installed",
      label: "Installed",
      icon: Download,
      badge: installedCount || undefined,
      badgeTone: "indigo",
    },
    {
      id: "updates",
      label: "Updates",
      icon: ArrowUpCircle,
      badge: updatesCount || undefined,
      badgeTone: "amber",
    },
  ];

  const categoryItems: {
    id: NavSection;
    label: string;
    icon: React.ComponentType<{ className?: string }>;
    badge?: number;
  }[] = [
    { id: "desktop", label: "Desktop Apps", icon: Monitor },
    { id: "cli", label: "CLI Tools", icon: Terminal },
    { id: "devtools", label: "DevTools & Scripts", icon: Wrench },
    { id: "obsidian", label: "Obsidian Plugins", icon: BookOpen },
    {
      id: "android_qr",
      label: "Android (QR)",
      icon: QrCode,
      badge: qrCount || undefined,
    },
    ...(privateCount > 0
      ? [
          {
            id: "private" as NavSection,
            label: "Private Releases",
            icon: Lock,
            badge: privateCount,
          },
        ]
      : []),
  ];

  return (
    <aside className="w-60 shrink-0 bg-zinc-900/70 border-r border-zinc-800/80 flex flex-col justify-between select-none">
      <div>
        <div className="px-4 pt-5 pb-4 flex items-center justify-between">
          <div className="flex items-center gap-2.5">
            <div className="w-8 h-8 rounded-lg bg-gradient-to-br from-indigo-500 to-sky-500 flex items-center justify-center font-bold text-white shadow-sm">
              A
            </div>
            <div>
              <div className="text-sm font-semibold text-zinc-100 leading-tight">
                Ashkan Hub
              </div>
              <div className="text-[11px] text-zinc-400">
                {platform?.platform_key ?? "Detecting OS..."}
              </div>
            </div>
          </div>
          <button
            onClick={() => refreshCatalog(true)}
            disabled={refreshing}
            title="Sync latest releases from GitHub"
            className="p-1.5 rounded-md text-zinc-400 hover:text-zinc-100 hover:bg-zinc-800 transition cursor-pointer disabled:opacity-50"
          >
            <RefreshCw
              className={clsx("w-4 h-4", refreshing && "animate-spin")}
            />
          </button>
        </div>

        <nav className="px-2.5 space-y-0.5">
          {primaryItems.map((item) => {
            const Icon = item.icon;
            const active = activeNav === item.id;
            return (
              <button
                key={item.id}
                onClick={() => setActiveNav(item.id)}
                className={clsx(
                  "w-full flex items-center justify-between px-3 py-2 rounded-lg text-sm font-medium transition cursor-pointer",
                  active
                    ? "bg-indigo-500/15 text-indigo-300"
                    : "text-zinc-400 hover:text-zinc-100 hover:bg-zinc-800/60"
                )}
              >
                <span className="flex items-center gap-2.5">
                  <Icon className="w-4 h-4" />
                  {item.label}
                </span>
                {item.badge !== undefined && (
                  <span
                    className={clsx(
                      "px-1.5 py-0.5 text-[11px] font-semibold rounded-full",
                      item.badgeTone === "amber"
                        ? "bg-amber-500/20 text-amber-300"
                        : "bg-indigo-500/20 text-indigo-300"
                    )}
                  >
                    {item.badge}
                  </span>
                )}
              </button>
            );
          })}
        </nav>

        <div className="px-5 pt-5 pb-1.5 text-[11px] font-semibold uppercase tracking-wider text-zinc-500">
          Categories
        </div>
        <nav className="px-2.5 space-y-0.5">
          {categoryItems.map((item) => {
            const Icon = item.icon;
            const active = activeNav === item.id;
            return (
              <button
                key={item.id}
                onClick={() => setActiveNav(item.id)}
                className={clsx(
                  "w-full flex items-center justify-between px-3 py-2 rounded-lg text-sm transition cursor-pointer",
                  active
                    ? "bg-zinc-800 text-zinc-100 font-medium"
                    : "text-zinc-400 hover:text-zinc-100 hover:bg-zinc-800/50"
                )}
              >
                <span className="flex items-center gap-2.5">
                  <Icon className="w-4 h-4" />
                  {item.label}
                </span>
                {item.badge !== undefined && (
                  <span className="text-[11px] text-zinc-500">
                    {item.badge}
                  </span>
                )}
              </button>
            );
          })}
        </nav>
      </div>

      <div className="p-3 border-t border-zinc-800/80 space-y-2">
        <button
          onClick={() => setActiveNav("settings")}
          className={clsx(
            "w-full flex items-center gap-2.5 px-3 py-2 rounded-lg text-sm transition cursor-pointer",
            activeNav === "settings"
              ? "bg-zinc-800 text-zinc-100 font-medium"
              : "text-zinc-400 hover:text-zinc-100 hover:bg-zinc-800/50"
          )}
        >
          <Settings className="w-4 h-4" />
          Settings & Auth
        </button>

        <div className="px-3 py-2 rounded-lg bg-zinc-950/60 border border-zinc-800/70 text-[11px] text-zinc-400">
          <div className="flex items-center justify-between">
            <span>GitHub API</span>
            <span
              className={clsx(
                "font-medium",
                authStatus?.authenticated ? "text-emerald-400" : "text-zinc-400"
              )}
            >
              {authStatus?.authenticated
                ? `@${authStatus.username ?? "auth"}`
                : "Public"}
            </span>
          </div>
          {authStatus?.rate_limit_remaining != null && (
            <div className="text-zinc-500 mt-0.5">
              Rate limit: {authStatus.rate_limit_remaining}/
              {authStatus.rate_limit_total}
            </div>
          )}
        </div>
      </div>
    </aside>
  );
}
