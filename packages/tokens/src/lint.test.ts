import { describe, expect, it } from "vitest";
import { lintSource } from "./lint.ts";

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
