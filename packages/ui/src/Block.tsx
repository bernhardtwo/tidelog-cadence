import type { ReactNode } from "react";
import { cx } from "./classes.ts";
import { formatClock } from "./format.ts";

export type BlockState = "upcoming" | "active" | "done" | "skipped" | "doesNotFit" | "unconfirmed";

export interface BlockProps {
  readonly name: string;
  readonly start: number;
  readonly end: number;
  readonly state: BlockState;
  readonly current?: boolean;
  readonly note?: string;
  readonly children?: ReactNode;
  readonly className?: string;
  readonly height?: number;
}

export function Block({
  name,
  start,
  end,
  state,
  current = false,
  note,
  children,
  className,
  height,
}: BlockProps) {
  const big = current && (state === "active" || state === "upcoming");
  const accented = big && state === "active";
  return (
    <li
      data-state={state}
      data-current={current ? "true" : undefined}
      style={height === undefined ? undefined : { minHeight: height }}
      className={cx(
        "flex rounded-base transition-colors",
        big ? "min-h-60 flex-col justify-between gap-4 p-6" : "min-h-14 items-center gap-4 px-5",
        accented && "bg-accent text-on-accent",
        big && !accented && "border-2 border-accent bg-surface-muted text-text",
        !big && "bg-surface text-text",
        state === "skipped" && "border border-alert",
        state === "done" && "opacity-50",
        className,
      )}
    >
      <span
        className={cx(
          "min-w-0 truncate font-display font-bold uppercase tracking-display",
          big ? "text-display leading-display" : "text-heading",
          state === "skipped" && "line-through text-text-muted",
        )}
      >
        {name}
      </span>
      <span className={cx("flex items-center gap-4", big ? "justify-between" : "ml-auto")}>
        {note === undefined ? null : (
          <span className="font-body font-semibold text-label uppercase tracking-label text-alert">
            {note}
          </span>
        )}
        <span
          className={cx(
            "font-mono font-medium tabular-nums tracking-mono",
            accented ? "text-on-accent-muted" : "text-text-soft",
          )}
        >
          {`${formatClock(start)} - ${formatClock(end)}`}
        </span>
      </span>
      {children}
    </li>
  );
}
