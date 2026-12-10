import type { TemplateActivity } from "./model.ts";

export const NON_WORK_ACTIVITIES = [
  "lunch",
  "meal",
  "breakfast",
  "dinner",
  "rest",
  "break",
  "personal",
  "comida",
  "almuerzo",
  "cena",
  "desayuno",
  "descanso",
] as const;

export function countsAsWork(activity: TemplateActivity | undefined): boolean {
  if (activity === undefined) {
    return true;
  }
  return activity.work ?? !(NON_WORK_ACTIVITIES as readonly string[]).includes(activity.id);
}
