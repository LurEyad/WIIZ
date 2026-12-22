import type { ReactNode } from "react";
import { cn } from "@/lib/cn";

/* ------------------------------------------------------------------ */
/* Page scaffolding: the typographic rhythm of the reference content.  */
/* ------------------------------------------------------------------ */

export function PageHeader({ title, subtitle }: { title: string; subtitle?: string }) {
  return (
    <header className="mb-5">
      <h1 className="text-[26px] font-bold leading-tight tracking-[-0.01em] text-fg rtl:tracking-normal">
        {title}
      </h1>
      {subtitle && <p className="mt-1 text-[13px] font-medium text-fg-soft">{subtitle}</p>}
    </header>
  );
}

/** "QUICK SETTINGS ............ All settings →" */
export function SectionHeader({ title, action }: { title: string; action?: ReactNode }) {
  return (
    <div className="flex h-8 items-center justify-between border-b border-line">
      <h2 className="text-[11px] font-bold uppercase tracking-[0.14em] text-[#76726f] rtl:text-[12px] rtl:tracking-normal">
        {title}
      </h2>
      {action}
    </div>
  );
}

export function Section({ children, className }: { children: ReactNode; className?: string }) {
  return <section className={cn("mb-4", className)}>{children}</section>;
}

interface SettingRowProps {
  label: string;
  description?: ReactNode;
  control?: ReactNode;
  /** Content rendered under the label, full width (like the reference "Upscaler" row). */
  below?: ReactNode;
}

/** Label/description on the start side, control on the end side, hairline divider. */
export function SettingRow({ label, description, control, below }: SettingRowProps) {
  return (
    <div className="border-b border-line py-[7px]">
      <div className="flex min-h-[30px] items-center justify-between gap-6">
        <div className="min-w-0">
          <div className="text-[13.5px] font-bold text-fg">{label}</div>
          {description && <div className="mt-0.5 truncate text-[12px] font-medium text-fg-muted">{description}</div>}
        </div>
        {control && <div className="flex shrink-0 items-center gap-2">{control}</div>}
      </div>
      {below && <div className="mt-2">{below}</div>}
    </div>
  );
}

/** Raised surface (#1A1917) used by package cards and info panels. */
export function Card({ children, className }: { children: ReactNode; className?: string }) {
  return <div className={cn("rounded-[10px] bg-raised", className)}>{children}</div>;
}

/** Read-only value shown in the control slot of a row. */
export function Value({ children, tone = "soft" }: { children: ReactNode; tone?: "strong" | "soft" | "muted" }) {
  return (
    <span
      className={cn(
        "text-[13px] font-semibold",
        tone === "strong" && "text-fg",
        tone === "soft" && "text-fg-soft",
        tone === "muted" && "text-fg-muted",
      )}
    >
      {children}
    </span>
  );
}

export function EmptyState({ icon, title, body }: { icon: ReactNode; title: string; body: string }) {
  return (
    <Card className="flex flex-col items-center px-8 py-10 text-center">
      <div className="mb-3 grid size-11 place-items-center rounded-full bg-well text-fg-muted">{icon}</div>
      <div className="text-[14px] font-bold text-fg">{title}</div>
      <p className="mt-1 max-w-sm text-[12px] font-medium leading-relaxed text-fg-muted">{body}</p>
    </Card>
  );
}

