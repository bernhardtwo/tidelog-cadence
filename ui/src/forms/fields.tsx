import { Label } from "@tidelog-cadence/ui-kit";
import { useId } from "react";

export const FIELD_CLASS =
  "h-11 min-w-0 rounded-base border-2 border-field bg-bg px-3 font-body text-body text-text outline-none focus-visible:outline-3 focus-visible:outline-focus";

function Row({
  label,
  id,
  children,
}: {
  readonly label: string;
  readonly id: string;
  readonly children: React.ReactNode;
}) {
  return (
    <div className="grid grid-cols-[minmax(0,1fr)_auto] items-center gap-4">
      <label htmlFor={id}>
        <Label tone="soft">{label}</Label>
      </label>
      {children}
    </div>
  );
}

export function TextField({
  label,
  value,
  onCommit,
  placeholder,
}: {
  readonly label: string;
  readonly value: string;
  readonly onCommit: (value: string) => void;
  readonly placeholder?: string;
}) {
  const id = useId();
  return (
    <Row label={label} id={id}>
      <input
        id={id}
        key={value}
        defaultValue={value}
        {...(placeholder === undefined ? {} : { placeholder })}
        onBlur={(event) => {
          if (event.target.value !== value) {
            onCommit(event.target.value);
          }
        }}
        className={`${FIELD_CLASS} w-32 font-mono tabular-nums`}
      />
    </Row>
  );
}

export function NumberField({
  label,
  value,
  min,
  max,
  onCommit,
}: {
  readonly label: string;
  readonly value: number;
  readonly min: number;
  readonly max: number;
  readonly onCommit: (value: number) => void;
}) {
  const id = useId();
  return (
    <Row label={label} id={id}>
      <input
        id={id}
        key={value}
        type="number"
        min={min}
        max={max}
        defaultValue={value}
        onBlur={(event) => {
          const next = Number.parseInt(event.target.value, 10);
          if (Number.isInteger(next) && next >= min && next <= max && next !== value) {
            onCommit(next);
          }
        }}
        className={`${FIELD_CLASS} w-32 font-mono tabular-nums`}
      />
    </Row>
  );
}

export function ToggleField({
  label,
  checked,
  onChange,
}: {
  readonly label: string;
  readonly checked: boolean;
  readonly onChange: (checked: boolean) => void;
}) {
  const id = useId();
  return (
    <Row label={label} id={id}>
      <button
        id={id}
        type="button"
        role="switch"
        aria-checked={checked}
        onClick={() => onChange(!checked)}
        className={`flex h-7 w-12 cursor-pointer items-center rounded-pill p-1 transition-colors focus-visible:outline-3 focus-visible:outline-focus ${
          checked ? "justify-end bg-accent" : "justify-start bg-surface-muted"
        }`}
      >
        <span className={`size-5 rounded-pill ${checked ? "bg-on-accent" : "bg-text-muted"}`} />
      </button>
    </Row>
  );
}

export function ChoiceField<T extends string>({
  label,
  value,
  options,
  onChange,
}: {
  readonly label: string;
  readonly value: T;
  readonly options: readonly { readonly value: T; readonly label: string }[];
  readonly onChange: (value: T) => void;
}) {
  const id = useId();
  return (
    <Row label={label} id={id}>
      <select
        id={id}
        value={value}
        onChange={(event) => {
          const next = options.find((option) => option.value === event.target.value);
          if (next !== undefined) {
            onChange(next.value);
          }
        }}
        className={`${FIELD_CLASS} w-48`}
      >
        {options.map((option) => (
          <option key={option.value} value={option.value}>
            {option.label}
          </option>
        ))}
      </select>
    </Row>
  );
}
