import { Well, WellButton } from "./Well";

export interface SegmentedOption<T extends string> {
  value: T;
  label: string;
}

interface SegmentedProps<T extends string> {
  options: SegmentedOption<T>[];
  value: T;
  onChange: (value: T) => void;
  disabled?: boolean;
  disabledReason?: string;
  ariaLabel?: string;
}

export function Segmented<T extends string>({
  options,
  value,
  onChange,
  disabled,
  disabledReason,
  ariaLabel,
}: SegmentedProps<T>) {
  return (
    <div role="radiogroup" aria-label={ariaLabel}>
      <Well>
        {options.map((o) => (
          <WellButton
            key={o.value}
            role="radio"
            aria-checked={o.value === value}
            active={o.value === value}
            disabled={disabled}
            disabledReason={disabledReason}
            onClick={() => onChange(o.value)}
          >
            {o.label}
          </WellButton>
        ))}
      </Well>
    </div>
  );
}

