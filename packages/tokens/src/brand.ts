import tokens from "../tokens.json" with { type: "json" };

export type BrandWaveToken = typeof tokens.brand.wave;

export function renderBrandTs(wave: BrandWaveToken = tokens.brand.wave): string {
  if (wave.invariant !== true) {
    throw new Error("brand.wave must be marked invariant: the Tidelog wave is never redrawn");
  }
  const { path, viewBox, strokeWidth, strokeLinecap } = wave;
  const fields = Object.entries({ path, viewBox, strokeWidth, strokeLinecap }).map(
    ([name, value]) => `  ${name}: ${JSON.stringify(value)},`,
  );
  return `${["export const BRAND_WAVE = {", ...fields, "} as const;"].join("\n")}\n`;
}
