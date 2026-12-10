import { describe, expect, it } from "vitest";
import { contrast, darkened, fromHex, mixed, oklch, toHex } from "./color.ts";

describe("srgb color", () => {
  it("round trips hex", () => {
    expect(toHex(fromHex("#3FE0C5"))).toBe("#3FE0C5");
    expect(toHex(fromHex("#3fe0c5"))).toBe("#3FE0C5");
  });

  it("rejects malformed hex", () => {
    expect(() => fromHex("3FE0C5")).toThrow();
    expect(() => fromHex("#3FE0C")).toThrow();
    expect(() => fromHex("#GGGGGG")).toThrow();
  });

  it("matches known contrast values", () => {
    const black = fromHex("#000000");
    const white = fromHex("#FFFFFF");
    expect(contrast(black, white)).toBeCloseTo(21, 3);
    expect(contrast(white, white)).toBeCloseTo(1, 3);
  });

  it("darkens by HSL lightness points", () => {
    expect(toHex(darkened(fromHex("#FFFFFF"), 0.12))).toBe("#E0E0E0");
    expect(toHex(darkened(fromHex("#000000"), 0.12))).toBe("#000000");
  });

  it("mixes linearly in sRGB", () => {
    expect(toHex(mixed(fromHex("#000000"), fromHex("#FFFFFF"), 0.5))).toBe("#808080");
  });

  it("gives grey no chroma", () => {
    expect(oklch(fromHex("#9A9A9A")).chroma).toBeLessThan(0.001);
    expect(Number.isNaN(oklch(fromHex("#FF6B3D")).chroma)).toBe(false);
  });
});
