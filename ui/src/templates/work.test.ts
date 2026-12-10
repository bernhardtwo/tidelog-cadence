import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";
import { countsAsWork, NON_WORK_ACTIVITIES } from "./work.ts";

const activity = (id: string, category?: "work" | "meal" | "rest" | "personal") => ({
  id,
  name: id,
  color: "#112233",
  ...(category === undefined ? {} : { category }),
});

describe("countsAsWork", () => {
  it("lists the same activities as the core", () => {
    const source = readFileSync(resolve(process.cwd(), "../crates/core/src/activity.rs"), "utf8");
    const list = source.slice(source.indexOf("NON_WORK_ACTIVITIES"), source.indexOf("];"));
    const ids = [...list.matchAll(/\("([a-z]+)"/g)].map((match) => match[1]);
    expect(ids).toEqual([...NON_WORK_ACTIVITIES]);
  });

  it("follows the category first and the id after", () => {
    expect(countsAsWork(activity("lunch"))).toBe(false);
    expect(countsAsWork(activity("work"))).toBe(true);
    expect(countsAsWork(activity("lunch", "work"))).toBe(true);
    expect(countsAsWork(activity("work", "personal"))).toBe(false);
    expect(countsAsWork(undefined)).toBe(true);
  });
});
