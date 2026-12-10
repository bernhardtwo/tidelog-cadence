import type { Locale } from "@tidelog-cadence/module-api";
import { Button, Card, cx, FOCUS_RING, Label } from "@tidelog-cadence/ui-kit";
import { useState } from "react";
import { ChoiceField, NumberField, TextField, ToggleField } from "../forms/fields.tsx";
import { type MessageKey, translate } from "../i18n.ts";
import {
  addBlock,
  copyMondayToWeekdays,
  makeFreeDay,
  moveBlock,
  planDay,
  removeBlock,
  replaceBlock,
  updateDay,
} from "./edit.ts";
import {
  type EditableTemplate,
  type PomodoroPlan,
  type TemplateBlock,
  type TemplateIssue,
  WEEKDAYS,
  type Weekday,
} from "./model.ts";
import { RoutineTransfer, type RoutineTransferActions } from "./RoutineTransfer.tsx";
import { countsAsWork } from "./work.ts";

export interface TemplatesScreenProps {
  readonly locale: Locale;
  readonly saved: EditableTemplate;
  readonly onSave: (template: EditableTemplate) => Promise<readonly TemplateIssue[]>;
  readonly transfer?: {
    readonly actions: RoutineTransferActions;
    readonly onImported: () => void;
  };
}

const KINDS: readonly { readonly value: TemplateBlock["kind"]; readonly key: MessageKey }[] = [
  { value: "anchored", key: "kindAnchored" },
  { value: "flexible", key: "kindFlexible" },
  { value: "soft", key: "kindSoft" },
];

const DEFAULT_POMODORO: PomodoroPlan = {
  focus: 25,
  shortBreak: 5,
  longBreak: 15,
  longBreakEvery: 4,
};

function BlockForm({
  locale,
  template,
  block,
  onChange,
}: {
  readonly locale: Locale;
  readonly template: EditableTemplate;
  readonly block: TemplateBlock;
  readonly onChange: (block: TemplateBlock) => void;
}) {
  const t = (key: MessageKey) => translate(locale, key);
  const { start, pomodoro, ...rest } = block;
  const plan = pomodoro ?? null;
  return (
    <div className="flex flex-col gap-3">
      <ChoiceField
        label={t("activity")}
        value={block.activity}
        options={template.activities.map((activity) => ({
          value: activity.id,
          label: activity.name,
        }))}
        onChange={(activity) => onChange({ ...block, activity })}
      />
      <ChoiceField
        label={t("timing")}
        value={block.kind}
        options={KINDS.map((kind) => ({ value: kind.value, label: t(kind.key) }))}
        onChange={(kind) => onChange({ ...block, kind })}
      />
      {block.kind === "flexible" ? null : (
        <TextField
          label={t("startTime")}
          value={start ?? ""}
          placeholder="09:00"
          onCommit={(value) => onChange(value === "" ? rest : { ...block, start: value })}
        />
      )}
      <NumberField
        label={t("durationMinutes")}
        value={block.duration ?? 0}
        min={0}
        max={1440}
        onCommit={(duration) => {
          const { duration: _, ...withoutDuration } = block;
          onChange(duration === 0 ? withoutDuration : { ...block, duration });
        }}
      />
      <ToggleField
        label={t("pomodoros")}
        checked={plan !== null}
        onChange={(on) => {
          const { pomodoro: _, ...withoutPomodoro } = block;
          onChange(on ? { ...block, pomodoro: DEFAULT_POMODORO } : withoutPomodoro);
        }}
      />
      {plan === null ? null : (
        <>
          <NumberField
            label={t("focusMinutes")}
            value={plan.focus}
            min={1}
            max={240}
            onCommit={(focus) => onChange({ ...block, pomodoro: { ...plan, focus } })}
          />
          <NumberField
            label={t("shortBreakMinutes")}
            value={plan.shortBreak}
            min={1}
            max={60}
            onCommit={(shortBreak) => onChange({ ...block, pomodoro: { ...plan, shortBreak } })}
          />
          <NumberField
            label={t("longBreakMinutes")}
            value={plan.longBreak}
            min={1}
            max={120}
            onCommit={(longBreak) => onChange({ ...block, pomodoro: { ...plan, longBreak } })}
          />
          <NumberField
            label={t("longBreakEvery")}
            value={plan.longBreakEvery}
            min={0}
            max={12}
            onCommit={(longBreakEvery) =>
              onChange({ ...block, pomodoro: { ...plan, longBreakEvery } })
            }
          />
          <ToggleField
            label={t("pushupsOnBreak")}
            checked={block.pushupsOnBreak === true}
            onChange={(pushupsOnBreak) => onChange({ ...block, pushupsOnBreak })}
          />
        </>
      )}
      <ToggleField
        label={t("fullscreenAlarm")}
        checked={block.fullscreenAlarm !== false}
        onChange={(fullscreenAlarm) => onChange({ ...block, fullscreenAlarm })}
      />
    </div>
  );
}

export function TemplatesScreen({ locale, saved, onSave, transfer }: TemplatesScreenProps) {
  const t = (key: MessageKey, values?: Record<string, string | number>) =>
    translate(locale, key, values);
  const [draft, setDraft] = useState(saved);
  const [base, setBase] = useState(saved);
  if (saved !== base && (draft === base || draft === saved)) {
    setBase(saved);
    setDraft(saved);
  }
  const stale = saved !== base;
  const [confirming, setConfirming] = useState(false);
  const [weekday, setWeekday] = useState<Weekday>("mon");
  const [selected, setSelected] = useState<number | null>(0);
  const [issues, setIssues] = useState<readonly TemplateIssue[] | null>(null);
  const day = draft.days[weekday];
  const block = selected === null ? undefined : day?.blocks[selected];
  const activityOf = (id: string) => draft.activities.find((activity) => activity.id === id);
  const name = (id: string) => activityOf(id)?.name ?? id;
  const dirty = draft !== base;
  const edit = (next: EditableTemplate) => {
    setDraft(next);
    setIssues(null);
  };
  const save = () => {
    setConfirming(false);
    void onSave(draft).then(setIssues);
  };
  const loadNew = () => {
    setConfirming(false);
    setBase(saved);
    edit(saved);
  };
  return (
    <div className="flex min-h-0 flex-1 flex-col gap-4">
      <div className="flex items-center gap-2">
        {WEEKDAYS.map((key) => (
          <button
            key={key}
            type="button"
            aria-pressed={key === weekday}
            onClick={() => {
              setWeekday(key);
              setSelected(0);
            }}
            className={cx(
              "h-9 min-w-14 cursor-pointer rounded-base border-2 px-3 font-display font-semibold text-body uppercase transition-colors",
              FOCUS_RING,
              key === weekday
                ? "border-accent bg-accent text-on-accent"
                : "border-field bg-transparent text-text hover:border-text",
              draft.days[key] === null && key !== weekday && "border-dotted text-text-muted",
            )}
          >
            {t(key)}
          </button>
        ))}
        <span className="ml-auto flex items-center gap-3">
          {issues === null ? null : issues.length === 0 ? (
            <Label tone="accent">{t("saved")}</Label>
          ) : (
            <Label tone="alert">{t("templateProblems", { count: issues.length })}</Label>
          )}
          <Button
            kind="outline"
            disabled={!dirty}
            onClick={() => {
              setBase(saved);
              setConfirming(false);
              edit(saved);
            }}
          >
            {t("revert")}
          </Button>
          <Button
            kind="primary"
            disabled={!dirty}
            onClick={() => (stale ? setConfirming(true) : save())}
          >
            {t("save")}
          </Button>
        </span>
      </div>
      {stale ? (
        <div
          role="alert"
          className="flex flex-wrap items-center gap-3 rounded-base border-2 border-alert px-4 py-3"
        >
          <Label tone="alert">
            {t(confirming ? "templateOverwriteConfirm" : "templateChangedOutside")}
          </Label>
          <span className="ml-auto flex gap-3">
            {confirming ? (
              <>
                <Button kind="primary" onClick={save}>
                  {t("templateOverwrite")}
                </Button>
                <Button onClick={() => setConfirming(false)}>{t("importCancel")}</Button>
              </>
            ) : (
              <>
                <Button onClick={loadNew}>{t("templateLoadNew")}</Button>
                <Button kind="outline" onClick={() => setConfirming(true)}>
                  {t("templateSaveMine")}
                </Button>
              </>
            )}
          </span>
        </div>
      ) : null}
      {transfer === undefined ? null : (
        <RoutineTransfer
          locale={locale}
          disabled={dirty}
          actions={transfer.actions}
          onImported={transfer.onImported}
        />
      )}
      {issues !== null && issues.length > 0 ? (
        <ul className="m-0 flex list-none flex-col gap-1 p-0">
          {issues.map((issue) => (
            <li key={`${issue.location}-${issue.message}`}>
              <Label tone="alert">{`${issue.location}: ${issue.message}`}</Label>
            </li>
          ))}
        </ul>
      ) : null}
      {day === null ? (
        <Card>
          <span className="font-display font-bold text-display uppercase tracking-display text-text-muted">
            {t("freeDay")}
          </span>
          <div>
            <Button kind="primary" onClick={() => edit(planDay(draft, weekday))}>
              {t("planDay")}
            </Button>
          </div>
        </Card>
      ) : (
        <div className="grid min-h-0 flex-1 grid-cols-[1fr_420px] gap-6">
          <div className="flex min-h-0 flex-col gap-3">
            <div className="flex items-center gap-4">
              <TextField
                label={t("dayStart")}
                value={day.dayStart}
                onCommit={(dayStart) => edit(updateDay(draft, weekday, { dayStart }))}
              />
              <TextField
                label={t("dayCutoff")}
                value={day.dayCutoff}
                onCommit={(dayCutoff) => edit(updateDay(draft, weekday, { dayCutoff }))}
              />
            </div>
            <ol className="m-0 flex min-h-0 list-none flex-col gap-2 overflow-y-auto p-0">
              {day.blocks
                .map((item, index) => ({ item, index, id: `block-${index}` }))
                .map(({ item, index, id }) => (
                  <li key={id}>
                    <button
                      type="button"
                      aria-pressed={index === selected}
                      onClick={() => setSelected(index)}
                      className={cx(
                        "flex w-full cursor-pointer items-center gap-4 rounded-base border-2 px-4 py-3 text-left text-text transition-colors",
                        FOCUS_RING,
                        countsAsWork(activityOf(item.activity))
                          ? "bg-surface"
                          : "border-dotted bg-transparent",
                        index === selected
                          ? "border-text"
                          : countsAsWork(activityOf(item.activity))
                            ? "border-transparent hover:border-line"
                            : "border-field",
                      )}
                    >
                      <span className="font-display font-bold text-heading uppercase tracking-display">
                        {name(item.activity)}
                      </span>
                      <span className="ml-auto font-mono text-label tabular-nums tracking-mono text-text-soft">
                        {[
                          item.start,
                          item.duration === undefined ? null : `${item.duration} min`,
                          item.pomodoro === undefined
                            ? null
                            : item.pomodoro.count === undefined
                              ? t("pomodoros")
                              : t("pomodoroCount", { count: item.pomodoro.count }),
                        ]
                          .filter((part) => part !== null && part !== undefined)
                          .join(" · ")}
                      </span>
                    </button>
                  </li>
                ))}
            </ol>
            <div className="flex flex-wrap gap-3">
              <Button
                onClick={() => {
                  edit(addBlock(draft, weekday));
                  setSelected(day.blocks.length);
                }}
              >
                {t("addBlock")}
              </Button>
              <Button kind="outline" onClick={() => edit(makeFreeDay(draft, weekday))}>
                {t("makeFreeDay")}
              </Button>
              {weekday === "mon" ? (
                <Button kind="outline" onClick={() => edit(copyMondayToWeekdays(draft))}>
                  {t("copyMonday")}
                </Button>
              ) : null}
            </div>
          </div>
          <Card title={block === undefined ? t("noBlockSelected") : name(block.activity)}>
            {block === undefined || selected === null ? null : (
              <>
                <BlockForm
                  locale={locale}
                  template={draft}
                  block={block}
                  onChange={(next) => edit(replaceBlock(draft, weekday, selected, next))}
                />
                <div className="flex gap-3">
                  <Button
                    kind="outline"
                    disabled={selected === 0}
                    onClick={() => {
                      edit(moveBlock(draft, weekday, selected, -1));
                      setSelected(selected - 1);
                    }}
                  >
                    {t("moveUp")}
                  </Button>
                  <Button
                    kind="outline"
                    disabled={selected === day.blocks.length - 1}
                    onClick={() => {
                      edit(moveBlock(draft, weekday, selected, 1));
                      setSelected(selected + 1);
                    }}
                  >
                    {t("moveDown")}
                  </Button>
                  <Button
                    kind="outline"
                    className="ml-auto text-alert"
                    onClick={() => {
                      edit(removeBlock(draft, weekday, selected));
                      setSelected(null);
                    }}
                  >
                    {t("deleteBlock")}
                  </Button>
                </div>
              </>
            )}
          </Card>
        </div>
      )}
    </div>
  );
}
