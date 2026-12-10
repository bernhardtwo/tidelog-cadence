import type { ButtonHTMLAttributes } from "react";
import { cx, FOCUS_RING } from "./classes.ts";

export interface TabButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  readonly active?: boolean;
}

export function TabButton({ active = false, className, type = "button", ...rest }: TabButtonProps) {
  return (
    <button
      type={type}
      aria-current={active ? "page" : undefined}
      className={cx(
        "inline-flex h-9 shrink-0 cursor-pointer items-center rounded-pill border-2 px-4",
        "font-display font-semibold text-body uppercase transition-colors",
        active
          ? "border-accent bg-accent text-on-accent"
          : "border-line bg-transparent text-text hover:border-text",
        FOCUS_RING,
        className,
      )}
      {...rest}
    />
  );
}
