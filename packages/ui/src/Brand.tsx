import { BRAND_WAVE } from "@tidelog-cadence/tokens";
import { cx } from "./classes.ts";

export interface BrandProps {
  readonly product: string;
  readonly className?: string;
}

export function Brand({ product, className }: BrandProps) {
  return (
    <span className={cx("inline-flex items-center gap-2 whitespace-nowrap", className)}>
      <svg
        aria-hidden="true"
        viewBox={BRAND_WAVE.viewBox}
        width="32"
        height="15"
        className="shrink-0 text-accent"
      >
        <path
          d={BRAND_WAVE.path}
          fill="none"
          stroke="currentColor"
          strokeWidth={BRAND_WAVE.strokeWidth}
          strokeLinecap={BRAND_WAVE.strokeLinecap}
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
