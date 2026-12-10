import { describe, expect, it } from "vitest";
import { currentView, NO_ACTIONS, sampleDay } from "./fixtures.ts";
import { focusKey } from "./keys.ts";

describe("focusKey", () => {
  it("pauses a running block with Space", () => {
    expect(focusKey(" ", sampleDay())).toEqual({ kind: "pause" });
  });

  it("resumes a paused block with Space", () => {
    const day = sampleDay({
      current: currentView({ paused: true }),
      actions: { ...NO_ACTIONS, canResume: true },
    });
    expect(focusKey(" ", day)).toEqual({ kind: "resume" });
  });

  it("does nothing with Space when nothing can pause", () => {
    expect(focusKey(" ", sampleDay({ actions: NO_ACTIONS }))).toBe(null);
  });

  it("leaves focus mode with Escape", () => {
    expect(focusKey("Escape", sampleDay())).toBe("exit");
  });

  it("ignores other keys", () => {
    expect(focusKey("a", sampleDay())).toBe(null);
  });
});
