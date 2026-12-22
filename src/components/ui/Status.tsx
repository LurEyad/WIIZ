import type { ReactNode } from "react";
import { cn } from "@/lib/cn";

export type Tone = "ok" | "warn" | "danger" | "idle" | "accent";

const dotColors: Record<Tone, string> = {
  ok: "bg-ok",
  warn: "bg-warn",
  danger: "bg-danger",
  idle: "bg-idle",
  accent: "bg-accent",
};

export function StatusDot({ tone, className }: { tone: Tone; className?: string }) {
  return <span aria-hidden className={cn("inline-block size-[7px] shrink-0 rounded-full", dotColors[tone], className)} />;
}

/** Hollow ring used as the package status marker ("○ MFG-Unlocker"). */
export function StatusRing({ tone }: { tone: Tone }) {
  const ring: Record<Tone, string> = {
    ok: "border-ok bg-ok/20",
    warn: "border-warn",
    danger: "border-danger",
    idle: "border-idle",
    accent: "border-accent",
  };
  return <span aria-hidden className={cn("inline-block size-[9px] shrink-0 rounded-full border-[1.5px]", ring[tone])} />;
}

export interface StatusItem {
  key: string;
  label: string;
  tone?: Tone;
  icon?: ReactNode;
}

/** Bottom-of-page summary ("● RTX 3080 · 9.8 GiB   📁 GTA6...   ● 9/9 runtimes verified"). */
export function StatusLine({ items }: { items: StatusItem[] }) {
  return (
    <div className="mt-4 flex flex-wrap items-center gap-x-6 gap-y-2 text-[12px] font-semibold text-fg-soft">
      {items.map((item) => (
        <span key={item.key} className="inline-flex items-center gap-2">
          {item.icon ?? <StatusDot tone={item.tone ?? "idle"} />}
          {item.label}
        </span>
      ))}
    </div>
  );
}

