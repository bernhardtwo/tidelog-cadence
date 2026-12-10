import { type ReactNode, useId } from "react";
import { cx } from "./classes.ts";
import { Label } from "./Label.tsx";

export interface CardProps {
  readonly title?: string;
  readonly className?: string;
  readonly children: ReactNode;
}

export function Card({ title, className, children }: CardProps) {
  const titleId = useId();
  return (
    <section
      aria-labelledby={title === undefined ? undefined : titleId}
      className={cx(
        "flex flex-col gap-3 rounded-base border-2 border-line p-5 text-text",
        className,
      )}
    >
      {title === undefined ? null : <Label id={titleId}>{title}</Label>}
      {children}
    </section>
  );
}
