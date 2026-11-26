import {
  Download,
  ArrowUpCircle,
  ExternalLink,
  CheckCircle2,
  QrCode,
  Lock,
  Loader2,
  Monitor,
  Apple,
} from "lucide-react";
import clsx from "clsx";
import { useHubStore } from "../store/useHubStore";
import { api } from "../lib/tauri";
import type { AppView } from "../types";

interface Props {
  item: AppView;
}

export function AppCard({ item }: Props) {
  const { selectApp, installApp, busyApps, progressByApp } = useHubStore();
  const { app, status, installed, latest_release } = item;
  const isBusy = !!busyApps[app.id];
  const progress = progressByApp[app.id];

  const hasMac = app.platforms.some((p) => p.startsWith("macos"));
  const hasWin = app.platforms.some((p) => p.startsWith("windows"));

  const initials = app.name
    .split(/[\s-]+/)
    .map((w) => w[0])
    .join("")
    .slice(0, 2)
    .toUpperCase();

  const handlePrimaryClick = (e: React.MouseEvent) => {
    e.stopPropagation();
    if (status === "qr_only" || status === "unsupported_os") {
      selectApp(app.id);
      return;
    }
    if (status === "installed" && installed?.install_path) {
      api.openApp(installed.install_path).catch(() => selectApp(app.id));
      return;
    }
    installApp(app.id);
  };

  return (
    <div
      onClick={() => selectApp(app.id)}
      className="group relative bg-zinc-900/75 hover:bg-zinc-900 border border-zinc-800/80 hover:border-zinc-700 rounded-xl p-4 flex flex-col justify-between transition cursor-pointer"
    >
      <div>
        <div className="flex items-start justify-between gap-3">
          <div className="flex items-center gap-3 min-w-0">
            <div className="w-10 h-10 rounded-lg bg-gradient-to-br from-indigo-500/20 to-sky-500/20 border border-indigo-500/30 flex items-center justify-center text-sm font-bold text-indigo-300 shrink-0">
              {initials}
            </div>
            <div className="min-w-0">
              <div className="flex items-center gap-1.5">
                <h3 className="text-sm font-semibold text-zinc-100 truncate">
                  {app.name}
                </h3>
                {app.is_private && (
                  <Lock className="w-3.5 h-3.5 text-amber-400 shrink-0" />
                )}
              </div>
              <div className="flex items-center gap-1.5 mt-0.5 text-[11px] text-zinc-400">
                {latest_release ? (
                  <span className="font-mono text-zinc-300">
                    {latest_release.tag_name}
                  </span>
                ) : (
                  <span>Latest</span>
                )}
                {installed && (
                  <span className="text-emerald-400 font-mono">
                    • installed {installed.version}
                  </span>
                )}
              </div>
            </div>
          </div>

          <div className="flex items-center gap-1 text-zinc-500 shrink-0">
            {hasMac && (
              <span title="macOS">
                <Apple className="w-3.5 h-3.5" />
              </span>
            )}
            {hasWin && (
              <span title="Windows">
                <Monitor className="w-3.5 h-3.5" />
              </span>
            )}
            {status === "qr_only" && (
              <span title="Android QR">
                <QrCode className="w-3.5 h-3.5 text-fuchsia-400" />
              </span>
            )}
          </div>
        </div>

        <p className="mt-3 text-xs text-zinc-400 line-clamp-2 leading-relaxed">
          {app.tagline}
        </p>
      </div>

      <div className="mt-4 pt-3 border-t border-zinc-800/70 flex items-center justify-between gap-2">
        <span className="text-[11px] uppercase tracking-wide text-zinc-500 font-medium">
          {app.category.replace("_", " ")}
        </span>

        {isBusy ? (
          <div className="flex items-center gap-2 text-xs text-indigo-300">
            <Loader2 className="w-3.5 h-3.5 animate-spin" />
            <span>
              {progress?.percent != null
                ? `${Math.round(progress.percent)}%`
                : progress?.stage ?? "Working..."}
            </span>
          </div>
        ) : (
          <button
            onClick={handlePrimaryClick}
            className={clsx(
              "px-3 py-1.5 rounded-lg text-xs font-medium flex items-center gap-1.5 transition cursor-pointer",
              status === "update_available" &&
                "bg-amber-500/20 text-amber-300 hover:bg-amber-500/30 border border-amber-500/30",
              status === "not_installed" &&
                "bg-indigo-600 hover:bg-indigo-500 text-white",
              status === "installed" &&
                "bg-emerald-500/15 text-emerald-300 hover:bg-emerald-500/25 border border-emerald-500/30",
              status === "qr_only" &&
                "bg-fuchsia-500/15 text-fuchsia-300 hover:bg-fuchsia-500/25 border border-fuchsia-500/30",
              status === "unsupported_os" &&
                "bg-zinc-800 text-zinc-300 hover:bg-zinc-700"
            )}
          >
            {status === "update_available" && (
              <>
                <ArrowUpCircle className="w-3.5 h-3.5" /> Update
              </>
            )}
            {status === "not_installed" && (
              <>
                <Download className="w-3.5 h-3.5" /> Install
              </>
            )}
            {status === "installed" && (
              <>
                <CheckCircle2 className="w-3.5 h-3.5" /> Open
              </>
            )}
            {status === "qr_only" && (
              <>
                <QrCode className="w-3.5 h-3.5" /> Show QR
              </>
            )}
            {status === "unsupported_os" && (
              <>
                <ExternalLink className="w-3.5 h-3.5" /> Installers
              </>
            )}
          </button>
        )}
      </div>

      {isBusy && progress?.percent != null && (
        <div className="absolute bottom-0 left-0 right-0 h-1 bg-zinc-800 rounded-b-xl overflow-hidden">
          <div
            className="h-full bg-indigo-500 transition-all duration-150"
            style={{ width: `${progress.percent}%` }}
          />
        </div>
      )}
    </div>
  );
}
