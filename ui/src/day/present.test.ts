import { describe, expect, it } from "vitest";
import { currentView, NO_ACTIONS, pomodoroView, sampleDay } from "./fixtures.ts";
import { focusClock, primaryAction } from "./present.ts";

describe("primaryAction", () => {
  it("starts a block that can start", () => {
    expect(primaryAction(sampleDay({ actions: { ...NO_ACTIONS, canStart: true } }))).toBe("start");
  });

  it("resumes a paused block", () => {
    expect(primaryAction(sampleDay({ actions: { ...NO_ACTIONS, canResume: true } }))).toBe(
      "resume",
    );
  });

  it("opens focus mode while a block runs", () => {
    expect(primaryAction(sampleDay())).toBe("focus");
  });

  it("offers nothing on a free day", () => {
    expect(primaryAction(sampleDay({ freeDay: true, current: null, actions: NO_ACTIONS }))).toBe(
      null,
    );
  });
});

describe("focusClock", () => {
  it("counts down the pomodoro phase while one runs", () => {
    expect(focusClock(sampleDay())).toEqual({
      label: "phase",
      phase: "focus",
      seconds: 754,
      progress: 1 - 754 / 1500,
    });
  });

  it("counts down the block when it has no pomodoro", () => {
    const day = sampleDay({
      current: currentView({ pomodoro: null, remainingSeconds: 600, start: 500, end: 560 }),
    });
    expect(focusClock(day)).toEqual({
      label: "block",
      phase: null,
      seconds: 600,
      progress: 1 - 600 / 3600,
    });
  });

  it("counts to the start of a block that has not started", () => {
    const day = sampleDay({
      now: 500,
      current: currentView({ running: false, start: 510, pomodoro: pomodoroView() }),
    });
    expect(focusClock(day)).toEqual({ label: "startsIn", phase: null, seconds: 600, progress: 0 });
  });

  it("shows nothing without a current block", () => {
    expect(focusClock(sampleDay({ current: null }))).toBe(null);
  });
});
