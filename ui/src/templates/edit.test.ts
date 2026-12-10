import { describe, expect, it } from "vitest";
import {
  addBlock,
  copyMondayToWeekdays,
  makeFreeDay,
  moveBlock,
  planDay,
  removeBlock,
  updateBlock,
} from "./edit.ts";
import type { DayTemplate, EditableTemplate } from "./model.ts";

const monday: DayTemplate = {
  dayStart: "08:30",
  dayCutoff: "23:00",
  blocks: [
    { activity: "work", kind: "anchored", start: "08:30", duration: 390 },
    { activity: "lunch", kind: "flexible", duration: 60 },
  ],
};

const template: EditableTemplate = {
  activities: [
    { id: "work", name: "Work", color: "#000000" },
    { id: "lunch", name: "Lunch", color: "#000000" },
  ],
  days: { mon: monday, tue: null, wed: null, thu: null, fri: null, sat: null, sun: null },
};

describe("template editing", () => {
  it("adds a flexible block for the first activity at the end", () => {
    const next = addBlock(template, "mon");
    expect(next.days.mon?.blocks.at(-1)).toEqual({
      activity: "work",
      kind: "flexible",
      duration: 30,
    });
    expect(template.days.mon?.blocks).toHaveLength(2);
  });

  it("updates one block", () => {
    const next = updateBlock(template, "mon", 1, { duration: 45 });
    expect(next.days.mon?.blocks[1]).toEqual({ activity: "lunch", kind: "flexible", duration: 45 });
  });

  it("removes and moves blocks", () => {
    expect(removeBlock(template, "mon", 0).days.mon?.blocks.map((b) => b.activity)).toEqual([
      "lunch",
    ]);
    expect(moveBlock(template, "mon", 1, -1).days.mon?.blocks.map((b) => b.activity)).toEqual([
      "lunch",
      "work",
    ]);
    expect(moveBlock(template, "mon", 0, -1)).toBe(template);
  });

  it("turns a day free and plans it again", () => {
    const free = makeFreeDay(template, "mon");
    expect(free.days.mon).toBe(null);
    expect(planDay(free, "sat").days.sat).toEqual({
      dayStart: "09:00",
      dayCutoff: "23:00",
      blocks: [],
    });
  });

  it("copies Monday to the other weekdays only", () => {
    const next = copyMondayToWeekdays(template);
    expect(next.days.fri).toEqual(monday);
    expect(next.days.sat).toBe(null);
  });
});
