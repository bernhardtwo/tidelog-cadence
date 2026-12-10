import { Button, cx, Label } from "@tidelog-cadence/ui-kit";
import { useEffect, useId, useRef, useState } from "react";
import {
  type CardView,
  type Checked,
  keyed,
  type MarkedChar,
  type Preferences,
  wordsOf,
} from "./api.ts";
import { Markup } from "./markup.tsx";
import type { Speaker } from "./speech.ts";
import type { Text } from "./text.ts";

const ACCENTS = ["à", "â", "é", "è", "ê", "ë", "î", "ï", "ô", "ù", "û", "ü", "ç", "œ"] as const;

const MARK = {
  equal: "",
  extra: "text-alert underline decoration-alert decoration-2 underline-offset-4",
  missing: "text-accent-text underline decoration-accent-text decoration-2 underline-offset-4",
} as const;

interface DictationProps {
  readonly card: CardView;
  readonly preferences: Preferences;
  readonly text: Text;
  readonly speaker: Speaker;
  readonly checked: Checked | null;
  readonly onCheck: (typed: string) => void;
}

function Diff({
  label,
  marks,
  empty,
}: {
  readonly label: string;
  readonly marks: readonly MarkedChar[];
  readonly empty: string;
}) {
  const words = wordsOf(marks);
  return (
    <div className="flex flex-col gap-1">
      <Label>{label}</Label>
      <fieldset
        aria-label={label}
        className="m-0 flex flex-wrap gap-x-3 gap-y-1 border-0 p-0 font-mono text-heading"
      >
        {words.length === 0 ? <span className="text-text-muted">{empty}</span> : null}
        {keyed(words, (word) => word.map((char) => char.text).join("")).map(
          ({ key, item: word }) => (
            <span
              key={key}
              data-wrong={word.some((char) => char.mark !== "equal") ? "true" : undefined}
              className={cx(
                "rounded-base px-1",
                word.some((char) => char.mark !== "equal") ? "bg-surface-muted" : "text-text",
              )}
            >
              {keyed(word, (char) => `${char.mark}-${char.text}`).map(({ key, item: char }) => (
                <span key={key} data-mark={char.mark} className={MARK[char.mark]}>
                  {char.text}
                </span>
              ))}
            </span>
          ),
        )}
      </fieldset>
    </div>
  );
}

function Result({
  card,
  checked,
  preferences,
  text,
}: Omit<DictationProps, "speaker" | "onCheck"> & { readonly checked: Checked }) {
  return (
    <div className="flex flex-col gap-4 border-t-2 border-line pt-6">
      <span className="font-mono text-caption tabular-nums text-text-soft">
        {text.score(checked.heard, checked.spelled, checked.words)}
      </span>
      <Diff label={text.you} marks={checked.answer} empty={text.nothing} />
      <Diff label={text.correct} marks={checked.correct} empty={text.nothing} />
      <p className="m-0 font-display text-title font-bold text-text">
        <Markup words={card.note.words} marked={preferences.markLiaisons} text={text} />
      </p>
      {card.note.ipa === "" || preferences.showIpa === "never" ? null : (
        <span className="font-mono text-heading text-text-soft">{`/${card.note.ipa}/`}</span>
      )}
      <span className="font-body text-body text-text-soft">{card.note.spanish}</span>
      {checked.errors.length === 0 ? (
        <span className="font-display text-heading font-bold uppercase tracking-display text-ok">
          {text.exact}
        </span>
      ) : (
        <ul className="m-0 flex list-none flex-col gap-2 p-0">
          {keyed(checked.errors, (error) => `${error.expected}-${error.answered}`).map(
            ({ key, item: error }) => (
              <li
                key={key}
                className="flex flex-wrap items-baseline gap-3 rounded-base bg-surface-muted p-3"
              >
                <Label tone={error.kind === "hearing" ? "alert" : "soft"}>
                  {error.kind === "hearing" ? text.hearing : text.spelling}
                </Label>
                <Label tone="text">
                  {error.category === null
                    ? error.reason === null
                      ? ""
                      : text.reasons[error.reason]
                    : text.categories[error.category]}
                </Label>
                <span className="font-mono text-body text-text">{error.expected || "-"}</span>
                <span className="font-mono text-body text-alert">{error.answered || "-"}</span>
              </li>
            ),
          )}
        </ul>
      )}
      <Label>{text.punctuation(checked.ignorePunctuation)}</Label>
    </div>
  );
}

export function Dictation({ card, preferences, text, speaker, checked, onCheck }: DictationProps) {
  const fieldId = useId();
  const field = useRef<HTMLInputElement>(null);
  const [typed, setTyped] = useState("");
  const [listens, setListens] = useState(0);
  const play = (rate: number) => {
    speaker.speak(card.note.french, rate);
    setListens((count) => count + 1);
  };
  const french = card.note.french;
  useEffect(() => {
    if (preferences.autoplay && speaker.available) {
      speaker.speak(french, 1);
      setListens((count) => count + 1);
    }
    return () => speaker.stop();
  }, [preferences.autoplay, speaker, french]);
  const insert = (accent: string) => {
    const input = field.current;
    const start = input?.selectionStart ?? typed.length;
    const end = input?.selectionEnd ?? typed.length;
    setTyped(`${typed.slice(0, start)}${accent}${typed.slice(end)}`);
    input?.focus();
  };
  return (
    <>
      <div className="flex items-center gap-3">
        <Label>{text.listen}</Label>
        <Label tone="soft">{text.heard(listens)}</Label>
      </div>
      {speaker.available ? (
        <div className="flex flex-wrap items-center gap-3">
          <Button kind="primary" size="medium" onClick={() => play(1)}>
            {listens === 0 ? text.play : text.replay}
          </Button>
          <Button kind="surface" size="medium" onClick={() => play(preferences.slowRate)}>
            {text.slower(preferences.slowRate)}
          </Button>
          {checked === null ? <Label className="ml-auto">{text.hidden}</Label> : null}
        </div>
      ) : (
        <p className="m-0 font-body text-body text-alert">{text.speechMissing}</p>
      )}
      <div className="flex flex-col gap-2">
        <label htmlFor={fieldId}>
          <Label>{text.write}</Label>
        </label>
        <input
          id={fieldId}
          ref={field}
          value={checked === null ? typed : checked.typed}
          placeholder={text.placeholder}
          disabled={checked !== null}
          lang="fr"
          spellCheck={false}
          autoComplete="off"
          onChange={(event) => setTyped(event.target.value)}
          onKeyDown={(event) => {
            if (event.key !== "Enter") {
              return;
            }
            event.preventDefault();
            onCheck(event.metaKey || event.ctrlKey ? "" : typed);
          }}
          className="rounded-base border-2 border-field bg-bg p-3 font-mono text-heading text-text outline-none focus-visible:outline-3 focus-visible:outline-focus"
        />
        {checked === null ? (
          <div className="flex flex-wrap items-center gap-2">
            <Label>{text.accents}</Label>
            {ACCENTS.map((accent) => (
              <Button
                key={accent}
                kind="outline"
                className="h-9 px-3 font-mono normal-case"
                onClick={() => insert(accent)}
              >
                {accent}
              </Button>
            ))}
          </div>
        ) : null}
        {checked === null ? (
          <div className="flex items-center gap-3">
            <Button kind="primary" size="medium" onClick={() => onCheck(typed)}>
              {text.check}
            </Button>
            <Button kind="outline" size="medium" onClick={() => onCheck("")}>
              {text.dontKnow}
            </Button>
          </div>
        ) : null}
      </div>
      {checked === null ? null : (
        <Result card={card} checked={checked} preferences={preferences} text={text} />
      )}
    </>
  );
}
