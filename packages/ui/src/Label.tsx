import type { HTMLAttributes } from "react";
import { cx } from "./classes.ts";

export type LabelTone = "muted" | "soft" | "text" | "alert" | "accent" | "onAccent";

export interface LabelProps extends HTMLAttributes<HTMLSpanElement> {
  readonly tone?: LabelTone;
}

const TONE: Record<LabelTone, string> = {
  muted: "text-text-muted",
  soft: "text-text-soft",
  text: "text-text",
  alert: "text-alert",
  accent: "text-accent-text",
  onAccent: "text-on-accent-muted",
};

export function Label({ tone = "muted", className, ...rest }: LabelProps) {
  return (
    <span
      className={cx(
        "font-body font-semibold text-label uppercase tracking-label",
        TONE[tone],
        className,
      )}
      {...rest}
    />
  );
}
