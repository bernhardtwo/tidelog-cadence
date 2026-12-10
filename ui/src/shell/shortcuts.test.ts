import { describe, expect, it } from "vitest";
import { shortcutTarget } from "./shortcuts.ts";

const modules = [
  { id: "notes", enabled: true, shortcut: "mod+n" },
  { id: "off", enabled: false, shortcut: "mod+k" },
  { id: "plain", enabled: true, shortcut: null },
];

const key = (
  over: Partial<{
    key: string;
    metaKey: boolean;
    ctrlKey: boolean;
    shiftKey: boolean;
    altKey: boolean;
  }>,
) => ({
  key: "n",
  metaKey: false,
  ctrlKey: false,
  shiftKey: false,
  altKey: false,
  ...over,
});

describe("shortcutTarget", () => {
  it("uses Cmd on macOS and Ctrl elsewhere", () => {
    expect(shortcutTarget(key({ metaKey: true }), modules, true)).toBe("notes");
    expect(shortcutTarget(key({ ctrlKey: true }), modules, true)).toBe(null);
    expect(shortcutTarget(key({ ctrlKey: true }), modules, false)).toBe("notes");
  });

  it("ignores disabled modules, extra modifiers and other keys", () => {
    expect(shortcutTarget(key({ key: "k", metaKey: true }), modules, true)).toBe(null);
    expect(shortcutTarget(key({ metaKey: true, shiftKey: true }), modules, true)).toBe(null);
    expect(shortcutTarget(key({ key: "x", metaKey: true }), modules, true)).toBe(null);
    expect(shortcutTarget(key({ key: "N", metaKey: true }), modules, true)).toBe("notes");
  });
});
