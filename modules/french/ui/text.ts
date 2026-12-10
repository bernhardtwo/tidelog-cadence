import type { Locale } from "@tidelog-cadence/module-api";
import type { DictationErrorView, Sound } from "./api.ts";

type Category = NonNullable<DictationErrorView["category"]>;
type Reason = NonNullable<DictationErrorView["reason"]>;

export interface Text {
  readonly decks: string;
  readonly review: string;
  readonly dictation: string;
  readonly reviewAll: string;
  readonly dictateAll: string;
  readonly remove: string;
  readonly due: (count: number) => string;
  readonly fresh: (count: number) => string;
  readonly toDictate: (count: number) => string;
  readonly contents: (words: number, phrases: number) => string;
  readonly minutes: (count: number) => string;
  readonly newToday: (count: number, limit: number) => string;
  readonly tomorrow: (count: number) => string;
  readonly unplayable: (count: number) => string;
  readonly empty: string;
  readonly problems: string;
  readonly importTitle: string;
  readonly importAction: string;
  readonly fileName: string;
  readonly markdown: string;
  readonly file: string;
  readonly imported: (notes: number, cards: number, deck: string) => string;
  readonly back: string;
  readonly undo: string;
  readonly left: (count: number) => string;
  readonly newCard: string;
  readonly practice: string;
  readonly vocabulary: string;
  readonly phrase: string;
  readonly listen: string;
  readonly show: string;
  readonly hear: string;
  readonly play: string;
  readonly replay: string;
  readonly slower: (rate: number) => string;
  readonly heard: (count: number) => string;
  readonly hidden: string;
  readonly write: string;
  readonly placeholder: string;
  readonly check: string;
  readonly dontKnow: string;
  readonly accents: string;
  readonly you: string;
  readonly correct: string;
  readonly nothing: string;
  readonly score: (heard: number, spelled: number, words: number) => string;
  readonly hearing: string;
  readonly spelling: string;
  readonly categories: Readonly<Record<Category, string>>;
  readonly reasons: Readonly<Record<Reason, string>>;
  readonly sounds: Readonly<Record<Sound, string>>;
  readonly allSounds: string;
  readonly soundsLabel: string;
  readonly punctuation: (ignored: boolean) => string;
  readonly exact: string;
  readonly suggestion: string;
  readonly grades: readonly [string, string, string, string];
  readonly gradeHint: string;
  readonly next: string;
  readonly done: string;
  readonly doneHint: string;
  readonly ipa: string;
  readonly spanish: string;
  readonly literally: (text: string) => string;
  readonly example: string;
  readonly hint: string;
  readonly notes: string;
  readonly syllables: (list: readonly string[]) => string;
  readonly genders: Readonly<Record<"m" | "f" | "mf", string>>;
  readonly genderMatch: (match: "same" | "different", spanish: string) => string;
  readonly liaison: (sound: string, optional: boolean) => string;
  readonly silent: string;
  readonly nasal: string;
  readonly speechMissing: string;
}

export const TEXT: Record<Locale, Text> = {
  en: {
    decks: "French decks",
    review: "Review",
    dictation: "Dictation",
    reviewAll: "Review all",
    dictateAll: "Dictate all",
    remove: "Delete",
    due: (count) => `${count} due`,
    fresh: (count) => `${count} new`,
    toDictate: (count) => `${count} to dictate`,
    contents: (words, phrases) => `${words} words · ${phrases} phrases`,
    minutes: (count) => `~${count} min`,
    newToday: (count, limit) => `New today ${count} of ${limit}`,
    tomorrow: (count) => `${count} due tomorrow`,
    unplayable: (count) =>
      `${count} shadowing cards need a microphone and are left out of the sessions`,
    empty:
      "No French decks yet. Import one with FR: notes for words and PHRASE: notes for sentences.",
    problems: "Problems in the deck files",
    importTitle: "Import a deck",
    importAction: "Import",
    fileName: "File name",
    markdown: "Markdown",
    file: "Markdown file",
    imported: (notes, cards, deck) => `${notes} notes, ${cards} cards imported into ${deck}`,
    back: "Decks",
    undo: "Undo",
    left: (count) => `${count} left`,
    newCard: "New",
    practice: "Practice",
    vocabulary: "Vocabulary",
    phrase: "Everyday phrase",
    listen: "Listen · dictation",
    show: "Show answer · Space",
    hear: "Hear it",
    play: "Play",
    replay: "Replay",
    slower: (rate) => `Slower ${rate.toFixed(2)}×`,
    heard: (count) => (count === 1 ? "Heard once" : `Heard ${count} times`),
    hidden: "The text stays hidden until you check",
    write: "Write what you heard",
    placeholder: "Type, then Enter",
    check: "Check · Enter",
    dontKnow: "I don't know",
    accents: "Accents",
    you: "You",
    correct: "Correct",
    nothing: "(nothing)",
    score: (heard, spelled, words) => `Hearing ${heard}/${words} · Spelling ${spelled}/${words}`,
    hearing: "Hearing",
    spelling: "Spelling",
    categories: {
      liaison: "Liaison",
      u_ou: "u / ou",
      nasal: "Nasal vowel",
      schwa: "Mute e",
      other: "Other sound",
    },
    reasons: {
      silent: "Silent letters",
      diacritics: "Accents",
      apostrophe: "Apostrophe",
      homophone: "Sounds the same",
      case: "Case or punctuation",
    },
    sounds: { liaison: "Liaison", nasal: "Nasals", u_ou: "u / ou", schwa: "Mute e" },
    allSounds: "All sounds",
    soundsLabel: "Sounds",
    punctuation: (ignored) =>
      ignored ? "Punctuation and case do not count" : "Punctuation and case count",
    exact: "Exactly right.",
    suggestion: "The suggestion counts hearing errors only; you decide",
    grades: ["Again", "Hard", "Good", "Easy"],
    gradeHint: "Keys 1 to 4 grade the card",
    next: "Next",
    done: "All done",
    doneHint: "Nothing else is due today",
    ipa: "IPA",
    spanish: "Spanish",
    literally: (text) => `Literally: «${text}».`,
    example: "Example",
    hint: "Hints for Spanish speakers",
    notes: "Notes",
    syllables: (list) =>
      list.length === 1 ? "1 syllable" : `${list.length} syllables · ${list.join(" · ")}`,
    genders: { m: "Masc.", f: "Fem.", mf: "Masc. or fem." },
    genderMatch: (match, spanish) =>
      match === "same"
        ? "same gender as in Spanish"
        : spanish === "m"
          ? "masculine in Spanish"
          : "feminine in Spanish",
    liaison: (sound, optional) => `${optional ? "optional liaison" : "liaison"} ${sound}`,
    silent: "silent letter",
    nasal: "nasal vowel",
    speechMissing: "This system has no speech voice, so dictation cannot play.",
  },
  es: {
    decks: "Mazos de francés",
    review: "Repasar",
    dictation: "Dictado",
    reviewAll: "Repasar todo",
    dictateAll: "Dictado de todo",
    remove: "Borrar",
    due: (count) => `${count} pendientes`,
    fresh: (count) => `${count} nuevas`,
    toDictate: (count) => `${count} para dictado`,
    contents: (words, phrases) => `${words} palabras · ${phrases} frases`,
    minutes: (count) => `~${count} min`,
    newToday: (count, limit) => `Nuevas hoy ${count} de ${limit}`,
    tomorrow: (count) => `${count} pendientes mañana`,
    unplayable: (count) =>
      `${count} tarjetas de shadowing necesitan micrófono y quedan fuera de las sesiones`,
    empty:
      "Todavía no hay mazos de francés. Importa uno con notas FR: para palabras y PHRASE: para frases.",
    problems: "Problemas en los archivos de mazos",
    importTitle: "Importar un mazo",
    importAction: "Importar",
    fileName: "Nombre del archivo",
    markdown: "Markdown",
    file: "Archivo Markdown",
    imported: (notes, cards, deck) => `${notes} notas, ${cards} tarjetas importadas en ${deck}`,
    back: "Mazos",
    undo: "Deshacer",
    left: (count) => `quedan ${count}`,
    newCard: "Nueva",
    practice: "Práctica",
    vocabulary: "Vocabulario",
    phrase: "Frase cotidiana",
    listen: "Escucha · dictado",
    show: "Mostrar respuesta · Espacio",
    hear: "Escuchar",
    play: "Reproducir",
    replay: "Repetir",
    slower: (rate) => `Más lento ${rate.toFixed(2)}×`,
    heard: (count) => (count === 1 ? "Escuchado una vez" : `Escuchado ${count} veces`),
    hidden: "El texto queda oculto hasta que compruebes",
    write: "Escribe lo que oíste",
    placeholder: "Escribe y pulsa Enter",
    check: "Comprobar · Enter",
    dontKnow: "No lo sé",
    accents: "Acentos",
    you: "Tú",
    correct: "Correcto",
    nothing: "(nada)",
    score: (heard, spelled, words) => `Oído ${heard}/${words} · Ortografía ${spelled}/${words}`,
    hearing: "Oído",
    spelling: "Ortografía",
    categories: {
      liaison: "Liaison",
      u_ou: "u / ou",
      nasal: "Vocal nasal",
      schwa: "E muda",
      other: "Otro sonido",
    },
    reasons: {
      silent: "Letras mudas",
      diacritics: "Acentos",
      apostrophe: "Apóstrofo",
      homophone: "Suena igual",
      case: "Mayúsculas o puntuación",
    },
    sounds: { liaison: "Liaison", nasal: "Nasales", u_ou: "u / ou", schwa: "E muda" },
    allSounds: "Todos los sonidos",
    soundsLabel: "Sonidos",
    punctuation: (ignored) =>
      ignored
        ? "La puntuación y las mayúsculas no cuentan"
        : "La puntuación y las mayúsculas cuentan",
    exact: "Exacto.",
    suggestion: "La sugerencia solo cuenta errores de oído; tú decides",
    grades: ["Otra vez", "Difícil", "Bien", "Fácil"],
    gradeHint: "Las teclas 1 a 4 califican la tarjeta",
    next: "Siguiente",
    done: "Todo listo",
    doneHint: "No queda nada pendiente por hoy",
    ipa: "AFI",
    spanish: "Español",
    literally: (text) => `Literalmente: «${text}».`,
    example: "Ejemplo",
    hint: "Pistas para hispanohablantes",
    notes: "Notas",
    syllables: (list) =>
      list.length === 1 ? "1 sílaba" : `${list.length} sílabas · ${list.join(" · ")}`,
    genders: { m: "Masc.", f: "Fem.", mf: "Masc. o fem." },
    genderMatch: (match, spanish) =>
      match === "same"
        ? "mismo género que en español"
        : spanish === "m"
          ? "masculino en español"
          : "femenino en español",
    liaison: (sound, optional) => `${optional ? "liaison opcional" : "liaison"} ${sound}`,
    silent: "letra muda",
    nasal: "vocal nasal",
    speechMissing: "Este sistema no tiene voz de síntesis, así que el dictado no puede sonar.",
  },
};
