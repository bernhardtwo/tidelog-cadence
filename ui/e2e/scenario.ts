import { PRESETS } from "@tidelog-cadence/tokens";
import { presetAccent } from "../src/settings/appearance.ts";
import type { AppSettings } from "../src/settings/model.ts";
import type { EditableTemplate } from "../src/templates/model.ts";
import type { Scenario } from "./backend.ts";

const weekday = {
  dayStart: "08:30",
  dayCutoff: "23:00",
  blocks: [
    {
      activity: "work",
      kind: "anchored",
      start: "08:30",
      duration: 390,
      pomodoro: { focus: 25, shortBreak: 5, longBreak: 15, longBreakEvery: 4 },
      pushupsOnBreak: true,
    },
    { activity: "lunch", kind: "flexible", duration: 60 },
    {
      activity: "french",
      kind: "flexible",
      pomodoro: { focus: 25, shortBreak: 5, longBreak: 15, longBreakEvery: 4, count: 2 },
      pushupsOnBreak: true,
    },
    { activity: "review", kind: "flexible", duration: 20, mode: "review" },
    { activity: "reading", kind: "soft", start: "21:00", duration: 30 },
  ],
} as const;

export const TEMPLATE: EditableTemplate = {
  activities: [
    { id: "work", name: "Work", color: PRESETS.lime },
    { id: "lunch", name: "Lunch", color: PRESETS.amber },
    { id: "french", name: "French", color: PRESETS.indigo },
    { id: "review", name: "Daily review", color: PRESETS.foam },
    { id: "reading", name: "Reading", color: PRESETS.water },
  ],
  days: {
    mon: weekday,
    tue: weekday,
    wed: weekday,
    thu: weekday,
    fri: weekday,
    sat: null,
    sun: null,
  },
};

export function settings(scheme: "dark" | "light"): AppSettings {
  return {
    startMinimized: false,
    sound: "default",
    maxSnoozes: 2,
    warnDayNoLongerFits: true,
    defaultReps: 10,
    language: "en",
    appearance: { accent: presetAccent("water"), scheme },
  };
}

export function scenario(base: Pick<Scenario, "day">, scheme: "dark" | "light"): Scenario {
  return {
    day: base.day,
    settings: settings(scheme),
    info: { version: "0.1.0", sponsorsUrl: "https://github.com/sponsors/bernhardtwo" },
    modules: [
      {
        id: "example",
        title: "Example",
        version: "0.1.0",
        author: "Tidelog Cadence contributors",
        license: "MPL-2.0",
        route: "/example",
        shortcut: null,
        enabled: false,
        network: [],
        permissions: [],
        settings: [
          { key: "greeting", label: "Greeting", kind: "text", default: "Hello" },
          { key: "shout", label: "Shout", kind: "toggle", default: false },
        ],
        values: {},
      },
    ],
    template: TEMPLATE,
  };
}
