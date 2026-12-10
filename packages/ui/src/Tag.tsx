import type { HTMLAttributes } from "react";
import { cx } from "./classes.ts";

export type TagTone = "plain" | "now" | "onAccent";

export interface TagProps extends HTMLAttributes<HTMLSpanElement> {
  readonly tone?: TagTone;
}

const TONE: Record<TagTone, string> = {
  plain: "border border-line text-text-soft",
  now: "bg-accent text-on-accent",
  onAccent: "bg-on-accent text-accent",
};

export function Tag({ tone = "plain", className, ...rest }: TagProps) {
  return (
    <span
      className={cx(
        "inline-flex items-center rounded-base px-2 py-0.5 font-body font-semibold text-caption uppercase leading-tight tracking-label",
        TONE[tone],
        className,
      )}
      {...rest}
    />
  );
}
