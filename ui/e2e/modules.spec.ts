import { expect, test } from "@playwright/test";
import {
  CHECKED,
  LISTEN,
  OVERVIEW,
  PHRASE,
  PREFERENCES,
} from "../../modules/french/ui/fixtures.ts";
import { sampleDay } from "../src/day/fixtures.ts";
import type { ModuleInfo } from "../src/shell/backend.ts";
import { mockBackend } from "./backend.ts";
import { scenario } from "./scenario.ts";
import { shotPath } from "./shots.ts";

interface ModuleShot {
  readonly name: string;
  readonly info: ModuleInfo;
  readonly replies: Record<string, unknown>;
  readonly heading: string;
  readonly channelMessages?: Record<string, readonly unknown[]>;
  readonly steps?: readonly { readonly click: string; readonly expect: string }[];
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
    name: "notes",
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
  ...(["decks", "review"] as const).map((view) => ({
    name: `study-${view}`,
    info: { ...base, id: "study", title: "Study", route: "/study", shortcut: null },
    replies: {
      "plugin:study|list_decks": {
        decks: [
          { name: "networks", files: ["networks.md"], cards: 42, due: 9, newCards: 5 },
          { name: "spanish", files: ["spanish.md"], cards: 120, due: 14, newCards: 10 },
          { name: "logic", files: ["logic.md"], cards: 18, due: 0, newCards: 0 },
        ],
        newToday: 2,
        newLimit: 10,
        dueTomorrow: 7,
        orphaned: 0,
        errors: [{ file: "networks.md", line: 9, message: "missing answer (A:)" }],
      },
      "plugin:study|next_card": {
        id: "cbeb3218f580d7b9",
        deck: "networks",
        kind: "question",
        prompt: "Which port does DNS use?",
        isNew: true,
        intervals: [60, 330, 600, 1_382_400],
        left: 8,
      },
    },
    heading: "networks",
    ...(view === "review"
      ? { steps: [{ click: "Study all", expect: "Which port does DNS use?" }] }
      : {}),
  })),
  {
    name: "terminal",
    info: {
      ...base,
      id: "terminal",
      title: "Terminal",
      route: "/terminal",
      shortcut: null,
      permissions: ["sidecar"],
    },
    replies: {
      "plugin:terminal|open_session": 1,
      "plugin:terminal|list": [{ id: 1, state: "idle", exited: false }],
      "plugin:terminal|resize": null,
      "plugin:terminal|write": null,
    },
    channelMessages: {
      "plugin:terminal|open_session": [
        {
          kind: "output",
          data: btoa(
            "~/projects/tidelog-cadence $ just test\r\ncargo test --workspace\r\n    Finished `test` profile in 2.41s\r\ntest result: ok. 182 passed; 0 failed\r\n~/projects/tidelog-cadence $ ",
          ),
        },
      ],
    },
    heading: "Shell 1",
  },
  ...(["player", "focus"] as const).map((view) => ({
    name: `spotify-${view}`,
    info: {
      ...base,
      id: "spotify",
      title: "Spotify",
      route: "/spotify",
      shortcut: null,
      network: ["accounts.spotify.com", "api.spotify.com"],
    },
    replies: {
      "plugin:spotify|status": {
        configured: true,
        connection: "connected",
        redirectUri: "http://127.0.0.1:43821/callback",
        autoplay: true,
      },
      "plugin:spotify|profile": { id: "user-1", displayName: "Listener", product: "premium" },
      "plugin:spotify|player": {
        active: true,
        isPlaying: true,
        progressMs: 72_000,
        device: {
          id: "device-computer-1",
          name: "This computer",
          kind: "Computer",
          isActive: true,
          volumePercent: 50,
        },
        track: {
          uri: "spotify:track:track-1",
          name: "Low Tide",
          artists: "Harbor Lights, Mira Sol",
          albumName: "Slack Water",
          imageUrl: "",
          durationMs: 214_000,
        },
        contextUri: "spotify:playlist:p1",
      },
      "plugin:spotify|devices": [
        {
          id: "device-computer-1",
          name: "This computer",
          kind: "Computer",
          isActive: true,
          volumePercent: 50,
        },
        {
          id: "device-phone-1",
          name: "Phone",
          kind: "Smartphone",
          isActive: false,
          volumePercent: 0,
        },
      ],
      "plugin:spotify|playlists": {
        items: [
          {
            id: "p1",
            uri: "spotify:playlist:p1",
            name: "Deep focus",
            ownerName: "Listener",
            imageUrl: "",
          },
          {
            id: "p2",
            uri: "spotify:playlist:p2",
            name: "Morning French",
            ownerName: "Listener",
            imageUrl: "",
          },
        ],
        total: 2,
        offset: 0,
        limit: 20,
        hasNext: false,
      },
      "plugin:spotify|activity_playlists": [
        { activity: "Work", uri: "spotify:playlist:p1", name: "Deep focus" },
        { activity: "French", uri: "spotify:playlist:p2", name: "Morning French" },
        { activity: "Reading", uri: null, name: null },
      ],
    },
    heading: "Low Tide",
    steps: view === "focus" ? [{ click: "Focus mode", expect: "Low Tide" }] : [],
  })),
  ...(
    [
      { view: "decks", card: PHRASE, steps: [] },
      {
        view: "review",
        card: PHRASE,
        steps: [
          { click: "Review french", expect: "Show answer" },
          { click: "Show answer · Space", expect: "Los niños llegan tarde." },
        ],
      },
      {
        view: "dictation",
        card: LISTEN,
        steps: [
          { click: "Dictation french", expect: "Write what you heard" },
          { click: "Check · Enter", expect: "sont" },
        ],
      },
    ] as const
  ).map(({ view, card, steps }) => ({
    name: `french-${view}`,
    info: { ...base, id: "french", title: "French", route: "/french", shortcut: null },
    replies: {
      "plugin:french|preferences": PREFERENCES,
      "plugin:french|list_decks": OVERVIEW,
      "plugin:french|next_card": card,
      "plugin:french|check_dictation": CHECKED,
    },
    heading: "Import a deck",
    steps,
  })),
];

for (const scheme of ["dark", "light"] as const) {
  for (const shot of MODULES) {
    test(`${shot.name} in ${scheme}`, async ({ page }) => {
      const data = {
        ...scenario({ day: sampleDay() }, scheme),
        modules: [shot.info],
        moduleReplies: shot.replies,
        ...(shot.channelMessages === undefined ? {} : { channelMessages: shot.channelMessages }),
      };
      await mockBackend(page, data);
      await page.emulateMedia({ reducedMotion: "reduce" });
      await page.goto(`/#${shot.info.route}`);
      await expect(page.getByText(shot.heading).first()).toBeVisible();
      for (const step of shot.steps ?? []) {
        await page.getByRole("button", { name: step.click }).first().click();
        await expect(page.getByText(step.expect).first()).toBeVisible();
      }
      await page.evaluate(() => document.fonts.ready);
      await page.screenshot({ path: shotPath(shot.info.id, shot.name, scheme) });
    });
  }
}
