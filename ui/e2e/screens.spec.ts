import { expect, test } from "@playwright/test";
import { currentView, NO_ACTIONS, pomodoroView, sampleDay } from "../src/day/fixtures.ts";
import { mockBackend } from "./backend.ts";
import { scenario } from "./scenario.ts";
import { shotPath } from "./shots.ts";

const SCREENS = [
  { name: "today", hash: "#/today", day: sampleDay(), heading: "Work" },
  { name: "focus", hash: "#/focus", day: sampleDay(), heading: "Focus" },
  { name: "templates", hash: "#/templates", day: sampleDay(), heading: "Mon" },
  { name: "settings", hash: "#/settings", day: sampleDay(), heading: "Appearance" },
  {
    name: "overlay-break",
    hash: "#/today",
    day: sampleDay({
      current: currentView({
        pomodoro: pomodoroView({
          phase: "shortBreak",
          onBreak: true,
          phaseSeconds: 300,
          remainingSeconds: 290,
        }),
      }),
      prompt: {
        kind: "break",
        index: 0,
        name: "Work",
        start: 510,
        end: 900,
        phase: "shortBreak",
        pushups: true,
        defaultReps: 10,
        snoozable: false,
      },
    }),
    heading: "Take a break",
  },
  {
    name: "free-day",
    hash: "#/today",
    day: sampleDay({
      freeDay: true,
      blocks: [],
      current: null,
      actions: NO_ACTIONS,
      summary: { doneMinutes: 0, targetMinutes: 0, pushupsToday: 0 },
    }),
    heading: "Free day",
  },
] as const;

for (const scheme of ["dark", "light"] as const) {
  for (const screen of SCREENS) {
    test(`${screen.name} in ${scheme}`, async ({ page }) => {
      await mockBackend(page, scenario({ day: screen.day }, scheme));
      await page.emulateMedia({ reducedMotion: "reduce" });
      await page.goto(`/${screen.hash}`);
      await expect(page.getByText(screen.heading, { exact: false }).first()).toBeVisible();
      await expect(page.locator("html")).toHaveAttribute("data-scheme", scheme);
      await page.evaluate(() => document.fonts.ready);
      await page.screenshot({ path: shotPath("foundations", screen.name, scheme) });
    });
  }
}

for (const scheme of ["dark", "light"] as const) {
  test(`templates-import in ${scheme}`, async ({ page }) => {
    await mockBackend(page, {
      ...scenario({ day: sampleDay() }, scheme),
      routinePreview: {
        fileName: "office.tidelog-routine.json",
        routines: [
          { id: "office", name: "Office days", days: ["mon", "tue", "wed"], blocks: 5 },
          { id: "weekend", name: "Weekend", days: ["sat", "sun"], blocks: 3 },
        ],
        replacedDays: ["mon", "tue", "wed", "sat"],
        newActivities: ["Errands", "Garden"],
        issues: [],
      },
    });
    await page.emulateMedia({ reducedMotion: "reduce" });
    await page.goto("/#/templates");
    await page.getByRole("button", { name: "Import routine" }).click();
    await expect(
      page.getByRole("region", { name: "Import office.tidelog-routine.json" }),
    ).toBeVisible();
    await page.evaluate(() => document.fonts.ready);
    await page.screenshot({ path: shotPath("foundations", "templates-import", scheme) });
  });
}
