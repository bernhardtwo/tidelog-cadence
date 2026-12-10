export type BlockStateName =
  | "done"
  | "active"
  | "upcoming"
  | "skipped"
  | "doesNotFit"
  | "unconfirmed";
export type PhaseName = "focus" | "shortBreak" | "longBreak";
export type PromptKind = "blockStart" | "break" | "blockDone" | "unconfirmed";

export interface BlockView {
  readonly index: number;
  readonly name: string;
  readonly activityId: string;
  readonly kind: "anchored" | "flexible" | "soft";
  readonly mode: "plain" | "study" | "review";
  readonly start: number;
  readonly end: number;
  readonly durationMinutes: number;
  readonly state: BlockStateName;
  readonly current: boolean;
  readonly overrunsCutoff: boolean;
  readonly pomodoroCount: number;
  readonly canRestore: boolean;
  readonly skippedAt: number | null;
  readonly workedMinutes: number;
  readonly pushups: boolean;
  readonly work: boolean;
}

export interface PomodoroView {
  readonly index: number;
  readonly total: number;
  readonly phase: PhaseName;
  readonly phaseSeconds: number;
  readonly remainingSeconds: number;
  readonly done: number;
  readonly onBreak: boolean;
  readonly nextBreakAt: number | null;
}

export interface CurrentView {
  readonly index: number;
  readonly name: string;
  readonly start: number;
  readonly end: number;
  readonly running: boolean;
  readonly paused: boolean;
  readonly remainingSeconds: number;
  readonly pomodoro: PomodoroView | null;
}

export interface PromptView {
  readonly kind: PromptKind;
  readonly index: number;
  readonly name: string;
  readonly start: number;
  readonly end: number;
  readonly phase: PhaseName | null;
  readonly pushups: boolean;
  readonly defaultReps: number;
  readonly snoozable: boolean;
}

export interface DayActions {
  readonly canStart: boolean;
  readonly canPause: boolean;
  readonly canResume: boolean;
  readonly canSkip: boolean;
  readonly canPostpone: boolean;
  readonly canFinish: boolean;
  readonly canExtend: boolean;
  readonly canSkipPhase: boolean;
}

export interface DayView {
  readonly date: string;
  readonly weekday: "mon" | "tue" | "wed" | "thu" | "fri" | "sat" | "sun";
  readonly now: number;
  readonly freeDay: boolean;
  readonly templateError: string | null;
  readonly storageError: string | null;
  readonly blocks: readonly BlockView[];
  readonly current: CurrentView | null;
  readonly actions: DayActions;
  readonly summary: {
    readonly doneMinutes: number;
    readonly targetMinutes: number;
    readonly pushupsToday: number;
  };
  readonly doesNotFit: boolean;
  readonly prompt: PromptView | null;
}
