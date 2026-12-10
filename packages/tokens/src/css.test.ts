import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { renderThemeCss, renderTokensCss } from "./css.ts";

const generated = (name: string) =>
  readFileSync(new URL(`../generated/${name}`, import.meta.url), "utf8");

describe("generated css", () => {
  it("tokens.css is up to date with tokens.json", () => {
    expect(generated("tokens.css")).toBe(renderTokensCss());
  });

  it("theme.css is up to date with tokens.json", () => {
    expect(generated("theme.css")).toBe(renderThemeCss());
  });

  it("puts dark first and light behind the scheme attribute", () => {
    const css = renderTokensCss();
    expect(css.indexOf(":root {")).toBeLessThan(css.indexOf(':root[data-scheme="light"]'));
    expect(css).toContain("--tc-bg: #0B0B0B;");
    expect(css).toContain("--tc-accent: #3FE0C5;");
  });

  it("turns motion off when the system asks for reduced motion", () => {
    expect(renderTokensCss()).toMatch(
      /@media \(prefers-reduced-motion: reduce\) \{\s*:root \{\s*--tc-motion-duration: 0ms;/,
    );
  });

  it("declares every bundled font face", () => {
    const css = renderTokensCss();
    expect(css).toContain('font-family: "Funnel Display";');
    expect(css).toContain("funnel-display-latin-700-normal.woff2");
    expect(css).toContain("archivo-latin-600-normal.woff2");
    expect(css).toContain("funnel-sans-latin-500-normal.woff2");
  });

  it("declares the system monospace stack as the code font, without a font face", () => {
    const css = renderTokensCss();
    expect(css).toContain(
      '--tc-font-code: ui-monospace, "SF Mono", Menlo, Consolas, "DejaVu Sans Mono", monospace;',
    );
    expect(css).not.toContain("ui-monospace-latin");
    expect(renderThemeCss()).toContain("--font-code: var(--tc-font-code);");
  });

  it("resets the Tailwind namespaces so only tokens exist", () => {
    const css = renderThemeCss();
    for (const namespace of ["color", "font", "radius", "text", "tracking"]) {
      expect(css).toContain(`--${namespace}-*: initial;`);
    }
    expect(css).toContain("--color-accent: var(--tc-accent);");
    expect(css).toContain("--radius-base: var(--tc-radius-base);");
    expect(css).toContain("--spacing: 4px;");
  });
});
