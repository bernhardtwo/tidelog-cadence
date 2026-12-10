import type { Locale } from "@tidelog-cadence/module-api";
import { Block, Button, Card, formatClock, formatDuration, Label } from "@tidelog-cadence/ui-kit";
import { useLayoutEffect, useRef, useState } from "react";
import { translate } from "../i18n.ts";
import type { DayAction } from "./backend.ts";
import { barHeights } from "./layout.ts";
import { primaryAction } from "./present.ts";
import type { BlockView, DayView } from "./view.ts";

export interface TodayScreenProps {
  readonly day: DayView;
  readonly locale: Locale;
  readonly onAction: (action: DayAction) => void;
  readonly onFocus: () => void;
}

function useHeight<T extends HTMLElement>(): [React.RefObject<T | null>, number] {
  const ref = useRef<T>(null);
  const [height, setHeight] = useState(0);
  useLayoutEffect(() => {
    const element = ref.current;
    if (element === null) {
      return;
    }
    const observer = new ResizeObserver(([entry]) => setHeight(entry?.contentRect.height ?? 0));
    observer.observe(element);
    setHeight(element.getBoundingClientRect().height);
    return () => observer.disconnect();
  }, []);
  return [ref, height];
}

function SkippedRow({
  block,
  locale,
  onRestore,
}: {
  readonly block: BlockView;
  readonly locale: Locale;
  readonly onRestore: () => void;
}) {
  return (
    <li className="grid shrink-0 grid-cols-[80px_minmax(0,1fr)_auto] items-center gap-3 rounded-base border-2 border-alert px-4 py-3">
      <span className="font-mono font-medium tabular-nums tracking-mono text-text-muted">
        {formatClock(block.start)}
      </span>
      <span className="flex min-w-0 flex-col gap-1">
        <span className="truncate font-display font-bold text-heading uppercase leading-tight tracking-display text-text-muted line-through">
          {block.name}
        </span>
        {block.skippedAt === null ? null : (
          <Label tone="alert">
            {translate(locale, "skippedAt", { time: formatClock(block.skippedAt) })}
          </Label>
        )}
      </span>
      {block.canRestore ? (
        <Button onClick={onRestore}>{translate(locale, "restore")}</Button>
      ) : (
        <span />
      )}
    </li>
  );
}

function pomodoroLine(day: DayView, locale: Locale): string {
  const pomodoro = day.current?.pomodoro ?? null;
  if (pomodoro !== null) {
    const of = translate(locale, "pomodoroOf", { index: pomodoro.index, total: pomodoro.total });
    return pomodoro.nextBreakAt === null
      ? of
      : `${of} · ${translate(locale, "nextBreak", { time: formatClock(pomodoro.nextBreakAt) })}`;
  }
  const count = day.blocks.find((block) => block.current)?.pomodoroCount ?? 0;
  return count > 0
    ? translate(locale, "pomodoroCount", { count })
    : translate(locale, "noPomodoros");
}

function PomodoroGrid({ day }: { readonly day: DayView }) {
  const current = day.blocks.find((block) => block.current);
  const total = current?.pomodoroCount ?? 0;
  if (total === 0) {
    return null;
  }
  const done = day.current?.pomodoro?.done ?? 0;
  const running = day.current?.pomodoro?.onBreak === false ? done : -1;
  const cycles = Array.from({ length: total }, (_, at) => ({ id: `pomodoro-${at + 1}`, at }));
  return (
    <ol className="m-0 grid list-none grid-cols-12 gap-1 p-0" aria-hidden="true">
      {cycles.map(({ id, at }) => (
        <li
          key={id}
          className={
            at < done
              ? "h-3 rounded-base border-2 border-accent-text bg-accent-text"
              : at === running
                ? "h-3 rounded-base border-2 border-text bg-surface"
                : "h-3 rounded-base border-2 border-field bg-surface"
          }
        />
      ))}
    </ol>
  );
}

export function TodayScreen({ day, locale, onAction, onFocus }: TodayScreenProps) {
  const [barsRef, height] = useHeight<HTMLOListElement>();
  const heights = barHeights(day.blocks, height);
  const primary = primaryAction(day);
  const current = day.current;
  const t = (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) =>
    translate(locale, key, values);
  return (
    <div className="grid min-h-0 flex-1 grid-cols-[minmax(0,1fr)_360px] gap-6">
      <ol ref={barsRef} className="m-0 flex min-h-0 list-none flex-col gap-2 overflow-y-auto p-0">
        {day.freeDay ? (
          <li className="font-display font-bold text-timer uppercase leading-display tracking-display text-text-muted">
            {t("freeDay")}
          </li>
        ) : null}
        {day.templateError === null && day.storageError === null ? null : (
          <li>
            <Label tone="alert">{day.templateError ?? day.storageError}</Label>
          </li>
        )}
        {day.blocks.map((block, at) =>
          block.state === "skipped" ? (
            <SkippedRow
              key={block.index}
              block={block}
              locale={locale}
              onRestore={() => onAction({ kind: "restore", index: block.index })}
            />
          ) : (
            <Block
              key={block.index}
              name={block.name}
              start={block.start}
              end={block.end}
              state={block.state}
              current={block.current}
              work={block.work}
              nowLabel={t("now")}
              {...(heights[at] == null ? {} : { height: heights[at] })}
              {...(block.overrunsCutoff ? { note: t("dayDoesNotFit") } : {})}
            />
          ),
        )}
      </ol>
      <aside className="flex min-h-0 flex-col gap-4 overflow-y-auto">
        <Card title={t("now")}>
          {current === null ? null : (
            <div className="flex flex-col gap-1">
              <h2 className="m-0 font-display font-bold text-title uppercase leading-tight tracking-display text-text">
                {current.name}
              </h2>
              <p className="m-0 font-mono text-label tabular-nums tracking-mono text-text-soft">
                {`${formatClock(current.start)} - ${formatClock(current.end)}`}
              </p>
            </div>
          )}
          <PomodoroGrid day={day} />
          <p className="m-0 font-body font-medium text-body text-text">
            {pomodoroLine(day, locale)}
          </p>
          <p className="m-0 font-mono text-label tabular-nums tracking-mono text-text-muted">
            {t("doneOfTarget", {
              done: formatDuration(day.summary.doneMinutes),
              target: formatDuration(day.summary.targetMinutes),
            })}
            {" · "}
            {t("pushupsToday", { count: day.summary.pushupsToday })}
          </p>
          <div className="mt-2 flex flex-col gap-2">
            {primary === null ? null : (
              <Button
                size="large"
                kind="primary"
                onClick={() =>
                  primary === "start"
                    ? onAction({ kind: "start" })
                    : primary === "resume"
                      ? onAction({ kind: "resume" })
                      : onFocus()
                }
              >
                {t(
                  primary === "start"
                    ? "startBlock"
                    : primary === "resume"
                      ? "resume"
                      : "focusMode",
                )}
              </Button>
            )}
            <div className="grid grid-cols-2 gap-2">
              <Button
                disabled={!day.actions.canPause && !day.actions.canResume}
                onClick={() => onAction({ kind: current?.paused === true ? "resume" : "pause" })}
              >
                {t(current?.paused === true ? "resume" : "pause")}
              </Button>
              <Button disabled={!day.actions.canSkip} onClick={() => onAction({ kind: "skip" })}>
                {t("skipBlock")}
              </Button>
              <Button
                disabled={!day.actions.canPostpone}
                onClick={() => onAction({ kind: "postpone" })}
              >
                {t("postpone")}
              </Button>
              <Button
                disabled={!day.actions.canExtend}
                onClick={() => onAction({ kind: "extend", minutes: 10 })}
              >
                {t("extend")}
              </Button>
            </div>
            {day.actions.canFinish ? (
              <Button kind="outline" onClick={() => onAction({ kind: "finish" })}>
                {t("finishBlock")}
              </Button>
            ) : null}
            {current?.running !== true && !day.freeDay ? (
              <Button kind="outline" onClick={onFocus}>
                {t("focusMode")}
              </Button>
            ) : null}
          </div>
          {day.doesNotFit ? <Label tone="alert">{t("dayDoesNotFit")}</Label> : null}
        </Card>
      </aside>
    </div>
  );
}
