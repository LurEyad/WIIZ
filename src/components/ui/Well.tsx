import type { ButtonHTMLAttributes, ReactNode } from "react";
import { cn } from "@/lib/cn";

/**
 * The dark recessed track used by segmented controls and action groups
 * in the reference design (#0B0B0B, 3px inset, 8px radius).
 */
export function Well({ children, className }: { children: ReactNode; className?: string }) {
  return (
    <div className={cn("inline-flex items-center gap-0.5 rounded-lg bg-well p-[3px]", className)}>{children}</div>
  );
}

interface WellButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  active?: boolean;
  icon?: ReactNode;
  disabledReason?: string;
}

export function WellButton({
  active = false,
  icon,
  disabledReason,
  disabled,
  title,
  className,
  children,
  ...rest
}: WellButtonProps) {
  return (
    <button
      type="button"
      disabled={disabled}
      title={disabled && disabledReason ? disabledReason : title}
      className={cn(
        "inline-flex h-[30px] items-center justify-center gap-1.5 whitespace-nowrap rounded-md px-3.5",
        "text-[13px] font-semibold transition-colors duration-150",
        active && !disabled && "bg-accent text-accent-ink hover:bg-accent-hover",
        active && disabled && "bg-accent-dim text-accent-dim-ink",
        !active && !disabled && "text-fg-soft hover:bg-raised hover:text-fg",
        !active && disabled && "text-fg-faint",
        className,
      )}
      {...rest}
    >
      {icon}
      {children}
    </button>
  );
}

