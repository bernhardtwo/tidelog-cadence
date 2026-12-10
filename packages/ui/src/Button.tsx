import type { ButtonHTMLAttributes } from "react";
import { cx, FOCUS_RING } from "./classes.ts";

export type ButtonKind = "surface" | "primary" | "light" | "outline";
export type ButtonSize = "touch" | "medium" | "large";

export interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  readonly kind?: ButtonKind;
  readonly size?: ButtonSize;
}

const KIND: Record<ButtonKind, string> = {
  surface: "border-line bg-transparent text-text enabled:hover:border-text",
  primary:
    "border-text bg-text text-bg enabled:hover:border-accent enabled:hover:bg-accent enabled:hover:text-on-accent",
  light:
    "border-text bg-text text-bg enabled:hover:border-accent enabled:hover:bg-accent enabled:hover:text-on-accent",
  outline: "border-text bg-transparent text-text enabled:hover:border-accent",
};

const SIZE: Record<ButtonSize, string> = {
  touch: "h-11 px-3 text-body",
  medium: "h-13 px-5 text-heading",
  large: "h-16 w-full px-6 text-title",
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
        "inline-flex items-center justify-center gap-2 whitespace-nowrap rounded-base border-2 font-display font-bold uppercase",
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
