import type { Locale, ModuleInvoke } from "@tidelog-cadence/module-api";
import { Button, Card, Label } from "@tidelog-cadence/ui-kit";
import { useCallback, useEffect, useEffectEvent, useRef, useState } from "react";
import {
  type CardView,
  type Checked,
  type Graded,
  type Mode,
  type Preferences,
  SOUNDS,
  type Sound,
  today,
} from "./api.ts";
import { ReadCard } from "./card.tsx";
import { Dictation } from "./dictation.tsx";
import { formatInterval } from "./interval.ts";
import type { Speaker } from "./speech.ts";
import type { Text } from "./text.ts";

interface SessionProps {
  readonly invoke: ModuleInvoke;
  readonly text: Text;
  readonly locale: Locale;
  readonly deck: string | null;
  readonly mode: Mode;
  readonly preferences: Preferences;
  readonly speaker: Speaker;
  readonly onBack: () => void;
}

const RATINGS = [1, 2, 3, 4] as const;

function typing(target: EventTarget | null): boolean {
  return target instanceof HTMLInputElement || target instanceof HTMLTextAreaElement;
}

export function Session({
  invoke,
  text,
  locale,
  deck,
  mode,
  preferences,
  speaker,
  onBack,
}: SessionProps) {
  const [card, setCard] = useState<CardView | null | undefined>(undefined);
  const [revealed, setRevealed] = useState(false);
  const [checked, setChecked] = useState<Checked | null>(null);
  const [logs, setLogs] = useState<readonly number[]>([]);
  const [sound, setSound] = useState<Sound | null>(null);
  const [failure, setFailure] = useState("");
  const practiced = useRef<readonly string[]>([]);
  const shownAt = useRef(Date.now());
  const busy = useRef(false);

  const next = useCallback(async () => {
    const view = await invoke<CardView | null>("next_card", {
      deck,
      mode,
      sound,
      practiced: practiced.current,
      today: today(),
    });
    setCard(view);
    setRevealed(false);
    setChecked(null);
    shownAt.current = Date.now();
  }, [invoke, deck, mode, sound]);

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

  const answered = card?.kind === "listen" ? checked !== null : revealed;

  const reveal = useCallback(() => {
    if (card !== null && card !== undefined && card.kind === "read") {
      setRevealed(true);
    }
  }, [card]);

  const check = async (typed: string) => {
    if (card === null || card === undefined || checked !== null) {
      return;
    }
    await run(async () => {
      setChecked(await invoke<Checked>("check_dictation", { id: card.id, typed }));
    });
  };

  const advance = useCallback(async () => {
    if (card === null || card === undefined || !answered) {
      return;
    }
    await run(async () => {
      practiced.current = [...practiced.current, card.noteKey];
      await next();
    });
  }, [card, answered, run, next]);

  const grade = useCallback(
    async (rating: number) => {
      if (card === null || card === undefined || !answered || card.practice) {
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
    [card, answered, invoke, run, next],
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

  const choose = (chosen: Sound | null) => {
    practiced.current = [];
    setSound(chosen);
  };

  const onKey = useEffectEvent((event: KeyboardEvent) => {
    if (typing(event.target)) {
      return;
    }
    if (event.key === " " || event.key === "Enter") {
      if (!answered) {
        event.preventDefault();
        reveal();
      } else if (card?.practice) {
        event.preventDefault();
        void advance();
      }
      return;
    }
    const rating = RATINGS.find((value) => String(value) === event.key);
    if (rating !== undefined && answered) {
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
    <div className="flex flex-col gap-3">
      <div className="flex items-center gap-4">
        <Button kind="outline" onClick={onBack}>
          {text.back}
        </Button>
        <Label tone="accent">{mode === "listen" ? text.dictation : text.review}</Label>
        {card ? <Label tone="soft">{card.deck}</Label> : null}
        {card?.isNew ? <Label tone="alert">{text.newCard}</Label> : null}
        {card?.practice ? <Label tone="alert">{text.practice}</Label> : null}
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
      {mode === "listen" ? (
        <fieldset className="m-0 flex flex-wrap items-center gap-2 border-0 p-0">
          <legend className="sr-only">{text.soundsLabel}</legend>
          <Button
            kind={sound === null ? "primary" : "surface"}
            aria-pressed={sound === null}
            onClick={() => choose(null)}
          >
            {text.allSounds}
          </Button>
          {SOUNDS.map((each) => (
            <Button
              key={each}
              kind={sound === each ? "primary" : "surface"}
              aria-pressed={sound === each}
              onClick={() => choose(each)}
            >
              {text.sounds[each]}
            </Button>
          ))}
        </fieldset>
      ) : null}
    </div>
  );

  const problem =
    failure === "" ? null : <p className="m-0 font-body text-body text-alert">{failure}</p>;

  if (card === undefined) {
    return (
      <div className="flex min-h-0 flex-1 flex-col gap-6">
        {header}
        {problem}
      </div>
    );
  }

  if (card === null) {
    return (
      <div className="flex min-h-0 flex-1 flex-col gap-6">
        {header}
        <Card title={text.done}>
          <p className="m-0 font-body text-body text-text-soft">{text.doneHint}</p>
        </Card>
        {problem}
      </div>
    );
  }

  const suggested = card.kind === "listen" && checked !== null ? checked.suggested : 3;
  return (
    <div className="flex min-h-0 flex-1 flex-col gap-6">
      {header}
      <section className="flex flex-1 flex-col gap-6 overflow-y-auto rounded-base border-2 border-line p-8 text-text">
        {card.kind === "listen" ? (
          <Dictation
            key={`${card.id}-${card.practice}`}
            card={card}
            preferences={preferences}
            text={text}
            speaker={speaker}
            checked={checked}
            onCheck={(typed) => void check(typed)}
          />
        ) : (
          <ReadCard
            key={card.id}
            card={card}
            revealed={revealed}
            preferences={preferences}
            text={text}
            onHear={(words) => speaker.speak(words, 1)}
          />
        )}
      </section>
      {card.kind === "read" && !revealed ? (
        <Button kind="primary" size="large" onClick={reveal}>
          {text.show}
        </Button>
      ) : null}
      {answered && card.practice ? (
        <Button kind="primary" size="large" onClick={() => void advance()}>
          {text.next}
        </Button>
      ) : null}
      {answered && !card.practice ? (
        <div className="flex flex-col gap-2">
          <div className="grid grid-cols-4 gap-3">
            {RATINGS.map((rating) => (
              <Button
                key={rating}
                kind={rating === suggested ? "primary" : "surface"}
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
          <Label>{card.kind === "listen" ? text.suggestion : text.gradeHint}</Label>
        </div>
      ) : null}
      {problem}
    </div>
  );
}
