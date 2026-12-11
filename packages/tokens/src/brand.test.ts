import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import tokens from "../tokens.json" with { type: "json" };
import { renderBrandTs } from "./brand.ts";
import { renderThemeCss, renderTokensCss } from "./css.ts";
import { BRAND_WAVE } from "./index.ts";

const OFFICIAL_WAVE = {
  path: "M40,150 C64,150 70,96 98,96 C126,96 132,168 160,168 C186,168 192,118 216,118",
  viewBox: "32 88 192 88",
  strokeWidth: 16,
  strokeLinecap: "round",
};

describe("brand wave", () => {
  it("is the official Tidelog wave, exactly", () => {
    expect(tokens.brand.wave).toEqual({ invariant: true, ...OFFICIAL_WAVE });
    expect(BRAND_WAVE).toEqual(OFFICIAL_WAVE);
  });

  it("is invariant: neither the theme nor the accent defines or changes it", () => {
    for (const css of [renderTokensCss(), renderThemeCss()]) {
      expect(css).not.toContain("wave");
      expect(css).not.toContain(OFFICIAL_WAVE.path);
    }
    expect(Object.keys(BRAND_WAVE)).not.toContain("color");
  });

  it("is exported by the generator as a TypeScript constant", () => {
    const generated = readFileSync(new URL("../generated/brand.ts", import.meta.url), "utf8");
    expect(generated).toBe(renderBrandTs());
    expect(generated).toContain("export const BRAND_WAVE = {");
    expect(generated).toContain("} as const;");
  });

  it("refuses to generate a wave that is not marked invariant", () => {
    expect(() => renderBrandTs({ ...tokens.brand.wave, invariant: false })).toThrow(/invariant/);
  });
});
