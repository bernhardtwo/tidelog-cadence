import type { Locale } from "@tidelog-cadence/module-api";

export interface Text {
  readonly decks: string;
  readonly studyAll: string;
  readonly study: string;
  readonly remove: string;
  readonly due: (count: number) => string;
  readonly fresh: (count: number) => string;
  readonly cards: (count: number) => string;
  readonly newToday: (count: number, limit: number) => string;
  readonly tomorrow: (count: number) => string;
  readonly empty: string;
  readonly problems: string;
  readonly importTitle: string;
  readonly importAction: string;
  readonly fileName: string;
  readonly markdown: string;
  readonly file: string;
  readonly imported: (count: number, deck: string) => string;
  readonly back: string;
  readonly undo: string;
  readonly left: (count: number) => string;
  readonly newCard: string;
  readonly kinds: Readonly<Record<string, string>>;
  readonly show: string;
  readonly answer: string;
  readonly placeholder: string;
  readonly yours: string;
  readonly expected: string;
  readonly right: string;
  readonly wrong: string;
  readonly grades: readonly [string, string, string, string];
  readonly gradeHint: string;
  readonly done: string;
  readonly doneHint: string;
  readonly blank: string;
}

export const TEXT: Record<Locale, Text> = {
  en: {
    decks: "Decks",
    studyAll: "Study all",
    study: "Study",
    remove: "Delete",
    due: (count) => `${count} due`,
    fresh: (count) => `${count} new`,
    cards: (count) => `${count} cards`,
    newToday: (count, limit) => `New today ${count} of ${limit}`,
    tomorrow: (count) => `${count} due tomorrow`,
    empty: "No decks yet. Import one to start.",
    problems: "Problems in the deck files",
    importTitle: "Import a deck",
    importAction: "Import",
    fileName: "File name",
    markdown: "Markdown",
    file: "Markdown file",
    imported: (count, deck) => `${count} cards imported into ${deck}`,
    back: "Decks",
    undo: "Undo",
    left: (count) => `${count} left`,
    newCard: "New",
    kinds: { question: "Question", typein: "Type the answer", cloze: "Fill the gap" },
    show: "Show answer · Space",
    answer: "Your answer",
    placeholder: "Type, then Enter",
    yours: "Yours",
    expected: "Expected",
    right: "Right",
    wrong: "Wrong",
    grades: ["Again", "Hard", "Good", "Easy"],
    gradeHint: "Keys 1 to 4 grade the card",
    done: "All done",
    doneHint: "Nothing else is due today",
    blank: "blank",
  },
  es: {
    decks: "Mazos",
    studyAll: "Estudiar todo",
    study: "Estudiar",
    remove: "Borrar",
    due: (count) => `${count} pendientes`,
    fresh: (count) => `${count} nuevas`,
    cards: (count) => `${count} tarjetas`,
    newToday: (count, limit) => `Nuevas hoy ${count} de ${limit}`,
    tomorrow: (count) => `${count} pendientes mañana`,
    empty: "Todavía no hay mazos. Importa uno para empezar.",
    problems: "Problemas en los archivos de mazos",
    importTitle: "Importar un mazo",
    importAction: "Importar",
    fileName: "Nombre del archivo",
    markdown: "Markdown",
    file: "Archivo Markdown",
    imported: (count, deck) => `${count} tarjetas importadas en ${deck}`,
    back: "Mazos",
    undo: "Deshacer",
    left: (count) => `quedan ${count}`,
    newCard: "Nueva",
    kinds: { question: "Pregunta", typein: "Escribe la respuesta", cloze: "Completa el hueco" },
    show: "Mostrar respuesta · Espacio",
    answer: "Tu respuesta",
    placeholder: "Escribe y pulsa Enter",
    yours: "Tuya",
    expected: "Esperada",
    right: "Correcta",
    wrong: "Incorrecta",
    grades: ["Otra vez", "Difícil", "Bien", "Fácil"],
    gradeHint: "Las teclas 1 a 4 califican la tarjeta",
    done: "Todo listo",
    doneHint: "No queda nada pendiente por hoy",
    blank: "hueco",
  },
};
