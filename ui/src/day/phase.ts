import type { MessageKey } from "../i18n.ts";
import type { PhaseName } from "./view.ts";

export const PHASE_LABEL: Record<PhaseName, MessageKey> = {
  focus: "phaseFocus",
  shortBreak: "phaseShortBreak",
  longBreak: "phaseLongBreak",
};
