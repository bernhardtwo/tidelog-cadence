export const cx = (...parts: readonly (string | false | undefined)[]): string =>
  parts.filter(Boolean).join(" ");

export const FOCUS_RING =
  "outline-none focus-visible:outline-3 focus-visible:outline-offset-3 focus-visible:outline-focus";
