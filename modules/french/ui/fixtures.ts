import type { CardView, Checked, Preferences } from "./api.ts";

export const PREFERENCES: Preferences = {
  newCardsPerDay: 10,
  variant: "fr-FR",
  slowRate: 0.75,
  autoplay: true,
  showIpa: "flip",
  hints: true,
  markLiaisons: true,
  ignorePunctuation: true,
};

export const OVERVIEW = {
  decks: [
    {
      name: "french",
      files: ["french.md"],
      words: 2,
      phrases: 4,
      cards: 11,
      due: 2,
      newCards: 4,
      listen: 3,
      minutes: 3,
    },
  ],
  newToday: 1,
  newLimit: 10,
  dueTomorrow: 5,
  unplayable: 2,
  errors: [{ file: "french.md", line: 40, message: "missing ES: with the Spanish meaning" }],
};

export const WORD: CardView = {
  id: "boulangerie#read",
  deck: "french",
  noteKey: "french\nboulangerie",
  kind: "read",
  practice: false,
  isNew: true,
  intervals: [60, 330, 600, 1_382_400],
  left: 6,
  note: {
    type: "word",
    french: "boulangerie",
    spanish: "la panadería",
    literal: "",
    ipa: "bu.lɑ̃ʒ.ʁi",
    gender: "f",
    articles: { definite: "la", indefinite: "une", elided: false },
    spanishGender: "f",
    genderMatch: "same",
    words: [
      {
        text: "boulangerie",
        spans: [
          { text: "boul", kind: "text" },
          { text: "an", kind: "nasal" },
          { text: "g", kind: "text" },
          { text: "e", kind: "silent" },
          { text: "ri", kind: "text" },
          { text: "e", kind: "silent" },
        ],
        liaison: null,
      },
    ],
    syllables: ["bou", "lange", "rie"],
    hints: [{ fragment: "lan", ipa: "ɑ̃", text: "Nasal: di «a» con la boca abierta." }],
    examples: [{ french: "Je vais à la boulangerie.", spanish: "Voy a la panadería." }],
    notes: [],
    wordCount: 1,
  },
};

export const PHRASE_NOTE: CardView["note"] = {
  type: "phrase",
  french: "Les enfants sont en retard.",
  spanish: "Los niños llegan tarde.",
  literal: "los niños están en retraso",
  ipa: "le.z‿ɑ̃.fɑ̃ sɔ̃.(t‿)ɑ̃ ʁə.taʁ",
  gender: "",
  articles: null,
  spanishGender: "",
  genderMatch: "unknown",
  words: [
    {
      text: "Les",
      spans: [
        { text: "Le", kind: "text" },
        { text: "s", kind: "link" },
      ],
      liaison: { sound: "z", optional: false },
    },
    {
      text: "enfants",
      spans: [
        { text: "en", kind: "nasal" },
        { text: "f", kind: "text" },
        { text: "an", kind: "nasal" },
        { text: "ts", kind: "silent" },
      ],
      liaison: null,
    },
    {
      text: "sont",
      spans: [
        { text: "s", kind: "text" },
        { text: "on", kind: "nasal" },
        { text: "t", kind: "link" },
      ],
      liaison: { sound: "t", optional: true },
    },
    { text: "en", spans: [{ text: "en", kind: "nasal" }], liaison: null },
    {
      text: "retard.",
      spans: [
        { text: "retar", kind: "text" },
        { text: "d", kind: "silent" },
        { text: ".", kind: "text" },
      ],
      liaison: null,
    },
  ],
  syllables: [],
  hints: [],
  examples: [],
  notes: [{ lead: "les‿enfants", text: "tras les la s se pega a la vocal y suena z." }],
  wordCount: 5,
};

export const PHRASE: CardView = {
  ...WORD,
  id: "a1b2c3d4e5f60718",
  noteKey: "french\nLes enfants sont en retard.",
  isNew: false,
  note: PHRASE_NOTE,
};

export const LISTEN: CardView = { ...PHRASE, id: "0f1e2d3c4b5a6978", kind: "listen" };

export const PRACTICE: CardView = { ...LISTEN, practice: true, left: 1 };

export const CHECKED: Checked = {
  typed: "Les enfants son en retard",
  answer: [..."Les enfants son en retard"].map((char) => ({ text: char, mark: "equal" })),
  correct: [..."Les enfants sont en retard."].map((char, index) => ({
    text: char,
    mark: index === 15 ? "missing" : "equal",
  })),
  errors: [
    {
      kind: "hearing",
      category: "liaison",
      reason: null,
      expected: "sont",
      answered: "son",
    },
  ],
  words: 5,
  heard: 4,
  spelled: 5,
  hearingErrors: 1,
  spellingErrors: 0,
  suggested: 2,
  ignorePunctuation: true,
};
