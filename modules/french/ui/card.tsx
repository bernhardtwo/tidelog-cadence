import { Button, Label } from "@tidelog-cadence/ui-kit";
import { type CardView, type Preferences, withArticle } from "./api.ts";
import { Markup } from "./markup.tsx";
import type { Text } from "./text.ts";

interface ReadCardProps {
  readonly card: CardView;
  readonly revealed: boolean;
  readonly preferences: Preferences;
  readonly text: Text;
  readonly onHear: (words: string) => void;
}

function Ipa({ ipa, text }: { readonly ipa: string; readonly text: Text }) {
  return (
    <div className="flex items-baseline gap-3">
      <Label>{text.ipa}</Label>
      <span className="font-mono text-heading text-text-soft">{`/${ipa}/`}</span>
    </div>
  );
}

function Back({ card, preferences, text }: Omit<ReadCardProps, "revealed" | "onHear">) {
  const { note } = card;
  const genderLine =
    note.gender === "" || note.gender === "mf" || note.genderMatch === "unknown"
      ? null
      : text.genderMatch(note.genderMatch, note.spanishGender);
  return (
    <div className="flex flex-col gap-4 border-t-2 border-line pt-6">
      <p className="m-0 font-display text-title font-bold text-text">
        <Markup words={note.words} marked={preferences.markLiaisons} text={text} />
      </p>
      {note.syllables.length > 1 ? (
        <span className="font-mono text-caption text-text-muted">
          {text.syllables(note.syllables)}
        </span>
      ) : null}
      {preferences.showIpa === "flip" && note.ipa !== "" ? (
        <Ipa ipa={note.ipa} text={text} />
      ) : null}
      <div className="flex flex-col gap-1">
        <Label>{text.spanish}</Label>
        <span className="font-body text-heading text-text">{note.spanish}</span>
        {genderLine === null ? null : (
          <span className="font-body text-caption text-text-muted">{genderLine}</span>
        )}
        {note.literal === "" ? null : (
          <span className="font-body text-body text-text-soft">{text.literally(note.literal)}</span>
        )}
      </div>
      {preferences.hints && note.hints.length > 0 ? (
        <div className="flex flex-col gap-2">
          <Label>{text.hint}</Label>
          <ul className="m-0 flex list-none flex-col gap-2 p-0">
            {note.hints.map((hint) => (
              <li key={`${hint.fragment}-${hint.text}`} className="flex items-baseline gap-3">
                <span className="font-display text-body font-bold text-text">{hint.fragment}</span>
                {hint.ipa === "" ? null : (
                  <span className="font-mono text-caption text-text-soft">{`/${hint.ipa}/`}</span>
                )}
                <span className="font-body text-body text-text-soft">{hint.text}</span>
              </li>
            ))}
          </ul>
        </div>
      ) : null}
      {note.examples.length > 0 ? (
        <div className="flex flex-col gap-2">
          <Label>{text.example}</Label>
          {note.examples.map((example) => (
            <div key={example.french} className="flex flex-col">
              <span className="font-body text-body text-text">{example.french}</span>
              <span className="font-body text-caption text-text-muted">{example.spanish}</span>
            </div>
          ))}
        </div>
      ) : null}
      {note.notes.length > 0 ? (
        <div className="flex flex-col gap-2">
          <Label>{text.notes}</Label>
          <ul className="m-0 flex list-none flex-col gap-1 p-0">
            {note.notes.map((line) => (
              <li key={`${line.lead}-${line.text}`} className="font-body text-body text-text-soft">
                {line.lead === "" ? null : (
                  <span className="font-bold text-text">{`${line.lead}: `}</span>
                )}
                {line.text}
              </li>
            ))}
          </ul>
        </div>
      ) : null}
    </div>
  );
}

export function ReadCard({ card, revealed, preferences, text, onHear }: ReadCardProps) {
  const { note } = card;
  const gender = note.gender === "" ? null : text.genders[note.gender];
  return (
    <>
      <div className="flex items-center gap-3">
        <Label>{note.type === "word" ? text.vocabulary : text.phrase}</Label>
        {gender === null || note.articles === null ? null : (
          <Label tone="soft">{`${gender} · ${note.articles.definite} / ${note.articles.indefinite}`}</Label>
        )}
        <Button className="ml-auto" kind="outline" onClick={() => onHear(note.french)}>
          {text.hear}
        </Button>
      </div>
      <p className="m-0 font-display text-display font-bold leading-tight text-text">
        {withArticle(note)}
      </p>
      {preferences.showIpa === "always" && note.ipa !== "" ? (
        <Ipa ipa={note.ipa} text={text} />
      ) : null}
      {revealed ? <Back card={card} preferences={preferences} text={text} /> : null}
    </>
  );
}
