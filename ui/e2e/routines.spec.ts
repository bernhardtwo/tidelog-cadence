import { expect, type Page, test } from "@playwright/test";
import { sampleDay } from "../src/day/fixtures.ts";
import type { ImportPreview } from "../src/templates/model.ts";
import { mockBackend } from "./backend.ts";
import { scenario } from "./scenario.ts";
import { shotPath } from "./shots.ts";

const PREVIEW: ImportPreview = {
  fileName: "office.tidelog-routine.json",
  routines: [
    { id: "office", name: "Office days", days: ["mon", "tue", "wed"], blocks: 5 },
    { id: "weekend", name: "Weekend", days: ["sat", "sun"], blocks: 3 },
  ],
  replacedDays: ["mon", "tue", "wed", "sat"],
  newActivities: ["Errands", "Garden"],
  issues: [],
};

const INVALID: ImportPreview = {
  fileName: "broken.tidelog-routine.json",
  routines: [{ id: "office", name: "Office days", days: ["mon", "tue"], blocks: 3 }],
  replacedDays: ["mon", "tue"],
  newActivities: [],
  issues: [
    { location: "routines[0].blocks[0]", message: "fixed blocks need a start time" },
    { location: "routines[0].blocks[2].color", message: "expected a color formatted as #RRGGBB" },
  ],
};

async function open(page: Page, scheme: "dark" | "light", preview?: ImportPreview) {
  await mockBackend(page, {
    ...scenario({ day: sampleDay() }, scheme),
    ...(preview === undefined ? {} : { routinePreview: preview }),
  });
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.goto("/#/templates");
  await expect(page.getByRole("button", { name: "Import routine" })).toBeVisible();
  await page.evaluate(() => document.fonts.ready);
}

for (const scheme of ["dark", "light"] as const) {
  test(`templates with import and export in ${scheme}`, async ({ page }) => {
    await open(page, scheme);
    await expect(page.getByRole("button", { name: "Export routines" })).toBeEnabled();
    await page.screenshot({ path: shotPath("templates", "buttons", scheme) });
  });

  test(`import preview in ${scheme}`, async ({ page }) => {
    await open(page, scheme, PREVIEW);
    await page.getByRole("button", { name: "Import routine" }).click();
    await expect(
      page.getByRole("region", { name: "Import office.tidelog-routine.json" }),
    ).toBeVisible();
    await expect(page.getByRole("button", { name: "Import", exact: true })).toBeEnabled();
    await page.screenshot({ path: shotPath("templates", "import-preview", scheme) });
  });

  test(`import of an invalid file in ${scheme}`, async ({ page }) => {
    await open(page, scheme, INVALID);
    await page.getByRole("button", { name: "Import routine" }).click();
    await expect(
      page.getByText("routines[0].blocks[0]: fixed blocks need a start time"),
    ).toBeVisible();
    await expect(page.getByRole("button", { name: "Import", exact: true })).toBeDisabled();
    await page.screenshot({ path: shotPath("templates", "import-invalid", scheme) });
  });

  test(`template changed outside in ${scheme}`, async ({ page }) => {
    await open(page, scheme);
    await page.getByRole("button", { name: "Make free day" }).click();
    await page.evaluate(() => {
      (
        window as unknown as { __CADENCE_MOCK__: { changeTemplateOutside: () => void } }
      ).__CADENCE_MOCK__.changeTemplateOutside();
    });
    const notice = page.getByRole("alert");
    await expect(notice).toContainText("The template changed outside this screen.");
    await expect(page.getByRole("button", { name: "Load the new one" })).toBeVisible();
    await expect(page.getByRole("button", { name: "Save mine over it" })).toBeVisible();
    await page.screenshot({ path: shotPath("templates", "changed-outside", scheme) });
    await page.getByRole("button", { name: "Save mine over it" }).click();
    await expect(page.getByRole("button", { name: "Replace it" })).toBeVisible();
    await page.screenshot({ path: shotPath("templates", "changed-outside-confirm", scheme) });
  });
}
