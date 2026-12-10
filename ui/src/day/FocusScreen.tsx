import type { Locale } from "@tidelog-cadence/module-api";
import { Button, formatClock, formatDuration, Label, Timer } from "@tidelog-cadence/ui-kit";
import { useEffect, useEffectEvent } from "react";
import { translate } from "../i18n.ts";
import type { DayAction } from "./backend.ts";
import { focusKey } from "./keys.ts";
import { PHASE_LABEL } from "./phase.ts";
import { focusClock } from "./present.ts";
import type { DayView } from "./view.ts";

export interface FocusScreenProps {
  readonly day: DayView;
  readonly locale: Locale;
  readonly onAction: (action: DayAction) => void;
  readonly onExit: () => void;
}

export function FocusScreen({ day, locale, onAction, onExit }: FocusScreenProps) {
  const onKey = useEffectEvent((event: KeyboardEvent) => {
    const action = focusKey(event.key, day);
    if (action === null) {
      return;
    }
    event.preventDefault();
    if (action === "exit") {
      onExit();
    } else {
      onAction(action);
    }
  });
  useEffect(() => {
    const listener = (event: KeyboardEvent) => onKey(event);
    window.addEventListener("keydown", listener);
    return () => window.removeEventListener("keydown", listener);
  }, []);
  const clock = focusClock(day);
  const current = day.current;
  const pomodoro = current?.pomodoro ?? null;
  const heading =
    clock === null
      ? ""
      : clock.label === "startsIn"
        ? translate(locale, "startsIn")
        : clock.phase === null
          ? (current?.name ?? "")
          : translate(locale, PHASE_LABEL[clock.phase]);
  return (
    <section className="flex flex-1 flex-col items-center justify-center gap-6">
      <span className="font-display font-bold text-title uppercase tracking-display text-accent-text">
        {heading}
      </span>
      {clock === null ? (
        <span className="font-display font-bold text-timer uppercase tracking-display text-text-muted">
          {translate(locale, "freeDay")}
        </span>
      ) : (
        <Timer seconds={clock.seconds} label={heading} className="text-accent-text" />
      )}
      {clock === null ? null : (
        <div className="h-2 w-full max-w-180 overflow-hidden rounded-pill bg-surface-muted">
          <div
            className="h-full rounded-pill bg-accent-text transition-[width]"
            style={{ width: `${Math.round(clock.progress * 100)}%` }}
          />
        </div>
      )}
      {current === null ? null : (
        <p className="m-0 font-display font-bold text-heading uppercase tracking-display">
          {pomodoro === null
            ? current.name
            : `${current.name} · ${translate(locale, "pomodoroCounter", {
                index: pomodoro.index,
                total: pomodoro.total,
              })}`}
        </p>
      )}
      {current?.running === true ? (
        <p className="m-0 font-mono text-body tabular-nums text-text-soft">
          {translate(locale, "blockEnds", {
            time: formatClock(current.end),
            left: formatDuration(Math.ceil(current.remainingSeconds / 60)),
          })}
        </p>
      ) : null}
      <div className="flex items-center gap-3">
        {pomodoro?.onBreak === true && day.actions.canSkipPhase ? (
          <Button onClick={() => onAction({ kind: "skipPhase" })}>
            {translate(locale, "skipBreak")}
          </Button>
        ) : null}
        <Button kind="outline" onClick={onExit}>
          {translate(locale, "exitFocus")}
        </Button>
      </div>
      <Label>{translate(locale, current?.paused === true ? "pausedHint" : "spaceToPause")}</Label>
    </section>
  );
}
