import tokens from "../tokens.json" with { type: "json" };
import { PRESETS } from "./accent.ts";
import { accentColors, type Scheme, schemeColors } from "./theme.ts";

const SYSTEM_FONTS = 'system-ui, -apple-system, "Segoe UI", sans-serif';

const FACES = {
  display: tokens.font.display,
  body: tokens.font.body,
  mono: tokens.font.mono,
} as const;

const FONT_FILES: Record<keyof typeof FACES, string> = {
  display: "funnel-display",
  body: "archivo",
  mono: "funnel-sans",
};

const GENERIC_FAMILIES = new Set([
  "monospace",
  "sans-serif",
  "serif",
  "system-ui",
  "ui-monospace",
  "ui-sans-serif",
  "ui-serif",
]);

const stack = (names: readonly string[]): string =>
  names
    .map((name) => (GENERIC_FAMILIES.has(name) || !name.includes(" ") ? name : `"${name}"`))
    .join(", ");

const kebab = (name: string): string => name.replace(/[A-Z]/g, (c) => `-${c.toLowerCase()}`);

const block = (selector: string, lines: readonly string[], indent = ""): string =>
  [`${indent}${selector} {`, ...lines.map((line) => `${indent}  ${line}`), `${indent}}`].join("\n");

const declarations = (entries: Record<string, string | number>): string[] =>
  Object.entries(entries).map(([name, value]) => `--tc-${name}: ${value};`);

export function accentVariables(hex: string, scheme: Scheme): Record<string, string> {
  const colors = accentColors(hex, scheme);
  return {
    "--tc-accent": colors.accent,
    "--tc-accent-water": colors.accentWater,
    "--tc-on-accent": colors.onAccent,
    "--tc-on-accent-muted": colors.onAccentMuted,
    "--tc-accent-text": colors.accentText,
    "--tc-focus": colors.accentText,
    "--tc-overrun": colors.overrun,
  };
}

function colorLines(scheme: Scheme): string[] {
  const colors = Object.entries(schemeColors(scheme)).map(
    ([name, value]) => `--tc-${kebab(name)}: ${value};`,
  );
  const accent = Object.entries(
    accentVariables(PRESETS[tokens.accent.default as "water"], scheme),
  ).map(([name, value]) => `${name}: ${value};`);
  return [...colors, ...accent];
}

function staticLines(): string[] {
  const fonts = {
    ...Object.fromEntries(
      Object.entries(FACES).map(([role, font]) => [
        `font-${role}`,
        `"${font.family}", ${SYSTEM_FONTS}`,
      ]),
    ),
    "font-code": stack(tokens.font.code.stack),
  };
  const px = (group: Record<string, number>, prefix: string) =>
    Object.fromEntries(
      Object.entries(group).map(([name, value]) => [`${prefix}-${kebab(name)}`, `${value}px`]),
    );
  const em = (group: Record<string, number>, prefix: string) =>
    Object.fromEntries(
      Object.entries(group).map(([name, value]) => [`${prefix}-${kebab(name)}`, `${value}em`]),
    );
  return declarations({
    ...fonts,
    ...px(tokens.type.size, "type"),
    ...em(tokens.type.tracking, "tracking"),
    ...Object.fromEntries(
      Object.entries(tokens.type.leading).map(([name, value]) => [`leading-${name}`, value]),
    ),
    ...px(tokens.space, "space"),
    ...px(tokens.radius, "radius"),
    ...px(tokens.stroke, "stroke"),
    ...px(tokens.size, "size"),
    "motion-duration": `${tokens.motion.duration}ms`,
    "motion-easing": tokens.motion.easing,
    "pressed-opacity": tokens.motion.pressedOpacity,
    "disabled-opacity": tokens.motion.disabledOpacity,
    "focus-width": `${tokens.focus.width}px`,
    "focus-offset": `${tokens.focus.offset}px`,
  });
}

function fontFaces(): string[] {
  return Object.entries(FACES).flatMap(([role, font]) =>
    font.weights.map((weight) =>
      block("@font-face", [
        `font-family: "${font.family}";`,
        "font-style: normal;",
        `font-weight: ${weight};`,
        "font-display: swap;",
        `src: url("../fonts/${FONT_FILES[role as keyof typeof FONT_FILES]}-latin-${weight}-normal.woff2") format("woff2");`,
      ]),
    ),
  );
}

export function renderTokensCss(): string {
  return `${[
    ...fontFaces(),
    block(":root", ["color-scheme: dark;", ...staticLines(), ...colorLines("dark")]),
    block(':root[data-scheme="light"]', ["color-scheme: light;", ...colorLines("light")]),
    `@media (prefers-reduced-motion: reduce) {\n${block(":root", ["--tc-motion-duration: 0ms;"], "  ")}\n}`,
  ].join("\n\n")}\n`;
}

function themeLines(): string[] {
  const colorNames = [
    ...Object.keys(schemeColors("dark")).map(kebab),
    "accent",
    "accent-water",
    "on-accent",
    "on-accent-muted",
    "accent-text",
    "focus",
    "overrun",
  ];
  const map = (namespace: string, names: readonly string[], source: string) =>
    names.map((name) => `--${namespace}-${name}: var(--tc-${source}-${name});`);
  return [
    "--color-*: initial;",
    ...colorNames.map((name) => `--color-${name}: var(--tc-${name});`),
    "--font-*: initial;",
    ...map("font", Object.keys(tokens.font), "font"),
    "--text-*: initial;",
    ...map("text", Object.keys(tokens.type.size).map(kebab), "type"),
    "--tracking-*: initial;",
    ...map("tracking", Object.keys(tokens.type.tracking).map(kebab), "tracking"),
    "--leading-*: initial;",
    ...map("leading", Object.keys(tokens.type.leading), "leading"),
    "--radius-*: initial;",
    ...map("radius", Object.keys(tokens.radius), "radius"),
    "--shadow-*: initial;",
    "--spacing: 4px;",
    "--default-transition-duration: var(--tc-motion-duration);",
    "--default-transition-timing-function: var(--tc-motion-easing);",
  ];
}

export function renderThemeCss(): string {
  return `${block("@theme inline", themeLines())}\n`;
}
