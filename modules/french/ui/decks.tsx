import type { ModuleInvoke } from "@tidelog-cadence/module-api";
import { Button, Card, Label } from "@tidelog-cadence/ui-kit";
import { useCallback, useEffect, useId, useState } from "react";
import {
  type ImportReport,
  type Mode,
  type Overview,
  type ParseError,
  problem,
  today,
} from "./api.ts";
import type { Text } from "./text.ts";

const FIELD =
  "rounded-base border-2 border-field bg-bg p-3 font-body text-body text-text outline-none focus-visible:outline-3 focus-visible:outline-focus";

interface DecksProps {
  readonly invoke: ModuleInvoke;
  readonly text: Text;
  readonly onStart: (deck: string | null, mode: Mode) => void;
}

function Problems({ errors }: { readonly errors: readonly ParseError[] }) {
  return (
    <ul className="m-0 flex list-none flex-col gap-1 p-0">
      {errors.map((error) => (
        <li
          key={`${error.file}:${error.line}:${error.message}`}
          className="font-mono text-caption text-alert"
        >
          {problem(error)}
        </li>
      ))}
    </ul>
  );
}

export function Decks({ invoke, text, onStart }: DecksProps) {
  const nameId = useId();
  const markdownId = useId();
  const fileId = useId();
  const [overview, setOverview] = useState<Overview | null>(null);
  const [fileName, setFileName] = useState("");
  const [markdown, setMarkdown] = useState("");
  const [report, setReport] = useState<ImportReport | null>(null);
  const [failure, setFailure] = useState("");
  const refresh = useCallback(async () => {
    try {
      setOverview(await invoke<Overview>("list_decks", { today: today() }));
    } catch (error) {
      setFailure(String(error));
    }
  }, [invoke]);
  useEffect(() => {
    void refresh();
  }, [refresh]);
  const submit = async () => {
    if (fileName.trim() === "" || markdown.trim() === "") {
      return;
    }
    setFailure("");
    try {
      setReport(await invoke<ImportReport>("import_deck", { fileName, text: markdown }));
      setFileName("");
      setMarkdown("");
    } catch (error) {
      setReport(null);
      setFailure(String(error));
    }
    await refresh();
  };
  const remove = async (deck: string) => {
    try {
      await invoke("delete_deck", { deck });
    } catch (error) {
      setFailure(String(error));
    }
    await refresh();
  };
  const pick = async (file: File | undefined) => {
    if (file !== undefined) {
      setMarkdown(await file.text());
      setFileName(file.name);
    }
  };
  const decks = overview?.decks ?? [];
  return (
    <div className="grid min-h-0 flex-1 grid-cols-[minmax(0,1fr)_minmax(0,1fr)] items-start gap-6">
      <Card title={text.decks}>
        {overview === null ? null : (
          <div className="flex flex-wrap items-center gap-4">
            <Label tone="soft">{text.newToday(overview.newToday, overview.newLimit)}</Label>
            <Label tone="soft">{text.tomorrow(overview.dueTomorrow)}</Label>
            <div className="ml-auto flex gap-2">
              <Button
                kind="primary"
                disabled={decks.every((deck) => deck.due + deck.newCards === 0)}
                onClick={() => onStart(null, "full")}
              >
                {text.reviewAll}
              </Button>
              <Button
                kind="surface"
                disabled={decks.length === 0}
                onClick={() => onStart(null, "listen")}
              >
                {text.dictateAll}
              </Button>
            </div>
          </div>
        )}
        {decks.length === 0 ? (
          <p className="m-0 font-body text-body text-text-muted">{text.empty}</p>
        ) : (
          <ul className="m-0 flex list-none flex-col gap-2 p-0">
            {decks.map((deck) => (
              <li
                key={deck.name}
                aria-label={deck.name}
                className="flex items-center gap-4 rounded-base border-2 border-transparent bg-surface px-4 py-3"
              >
                <div className="flex min-w-0 flex-1 flex-col gap-1">
                  <span className="truncate font-display text-heading font-bold uppercase tracking-display text-text">
                    {deck.name}
                  </span>
                  <span className="font-body text-caption text-text-soft">
                    {text.contents(deck.words, deck.phrases)}
                  </span>
                  <div className="flex flex-wrap gap-3 font-mono text-caption tabular-nums">
                    <span className="text-accent-text">{text.due(deck.due)}</span>
                    <span className="text-text-soft">{text.fresh(deck.newCards)}</span>
                    <span className="text-text-soft">{text.toDictate(deck.listen)}</span>
                    <span className="text-text-muted">{text.minutes(deck.minutes)}</span>
                  </div>
                </div>
                <Button
                  kind="primary"
                  aria-label={`${text.review} ${deck.name}`}
                  disabled={deck.due + deck.newCards === 0}
                  onClick={() => onStart(deck.name, "full")}
                >
                  {text.review}
                </Button>
                <Button
                  kind="surface"
                  aria-label={`${text.dictation} ${deck.name}`}
                  onClick={() => onStart(deck.name, "listen")}
                >
                  {text.dictation}
                </Button>
                <Button
                  kind="outline"
                  aria-label={`${text.remove} ${deck.name}`}
                  onClick={() => void remove(deck.name)}
                >
                  {text.remove}
                </Button>
              </li>
            ))}
          </ul>
        )}
        {overview === null || overview.unplayable === 0 ? null : (
          <Label tone="soft">{text.unplayable(overview.unplayable)}</Label>
        )}
        {overview === null || overview.errors.length === 0 ? null : (
          <>
            <Label tone="alert">{text.problems}</Label>
            <Problems errors={overview.errors} />
          </>
        )}
      </Card>
      <Card title={text.importTitle}>
        <label htmlFor={nameId}>
          <Label>{text.fileName}</Label>
        </label>
        <input
          id={nameId}
          value={fileName}
          onChange={(event) => setFileName(event.target.value)}
          className={FIELD}
        />
        <label htmlFor={markdownId}>
          <Label>{text.markdown}</Label>
        </label>
        <textarea
          id={markdownId}
          value={markdown}
          rows={10}
          onChange={(event) => setMarkdown(event.target.value)}
          className={`min-h-48 resize-y ${FIELD}`}
        />
        <label htmlFor={fileId}>
          <Label>{text.file}</Label>
        </label>
        <input
          id={fileId}
          type="file"
          accept=".md,text/markdown"
          onChange={(event) => void pick(event.target.files?.[0])}
          className="font-body text-body text-text-soft"
        />
        <div className="flex items-center gap-3">
          <Button kind="primary" onClick={() => void submit()}>
            {text.importAction}
          </Button>
        </div>
        {report === null ? null : (
          <>
            <p className="m-0 font-body text-body text-ok">
              {text.imported(report.notes, report.cards, report.deck)}
            </p>
            <Problems errors={report.errors} />
          </>
        )}
        {failure === "" ? null : <p className="m-0 font-body text-body text-alert">{failure}</p>}
      </Card>
    </div>
  );
}
