import type { DayAction } from "./backend.ts";
import type { DayView } from "./view.ts";

export function focusKey(key: string, day: DayView): DayAction | "exit" | null {
  if (key === "Escape") {
    return "exit";
  }
  if (key !== " ") {
    return null;
  }
  if (day.actions.canResume) {
    return { kind: "resume" };
  }
  return day.actions.canPause ? { kind: "pause" } : null;
}
