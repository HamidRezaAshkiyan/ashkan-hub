import { CheckCircle2, AlertCircle, Info, X } from "lucide-react";
import clsx from "clsx";
import { useHubStore } from "../store/useHubStore";

export function ToastContainer() {
  const { toasts, dismissToast } = useHubStore();
  if (toasts.length === 0) return null;

  return (
    <div className="fixed bottom-4 right-4 z-50 flex flex-col gap-2 max-w-sm">
      {toasts.map((t) => (
        <div
          key={t.id}
          className={clsx(
            "flex items-center gap-2.5 px-3.5 py-2.5 rounded-xl border shadow-lg text-xs font-medium backdrop-blur-md",
            t.type === "success" &&
              "bg-emerald-950/90 border-emerald-700/60 text-emerald-200",
            t.type === "error" &&
              "bg-rose-950/90 border-rose-700/60 text-rose-200",
            t.type === "info" &&
              "bg-zinc-900/95 border-zinc-700 text-zinc-200"
          )}
        >
          {t.type === "success" && (
            <CheckCircle2 className="w-4 h-4 text-emerald-400 shrink-0" />
          )}
          {t.type === "error" && (
            <AlertCircle className="w-4 h-4 text-rose-400 shrink-0" />
          )}
          {t.type === "info" && (
            <Info className="w-4 h-4 text-indigo-400 shrink-0" />
          )}
          <span className="flex-1 break-words">{t.message}</span>
          <button
            onClick={() => dismissToast(t.id)}
            className="text-zinc-400 hover:text-zinc-100 cursor-pointer"
          >
            <X className="w-3.5 h-3.5" />
          </button>
        </div>
      ))}
    </div>
  );
}
