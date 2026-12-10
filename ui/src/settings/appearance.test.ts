import { DEFAULT_PRESET, PRESETS } from "@tidelog-cadence/tokens";
import { describe, expect, it } from "vitest";
import { accentHex, applyAppearance, presetAccent } from "./appearance.ts";

describe("appearance", () => {
  it("builds a solid accent from a preset", () => {
    expect(presetAccent("lime")).toEqual({ preset: "lime", colors: [PRESETS.lime], angle: 0 });
  });

  it("falls back to the default preset for an unknown or empty accent", () => {
    expect(accentHex({ preset: "custom", colors: [], angle: 0 })).toBe(PRESETS[DEFAULT_PRESET]);
    expect(accentHex({ preset: "custom", colors: ["#112233"], angle: 0 })).toBe("#112233");
  });

  it("writes the scheme and the accent variables on the root", () => {
    const root = document.createElement("html");
    applyAppearance(root, { accent: presetAccent("amber"), scheme: "light" });
    expect(root.getAttribute("data-scheme")).toBe("light");
    expect(root.style.getPropertyValue("--tc-accent")).not.toBe("");
  });
});
