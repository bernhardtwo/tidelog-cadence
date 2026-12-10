import tokens from "../tokens.json" with { type: "json" };
import {
  accentPalette,
  MINIMUM_GRAPHIC_CONTRAST,
  MINIMUM_TEXT_CONTRAST,
  overrunMark,
} from "./accent.ts";
import { contrast, darkened, fromHex, lightened, toHex } from "./color.ts";

export const SCHEMES = ["dark", "light"] as const;
export type Scheme = (typeof SCHEMES)[number];

export type SchemeColors = Readonly<Record<keyof typeof tokens.color.dark | "field", string>>;

export interface AccentColors {
  readonly accent: string;
  readonly accentWater: string;
  readonly onAccent: string;
  readonly onAccentMuted: string;
  readonly accentText: string;
  readonly overrun: string;
  readonly overrunShowsIcon: boolean;
}

const TEXT_ROLES = ["textMuted", "alert", "ok", "caution"] as const;
const STEP = 0.01;

export function readable(
  hex: string,
  backgrounds: readonly string[],
  minimum: number,
  scheme: Scheme,
): string {
  const surfaces = backgrounds.map(fromHex);
  const reads = (candidate: string) =>
    surfaces.every((surface) => contrast(fromHex(candidate), surface) >= minimum);
  let candidate = hex;
  for (let step = 0; step < 1 / STEP && !reads(candidate); step += 1) {
    const color = fromHex(candidate);
    candidate = toHex(scheme === "light" ? darkened(color, STEP) : lightened(color, STEP));
  }
  return candidate;
}

const surfacesOf = (colors: SchemeColors) => [colors.bg, colors.surface, colors.surfaceMuted];

export function schemeColors(scheme: Scheme): SchemeColors {
  const raw = tokens.color[scheme];
  const surfaces = [raw.bg, raw.surface, raw.surfaceMuted];
  const field = readable(raw.line, [raw.bg, raw.surface], MINIMUM_GRAPHIC_CONTRAST, scheme);
  const base: SchemeColors = { ...raw, field };
  const adjusted = Object.fromEntries(
    TEXT_ROLES.map((role) => [role, readable(base[role], surfaces, MINIMUM_TEXT_CONTRAST, scheme)]),
  );
  return { ...base, ...adjusted };
}

export function accentColors(hex: string, scheme: Scheme): AccentColors {
  const palette = accentPalette(hex);
  const colors = schemeColors(scheme);
  const mark = overrunMark(palette, scheme === "dark");
  return {
    accent: toHex(palette.accent),
    accentWater: toHex(palette.water),
    onAccent: toHex(palette.textOnAccent),
    onAccentMuted: toHex(palette.textOnAccentMuted),
    accentText:
      scheme === "light"
        ? colors.text
        : readable(toHex(palette.accent), surfacesOf(colors), MINIMUM_TEXT_CONTRAST, scheme),
    overrun: toHex(mark.color),
    overrunShowsIcon: mark.showsAlertIcon,
  };
}
