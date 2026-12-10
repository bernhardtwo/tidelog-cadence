import { describe, expect, it } from "vitest";
import { barHeights, LAYOUT } from "./layout.ts";

const block = (
  durationMinutes: number,
  state: "done" | "upcoming" | "skipped",
  current = false,
  work = true,
) => ({
  durationMinutes,
  state,
  current,
  work,
});

describe("barHeights", () => {
  it("splits the free height in proportion to the minutes", () => {
    const heights = barHeights([block(60, "upcoming"), block(180, "upcoming")], 800 + LAYOUT.gap);
    expect(heights).toEqual([200, 600]);
  });

  it("never draws a bar below the minimum and keeps the current one big", () => {
    const heights = barHeights(
      [block(5, "upcoming", true), block(5, "upcoming"), block(600, "upcoming")],
      600,
    );
    expect(heights[0]).toBe(LAYOUT.currentMin);
    expect(heights[1]).toBe(LAYOUT.blockMin);
  });

  it("collapses done blocks and leaves skipped ones out of the total", () => {
    const heights = barHeights(
      [block(120, "done"), block(60, "skipped"), block(60, "upcoming")],
      400,
    );
    expect(heights[0]).toBe(LAYOUT.blockMin);
    expect(heights[1]).toBe(null);
  });

  it("handles an empty day", () => {
    expect(barHeights([], 500)).toEqual([]);
  });

  it("leaves time that is not work at its row height and out of the total", () => {
    const heights = barHeights(
      [block(60, "upcoming"), block(600, "upcoming", false, false), block(180, "upcoming")],
      800 + LAYOUT.gap * 2 + LAYOUT.restRow,
    );
    expect(heights).toEqual([200, null, 600]);
  });
});
