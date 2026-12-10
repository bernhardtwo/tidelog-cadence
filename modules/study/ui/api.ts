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
  readonly cards: number;
  readonly due: number;
  readonly newCards: number;
}

export interface Overview {
  readonly decks: readonly DeckSummary[];
  readonly newToday: number;
  readonly newLimit: number;
  readonly dueTomorrow: number;
  readonly orphaned: number;
  readonly errors: readonly ParseError[];
}

export interface ImportReport {
  readonly file: string;
  readonly deck: string;
  readonly cards: number;
  readonly errors: readonly ParseError[];
}

export interface CardView {
  readonly id: string;
  readonly deck: string;
  readonly kind: "question" | "typein" | "cloze";
  readonly prompt: string;
  readonly isNew: boolean;
  readonly intervals: readonly [number, number, number, number];
  readonly left: number;
}

export interface Revealed {
  readonly answer: string;
  readonly full: string;
  readonly correct: boolean | null;
}

export interface Graded {
  readonly log: number;
  readonly state: string;
  readonly due: number;
  readonly interval: number;
}

export const GAP = "[...]";

export function today(now: Date = new Date()): Today {
  const start = new Date(now.getFullYear(), now.getMonth(), now.getDate());
  const end = new Date(now.getFullYear(), now.getMonth(), now.getDate() + 1);
  return { start: Math.floor(start.getTime() / 1000), end: Math.floor(end.getTime() / 1000) };
}

export function problem(error: ParseError): string {
  return `${error.file}:${error.line} ${error.message}`;
}
