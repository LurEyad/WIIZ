import { cn } from "@/lib/cn";

interface ToggleProps {
  checked: boolean;
  onChange: (checked: boolean) => void;
  disabled?: boolean;
  disabledReason?: string;
  label: string;
}

/** Pill switch from the reference ("Enable DLSS FG 2×"). */
export function Toggle({ checked, onChange, disabled, disabledReason, label }: ToggleProps) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      disabled={disabled}
      title={disabled ? disabledReason : undefined}
      onClick={() => onChange(!checked)}
      className={cn(
        "relative h-[22px] w-[42px] shrink-0 rounded-full transition-colors duration-200",
        checked ? "bg-accent" : "bg-well ring-1 ring-line",
        disabled && "opacity-40",
      )}
    >
      <span
        className={cn(
          "absolute top-[3px] size-4 rounded-full transition-all duration-200",
          checked ? "start-[23px] bg-accent-ink" : "start-[3px] bg-fg-soft",
        )}
      />
    </button>
  );
}

