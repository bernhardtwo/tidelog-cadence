import tokens from "../tokens.json" with { type: "json" };
import { contrast, darkened, fromHex, mixed, oklch, type Srgb } from "./color.ts";

export type Preset = keyof typeof tokens.accent.presets;

export const PRESETS: Readonly<Record<Preset, string>> = tokens.accent.presets;
export const DEFAULT_PRESET = tokens.accent.default as Preset;
export const DARK_INK = fromHex(tokens.accent.darkInk);
export const LIGHT_INK = fromHex(tokens.accent.lightInk);
export const ALERT_LIGHT = fromHex(tokens.color.light.alert);
export const ALERT_DARK = fromHex(tokens.color.dark.alert);
export const MINIMUM_TEXT_CONTRAST = tokens.accent.minimumTextContrast;
export const MINIMUM_GRAPHIC_CONTRAST = tokens.accent.minimumGraphicContrast;

export interface AccentPalette {
  readonly accent: Srgb;
  readonly water: Srgb;
  readonly textOnAccent: Srgb;
  readonly textOnAccentMuted: Srgb;
  readonly clashesWithAlert: boolean;
}

export interface OverrunMark {
  readonly color: Srgb;
  readonly showsAlertIcon: boolean;
}

export function isPreset(value: string): value is Preset {
  return Object.hasOwn(PRESETS, value);
}

export function clashes(accent: Srgb, alert: Srgb): boolean {
  const lhs = oklch(accent);
  const rhs = oklch(alert);
  if (lhs.chroma < tokens.accent.achromaticChroma) {
    return false;
  }
  const hueDistance = Math.abs(lhs.hue - rhs.hue);
  return (
    Math.min(hueDistance, 360 - hueDistance) < tokens.accent.alertHueTolerance &&
    Math.abs(lhs.lightness - rhs.lightness) < tokens.accent.alertLightnessTolerance
  );
}

export function accentPalette(hex: string): AccentPalette {
  const accent = fromHex(hex);
  const water = darkened(accent, tokens.accent.waterDarkening);
  const textOnAccent =
    contrast(accent, DARK_INK) >= contrast(accent, LIGHT_INK) ? DARK_INK : LIGHT_INK;
  const muted = mixed(textOnAccent, accent, tokens.accent.mutedAccentShare);
  const textOnAccentMuted = contrast(muted, accent) >= MINIMUM_TEXT_CONTRAST ? muted : textOnAccent;
  return {
    accent,
    water,
    textOnAccent,
    textOnAccentMuted,
    clashesWithAlert: clashes(accent, ALERT_LIGHT) || clashes(accent, ALERT_DARK),
  };
}

export function overrunMark(palette: AccentPalette, dark: boolean): OverrunMark {
  const alert = dark ? ALERT_DARK : ALERT_LIGHT;
  if (!palette.clashesWithAlert && contrast(alert, palette.water) >= MINIMUM_GRAPHIC_CONTRAST) {
    return { color: alert, showsAlertIcon: false };
  }
  if (contrast(palette.textOnAccent, palette.water) >= MINIMUM_GRAPHIC_CONTRAST) {
    return { color: palette.textOnAccent, showsAlertIcon: true };
  }
  const ink =
    contrast(DARK_INK, palette.water) >= contrast(LIGHT_INK, palette.water) ? DARK_INK : LIGHT_INK;
  return { color: ink, showsAlertIcon: true };
}
