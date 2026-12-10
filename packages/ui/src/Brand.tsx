import { cx } from "./classes.ts";

export const TIDELOG_WAVE =
  "M40,150 C64,150 70,96 98,96 C126,96 132,168 160,168 C186,168 192,118 216,118";

export interface BrandProps {
  readonly product: string;
  readonly className?: string;
}

export function Brand({ product, className }: BrandProps) {
  return (
    <span className={cx("inline-flex items-center gap-2 whitespace-nowrap", className)}>
      <svg
        aria-hidden="true"
        viewBox="32 88 192 88"
        width="32"
        height="15"
        className="shrink-0 text-accent"
      >
        <path
          d={TIDELOG_WAVE}
          fill="none"
          stroke="currentColor"
          strokeWidth="16"
          strokeLinecap="round"
        />
      </svg>
      <span className="font-display font-bold text-heading leading-tight tracking-display text-text">
        tidelog
      </span>
      <span className="rounded-base bg-accent px-2 py-0.5 font-mono font-medium text-label uppercase leading-body tracking-label text-on-accent">
        {product}
      </span>
    </span>
  );
}
