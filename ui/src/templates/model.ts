export const WEEKDAYS = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"] as const;
export type Weekday = (typeof WEEKDAYS)[number];

export interface PomodoroPlan {
  readonly focus: number;
  readonly shortBreak: number;
  readonly longBreak: number;
  readonly longBreakEvery: number;
  readonly count?: number;
}

export interface TemplateBlock {
  readonly activity: string;
  readonly kind: "anchored" | "flexible" | "soft";
  readonly start?: string;
  readonly duration?: number;
  readonly pomodoro?: PomodoroPlan;
  readonly pushupsOnBreak?: boolean;
  readonly fullscreenAlarm?: boolean;
  readonly mode?: "plain" | "study" | "review";
}

export interface DayTemplate {
  readonly dayStart: string;
  readonly dayCutoff: string;
  readonly blocks: readonly TemplateBlock[];
}

export interface TemplateActivity {
  readonly id: string;
  readonly name: string;
  readonly color: string;
  readonly category?: "work" | "meal" | "rest" | "personal";
}

export interface EditableTemplate {
  readonly activities: readonly TemplateActivity[];
  readonly days: Readonly<Record<Weekday, DayTemplate | null>>;
}

export interface TemplateIssue {
  readonly location: string;
  readonly message: string;
}

export interface RoutineSummary {
  readonly id: string;
  readonly name: string;
  readonly days: readonly Weekday[];
  readonly blocks: number;
}

export interface ImportPreview {
  readonly fileName: string;
  readonly routines: readonly RoutineSummary[];
  readonly replacedDays: readonly Weekday[];
  readonly newActivities: readonly string[];
  readonly issues: readonly TemplateIssue[];
}
