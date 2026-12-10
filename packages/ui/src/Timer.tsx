import { cx } from "./classes.ts";
import { formatCountdown } from "./format.ts";

export type TimerSize = "timer" | "display" | "title";

export interface TimerProps {
  readonly seconds: number;
  readonly label: string;
  readonly size?: TimerSize;
  readonly className?: string;
}

const SIZE: Record<TimerSize, string> = {
  timer: "text-timer tracking-display-large leading-display",
  display: "text-display tracking-display-large leading-display",
  title: "text-title tracking-display leading-tight",
};

export function Timer({ seconds, label, size = "timer", className }: TimerProps) {
  return (
    <span
      role="timer"
      aria-label={label}
      className={cx("font-display font-bold tabular-nums", SIZE[size], className)}
    >
      {formatCountdown(seconds)}
    </span>
  );
}
