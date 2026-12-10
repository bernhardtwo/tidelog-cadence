import { describe, expect, it } from "vitest";
import {
  ALERT_DARK,
  ALERT_LIGHT,
  accentPalette,
  clashes,
  DARK_INK,
  LIGHT_INK,
  MINIMUM_GRAPHIC_CONTRAST,
  MINIMUM_TEXT_CONTRAST,
  overrunMark,
  PRESETS,
  type Preset,
} from "./accent.ts";
import { contrast, fromHex, mixed, oklch, toHex } from "./color.ts";

const presetNames = Object.keys(PRESETS) as Preset[];

describe("accent palette", () => {
  it.each(presetNames)("preset %s uses dark ink with readable contrast", (preset) => {
    const palette = accentPalette(PRESETS[preset]);
    expect(palette.textOnAccent).toEqual(DARK_INK);
    expect(contrast(palette.accent, palette.textOnAccent)).toBeGreaterThanOrEqual(
      MINIMUM_TEXT_CONTRAST,
    );
    expect(contrast(palette.accent, palette.textOnAccentMuted)).toBeGreaterThanOrEqual(
      MINIMUM_TEXT_CONTRAST,
    );
  });

  it("a dark accent uses light ink", () => {
    const palette = accentPalette("#1B3A8A");
    expect(palette.textOnAccent).toEqual(LIGHT_INK);
    expect(contrast(palette.accent, palette.textOnAccent)).toBeGreaterThan(
      contrast(palette.accent, DARK_INK),
    );
    expect(contrast(palette.accent, palette.textOnAccent)).toBeGreaterThanOrEqual(
      MINIMUM_TEXT_CONTRAST,
    );
  });

  it("a light accent uses dark ink", () => {
    const palette = accentPalette("#FFF6A0");
    expect(palette.textOnAccent).toEqual(DARK_INK);
    expect(contrast(palette.accent, palette.textOnAccent)).toBeGreaterThanOrEqual(
      MINIMUM_TEXT_CONTRAST,
    );
  });

  it("water is the accent twelve points darker", () => {
    const water = accentPalette("#3FE0C5").water;
    const reference = fromHex("#2CC2A8");
    expect(Math.abs(water.red - reference.red) * 255).toBeLessThanOrEqual(14);
    expect(Math.abs(water.green - reference.green) * 255).toBeLessThanOrEqual(2);
    expect(Math.abs(water.blue - reference.blue) * 255).toBeLessThanOrEqual(2);
    expect(toHex(accentPalette("#FFFFFF").water)).toBe("#E0E0E0");
    expect(toHex(accentPalette("#000000").water)).toBe("#000000");
  });

  it("muted ink falls back when the tint is too weak", () => {
    const water = accentPalette("#3FE0C5");
    expect(water.textOnAccentMuted).not.toEqual(water.textOnAccent);
    expect(toHex(water.textOnAccentMuted)).toBe("#1D564C");

    const midGrey = accentPalette("#767676");
    expect(
      contrast(midGrey.accent, mixed(midGrey.textOnAccent, midGrey.accent, 0.35)),
    ).toBeLessThan(4.5);
    expect(midGrey.textOnAccentMuted).toEqual(midGrey.textOnAccent);
  });
});

describe("accent and alert clash", () => {
  it.each(["water", "lime", "amber", "indigo"] as const)("%s keeps the alert stripe", (preset) => {
    expect(accentPalette(PRESETS[preset]).clashesWithAlert).toBe(false);
  });

  it.each(["#FF7A59", "#FF5533"])("%s near alert uses stripes", (hex) => {
    expect(accentPalette(hex).clashesWithAlert).toBe(true);
  });

  it("presets drop coral for indigo", () => {
    expect(Object.values(PRESETS)).toEqual(["#3FE0C5", "#8EF0D2", "#D6FF3F", "#FFB23F", "#8C9EFF"]);
  });

  it("grey accents never clash on hue", () => {
    expect(accentPalette("#9A9A9A").clashesWithAlert).toBe(false);
    expect(Number.isNaN(oklch(fromHex("#FF6B3D")).chroma)).toBe(false);
    expect(accentPalette("#FF6B3D").clashesWithAlert).toBe(true);
    expect(clashes(fromHex("#FF6B3D"), ALERT_DARK)).toBe(true);
  });
});

describe("overrun mark", () => {
  const cases: [string, string, boolean, boolean][] = [
    ["water", PRESETS.water, false, false],
    ["water", PRESETS.water, true, false],
    ["foam", PRESETS.foam, false, true],
    ["foam", PRESETS.foam, true, false],
    ["lime", PRESETS.lime, false, true],
    ["lime", PRESETS.lime, true, false],
    ["amber", PRESETS.amber, false, false],
    ["amber", PRESETS.amber, true, false],
    ["indigo", PRESETS.indigo, false, false],
    ["indigo", PRESETS.indigo, true, false],
    ["blue 000AFF", "#000AFF", false, false],
    ["blue 000AFF", "#000AFF", true, true],
    ["coral FF7A59", "#FF7A59", false, false],
    ["coral FF7A59", "#FF7A59", true, false],
  ];

  it.each(cases)("%s (dark %s) reads against the water", (_name, hex, dark, usesAlert) => {
    const palette = accentPalette(hex);
    const mark = overrunMark(palette, dark);
    expect(contrast(mark.color, palette.water)).toBeGreaterThanOrEqual(MINIMUM_GRAPHIC_CONTRAST);
    expect(mark.showsAlertIcon).toBe(!usesAlert);
    if (usesAlert) {
      expect(mark.color).toEqual(dark ? ALERT_DARK : ALERT_LIGHT);
    } else {
      expect(mark.color).toEqual(palette.textOnAccent);
    }
  });

  it("a clashing accent never uses alert even when it would read", () => {
    const palette = accentPalette("#FF7A59");
    expect(palette.clashesWithAlert).toBe(true);
    for (const dark of [false, true]) {
      expect(overrunMark(palette, dark).showsAlertIcon).toBe(true);
    }
  });

  const greys = Array.from({ length: 15 }, (_, index) => {
    const channel = ((index + 1) * 0x10).toString(16).toUpperCase().padStart(2, "0");
    return `#${channel}${channel}${channel}`;
  });

  it.each(greys)("grey accent %s gets a readable mark", (hex) => {
    const palette = accentPalette(hex);
    for (const dark of [false, true]) {
      expect(contrast(overrunMark(palette, dark).color, palette.water)).toBeGreaterThanOrEqual(
        MINIMUM_GRAPHIC_CONTRAST,
      );
    }
  });
});
