import type { Scheme } from "@tidelog-cadence/tokens";
import type { LanguageSetting } from "../i18n.ts";

export interface AccentSetting {
  readonly preset: string;
  readonly colors: readonly string[];
  readonly angle: number;
}

export interface AppSettings {
  readonly startMinimized: boolean;
  readonly sound: "default" | "soft" | "silent";
  readonly maxSnoozes: number;
  readonly warnDayNoLongerFits: boolean;
  readonly defaultReps: number;
  readonly language: LanguageSetting;
  readonly appearance: { readonly accent: AccentSetting; readonly scheme: Scheme };
}

export interface AppInfo {
  readonly version: string;
  readonly sponsorsUrl: string | null;
}
