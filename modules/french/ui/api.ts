export interface Today {
  readonly start: number;
  readonly end: number;
}

export interface ParseError {
  readonly file: string;
  readonly line: number;
  readonly message: string;
}

export interface DeckSummary {
  readonly name: string;
  readonly files: readonly string[];
  readonly words: number;
  readonly phrases: number;
  readonly cards: number;
  readonly due: number;
  readonly newCards: number;
  readonly listen: number;
  readonly minutes: number;
}

export interface Overview {
  readonly decks: readonly DeckSummary[];
  readonly newToday: number;
  readonly newLimit: number;
  readonly dueTomorrow: number;
  readonly unplayable: number;
  readonly errors: readonly ParseError[];
}

export interface ImportReport {
  readonly file: string;
  readonly deck: string;
  readonly notes: number;
  readonly cards: number;
  readonly errors: readonly ParseError[];
}

export interface Preferences {
  readonly newCardsPerDay: number;
  readonly variant: string;
  readonly slowRate: number;
  readonly autoplay: boolean;
  readonly showIpa: "always" | "flip" | "never";
  readonly hints: boolean;
  readonly markLiaisons: boolean;
  readonly ignorePunctuation: boolean;
}

export type SegmentKind = "text" | "silent" | "nasal" | "link";

export interface Segment {
  readonly text: string;
  readonly kind: SegmentKind;
}

export interface WordView {
  readonly text: string;
  readonly spans: readonly Segment[];
  readonly liaison: { readonly sound: string; readonly optional: boolean } | null;
}

export interface NoteView {
  readonly type: "word" | "phrase";
  readonly french: string;
  readonly spanish: string;
  readonly literal: string;
  readonly ipa: string;
  readonly gender: "" | "m" | "f" | "mf";
  readonly articles: {
    readonly definite: string;
    readonly indefinite: string;
    readonly elided: boolean;
  } | null;
  readonly spanishGender: "" | "m" | "f" | "mf";
  readonly genderMatch: "same" | "different" | "unknown";
  readonly words: readonly WordView[];
  readonly syllables: readonly string[];
  readonly hints: readonly {
    readonly fragment: string;
    readonly ipa: string;
    readonly text: string;
  }[];
  readonly examples: readonly { readonly french: string; readonly spanish: string }[];
  readonly notes: readonly { readonly lead: string; readonly text: string }[];
  readonly wordCount: number;
}

export interface CardView {
  readonly id: string;
  readonly deck: string;
  readonly noteKey: string;
  readonly kind: "read" | "listen";
  readonly practice: boolean;
  readonly isNew: boolean;
  readonly intervals: readonly [number, number, number, number];
  readonly left: number;
  readonly note: NoteView;
}

export type Mark = "equal" | "extra" | "missing";

export interface MarkedChar {
  readonly text: string;
  readonly mark: Mark;
}

export interface DictationErrorView {
  readonly kind: "hearing" | "spelling";
  readonly category: "liaison" | "u_ou" | "nasal" | "schwa" | "other" | null;
  readonly reason: "silent" | "diacritics" | "apostrophe" | "homophone" | "case" | null;
  readonly expected: string;
  readonly answered: string;
}

export interface Checked {
  readonly typed: string;
  readonly answer: readonly MarkedChar[];
  readonly correct: readonly MarkedChar[];
  readonly errors: readonly DictationErrorView[];
  readonly words: number;
  readonly heard: number;
  readonly spelled: number;
  readonly hearingErrors: number;
  readonly spellingErrors: number;
  readonly suggested: number;
  readonly ignorePunctuation: boolean;
}

export interface Graded {
  readonly log: number;
  readonly state: string;
  readonly due: number;
  readonly interval: number;
}

export type Mode = "full" | "listen";

export type Sound = "liaison" | "nasal" | "u_ou" | "schwa";

export const SOUNDS: readonly Sound[] = ["liaison", "nasal", "u_ou", "schwa"];

export function today(now: Date = new Date()): Today {
  const start = new Date(now.getFullYear(), now.getMonth(), now.getDate());
  const end = new Date(now.getFullYear(), now.getMonth(), now.getDate() + 1);
  return { start: Math.floor(start.getTime() / 1000), end: Math.floor(end.getTime() / 1000) };
}

export function problem(error: ParseError): string {
  return `${error.file}:${error.line} ${error.message}`;
}

export function withArticle(note: NoteView): string {
  if (note.articles === null) {
    return note.french;
  }
  const { definite, elided } = note.articles;
  return elided ? `${definite}${note.french}` : `${definite} ${note.french}`;
}

export function wordsOf(marks: readonly MarkedChar[]): MarkedChar[][] {
  const words: MarkedChar[][] = [];
  let current: MarkedChar[] = [];
  for (const char of marks) {
    if (/\s/.test(char.text)) {
      if (current.length > 0) {
        words.push(current);
      }
      current = [];
    } else {
      current.push(char);
    }
  }
  if (current.length > 0) {
    words.push(current);
  }
  return words;
}

export function keyed<T>(
  items: readonly T[],
  name: (item: T) => string,
): { readonly key: string; readonly item: T }[] {
  const seen = new Map<string, number>();
  return items.map((item) => {
    const base = name(item);
    const count = seen.get(base) ?? 0;
    seen.set(base, count + 1);
    return { key: `${base}-${count}`, item };
  });
}
