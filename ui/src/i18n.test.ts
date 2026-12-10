import { describe, expect, it } from "vitest";
import { MESSAGES, resolveLocale, translate } from "./i18n.ts";

describe("i18n", () => {
  it("has every English key in Spanish", () => {
    expect(Object.keys(MESSAGES.es).sort()).toEqual(Object.keys(MESSAGES.en).sort());
  });

  it("fills placeholders", () => {
    expect(translate("en", "blockRange", { start: "09:00", end: "11:00" })).toBe("09:00 to 11:00");
    expect(translate("es", "blockRange", { start: "09:00", end: "11:00" })).toBe("09:00 a 11:00");
  });

  it("follows the system language unless a language is set", () => {
    expect(resolveLocale("system", ["es-MX", "en"])).toBe("es");
    expect(resolveLocale("system", ["fr-FR"])).toBe("en");
    expect(resolveLocale("en", ["es-MX"])).toBe("en");
  });
});
