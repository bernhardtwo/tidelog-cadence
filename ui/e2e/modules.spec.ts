import { expect, test } from "@playwright/test";
import { sampleDay } from "../src/day/fixtures.ts";
import type { ModuleInfo } from "../src/shell/backend.ts";
import { mockBackend } from "./backend.ts";
import { scenario } from "./scenario.ts";

interface ModuleShot {
  readonly info: ModuleInfo;
  readonly replies: Record<string, unknown>;
  readonly heading: string;
}

const base = {
  version: "0.1.0",
  author: "Tidelog Cadence contributors",
  license: "MPL-2.0",
  enabled: true,
  network: [],
  permissions: [],
  settings: [],
  values: {},
} as const;

const NOW = 1_796_800_000;

const MODULES: readonly ModuleShot[] = [
  {
    info: { ...base, id: "notes", title: "Notes", route: "/notes", shortcut: "mod+n" },
    replies: {
      "plugin:notes|list_notes": [
        { id: 3, text: "Ask about the invoice template", created: NOW, updated: NOW },
        {
          id: 2,
          text: "Liaison: les_amis, vous_avez\nSilent: beaucoup, temps",
          created: NOW - 3600,
          updated: NOW - 3600,
        },
        { id: 1, text: "Buy rice and lentils", created: NOW - 86_400, updated: NOW - 86_400 },
      ],
    },
    heading: "Buy rice and lentils",
  },
];

for (const scheme of ["dark", "light"] as const) {
  for (const shot of MODULES) {
    test(`${shot.info.id} in ${scheme}`, async ({ page }) => {
      const data = {
        ...scenario({ day: sampleDay() }, scheme),
        modules: [shot.info],
        moduleReplies: shot.replies,
      };
      await mockBackend(page, data);
      await page.emulateMedia({ reducedMotion: "reduce" });
      await page.goto(`/#${shot.info.route}`);
      await expect(page.getByText(shot.heading).first()).toBeVisible();
      await page.evaluate(() => document.fonts.ready);
      await page.screenshot({ path: `../qa/${shot.info.id}/${shot.info.id}-${scheme}.png` });
    });
  }
}
