import { cx } from "@tidelog-cadence/ui-kit";
import { keyed, type SegmentKind, type WordView } from "./api.ts";
import type { Text } from "./text.ts";

const SEGMENT: Record<SegmentKind, string> = {
  text: "",
  silent: "text-text-muted",
  nasal: "underline decoration-accent-text decoration-2 underline-offset-4",
  link: "text-accent-text",
};

interface MarkupProps {
  readonly words: readonly WordView[];
  readonly marked: boolean;
  readonly text: Text;
  readonly className?: string;
}

export function Markup({ words, marked, text, className }: MarkupProps) {
  return (
    <span className={cx("inline-flex flex-wrap items-baseline gap-x-3 gap-y-1", className)}>
      {keyed(words, (word) => word.text).map(({ key, item: word }) => (
        <span key={key} className="inline-flex items-baseline">
          {marked
            ? keyed(word.spans, (span) => `${span.kind}-${span.text}`).map(
                ({ key, item: span }) => (
                  <span
                    key={key}
                    data-kind={span.kind}
                    title={
                      span.kind === "silent"
                        ? text.silent
                        : span.kind === "nasal"
                          ? text.nasal
                          : undefined
                    }
                    className={SEGMENT[span.kind]}
                  >
                    {span.text}
                  </span>
                ),
              )
            : word.text}
          {marked && word.liaison !== null ? (
            <span
              role="img"
              aria-label={text.liaison(word.liaison.sound, word.liaison.optional)}
              className={cx(
                "ml-1 font-mono text-caption",
                word.liaison.optional ? "text-text-muted" : "text-accent-text",
              )}
            >
              {`‿${word.liaison.sound}${word.liaison.optional ? "?" : ""}`}
            </span>
          ) : null}
        </span>
      ))}
    </span>
  );
}
