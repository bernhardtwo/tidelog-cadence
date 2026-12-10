import { describe, expect, it } from "vitest";
import { terminalFont, terminalTheme } from "./theme.ts";

function style(values: Record<string, string>) {
  return { getPropertyValue: (name: string) => values[name] ?? "" };
}

describe("terminal theme", () => {
  it("takes every color from the token variables", () => {
    const theme = terminalTheme(
      style({
        "--tc-bg": " #0B0B0B",
        "--tc-text": "#F2F0EA ",
        "--tc-text-muted": "#93918A",
        "--tc-accent": "#3FE0C5",
        "--tc-accent-water": "#1FC2A7",
        "--tc-on-accent": "#0B0B0B",
        "--tc-alert": "#FF6B3D",
        "--tc-ok": "#37B26B",
        "--tc-caution": "#E0A13B",
      }),
    );
    expect(theme).toEqual({
      background: "#0B0B0B",
      foreground: "#F2F0EA",
      cursor: "#3FE0C5",
      cursorAccent: "#0B0B0B",
      selectionBackground: "#1FC2A7",
      selectionForeground: "#0B0B0B",
      brightBlack: "#93918A",
      red: "#FF6B3D",
      green: "#37B26B",
      yellow: "#E0A13B",
      blue: "#3FE0C5",
      cyan: "#1FC2A7",
    });
  });

  it("leaves out variables the page does not define", () => {
    expect(terminalTheme(style({ "--tc-bg": "#000000" }))).toEqual({
      background: "#000000",
      cursorAccent: "#000000",
    });
  });

  it("uses the system monospace family and the label size of the tokens", () => {
    const family = 'ui-monospace, "SF Mono", Menlo, Consolas, "DejaVu Sans Mono", monospace';
    expect(
      terminalFont(
        style({ "--tc-font-mono": ' "Funnel Sans", system-ui', "--tc-type-label": "14px" }),
      ),
    ).toEqual({ family, size: 14 });
    expect(terminalFont(style({}))).toEqual({ family, size: 13 });
  });
});
