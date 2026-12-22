import type { ButtonHTMLAttributes, ReactNode } from "react";
import { cn } from "@/lib/cn";

type Variant = "primary" | "secondary" | "ghost" | "link";

interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: Variant;
  icon?: ReactNode;
  /** Trailing icon (e.g. arrows). Mirrored automatically in RTL when `mirrorTrailing`. */
  trailing?: ReactNode;
  mirrorTrailing?: boolean;
  /** Shown as tooltip when the button is disabled, so users know why. */
  disabledReason?: string;
}

const variants: Record<Variant, string> = {
  primary:
    "h-[38px] min-w-[132px] justify-center rounded-xl px-5 text-[13.5px] font-extrabold " +
    "bg-gradient-to-r from-[#ff5e7a] via-[#f4723c] to-[#f79642] text-accent-ink " +
    "shadow-[0_6px_20px_rgba(244,114,60,0.28)] hover:brightness-110 active:scale-[0.985] active:brightness-95 " +
    "disabled:bg-none disabled:bg-accent-dim disabled:text-accent-dim-ink disabled:shadow-none",
  secondary:
    "h-[38px] justify-center rounded-xl border border-white/10 bg-white/[0.06] px-4 text-[13px] font-bold text-fg " +
    "backdrop-blur-md hover:border-white/18 hover:bg-white/[0.11] active:scale-[0.985] " +
    "disabled:border-line/50 disabled:bg-well/40 disabled:text-fg-faint",
  ghost:
    "h-[38px] rounded-xl px-3.5 text-[13px] font-semibold text-fg-soft " +
    "hover:bg-white/[0.07] hover:text-fg active:bg-white/[0.1] " +
    "disabled:text-fg-faint disabled:hover:bg-transparent",
  link: "text-[13px] font-semibold text-fg-soft hover:text-fg disabled:text-fg-faint",
};

export function Button({
  variant = "ghost",
  icon,
  trailing,
  mirrorTrailing = true,
  disabledReason,
  className,
  children,
  disabled,
  title,
  ...rest
}: ButtonProps) {
  return (
    <button
      type="button"
      disabled={disabled}
      title={disabled && disabledReason ? disabledReason : title}
      className={cn(
        "inline-flex shrink-0 items-center gap-2 whitespace-nowrap transition-all duration-150",
        variants[variant],
        className,
      )}
      {...rest}
    >
      {icon}
      {children}
      {trailing && <span className={cn("inline-flex", mirrorTrailing && "rtl:-scale-x-100")}>{trailing}</span>}
    </button>
  );
}
