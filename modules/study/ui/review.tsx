import type { Locale, ModuleInvoke } from "@tidelog-cadence/module-api";
import { Button, Card, cx, Label } from "@tidelog-cadence/ui-kit";
import {
  type ReactNode,
  useCallback,
  useEffect,
  useEffectEvent,
  useId,
  useRef,
  useState,
} from "react";
import { type CardView, GAP, type Graded, type Revealed, today } from "./api.ts";
import { formatInterval } from "./interval.ts";
import type { Text } from "./text.ts";

interface ReviewProps {
  readonly invoke: ModuleInvoke;
  readonly text: Text;
  readonly locale: Locale;
  readonly deck: string | null;
  readonly onBack: () => void;
}

const RATINGS = [1, 2, 3, 4] as const;

function Cloze({ prompt, blank }: { readonly prompt: string; readonly blank: string }) {
  const nodes: ReactNode[] = [];
  let rest = prompt;
  let offset = 0;
  for (let at = rest.indexOf(GAP); at >= 0; at = rest.indexOf(GAP)) {
    nodes.push(rest.slice(0, at));
    nodes.push(
      <span
        key={offset + at}
        role="img"
        aria-label={blank}
        className="mx-1 inline-block min-w-24 border-b-4 border-accent align-baseline"
      >
        {"\u00a0"}
      </span>,
    );
    offset += at + GAP.length;
    rest = rest.slice(at + GAP.length);
  }
  nodes.push(rest);
  return <>{nodes}</>;
}

export function Review({ invoke, text, locale, deck, onBack }: ReviewProps) {
  const answerId = useId();
  const [card, setCard] = useState<CardView | null | undefined>(undefined);
  const [revealed, setRevealed] = useState<Revealed | null>(null);
  const [typed, setTyped] = useState("");
  const [logs, setLogs] = useState<readonly number[]>([]);
  const [failure, setFailure] = useState("");
  const shownAt = useRef(Date.now());
  const busy = useRef(false);

  const next = useCallback(async () => {
    const view = await invoke<CardView | null>("next_card", { deck, today: today() });
    setCard(view);
    setRevealed(null);
    setTyped("");
    shownAt.current = Date.now();
  }, [invoke, deck]);

  const run = useCallback(async (work: () => Promise<void>) => {
    if (busy.current) {
      return;
    }
    busy.current = true;
    try {
      setFailure("");
      await work();
    } catch (error) {
      setFailure(String(error));
    } finally {
      busy.current = false;
    }
  }, []);

  useEffect(() => {
    void run(next);
  }, [run, next]);

  const reveal = useCallback(async () => {
    if (card === null || card === undefined || revealed !== null) {
      return;
    }
    await run(async () => {
      setRevealed(
        await invoke<Revealed>("reveal_card", {
          id: card.id,
          typed: card.kind === "typein" ? typed : null,
        }),
      );
    });
  }, [card, revealed, typed, invoke, run]);

  const grade = useCallback(
    async (rating: number) => {
      if (card === null || card === undefined || revealed === null) {
        return;
      }
      await run(async () => {
        const graded = await invoke<Graded>("grade_card", {
          id: card.id,
          rating,
          elapsedMs: Date.now() - shownAt.current,
        });
        setLogs((current) => [...current, graded.log]);
        await next();
      });
    },
    [card, revealed, invoke, run, next],
  );

  const undo = async () => {
    const log = logs.at(-1);
    if (log === undefined) {
      return;
    }
    await run(async () => {
      await invoke("undo_grade", { log });
      setLogs((current) => current.slice(0, -1));
      await next();
    });
  };

  const onKey = useEffectEvent((event: KeyboardEvent) => {
    if (event.target instanceof HTMLInputElement || event.target instanceof HTMLTextAreaElement) {
      return;
    }
    if (event.key === " " || event.key === "Enter") {
      if (revealed === null) {
        event.preventDefault();
        void reveal();
      }
      return;
    }
    const rating = RATINGS.find((value) => String(value) === event.key);
    if (rating !== undefined && revealed !== null) {
      event.preventDefault();
      void grade(rating);
    }
  });

  useEffect(() => {
    const listener = (event: KeyboardEvent) => onKey(event);
    window.addEventListener("keydown", listener);
    return () => window.removeEventListener("keydown", listener);
  }, []);

  const header = (
    <div className="flex items-center gap-4">
      <Button kind="outline" onClick={onBack}>
        {text.back}
      </Button>
      {card ? <Label tone="accent">{card.deck}</Label> : null}
      {card?.isNew ? <Label tone="alert">{text.newCard}</Label> : null}
      {card ? <Label className="ml-auto">{text.left(card.left)}</Label> : null}
      <Button
        className={card ? undefined : "ml-auto"}
        kind="surface"
        disabled={logs.length === 0}
        onClick={() => void undo()}
      >
        {text.undo}
      </Button>
    </div>
  );

  if (card === undefined) {
    return <div className="flex min-h-0 flex-1 flex-col gap-6">{header}</div>;
  }

  if (card === null) {
    return (
      <div className="flex min-h-0 flex-1 flex-col gap-6">
        {header}
        <Card title={text.done}>
          <p className="m-0 font-body text-body text-text-soft">{text.doneHint}</p>
        </Card>
        {failure === "" ? null : <p className="m-0 font-body text-body text-alert">{failure}</p>}
      </div>
    );
  }

  const typein = card.kind === "typein";
  return (
    <div className="flex min-h-0 flex-1 flex-col gap-6">
      {header}
      <section className="flex flex-1 flex-col gap-6 rounded-base border-2 border-line p-8 text-text">
        <Label>{text.kinds[card.kind]}</Label>
        <p className="m-0 whitespace-pre-wrap font-display text-display font-bold leading-tight text-text">
          {card.kind === "cloze" && revealed === null ? (
            <Cloze prompt={card.prompt} blank={text.blank} />
          ) : card.kind === "cloze" && revealed !== null ? (
            revealed.full
          ) : (
            card.prompt
          )}
        </p>
        {typein ? (
          <div className="flex flex-col gap-2">
            <label htmlFor={answerId}>
              <Label>{text.answer}</Label>
            </label>
            <input
              id={answerId}
              value={typed}
              placeholder={text.placeholder}
              disabled={revealed !== null}
              onChange={(event) => setTyped(event.target.value)}
              onKeyDown={(event) => {
                if (event.key === "Enter") {
                  event.preventDefault();
                  void reveal();
                }
              }}
              className="rounded-base border-2 border-field bg-bg p-3 font-mono text-heading text-text outline-none focus-visible:outline-3 focus-visible:outline-focus"
            />
          </div>
        ) : null}
        {revealed === null ? null : (
          <div className="flex flex-col gap-3 border-t-2 border-line pt-6">
            {typein ? (
              <>
                <span
                  className={cx(
                    "font-display text-heading font-bold uppercase tracking-display",
                    revealed.correct ? "text-ok" : "text-alert",
                  )}
                >
                  {revealed.correct ? text.right : text.wrong}
                </span>
                <div className="grid grid-cols-2 gap-4">
                  <div className="flex flex-col gap-1">
                    <Label>{text.yours}</Label>
                    <span className="font-mono text-heading text-text-soft">{typed}</span>
                  </div>
                  <div className="flex flex-col gap-1">
                    <Label>{text.expected}</Label>
                    <span className="font-mono text-heading text-text">{revealed.answer}</span>
                  </div>
                </div>
              </>
            ) : (
              <p className="m-0 whitespace-pre-wrap font-body text-heading text-text">
                {revealed.answer}
              </p>
            )}
          </div>
        )}
      </section>
      {revealed === null ? (
        <Button kind="primary" size="large" onClick={() => void reveal()}>
          {text.show}
        </Button>
      ) : (
        <div className="flex flex-col gap-2">
          <div className="grid grid-cols-4 gap-3">
            {RATINGS.map((rating) => (
              <Button
                key={rating}
                kind={rating === 3 ? "primary" : "surface"}
                size="large"
                className="flex-col gap-0"
                onClick={() => void grade(rating)}
              >
                <span>{`${rating} · ${text.grades[rating - 1]}`}</span>
                <span className="font-mono text-caption tabular-nums">
                  {formatInterval(card.intervals[rating - 1] ?? 0, locale)}
                </span>
              </Button>
            ))}
          </div>
          <Label>{text.gradeHint}</Label>
        </div>
      )}
      {failure === "" ? null : <p className="m-0 font-body text-body text-alert">{failure}</p>}
    </div>
  );
}
