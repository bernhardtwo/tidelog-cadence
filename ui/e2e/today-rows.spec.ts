import { expect, test } from "@playwright/test";
import { sampleDay } from "../src/day/fixtures.ts";
import { mockBackend } from "./backend.ts";
import { scenario } from "./scenario.ts";
import { shotPath } from "./shots.ts";

for (const scheme of ["dark", "light"] as const) {
  test(`today with one row per block in ${scheme}`, async ({ page }) => {
    await mockBackend(page, scenario({ day: sampleDay() }, scheme));
    await page.emulateMedia({ reducedMotion: "reduce" });
    await page.goto("/#/today");
    const rows = page.locator("li[data-state]:not([data-state='skipped'])");
    await expect(rows.first()).toBeVisible();
    await expect(page.locator("li[data-current='true']")).toContainText("Now");
    await page.evaluate(() => document.fonts.ready);
    const heights = await rows.evaluateAll((items) =>
      items.map((item) => Math.round(item.getBoundingClientRect().height)),
    );
    expect(heights.length).toBeGreaterThan(1);
    expect(new Set(heights).size).toBe(1);
    await page.screenshot({ path: shotPath("today", "rows", scheme) });
  });

  test(`templates with a free day in ${scheme}`, async ({ page }) => {
    await mockBackend(page, scenario({ day: sampleDay() }, scheme));
    await page.emulateMedia({ reducedMotion: "reduce" });
    await page.goto("/#/templates");
    await page.getByRole("button", { name: "Make free day" }).click();
    const plan = page.getByRole("button", { name: "Plan this day" });
    await expect(plan).toBeVisible();
    const radius = (name: string) =>
      page
        .getByRole("button", { name, exact: true })
        .evaluate((element) => getComputedStyle(element).borderRadius);
    expect(await radius("Plan this day")).toBe(await radius("Save"));
    await page.evaluate(() => document.fonts.ready);
    await page.screenshot({ path: shotPath("templates", "free-day", scheme) });
  });
}
