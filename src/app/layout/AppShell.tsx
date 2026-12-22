import { useEffect } from "react";
import { CheckCircle2, AlertCircle, Info, X } from "lucide-react";
import { NAV_ITEMS } from "@/app/navigation";
import { useNavigation } from "@/store/navigation";
import { useAppStore } from "@/store/app";
import { TitleBar } from "./TitleBar";
import { cn } from "@/lib/cn";

export function AppShell() {
  const page = useNavigation((s) => s.page);
  const init = useAppStore((s) => s.init);
  const toast = useAppStore((s) => s.toast);
  const clearToast = useAppStore((s) => s.clearToast);

  useEffect(() => {
    void init();
  }, [init]);

  const Page = NAV_ITEMS.find((n) => n.id === page)!.component;

  return (
    <div className="flex h-full flex-col overflow-hidden bg-shell">
      <TitleBar />
      <main className="relative flex min-h-0 flex-1 flex-col overflow-hidden border-t border-line/70 bg-panel">
        <div
          key={page}
          className={cn(
            "min-h-0 flex-1 animate-[page-in_160ms_ease-out]",
            page === "mods" ? "flex overflow-hidden" : "scroll-area",
          )}
        >
          <Page />
        </div>

        {/* Floating status toast */}
        {toast && (
          <div
            role="status"
            className={cn(
              "absolute bottom-5 left-1/2 z-40 flex -translate-x-1/2 items-center gap-2.5 rounded-full border px-4 py-2 text-[12.5px] font-bold shadow-[0_12px_32px_rgba(0,0,0,0.55)] backdrop-blur-xl",
              toast.tone === "ok" && "border-ok/35 bg-[#0f1d15]/95 text-ok",
              toast.tone === "danger" && "border-danger/35 bg-[#231214]/95 text-danger",
              toast.tone === "accent" && "border-accent/35 bg-[#211610]/95 text-accent",
            )}
          >
            {toast.tone === "ok" && <CheckCircle2 size={15} />}
            {toast.tone === "danger" && <AlertCircle size={15} />}
            {toast.tone === "accent" && <Info size={15} />}
            <span className="text-fg">{toast.text}</span>
            <button
              type="button"
              onClick={clearToast}
              className="ms-1 text-fg-muted transition-colors hover:text-fg"
            >
              <X size={13} />
            </button>
          </div>
        )}
      </main>
    </div>
  );
}
