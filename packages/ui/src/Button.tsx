import type { ButtonHTMLAttributes } from "react";
import { cx, FOCUS_RING } from "./classes.ts";

export type ButtonKind = "surface" | "primary" | "light" | "outline";
export type ButtonSize = "touch" | "medium" | "large";

export interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  readonly kind?: ButtonKind;
  readonly size?: ButtonSize;
}

const KIND: Record<ButtonKind, string> = {
  surface: "bg-surface-muted text-text border border-line",
  primary: "bg-accent text-on-accent",
  light: "bg-text text-bg",
  outline: "bg-transparent text-text border-2 border-field",
};

const SIZE: Record<ButtonSize, string> = {
  touch: "h-11 px-5 text-body",
  medium: "h-13 px-6 text-heading",
  large: "h-16 px-8 text-title",
};

export function Button({
  kind = "surface",
  size = "touch",
  className,
  type = "button",
  ...rest
}: ButtonProps) {
  return (
    <button
      type={type}
      className={cx(
        "inline-flex items-center justify-center gap-2 rounded-base font-display font-bold uppercase tracking-display",
        "transition-colors active:opacity-70 disabled:opacity-40 disabled:cursor-default cursor-pointer",
        FOCUS_RING,
        KIND[kind],
        SIZE[size],
        className,
      )}
      {...rest}
    />
  );
}
