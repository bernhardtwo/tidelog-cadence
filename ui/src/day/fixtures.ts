import type { BlockView, CurrentView, DayActions, DayView, PomodoroView } from "./view.ts";

export const NO_ACTIONS: DayActions = {
  canStart: false,
  canPause: false,
  canResume: false,
  canSkip: false,
  canPostpone: false,
  canFinish: false,
  canExtend: false,
  canSkipPhase: false,
};

export function blockView(
  overrides: Partial<BlockView> & Pick<BlockView, "index" | "name">,
): BlockView {
  return {
    activityId: overrides.name.toLowerCase(),
    kind: "flexible",
    mode: "plain",
    start: 540,
    end: 600,
    durationMinutes: 60,
    state: "upcoming",
    current: false,
    overrunsCutoff: false,
    pomodoroCount: 0,
    canRestore: false,
    skippedAt: null,
    workedMinutes: 0,
    pushups: false,
    work: true,
    ...overrides,
  };
}

export function pomodoroView(overrides: Partial<PomodoroView> = {}): PomodoroView {
  return {
    index: 2,
    total: 12,
    phase: "focus",
    phaseSeconds: 1500,
    remainingSeconds: 754,
    done: 1,
    onBreak: false,
    nextBreakAt: 572,
    ...overrides,
  };
}

export function currentView(overrides: Partial<CurrentView> = {}): CurrentView {
  return {
    index: 0,
    name: "Work",
    start: 510,
    end: 900,
    running: true,
    paused: false,
    remainingSeconds: 21_000,
    pomodoro: pomodoroView(),
    ...overrides,
  };
}

export function sampleDay(overrides: Partial<DayView> = {}): DayView {
  return {
    date: "2026-12-09",
    weekday: "wed",
    now: 559,
    freeDay: false,
    templateError: null,
    storageError: null,
    blocks: [
      blockView({
        index: 0,
        name: "Work",
        start: 510,
        end: 900,
        durationMinutes: 390,
        state: "active",
        current: true,
        pomodoroCount: 12,
        pushups: true,
      }),
      blockView({ index: 1, name: "Lunch", start: 900, end: 960, work: false }),
      blockView({
        index: 2,
        name: "French",
        start: 960,
        end: 1015,
        durationMinutes: 55,
        pomodoroCount: 2,
        pushups: true,
      }),
      blockView({
        index: 3,
        name: "Logic",
        start: 1015,
        end: 1040,
        durationMinutes: 25,
        state: "skipped",
        canRestore: true,
        skippedAt: 559,
      }),
      blockView({
        index: 4,
        name: "Daily review",
        start: 1040,
        end: 1060,
        durationMinutes: 20,
        mode: "review",
      }),
      blockView({
        index: 5,
        name: "Reading",
        kind: "soft",
        start: 1260,
        end: 1290,
        durationMinutes: 30,
      }),
    ],
    current: currentView(),
    actions: { ...NO_ACTIONS, canPause: true, canSkip: true, canExtend: true, canFinish: true },
    summary: { doneMinutes: 49, targetMinutes: 520, pushupsToday: 20 },
    doesNotFit: false,
    prompt: null,
    ...overrides,
  };
}
