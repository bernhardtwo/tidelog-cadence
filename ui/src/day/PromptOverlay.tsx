import type { Locale } from "@tidelog-cadence/module-api";
import { Button, formatClock, Label } from "@tidelog-cadence/ui-kit";
import { useEffect, useState } from "react";
import { type MessageKey, translate } from "../i18n.ts";
import type { DayAction } from "./backend.ts";
import { PHASE_LABEL } from "./phase.ts";
import type { PromptKind, PromptView } from "./view.ts";

export interface PromptOverlayProps {
  readonly prompt: PromptView;
  readonly locale: Locale;
  readonly onAction: (action: DayAction) => void;
}

const TITLE: Record<PromptKind, MessageKey> = {
  blockStart: "promptBlockStart",
  break: "promptBreak",
  blockDone: "promptBlockDone",
  unconfirmed: "promptUnconfirmed",
};

export function PromptOverlay({ prompt, locale, onAction }: PromptOverlayProps) {
  const [reps, setReps] = useState(prompt.defaultReps);
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        event.preventDefault();
        onAction({ kind: "dismissPrompt" });
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onAction]);
  const dismiss = () => onAction({ kind: "dismissPrompt" });
  return (
    <div
      role="alertdialog"
      aria-modal="true"
      aria-labelledby="prompt-title"
      className="fixed inset-0 z-10 flex flex-col items-center justify-center gap-6 bg-bg p-10"
    >
      <Label tone="accent">{translate(locale, TITLE[prompt.kind])}</Label>
      <h1
        id="prompt-title"
        className="m-0 text-center font-display font-bold text-timer uppercase leading-display tracking-display"
      >
        {prompt.kind === "break" && prompt.phase !== null
          ? translate(locale, PHASE_LABEL[prompt.phase])
          : prompt.name}
      </h1>
      <p className="m-0 font-mono text-title tabular-nums text-text-soft">
        {`${formatClock(prompt.start)} - ${formatClock(prompt.end)}`}
      </p>
      {prompt.pushups ? (
        <div className="flex flex-col items-center gap-4 rounded-base border-2 border-line p-6">
          <span className="font-display font-bold text-display uppercase tracking-display text-accent-text">
            {translate(locale, "dropAndGive", { reps })}
          </span>
          <div className="flex items-center gap-3">
            <Button kind="outline" onClick={() => setReps((value) => Math.max(1, value - 5))}>
              -5
            </Button>
            <Button kind="outline" onClick={() => setReps((value) => value + 5)}>
              +5
            </Button>
            <Button kind="primary" onClick={() => onAction({ kind: "logPushups", reps })}>
              {translate(locale, "logSet")}
            </Button>
          </div>
        </div>
      ) : null}
      <div className="flex items-center gap-3">
        {prompt.kind === "blockStart" ? (
          <>
            <Button size="large" kind="primary" onClick={() => onAction({ kind: "start" })}>
              {translate(locale, "start")}
            </Button>
            {prompt.snoozable ? (
              <Button
                size="large"
                onClick={() => onAction({ kind: "snooze", index: prompt.index })}
              >
                {translate(locale, "snooze")}
              </Button>
            ) : null}
          </>
        ) : prompt.kind === "unconfirmed" ? (
          <>
            <Button
              size="large"
              kind="primary"
              onClick={() => onAction({ kind: "confirm", index: prompt.index, happened: true })}
            >
              {translate(locale, "yes")}
            </Button>
            <Button
              size="large"
              onClick={() => onAction({ kind: "confirm", index: prompt.index, happened: false })}
            >
              {translate(locale, "no")}
            </Button>
          </>
        ) : prompt.kind === "break" ? (
          <>
            <Button size="large" kind="light" onClick={dismiss}>
              {translate(locale, "continue")}
            </Button>
            <Button size="large" onClick={() => onAction({ kind: "skipPhase" })}>
              {translate(locale, "skipBreak")}
            </Button>
          </>
        ) : (
          <Button size="large" kind="light" onClick={dismiss}>
            {translate(locale, "continue")}
          </Button>
        )}
      </div>
      <Label>{translate(locale, "dismissHint")}</Label>
    </div>
  );
}
