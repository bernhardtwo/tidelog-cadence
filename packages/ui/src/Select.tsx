import { type KeyboardEvent, useEffect, useId, useRef, useState } from "react";
import { cx, FOCUS_RING } from "./classes.ts";

export interface SelectOption {
  readonly value: string;
  readonly label: string;
}

export interface SelectProps {
  readonly value: string | null;
  readonly options: readonly SelectOption[];
  readonly onChange: (value: string) => void;
  readonly id?: string;
  readonly placeholder?: string;
  readonly disabled?: boolean;
  readonly className?: string;
  readonly "aria-label"?: string;
}

const clamp = (index: number, length: number) => Math.max(0, Math.min(length - 1, index));

function Chevron() {
  return (
    <svg
      aria-hidden="true"
      viewBox="0 0 12 12"
      className="size-3 shrink-0 text-text-muted"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.75"
      strokeLinecap="round"
      strokeLinejoin="round"
    >
      <path d="M2.5 4.5 6 8l3.5-3.5" />
    </svg>
  );
}

export function Select({
  value,
  options,
  onChange,
  id,
  placeholder = "",
  disabled = false,
  className,
  "aria-label": ariaLabel,
}: SelectProps) {
  const generated = useId();
  const buttonId = id ?? `${generated}-button`;
  const listId = `${generated}-list`;
  const optionId = (index: number) => `${generated}-option-${index}`;
  const [open, setOpen] = useState(false);
  const [active, setActive] = useState(0);
  const root = useRef<HTMLDivElement>(null);
  const button = useRef<HTMLButtonElement>(null);
  const selectedIndex = options.findIndex((option) => option.value === value);
  const selected = selectedIndex === -1 ? undefined : options[selectedIndex];

  useEffect(() => {
    if (!open) {
      return;
    }
    const close = (event: PointerEvent) => {
      if (!root.current?.contains(event.target as Node)) {
        setOpen(false);
      }
    };
    document.addEventListener("pointerdown", close);
    return () => document.removeEventListener("pointerdown", close);
  }, [open]);

  useEffect(() => {
    if (open) {
      document.getElementById(optionId(active))?.scrollIntoView?.({ block: "nearest" });
    }
  });

  const show = (index: number) => {
    if (disabled || options.length === 0) {
      return;
    }
    setActive(clamp(index, options.length));
    setOpen(true);
  };

  const choose = (index: number) => {
    const option = options[index];
    setOpen(false);
    button.current?.focus();
    if (option !== undefined && option.value !== value) {
      onChange(option.value);
    }
  };

  const typeahead = (key: string) => {
    const letter = key.toLowerCase();
    const order = options.map((_, offset) => (active + 1 + offset) % options.length);
    const match = order.find((index) => options[index]?.label.toLowerCase().startsWith(letter));
    if (match !== undefined) {
      setActive(match);
    }
  };

  const onKeyDown = (event: KeyboardEvent<HTMLButtonElement>) => {
    const start = selectedIndex === -1 ? 0 : selectedIndex;
    if (!open) {
      if (["ArrowDown", "ArrowUp", "Enter", " "].includes(event.key)) {
        event.preventDefault();
        show(start);
      } else if (event.key === "Home" || event.key === "End") {
        event.preventDefault();
        show(event.key === "Home" ? 0 : options.length - 1);
      }
      return;
    }
    const moves: Record<string, number> = {
      ArrowDown: active + 1,
      ArrowUp: active - 1,
      Home: 0,
      End: options.length - 1,
      PageDown: active + 10,
      PageUp: active - 10,
    };
    const target = moves[event.key];
    if (target !== undefined) {
      event.preventDefault();
      setActive(clamp(target, options.length));
    } else if (event.key === "Enter" || event.key === " ") {
      event.preventDefault();
      choose(active);
    } else if (event.key === "Escape") {
      event.preventDefault();
      setOpen(false);
    } else if (event.key === "Tab") {
      setOpen(false);
    } else if (event.key.length === 1 && /\S/.test(event.key)) {
      typeahead(event.key);
    }
  };

  return (
    <div ref={root} className={cx("relative", className)}>
      <button
        ref={button}
        id={buttonId}
        type="button"
        role="combobox"
        aria-haspopup="listbox"
        aria-expanded={open}
        aria-controls={listId}
        {...(ariaLabel === undefined ? {} : { "aria-label": ariaLabel })}
        {...(open ? { "aria-activedescendant": optionId(active) } : {})}
        disabled={disabled}
        onClick={() => (open ? setOpen(false) : show(selectedIndex === -1 ? 0 : selectedIndex))}
        onKeyDown={onKeyDown}
        className={cx(
          "flex h-11 w-full min-w-0 cursor-pointer items-center justify-between gap-3 rounded-base border-2 border-field bg-bg px-3",
          "text-left font-body text-body text-text transition-colors hover:border-text-muted",
          "disabled:cursor-default disabled:opacity-40",
          FOCUS_RING,
        )}
      >
        <span className={cx("truncate", selected === undefined && "text-text-muted")}>
          {selected?.label ?? placeholder}
        </span>
        <Chevron />
      </button>
      {open && (
        <div
          id={listId}
          role="listbox"
          tabIndex={-1}
          {...(ariaLabel === undefined
            ? { "aria-labelledby": buttonId }
            : { "aria-label": ariaLabel })}
          className="absolute top-full right-0 left-0 z-20 mt-1 max-h-72 min-w-full overflow-y-auto rounded-base border border-line bg-surface py-1"
        >
          {options.map((option, index) => (
            <div
              key={option.value}
              id={optionId(index)}
              role="option"
              tabIndex={-1}
              aria-selected={index === selectedIndex}
              onPointerMove={() => setActive(index)}
              onPointerDown={(event) => event.preventDefault()}
              onClick={() => choose(index)}
              onKeyDown={(event) => {
                if (event.key === "Enter" || event.key === " ") {
                  event.preventDefault();
                  choose(index);
                }
              }}
              className={cx(
                "flex cursor-pointer items-center justify-between gap-3 px-3 py-2 font-body text-body",
                index === active ? "bg-surface-muted text-text" : "text-text",
                index === selectedIndex && "font-semibold text-accent-text",
              )}
            >
              <span className="truncate">{option.label}</span>
              {index === selectedIndex && (
                <svg
                  aria-hidden="true"
                  viewBox="0 0 12 12"
                  className="size-3 shrink-0"
                  fill="none"
                  stroke="currentColor"
                  strokeWidth="1.75"
                  strokeLinecap="round"
                  strokeLinejoin="round"
                >
                  <path d="M2 6.5 5 9l5-6" />
                </svg>
              )}
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
