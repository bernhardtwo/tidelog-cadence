import { describe, expect, it } from "vitest";
import { formatClock, formatCountdown, formatDuration } from "./format.ts";

describe("countdown", () => {
  it("shows minutes and seconds under an hour", () => {
    expect(formatCountdown(0)).toBe("00:00");
    expect(formatCountdown(59)).toBe("00:59");
    expect(formatCountdown(25 * 60)).toBe("25:00");
  });

  it("adds hours from one hour up", () => {
    expect(formatCountdown(3600)).toBe("1:00:00");
    expect(formatCountdown(3 * 3600 + 5 * 60 + 9)).toBe("3:05:09");
  });

  it("clamps negatives and drops fractions", () => {
    expect(formatCountdown(-5)).toBe("00:00");
    expect(formatCountdown(59.9)).toBe("00:59");
  });
});

describe("clock and duration", () => {
  it("formats minutes of the day as 24 hour time", () => {
    expect(formatClock(0)).toBe("00:00");
    expect(formatClock(9 * 60 + 5)).toBe("09:05");
    expect(formatClock(23 * 60 + 59)).toBe("23:59");
  });

  it("formats durations in hours and minutes", () => {
    expect(formatDuration(45)).toBe("45m");
    expect(formatDuration(60)).toBe("1h");
    expect(formatDuration(452)).toBe("7h 32m");
  });
});
