import { useState, useEffect } from "react";
import {
  KeyRound,
  Lock,
  FolderOpen,
  Plus,
  Trash2,
  RefreshCw,
  CheckCircle2,
  ShieldAlert,
} from "lucide-react";
import { useHubStore } from "../store/useHubStore";
import { api } from "../lib/tauri";
import type { AuthMode, HubSettings } from "../types";

export function SettingsView() {
  const { settings, authStatus, saveSettings, refreshAuth, addToast } =
    useHubStore();
  const [draft, setDraft] = useState<HubSettings | null>(settings);
  const [customRepoInput, setCustomRepoInput] = useState("");

  useEffect(() => {
    setDraft(settings);
  }, [settings]);

  if (!draft) return null;

  const handlePickVault = async () => {
    const dir = await api.pickDirectory();
    if (dir) {
      setDraft({ ...draft, obsidian_vault_path: dir });
    }
  };

  const handleAddCustomRepo = async () => {
    const trimmed = customRepoInput.trim();
    if (!trimmed.includes("/")) {
      addToast("error", "Enter a valid GitHub repo as owner/name");
      return;
    }
    const updated = await api.addCustomRepo({ repo: trimmed });
    setDraft(updated);
    setCustomRepoInput("");
    await saveSettings(updated);
  };

  const handleRemoveCustomRepo = async (repo: string) => {
    const updated = await api.removeCustomRepo(repo);
    setDraft(updated);
    await saveSettings(updated);
  };

  const handleClearCache = async () => {
    await api.clearCache();
    addToast("info", "GitHub release cache cleared");
  };

  return (
    <div className="max-w-3xl mx-auto space-y-6 pb-10">
      <div>
        <h1 className="text-xl font-bold text-zinc-100">Settings & Auth</h1>
        <p className="text-xs text-zinc-400 mt-1">
          Configure GitHub authentication, private release discovery, custom
          repositories, and Obsidian vault paths.
        </p>
      </div>

      {/* GitHub Auth */}
      <section className="p-5 rounded-xl bg-zinc-900/70 border border-zinc-800 space-y-4">
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-2 text-sm font-semibold text-zinc-100">
            <KeyRound className="w-4 h-4 text-indigo-400" />
            GitHub Authentication
          </div>
          <button
            onClick={refreshAuth}
            className="text-xs text-zinc-400 hover:text-zinc-200 flex items-center gap-1 cursor-pointer"
          >
            <RefreshCw className="w-3.5 h-3.5" /> Test Connection
          </button>
        </div>

        <div className="p-3 rounded-lg bg-zinc-950/70 border border-zinc-800 flex items-center justify-between text-xs">
          <div className="flex items-center gap-2">
            {authStatus?.authenticated ? (
              <CheckCircle2 className="w-4 h-4 text-emerald-400" />
            ) : (
              <ShieldAlert className="w-4 h-4 text-amber-400" />
            )}
            <span>
              {authStatus?.authenticated
                ? `Signed in as @${authStatus.username} via ${authStatus.source}`
                : "Not authenticated (60 req/hr public rate limit)"}
            </span>
          </div>
          {authStatus?.rate_limit_remaining != null && (
            <span className="text-zinc-400 font-mono">
              {authStatus.rate_limit_remaining}/{authStatus.rate_limit_total}
            </span>
          )}
        </div>

        <div className="grid grid-cols-3 gap-2">
          {(
            [
              { id: "gh_cli", label: "GitHub CLI (gh)" },
              { id: "token", label: "Personal Token" },
              { id: "none", label: "Public Only" },
            ] as { id: AuthMode; label: string }[]
          ).map((opt) => (
            <button
              key={opt.id}
              onClick={() => setDraft({ ...draft, auth_mode: opt.id })}
              className={`px-3 py-2 rounded-lg text-xs font-medium border transition cursor-pointer ${
                draft.auth_mode === opt.id
                  ? "bg-indigo-600/20 border-indigo-500 text-indigo-200"
                  : "bg-zinc-950/60 border-zinc-800 text-zinc-400 hover:text-zinc-200"
              }`}
            >
              {opt.label}
            </button>
          ))}
        </div>

        {draft.auth_mode === "token" && (
          <div>
            <label className="block text-xs text-zinc-400 mb-1.5">
              GitHub Personal Access Token (stored locally in ~/.ashkan-hub)
            </label>
            <input
              type="password"
              value={draft.github_token ?? ""}
              onChange={(e) =>
                setDraft({ ...draft, github_token: e.target.value })
              }
              placeholder="ghp_xxxxxxxxxxxxxxxxxxxx"
              className="w-full px-3 py-2 rounded-lg bg-zinc-950 border border-zinc-800 text-xs text-zinc-100 focus:outline-none focus:border-indigo-500"
            />
          </div>
        )}

        <label className="flex items-start gap-3 pt-2 cursor-pointer">
          <input
            type="checkbox"
            checked={draft.include_private_repos}
            onChange={(e) =>
              setDraft({ ...draft, include_private_repos: e.target.checked })
            }
            className="mt-0.5 accent-indigo-500"
          />
          <div>
            <div className="text-xs font-medium text-zinc-200 flex items-center gap-1.5">
              <Lock className="w-3.5 h-3.5 text-amber-400" />
              Auto-discover my private GitHub releases
            </div>
            <p className="text-[11px] text-zinc-400 mt-0.5">
              When authenticated, dynamically queries your private repositories
              that have GitHub Releases and surfaces them locally without
              storing them in the public catalog.
            </p>
          </div>
        </label>
      </section>

      {/* Obsidian Vault */}
      <section className="p-5 rounded-xl bg-zinc-900/70 border border-zinc-800 space-y-3">
        <div className="text-sm font-semibold text-zinc-100">
          Obsidian Vault Path
        </div>
        <p className="text-xs text-zinc-400">
          Required for 1-click installation and updates of Obsidian plugins into{" "}
          <code className="text-zinc-300">.obsidian/plugins/</code>.
        </p>
        <div className="flex items-center gap-2">
          <input
            type="text"
            value={draft.obsidian_vault_path ?? ""}
            onChange={(e) =>
              setDraft({ ...draft, obsidian_vault_path: e.target.value })
            }
            placeholder="/path/to/your/obsidian-vault"
            className="flex-1 px-3 py-2 rounded-lg bg-zinc-950 border border-zinc-800 text-xs text-zinc-100 focus:outline-none focus:border-indigo-500"
          />
          <button
            onClick={handlePickVault}
            className="px-3 py-2 rounded-lg bg-zinc-800 hover:bg-zinc-700 text-xs text-zinc-200 flex items-center gap-1.5 cursor-pointer"
          >
            <FolderOpen className="w-3.5 h-3.5" /> Browse
          </button>
        </div>
      </section>

      {/* Custom Repos */}
      <section className="p-5 rounded-xl bg-zinc-900/70 border border-zinc-800 space-y-3">
        <div className="text-sm font-semibold text-zinc-100">
          Custom GitHub Repositories
        </div>
        <p className="text-xs text-zinc-400">
          Track any extra GitHub repository (public or private) in Ashkan Hub.
        </p>
        <div className="flex items-center gap-2">
          <input
            type="text"
            value={customRepoInput}
            onChange={(e) => setCustomRepoInput(e.target.value)}
            placeholder="owner/repository"
            className="flex-1 px-3 py-2 rounded-lg bg-zinc-950 border border-zinc-800 text-xs text-zinc-100 focus:outline-none focus:border-indigo-500"
          />
          <button
            onClick={handleAddCustomRepo}
            className="px-3.5 py-2 rounded-lg bg-indigo-600 hover:bg-indigo-500 text-white text-xs font-medium flex items-center gap-1 cursor-pointer"
          >
            <Plus className="w-3.5 h-3.5" /> Add
          </button>
        </div>

        {draft.custom_repos.length > 0 && (
          <div className="space-y-1.5 pt-1">
            {draft.custom_repos.map((r) => (
              <div
                key={r.repo}
                className="flex items-center justify-between px-3 py-2 rounded-lg bg-zinc-950/70 border border-zinc-800 text-xs"
              >
                <span className="font-mono text-zinc-200">{r.repo}</span>
                <button
                  onClick={() => handleRemoveCustomRepo(r.repo)}
                  className="text-zinc-400 hover:text-rose-400 cursor-pointer"
                >
                  <Trash2 className="w-3.5 h-3.5" />
                </button>
              </div>
            ))}
          </div>
        )}
      </section>

      <div className="flex items-center justify-between">
        <button
          onClick={handleClearCache}
          className="px-3.5 py-2 rounded-lg bg-zinc-800 hover:bg-zinc-700 text-xs text-zinc-300 cursor-pointer"
        >
          Clear Release Cache
        </button>

        <button
          onClick={() => saveSettings(draft)}
          className="px-5 py-2 rounded-lg bg-indigo-600 hover:bg-indigo-500 text-white text-xs font-semibold cursor-pointer"
        >
          Save & Sync
        </button>
      </div>
    </div>
  );
}
