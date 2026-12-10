import { invoke } from "@tauri-apps/api/core";
import type { DayView } from "./view.ts";

export type DayAction =
  | { readonly kind: "start" }
  | { readonly kind: "pause" }
  | { readonly kind: "resume" }
  | { readonly kind: "skip" }
  | { readonly kind: "skipPhase" }
  | { readonly kind: "postpone" }
  | { readonly kind: "extend"; readonly minutes: number }
  | { readonly kind: "finish" }
  | { readonly kind: "confirm"; readonly index: number; readonly happened: boolean }
  | { readonly kind: "restore"; readonly index: number }
  | { readonly kind: "snooze"; readonly index: number }
  | { readonly kind: "logPushups"; readonly reps: number }
  | { readonly kind: "dismissPrompt" };

export const getDay = () => invoke<DayView>("day_view");

export const act = (action: DayAction) => invoke<DayView>("day_act", { action });
