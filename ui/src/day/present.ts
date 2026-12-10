import type { DayView, PhaseName } from "./view.ts";

export type PrimaryAction = "start" | "resume" | "focus";

export function primaryAction(day: DayView): PrimaryAction | null {
  if (day.actions.canStart) {
    return "start";
  }
  if (day.actions.canResume) {
    return "resume";
  }
  return day.current?.running === true ? "focus" : null;
}

export interface FocusClock {
  readonly label: "phase" | "block" | "startsIn";
  readonly phase: PhaseName | null;
  readonly seconds: number;
  readonly progress: number;
}

export function focusClock(day: DayView): FocusClock | null {
  const current = day.current;
  if (current === null) {
    return null;
  }
  if (!current.running) {
    return {
      label: "startsIn",
      phase: null,
      seconds: Math.max(0, current.start - day.now) * 60,
      progress: 0,
    };
  }
  const pomodoro = current.pomodoro;
  if (pomodoro !== null) {
    return {
      label: "phase",
      phase: pomodoro.phase,
      seconds: pomodoro.remainingSeconds,
      progress: 1 - pomodoro.remainingSeconds / Math.max(1, pomodoro.phaseSeconds),
    };
  }
  const total = Math.max(1, (current.end - current.start) * 60);
  return {
    label: "block",
    phase: null,
    seconds: current.remainingSeconds,
    progress: 1 - current.remainingSeconds / total,
  };
}
