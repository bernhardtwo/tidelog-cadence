import type { ReactNode } from "react";
import { cx } from "./classes.ts";
import { formatClock, formatDuration } from "./format.ts";
import { Tag } from "./Tag.tsx";

export type BlockState = "upcoming" | "active" | "done" | "skipped" | "doesNotFit" | "unconfirmed";

export interface BlockProps {
  readonly name: string;
  readonly start: number;
  readonly end: number;
  readonly state: BlockState;
  readonly current?: boolean;
  readonly work?: boolean;
  readonly nowLabel?: string;
  readonly note?: string;
  readonly children?: ReactNode;
  readonly className?: string;
  readonly height?: number;
}

function surface(state: BlockState, current: boolean, work: boolean): string {
  if (current && state === "active") {
    return "border-accent bg-accent text-on-accent";
  }
  if (current) {
    return cx("border-text text-text", work ? "bg-surface" : "border-dotted bg-transparent");
  }
  if (state === "skipped") {
    return "border-alert bg-transparent text-text";
  }
  if (!work) {
    return "border-dotted border-field bg-transparent text-text";
  }
  if (state === "done") {
    return "border-transparent bg-surface-muted text-text-muted";
  }
  return "border-transparent bg-surface text-text";
}

export function Block({
  name,
  start,
  end,
  state,
  current = false,
  work = true,
  nowLabel,
  note,
  children,
  className,
  height,
}: BlockProps) {
  const big = current && (state === "active" || state === "upcoming");
  const accented = big && state === "active";
  const grows = work && height !== undefined;
  const range = `${formatClock(start)} - ${formatClock(end)} · ${formatDuration(end - start)}`;
  return (
    <li
      data-state={state}
      data-current={current ? "true" : undefined}
      data-work={work ? "true" : "false"}
      style={grows ? { minHeight: height } : undefined}
      className={cx(
        "grid shrink-0 grid-cols-[80px_minmax(0,1fr)_auto] items-start gap-3 rounded-base border-2 transition-colors",
        big ? "px-5 py-5" : "px-4 py-3",
        surface(state, current, work),
        className,
      )}
    >
      <span
        className={cx(
          "pt-0.5 font-mono font-medium tabular-nums tracking-mono",
          accented ? "text-on-accent-muted" : "text-text-soft",
        )}
      >
        {formatClock(start)}
      </span>
      <span className="flex min-w-0 flex-col gap-1">
        <span className="flex min-w-0 items-center gap-2">
          <span
            className={cx(
              "min-w-0 truncate font-display font-bold uppercase tracking-display",
              big ? "text-display leading-display" : "text-heading leading-tight",
              state === "skipped" && "line-through text-text-muted",
            )}
          >
            {name}
          </span>
          {big && nowLabel !== undefined ? (
            <Tag tone={accented ? "onAccent" : "now"}>{nowLabel}</Tag>
          ) : null}
        </span>
        <span
          className={cx(
            "font-mono text-label tabular-nums tracking-mono",
            accented ? "text-on-accent-muted" : "text-text-soft",
          )}
        >
          {range}
        </span>
        {note === undefined ? null : (
          <span className="font-body font-semibold text-label uppercase tracking-label text-alert">
            {note}
          </span>
        )}
      </span>
      <span className="flex items-center gap-2">{children}</span>
    </li>
  );
}
