import { describe, expect, it } from "vitest";
import { formatRoute, parseRoute } from "./navigation.ts";

describe("navigation", () => {
  it("parses the core screens", () => {
    expect(parseRoute("#/today")).toEqual({ kind: "today" });
    expect(parseRoute("#/focus")).toEqual({ kind: "focus" });
    expect(parseRoute("#/templates")).toEqual({ kind: "templates" });
    expect(parseRoute("#/settings")).toEqual({ kind: "settings" });
  });

  it("parses module routes by id", () => {
    expect(parseRoute("#/example")).toEqual({ kind: "module", id: "example" });
  });

  it("falls back to today for anything else", () => {
    expect(parseRoute("")).toEqual({ kind: "today" });
    expect(parseRoute("#/")).toEqual({ kind: "today" });
    expect(parseRoute("#/Bad Route")).toEqual({ kind: "today" });
  });

  it("round trips", () => {
    for (const hash of ["#/today", "#/focus", "#/templates", "#/settings", "#/example"]) {
      expect(formatRoute(parseRoute(hash))).toBe(hash);
    }
  });
});
