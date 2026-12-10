import type { Locale } from "@tidelog-cadence/module-api";
import { Button, Card, Label } from "@tidelog-cadence/ui-kit";
import { useState } from "react";
import { type MessageKey, translate } from "../i18n.ts";
import type { ImportPreview, TemplateIssue, Weekday } from "./model.ts";

export interface RoutineTransferActions {
  readonly pick: () => Promise<ImportPreview | null>;
  readonly confirm: () => Promise<readonly TemplateIssue[]>;
  readonly cancel: () => Promise<unknown>;
  readonly export: () => Promise<string | null>;
}

export interface RoutineTransferProps {
  readonly locale: Locale;
  readonly disabled: boolean;
  readonly actions: RoutineTransferActions;
  readonly onImported: () => void;
}

const message = (error: unknown): string =>
  error instanceof Error ? error.message : String(error);

export function RoutineTransfer({ locale, disabled, actions, onImported }: RoutineTransferProps) {
  const t = (key: MessageKey, values?: Record<string, string | number>) =>
    translate(locale, key, values);
  const days = (list: readonly Weekday[]) =>
    list.length === 0 ? t("routineNoDays") : list.map((day) => t(day)).join(", ");
  const [preview, setPreview] = useState<ImportPreview | null>(null);
  const [issues, setIssues] = useState<readonly TemplateIssue[]>([]);
  const [status, setStatus] = useState<{
    readonly tone: "accent" | "alert";
    readonly text: string;
  } | null>(null);
  const pick = async () => {
    setStatus(null);
    try {
      const found = await actions.pick();
      setPreview(found);
      setIssues(found?.issues ?? []);
    } catch (error) {
      setPreview(null);
      setStatus({ tone: "alert", text: message(error) });
    }
  };
  const confirm = async () => {
    try {
      const found = await actions.confirm();
      if (found.length === 0) {
        setPreview(null);
        onImported();
      } else {
        setIssues(found);
      }
    } catch (error) {
      setPreview(null);
      setStatus({ tone: "alert", text: message(error) });
    }
  };
  const cancel = async () => {
    setPreview(null);
    await actions.cancel();
  };
  const exportAll = async () => {
    setStatus(null);
    try {
      const file = await actions.export();
      if (file !== null) {
        setStatus({ tone: "accent", text: t("exportedAs", { file }) });
      }
    } catch (error) {
      setStatus({ tone: "alert", text: message(error) });
    }
  };
  return (
    <div className="flex flex-col gap-3">
      <div className="flex flex-wrap items-center gap-3">
        <Button disabled={disabled} onClick={() => void pick()}>
          {t("importRoutine")}
        </Button>
        <Button disabled={disabled} onClick={() => void exportAll()}>
          {t("exportRoutines")}
        </Button>
        {status === null ? null : <Label tone={status.tone}>{status.text}</Label>}
      </div>
      {preview === null ? null : (
        <Card title={t("importTitle", { file: preview.fileName })}>
          <ul className="m-0 flex list-none flex-col gap-2 p-0">
            {preview.routines.map((routine) => (
              <li
                key={routine.id}
                className="flex flex-col gap-1 rounded-base border-2 border-transparent bg-surface px-4 py-3"
              >
                <span className="font-display font-bold text-heading uppercase leading-tight tracking-display">
                  {routine.name}
                </span>
                <span className="font-mono text-label tabular-nums tracking-mono text-text-soft">
                  {t("routineBlocks", { days: days(routine.days), count: routine.blocks })}
                </span>
              </li>
            ))}
          </ul>
          {preview.replacedDays.length === 0 ? null : (
            <Label tone="text">{t("importReplaces", { days: days(preview.replacedDays) })}</Label>
          )}
          {preview.newActivities.length === 0 ? null : (
            <Label tone="soft">
              {t("importNewActivities", { names: preview.newActivities.join(", ") })}
            </Label>
          )}
          {issues.length === 0 ? null : (
            <ul className="m-0 flex list-none flex-col gap-1 p-0">
              {issues.map((issue) => (
                <li key={`${issue.location}-${issue.message}`}>
                  <Label tone="alert">{`${issue.location}: ${issue.message}`}</Label>
                </li>
              ))}
            </ul>
          )}
          <div className="flex gap-3">
            <Button kind="primary" disabled={issues.length > 0} onClick={() => void confirm()}>
              {t("importConfirm")}
            </Button>
            <Button onClick={() => void cancel()}>{t("importCancel")}</Button>
          </div>
        </Card>
      )}
    </div>
  );
}
