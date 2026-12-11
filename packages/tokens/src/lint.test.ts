import { describe, expect, it } from "vitest";
import { lintSource, lintWave } from "./lint.ts";

const kinds = (path: string, text: string) => lintSource(path, text).map((v) => [v.line, v.kind]);

describe("token lint", () => {
  it("flags hex colors and color functions", () => {
    expect(kinds("a.css", ".a {\n  color: #3fe0c5;\n}\n")).toEqual([[2, "color"]]);
    expect(kinds("a.tsx", 'const c = "#FFF";\n')).toEqual([[1, "color"]]);
    expect(kinds("a.css", ".a { background: rgb(0 0 0 / 0.5); }\n")).toEqual([[1, "color"]]);
    expect(kinds("a.tsx", '<div className="bg-[#000]" />\n')).toEqual([[1, "color"]]);
  });

  it("allows token variables", () => {
    expect(
      kinds("a.css", ".a { color: var(--tc-text); border-radius: var(--tc-radius-base); }\n"),
    ).toEqual([]);
    expect(kinds("a.css", ".a { font-family: var(--tc-font-body); }\n")).toEqual([]);
  });

  it("flags font families", () => {
    expect(kinds("a.css", ".a { font-family: Inter, sans-serif; }\n")).toEqual([[1, "font"]]);
    expect(kinds("a.tsx", 'const s = { fontFamily: "Inter" };\n')).toEqual([[1, "font"]]);
    expect(kinds("a.tsx", '<p className="font-[Inter]" />\n')).toEqual([[1, "font"]]);
  });

  it("flags font stacks written by hand in TypeScript", () => {
    expect(kinds("a.ts", "const f = 'ui-monospace, \"SF Mono\", Menlo, monospace';\n")).toEqual([
      [1, "font"],
    ]);
    expect(kinds("a.tsx", 'const f = "Inter, sans-serif";\n')).toEqual([[1, "font"]]);
    expect(kinds("a.ts", "const f = `system-ui`;\n")).toEqual([[1, "font"]]);
    expect(kinds("a.ts", 'const f = "monospace";\n')).toEqual([[1, "font"]]);
    expect(kinds("a.tsx", "const f = '-apple-system, BlinkMacSystemFont';\n")).toEqual([
      [1, "font"],
    ]);
  });

  it("leaves ordinary words and token reads alone", () => {
    expect(kinds("a.ts", 'const label = "Archivo";\n')).toEqual([]);
    expect(kinds("a.ts", 'const hint = "Shows code in a monospace face";\n')).toEqual([]);
    expect(kinds("a.ts", 'style.getPropertyValue("--tc-font-code");\n')).toEqual([]);
  });

  it("flags radii that are not tokens", () => {
    expect(kinds("a.css", ".a { border-radius: 8px; }\n")).toEqual([[1, "radius"]]);
    expect(kinds("a.tsx", "const s = { borderRadius: 6 };\n")).toEqual([[1, "radius"]]);
    expect(kinds("a.tsx", '<p className="rounded-lg" />\n')).toEqual([[1, "radius"]]);
    expect(kinds("a.tsx", '<p className="rounded-[3px]" />\n')).toEqual([[1, "radius"]]);
    expect(kinds("a.tsx", '<p className="rounded" />\n')).toEqual([[1, "radius"]]);
  });

  it("allows radius tokens and zero", () => {
    expect(kinds("a.tsx", '<p className="rounded-base rounded-pill rounded-none" />\n')).toEqual(
      [],
    );
    expect(kinds("a.css", ".a { border-radius: 0; }\n")).toEqual([]);
  });

  it("does not mistake ids or anchors for colors", () => {
    expect(kinds("a.tsx", 'const href = "#today";\n')).toEqual([]);
    expect(kinds("a.css", "#root { margin: 0; }\n")).toEqual([]);
  });
});

describe("wave lint", () => {
  const waves = (path: string, text: string) => lintWave(path, text).map((v) => [v.line, v.kind]);

  it("flags a copy of the official wave, however it is spaced", () => {
    expect(
      waves(
        "a.tsx",
        'const d =\n  "M40,150 C64,150 70,96 98,96 C126,96 132,168 160,168 C186,168 192,118 216,118";\n',
      ),
    ).toEqual([[2, "wave"]]);
    expect(waves("a.svg", '<path d="M40 150C64 150 70 96 98 96 C1,2 3,4 5,6"/>\n')).toEqual([
      [1, "wave"],
    ]);
    expect(waves("a.rs", 'const WAVE: &str = "M 40, 150 C 64, 150, 70, 96, 98, 96";\n')).toEqual([
      [1, "wave"],
    ]);
  });

  it("flags the old wave", () => {
    expect(waves("a.tsx", '<path d="M2 12 C6 12 7 3 11 3 C15 3 16 12 22 12" />\n')).toEqual([
      [1, "wave"],
    ]);
    expect(waves("a.md", "M2,12 C6,12 7,3 11,3\n")).toEqual([[1, "wave"]]);
  });

  it("leaves other paths and reads of the token alone", () => {
    expect(waves("a.tsx", '<path d="M2 12 L22 12" />\n')).toEqual([]);
    expect(waves("a.tsx", '<path d="M2 12 C6 12 7 3 11 30" />\n')).toEqual([]);
    expect(waves("a.tsx", "<path d={BRAND_WAVE.path} />\n")).toEqual([]);
    expect(waves("a.svg", '<path d="M40,150 L216,118"/>\n')).toEqual([]);
  });
});
