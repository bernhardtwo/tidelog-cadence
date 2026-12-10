export interface StyleSource {
  getPropertyValue(name: string): string;
}

const COLORS: readonly (readonly [string, string])[] = [
  ["background", "--tc-bg"],
  ["foreground", "--tc-text"],
  ["cursor", "--tc-accent"],
  ["cursorAccent", "--tc-bg"],
  ["selectionBackground", "--tc-accent-water"],
  ["selectionForeground", "--tc-on-accent"],
  ["brightBlack", "--tc-text-muted"],
  ["red", "--tc-alert"],
  ["green", "--tc-ok"],
  ["yellow", "--tc-caution"],
  ["blue", "--tc-accent"],
  ["cyan", "--tc-accent-water"],
];

const DEFAULT_SIZE = 13;

export function terminalTheme(style: StyleSource): Record<string, string> {
  return Object.fromEntries(
    COLORS.map(([key, variable]) => [key, style.getPropertyValue(variable).trim()]).filter(
      ([, value]) => value !== "",
    ),
  );
}

export function terminalFont(style: StyleSource): { family: string | undefined; size: number } {
  const size = Number.parseFloat(style.getPropertyValue("--tc-type-label"));
  const family = style.getPropertyValue("--tc-font-code").trim();
  return {
    family: family === "" ? undefined : family,
    size: Number.isFinite(size) && size > 0 ? size : DEFAULT_SIZE,
  };
}
