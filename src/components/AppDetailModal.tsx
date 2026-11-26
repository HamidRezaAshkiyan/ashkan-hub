import { useEffect, useState } from "react";
import {
  X,
  Download,
  Trash2,
  ExternalLink,
  ArrowUpCircle,
  Loader2,
  Package,
  FileText,
  FolderOpen,
  QrCode,
  Copy,
  Check,
} from "lucide-react";
import clsx from "clsx";
import ReactMarkdown from "react-markdown";
import remarkGfm from "remark-gfm";
import { QRCodeSVG } from "qrcode.react";
import { useHubStore } from "../store/useHubStore";
import { api } from "../lib/tauri";
import type { ReleaseInfo } from "../types";

export function AppDetailModal() {
  const {
    apps,
    selectedAppId,
    selectApp,
    installApp,
    uninstallApp,
    downloadAsset,
    busyApps,
    progressByApp,
    addToast,
  } = useHubStore();

  const item = apps.find((a) => a.app.id === selectedAppId);
  const [tab, setTab] = useState<"installers" | "changelog">("installers");
  const [releases, setReleases] = useState<ReleaseInfo[]>([]);
  const [loadingReleases, setLoadingReleases] = useState(false);
  const [qrMode, setQrMode] = useState<"releases" | "apk">("releases");
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    if (!item) return;
    setTab("installers");
    setLoadingReleases(true);
    api
      .getAppReleases(item.app.repo, 10)
      .then((list) => setReleases(list))
      .catch(() => setReleases(item.latest_release ? [item.latest_release] : []))
      .finally(() => setLoadingReleases(false));
  }, [item?.app.id]);

  if (!item) return null;

  const { app, status, installed, latest_release, recommended_asset } = item;
  const isBusy = !!busyApps[app.id];
  const progress = progressByApp[app.id];
  const isAndroidQr = status === "qr_only";

  const apkAsset = latest_release?.assets.find((a) =>
    a.name.toLowerCase().endsWith(".apk")
  );
  const qrTargetUrl =
    qrMode === "apk" && apkAsset ? apkAsset.download_url : item.releases_url;

  const handleCopyUrl = async () => {
    await navigator.clipboard.writeText(qrTargetUrl);
    setCopied(true);
    addToast("info", "Release link copied to clipboard");
    setTimeout(() => setCopied(false), 2000);
  };

  return (
    <div
      className="fixed inset-0 z-40 bg-black/60 backdrop-blur-xs flex justify-end"
      onClick={() => selectApp(null)}
    >
      <div
        className="w-full max-w-2xl bg-zinc-950 border-l border-zinc-800 h-full flex flex-col shadow-2xl"
        onClick={(e) => e.stopPropagation()}
      >
        {/* Header */}
        <div className="px-6 py-5 border-b border-zinc-800/80 flex items-start justify-between gap-4">
          <div className="min-w-0">
            <div className="flex items-center gap-2.5 flex-wrap">
              <h2 className="text-lg font-bold text-zinc-100">{app.name}</h2>
              {latest_release && (
                <span className="px-2 py-0.5 rounded-full text-xs font-mono bg-zinc-800 text-zinc-300">
                  {latest_release.tag_name}
                </span>
              )}
              {installed && (
                <span className="px-2 py-0.5 rounded-full text-xs font-medium bg-emerald-500/15 text-emerald-300 border border-emerald-500/30">
                  Installed {installed.version}
                </span>
              )}
            </div>
            <p className="text-xs text-zinc-400 mt-1.5 leading-relaxed">
              {app.description}
            </p>
            <div className="flex items-center gap-3 mt-3 text-xs">
              <button
                onClick={() => api.openExternalUrl(item.repo_url)}
                className="text-indigo-400 hover:text-indigo-300 flex items-center gap-1 cursor-pointer"
              >
                GitHub Repo <ExternalLink className="w-3 h-3" />
              </button>
              <button
                onClick={() => api.openExternalUrl(item.releases_url)}
                className="text-zinc-400 hover:text-zinc-200 flex items-center gap-1 cursor-pointer"
              >
                Releases Page <ExternalLink className="w-3 h-3" />
              </button>
            </div>
          </div>

          <button
            onClick={() => selectApp(null)}
            className="p-1.5 rounded-lg text-zinc-400 hover:text-zinc-100 hover:bg-zinc-800 cursor-pointer"
          >
            <X className="w-5 h-5" />
          </button>
        </div>

        {/* Action Bar */}
        {!isAndroidQr && (
          <div className="px-6 py-3.5 bg-zinc-900/50 border-b border-zinc-800/80 flex items-center justify-between gap-3 flex-wrap">
            <div className="flex items-center gap-2">
              {status !== "unsupported_os" && (
                <button
                  disabled={isBusy}
                  onClick={() => installApp(app.id)}
                  className={clsx(
                    "px-4 py-2 rounded-lg text-xs font-semibold flex items-center gap-1.5 transition cursor-pointer disabled:opacity-60",
                    status === "update_available"
                      ? "bg-amber-500 hover:bg-amber-400 text-zinc-950"
                      : "bg-indigo-600 hover:bg-indigo-500 text-white"
                  )}
                >
                  {isBusy ? (
                    <Loader2 className="w-4 h-4 animate-spin" />
                  ) : status === "update_available" ? (
                    <ArrowUpCircle className="w-4 h-4" />
                  ) : (
                    <Download className="w-4 h-4" />
                  )}
                  {isBusy
                    ? progress?.message ?? "Working..."
                    : status === "update_available"
                      ? `Update to ${latest_release?.tag_name ?? "latest"}`
                      : status === "installed"
                        ? "Reinstall Latest"
                        : "Install"}
                </button>
              )}

              {installed?.install_path && (
                <button
                  onClick={() => api.openApp(installed.install_path!)}
                  className="px-3 py-2 rounded-lg text-xs font-medium bg-zinc-800 hover:bg-zinc-700 text-zinc-200 flex items-center gap-1.5 cursor-pointer"
                >
                  <FolderOpen className="w-3.5 h-3.5" /> Open
                </button>
              )}
            </div>

            {installed && (
              <button
                disabled={isBusy}
                onClick={() => uninstallApp(app.id)}
                className="px-3 py-2 rounded-lg text-xs font-medium bg-rose-500/10 hover:bg-rose-500/20 text-rose-300 border border-rose-500/30 flex items-center gap-1.5 cursor-pointer disabled:opacity-50"
              >
                <Trash2 className="w-3.5 h-3.5" /> Uninstall
              </button>
            )}
          </div>
        )}

        {/* Tabs */}
        <div className="px-6 pt-3 border-b border-zinc-800/80 flex items-center gap-4">
          <button
            onClick={() => setTab("installers")}
            className={clsx(
              "pb-2.5 text-xs font-semibold flex items-center gap-1.5 border-b-2 transition cursor-pointer",
              tab === "installers"
                ? "border-indigo-500 text-zinc-100"
                : "border-transparent text-zinc-400 hover:text-zinc-200"
            )}
          >
            {isAndroidQr ? (
              <>
                <QrCode className="w-3.5 h-3.5" /> Scan QR for Android
              </>
            ) : (
              <>
                <Package className="w-3.5 h-3.5" /> Installers & Assets
              </>
            )}
          </button>
          <button
            onClick={() => setTab("changelog")}
            className={clsx(
              "pb-2.5 text-xs font-semibold flex items-center gap-1.5 border-b-2 transition cursor-pointer",
              tab === "changelog"
                ? "border-indigo-500 text-zinc-100"
                : "border-transparent text-zinc-400 hover:text-zinc-200"
            )}
          >
            <FileText className="w-3.5 h-3.5" /> Changelog
            {releases.length > 0 && (
              <span className="text-[11px] text-zinc-500">
                ({releases.length})
              </span>
            )}
          </button>
        </div>

        {/* Body */}
        <div className="flex-1 overflow-y-auto p-6 space-y-5">
          {tab === "installers" && isAndroidQr && (
            <div className="flex flex-col items-center text-center py-4 space-y-4">
              <div className="p-5 bg-white rounded-2xl shadow-lg">
                <QRCodeSVG value={qrTargetUrl} size={210} level="M" />
              </div>

              <div className="space-y-1">
                <div className="text-sm font-semibold text-zinc-100">
                  Scan with your Android phone
                </div>
                <p className="text-xs text-zinc-400 max-w-md">
                  Opens{" "}
                  <span className="text-zinc-200 font-medium">
                    {qrMode === "apk" && apkAsset
                      ? apkAsset.name
                      : `${app.name} GitHub Releases`}
                  </span>{" "}
                  directly on your phone so you can download and install the
                  latest APK.
                </p>
              </div>

              {apkAsset && (
                <div className="flex items-center gap-2 bg-zinc-900 p-1 rounded-lg border border-zinc-800">
                  <button
                    onClick={() => setQrMode("releases")}
                    className={clsx(
                      "px-3 py-1.5 rounded-md text-xs font-medium transition cursor-pointer",
                      qrMode === "releases"
                        ? "bg-indigo-600 text-white"
                        : "text-zinc-400 hover:text-zinc-200"
                    )}
                  >
                    Releases Page
                  </button>
                  <button
                    onClick={() => setQrMode("apk")}
                    className={clsx(
                      "px-3 py-1.5 rounded-md text-xs font-medium transition cursor-pointer",
                      qrMode === "apk"
                        ? "bg-indigo-600 text-white"
                        : "text-zinc-400 hover:text-zinc-200"
                    )}
                  >
                    Direct APK ({latest_release?.tag_name})
                  </button>
                </div>
              )}

              <div className="flex items-center gap-2 pt-2">
                <button
                  onClick={handleCopyUrl}
                  className="px-3.5 py-2 rounded-lg text-xs font-medium bg-zinc-800 hover:bg-zinc-700 text-zinc-200 flex items-center gap-1.5 cursor-pointer"
                >
                  {copied ? (
                    <Check className="w-3.5 h-3.5 text-emerald-400" />
                  ) : (
                    <Copy className="w-3.5 h-3.5" />
                  )}
                  {copied ? "Copied" : "Copy Link"}
                </button>
                <button
                  onClick={() => api.openExternalUrl(qrTargetUrl)}
                  className="px-3.5 py-2 rounded-lg text-xs font-medium bg-indigo-600 hover:bg-indigo-500 text-white flex items-center gap-1.5 cursor-pointer"
                >
                  Open in Browser <ExternalLink className="w-3.5 h-3.5" />
                </button>
              </div>
            </div>
          )}

          {tab === "installers" && !isAndroidQr && (
            <>
              {installed?.install_path && (
                <div className="p-3.5 rounded-xl bg-zinc-900/70 border border-zinc-800 text-xs">
                  <div className="text-zinc-400 font-medium">
                    Installed Location
                  </div>
                  <div className="font-mono text-zinc-200 mt-1 break-all">
                    {installed.install_path}
                  </div>
                </div>
              )}

              {recommended_asset && (
                <div className="p-4 rounded-xl bg-indigo-500/10 border border-indigo-500/30 flex items-center justify-between gap-3">
                  <div className="min-w-0">
                    <div className="text-[11px] uppercase tracking-wider font-semibold text-indigo-300">
                      Recommended for this OS
                    </div>
                    <div className="text-sm font-mono text-zinc-100 truncate mt-0.5">
                      {recommended_asset.name}
                    </div>
                    <div className="text-xs text-zinc-400 mt-0.5">
                      {(recommended_asset.size / (1024 * 1024)).toFixed(1)} MB
                    </div>
                  </div>
                  <button
                    disabled={isBusy}
                    onClick={() => installApp(app.id)}
                    className="px-3.5 py-2 rounded-lg bg-indigo-600 hover:bg-indigo-500 text-white text-xs font-semibold shrink-0 cursor-pointer disabled:opacity-50"
                  >
                    Install Now
                  </button>
                </div>
              )}

              <div>
                <h3 className="text-xs font-semibold uppercase tracking-wider text-zinc-400 mb-3">
                  All Release Installers (Windows & macOS)
                </h3>
                {latest_release && latest_release.assets.length > 0 ? (
                  <div className="space-y-2">
                    {latest_release.assets.map((asset) => (
                      <div
                        key={asset.name}
                        className="flex items-center justify-between gap-3 px-3.5 py-2.5 rounded-lg bg-zinc-900/70 border border-zinc-800/80 hover:border-zinc-700 transition"
                      >
                        <div className="min-w-0">
                          <div className="text-xs font-mono text-zinc-200 truncate">
                            {asset.name}
                          </div>
                          <div className="text-[11px] text-zinc-500 flex items-center gap-2 mt-0.5">
                            <span>
                              {(asset.size / (1024 * 1024)).toFixed(1)} MB
                            </span>
                            {asset.platform_hint && (
                              <span className="px-1.5 py-0.2 rounded bg-zinc-800 text-zinc-300">
                                {asset.platform_hint}
                              </span>
                            )}
                          </div>
                        </div>
                        <button
                          disabled={isBusy}
                          onClick={() => downloadAsset(app.id, asset)}
                          className="px-2.5 py-1.5 rounded-md bg-zinc-800 hover:bg-zinc-700 text-zinc-200 text-xs flex items-center gap-1 shrink-0 cursor-pointer disabled:opacity-50"
                        >
                          <Download className="w-3.5 h-3.5" /> Save
                        </button>
                      </div>
                    ))}
                  </div>
                ) : (
                  <div className="p-4 rounded-xl bg-zinc-900/60 border border-zinc-800 text-xs text-zinc-400">
                    This tool is installed via its package manager or script
                    rather than GitHub binary assets. Click{" "}
                    <span className="text-zinc-200 font-medium">Install</span>{" "}
                    above to run the configured installer.
                  </div>
                )}
              </div>
            </>
          )}

          {tab === "changelog" && (
            <div className="space-y-5">
              {loadingReleases ? (
                <div className="flex items-center gap-2 text-xs text-zinc-400 py-8 justify-center">
                  <Loader2 className="w-4 h-4 animate-spin" /> Loading release
                  history...
                </div>
              ) : releases.length === 0 ? (
                <div className="text-xs text-zinc-400 text-center py-8">
                  No GitHub releases published yet for this repository.
                </div>
              ) : (
                releases.map((rel) => (
                  <div
                    key={rel.tag_name}
                    className="p-4 rounded-xl bg-zinc-900/60 border border-zinc-800/80"
                  >
                    <div className="flex items-center justify-between gap-2 pb-2.5 mb-3 border-b border-zinc-800">
                      <div className="flex items-center gap-2">
                        <span className="text-sm font-bold text-indigo-300 font-mono">
                          {rel.tag_name}
                        </span>
                        {rel.name && rel.name !== rel.tag_name && (
                          <span className="text-xs text-zinc-300">
                            {rel.name}
                          </span>
                        )}
                      </div>
                      {rel.published_at && (
                        <span className="text-[11px] text-zinc-500">
                          {rel.published_at.split("T")[0]}
                        </span>
                      )}
                    </div>
                    {rel.body.trim() ? (
                      <div className="markdown-body text-xs">
                        <ReactMarkdown remarkPlugins={[remarkGfm]}>
                          {rel.body}
                        </ReactMarkdown>
                      </div>
                    ) : (
                      <p className="text-xs text-zinc-500 italic">
                        No release notes provided for this version.
                      </p>
                    )}
                  </div>
                ))
              )}
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
