import { describe, expect, it } from "vitest";
import { MINIMUM_TEXT_CONTRAST, PRESETS, type Preset } from "./accent.ts";
import { contrast, fromHex } from "./color.ts";
import { accentColors, readable, SCHEMES, type Scheme, schemeColors } from "./theme.ts";

const TEXT_ROLES = ["text", "textSoft", "textMuted", "alert", "ok", "caution"] as const;
const BACKGROUNDS = ["bg", "surface", "surfaceMuted"] as const;
const presets = Object.keys(PRESETS) as Preset[];

describe("readable derivation", () => {
  it("keeps a color that already reads", () => {
    expect(readable("#F2F0EA", ["#0B0B0B"], 4.5, "dark")).toBe("#F2F0EA");
  });

  it("moves away from light backgrounds until it reads", () => {
    const result = readable("#C2410C", ["#E3DFD5", "#D8D4C9"], 4.5, "light");
    expect(result).not.toBe("#C2410C");
    expect(contrast(fromHex(result), fromHex("#D8D4C9"))).toBeGreaterThanOrEqual(4.5);
  });

  it("moves away from dark backgrounds until it reads", () => {
    const result = readable("#8F8C84", ["#2A2A28"], 4.5, "dark");
    expect(contrast(fromHex(result), fromHex("#2A2A28"))).toBeGreaterThanOrEqual(4.5);
  });
});

describe.each(SCHEMES)("%s scheme", (scheme: Scheme) => {
  const colors = schemeColors(scheme);

  it.each(TEXT_ROLES)("%s reads on every surface", (role) => {
    for (const background of BACKGROUNDS) {
      expect(
        contrast(fromHex(colors[role]), fromHex(colors[background])),
        `${role} on ${background}`,
      ).toBeGreaterThanOrEqual(MINIMUM_TEXT_CONTRAST);
    }
  });

  it.each(presets)("accent %s keeps small text readable", (preset) => {
    const accent = accentColors(PRESETS[preset], scheme);
    expect(contrast(fromHex(accent.onAccent), fromHex(accent.accent))).toBeGreaterThanOrEqual(
      MINIMUM_TEXT_CONTRAST,
    );
    expect(contrast(fromHex(accent.onAccentMuted), fromHex(accent.accent))).toBeGreaterThanOrEqual(
      MINIMUM_TEXT_CONTRAST,
    );
    for (const background of BACKGROUNDS) {
      expect(
        contrast(fromHex(accent.accentText), fromHex(colors[background])),
        `accent text on ${background}`,
      ).toBeGreaterThanOrEqual(MINIMUM_TEXT_CONTRAST);
    }
  });
});

describe("field borders", () => {
  it.each(SCHEMES)("reach 3:1 against the surfaces in %s", (scheme) => {
    const colors = schemeColors(scheme);
    for (const background of ["bg", "surface"] as const) {
      expect(contrast(fromHex(colors.field), fromHex(colors[background]))).toBeGreaterThanOrEqual(
        3,
      );
    }
  });
});

describe("accent colors", () => {
  it("uses the accent itself as text in dark", () => {
    expect(accentColors(PRESETS.water, "dark").accentText).toBe("#3FE0C5");
  });

  it("never uses the accent as text in light", () => {
    expect(accentColors(PRESETS.water, "light").accentText).toBe(schemeColors("light").text);
  });

  it("derives water, inks and the overrun mark", () => {
    const water = accentColors(PRESETS.water, "dark");
    expect(water.onAccent).toBe("#0B0B0B");
    expect(water.onAccentMuted).toBe("#1D564C");
    expect(water.overrunShowsIcon).toBe(true);
    expect(accentColors("#000AFF", "dark").overrunShowsIcon).toBe(false);
    expect(accentColors("#000AFF", "dark").overrun).toBe("#FF6B3D");
  });

  it("keeps the exact Tidelog values where they already read", () => {
    expect(schemeColors("dark").alert).toBe("#FF6B3D");
    expect(schemeColors("dark").text).toBe("#F2F0EA");
    expect(schemeColors("light").bg).toBe("#F2F0EA");
  });
});
