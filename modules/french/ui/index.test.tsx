import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { type CardView, type Checked, type Preferences, wordsOf } from "./api.ts";
import French from "./index.tsx";
import { frenchVoice } from "./speech.ts";

const PREFERENCES: Preferences = {
  newCardsPerDay: 10,
  variant: "fr-FR",
  slowRate: 0.75,
  autoplay: true,
  showIpa: "flip",
  hints: true,
  markLiaisons: true,
  ignorePunctuation: true,
};

const OVERVIEW = {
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

const WORD: CardView = {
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

const PHRASE_NOTE: CardView["note"] = {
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

const PHRASE: CardView = {
  ...WORD,
  id: "a1b2c3d4e5f60718",
  noteKey: "french\nLes enfants sont en retard.",
  isNew: false,
  note: PHRASE_NOTE,
};

const LISTEN: CardView = { ...PHRASE, id: "0f1e2d3c4b5a6978", kind: "listen" };

const PRACTICE: CardView = { ...LISTEN, practice: true, left: 1 };

const CHECKED: Checked = {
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

class Utterance {
  readonly text: string;
  lang = "";
  rate = 1;
  voice: unknown = null;
  constructor(text: string) {
    this.text = text;
  }
}

const VOICES = [
  { lang: "en-US", name: "Alex", localService: true },
  { lang: "fr-CA", name: "Amélie", localService: true },
  { lang: "fr-FR", name: "Thomas", localService: true },
];

const synthesis = {
  speak: vi.fn(),
  cancel: vi.fn(),
  getVoices: vi.fn(() => VOICES),
};

function backend(cards: (CardView | null)[], preferences: Preferences = PREFERENCES) {
  const queue = [...cards];
  return vi.fn(async (command: string, _args?: Record<string, unknown>) => {
    switch (command) {
      case "preferences":
        return preferences;
      case "list_decks":
        return OVERVIEW;
      case "next_card":
        return queue.shift() ?? null;
      case "check_dictation":
        return CHECKED;
      case "grade_card":
        return { log: 7, state: "learning", due: 0, interval: 600 };
      case "import_deck":
        return { file: "words.md", deck: "words", notes: 2, cards: 3, errors: [] };
      case "delete_deck":
      case "undo_grade":
        return null;
      default:
        throw new Error(command);
    }
  });
}

function show(invoke: ReturnType<typeof backend>, locale: "en" | "es" = "en") {
  render(<French invoke={invoke as never} locale={locale} summoned={0} />);
}

function spoken(): Utterance[] {
  return synthesis.speak.mock.calls.map(([utterance]) => utterance as Utterance);
}

beforeEach(() => {
  vi.stubGlobal("speechSynthesis", synthesis);
  vi.stubGlobal("SpeechSynthesisUtterance", Utterance);
});

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
  synthesis.speak.mockClear();
  synthesis.cancel.mockClear();
});

describe("helpers", () => {
  it("picks a French voice of the variant, then any French voice", () => {
    const voices = VOICES as unknown as SpeechSynthesisVoice[];
    expect(frenchVoice(voices, "fr-FR")?.name).toBe("Thomas");
    expect(frenchVoice(voices, "fr-CA")?.name).toBe("Amélie");
    expect(frenchVoice(voices.slice(0, 2), "fr-FR")?.name).toBe("Amélie");
    expect(frenchVoice(voices.slice(0, 1), "fr-FR")).toBe(null);
  });

  it("groups marked letters into words", () => {
    const words = wordsOf(CHECKED.correct);
    expect(words.length).toBe(5);
    expect(words[2]?.map((char) => char.text).join("")).toBe("sont");
  });
});

describe("French", () => {
  it("lists the decks with today's counts, problems and left out cards", async () => {
    const invoke = backend([]);
    show(invoke);
    const deck = await screen.findByRole("listitem", { name: "french" });
    expect(within(deck).getByText("2 due")).toBeTruthy();
    expect(within(deck).getByText("4 new")).toBeTruthy();
    expect(within(deck).getByText("3 to dictate")).toBeTruthy();
    expect(within(deck).getByText("2 words · 4 phrases")).toBeTruthy();
    expect(screen.getByText("french.md:40 missing ES: with the Spanish meaning")).toBeTruthy();
    expect(screen.getByText(/2 shadowing cards need a microphone/)).toBeTruthy();
  });

  it("imports pasted Markdown and deletes a deck", async () => {
    const invoke = backend([]);
    show(invoke);
    fireEvent.change(await screen.findByLabelText("File name"), { target: { value: "words" } });
    fireEvent.change(screen.getByLabelText("Markdown"), {
      target: { value: "FR: chat\nES: el gato\nGENDER: m" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Import" }));
    await screen.findByText("2 notes, 3 cards imported into words");
    expect(invoke).toHaveBeenCalledWith("import_deck", {
      fileName: "words",
      text: "FR: chat\nES: el gato\nGENDER: m",
    });
    fireEvent.click(screen.getByRole("button", { name: "Delete french" }));
    await waitFor(() => expect(invoke).toHaveBeenCalledWith("delete_deck", { deck: "french" }));
  });

  it("reviews a word: article in front, IPA and marks on flip, graded with the keys", async () => {
    const invoke = backend([WORD, null]);
    show(invoke);
    fireEvent.click(await screen.findByRole("button", { name: "Review french" }));
    await screen.findByText("la boulangerie");
    expect(invoke).toHaveBeenCalledWith(
      "next_card",
      expect.objectContaining({ deck: "french", mode: "full", sound: null, practiced: [] }),
    );
    expect(screen.queryByText("/bu.lɑ̃ʒ.ʁi/")).toBe(null);
    expect(screen.getByText("Fem. · la / une")).toBeTruthy();
    fireEvent.keyDown(window, { key: " " });
    await screen.findByText("la panadería");
    expect(screen.getByText("/bu.lɑ̃ʒ.ʁi/").className).toContain("font-mono");
    expect(screen.getByText("same gender as in Spanish")).toBeTruthy();
    expect(screen.getByText("3 syllables · bou · lange · rie")).toBeTruthy();
    const silent = document.querySelectorAll('[data-kind="silent"]');
    expect(silent.length).toBe(2);
    expect(silent[0]?.className).toContain("text-text-muted");
    expect(document.querySelector('[data-kind="nasal"]')?.textContent).toBe("an");
    expect(screen.getByRole("button", { name: /Good/ }).textContent).toContain("10 min");
    fireEvent.keyDown(window, { key: "3" });
    await screen.findByText("All done");
    expect(invoke).toHaveBeenCalledWith(
      "grade_card",
      expect.objectContaining({ id: "boulangerie#read", rating: 3 }),
    );
    fireEvent.click(screen.getByRole("button", { name: "Undo" }));
    await waitFor(() => expect(invoke).toHaveBeenCalledWith("undo_grade", { log: 7 }));
  });

  it("speaks the word on request in French", async () => {
    const invoke = backend([WORD]);
    show(invoke);
    fireEvent.click(await screen.findByRole("button", { name: "Review french" }));
    fireEvent.click(await screen.findByRole("button", { name: "Hear it" }));
    const [utterance] = spoken();
    expect(utterance?.text).toBe("boulangerie");
    expect(utterance?.lang).toBe("fr-FR");
    expect(utterance?.voice).toEqual(expect.objectContaining({ name: "Thomas" }));
  });

  it("marks the liaisons of a phrase, the optional one apart", async () => {
    const invoke = backend([PHRASE]);
    show(invoke);
    fireEvent.click(await screen.findByRole("button", { name: "Review french" }));
    fireEvent.click(await screen.findByRole("button", { name: /Show answer/ }));
    const obligatory = await screen.findByRole("img", { name: "liaison z" });
    expect(obligatory.textContent).toBe("‿z");
    expect(screen.getByRole("img", { name: "optional liaison t" }).className).toContain(
      "text-text-muted",
    );
    expect(screen.getByText("Literally: «los niños están en retraso».")).toBeTruthy();
    expect(screen.getByText("les‿enfants:", { exact: false })).toBeTruthy();
  });

  it("leaves the marks out when the setting says so", async () => {
    const invoke = backend([PHRASE], { ...PREFERENCES, markLiaisons: false, showIpa: "always" });
    show(invoke);
    fireEvent.click(await screen.findByRole("button", { name: "Review french" }));
    expect(await screen.findByText("/le.z‿ɑ̃.fɑ̃ sɔ̃.(t‿)ɑ̃ ʁə.taʁ/")).toBeTruthy();
    fireEvent.keyDown(window, { key: "Enter" });
    await screen.findByText("Los niños llegan tarde.");
    expect(screen.queryByRole("img", { name: "liaison z" })).toBe(null);
  });

  it("plays a dictation, slower on request, and checks the typed text word by word", async () => {
    const invoke = backend([LISTEN, null]);
    show(invoke);
    fireEvent.click(await screen.findByRole("button", { name: "Dictation french" }));
    const field = await screen.findByLabelText("Write what you heard");
    expect(screen.queryByText("Les enfants sont en retard.")).toBe(null);
    await waitFor(() => expect(spoken().length).toBe(1));
    expect(spoken()[0]?.text).toBe("Les enfants sont en retard.");
    expect(spoken()[0]?.rate).toBe(1);
    expect(screen.getByText("Heard once")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Slower 0.75×" }));
    expect(spoken()[1]?.rate).toBe(0.75);
    fireEvent.click(screen.getByRole("button", { name: "Replay" }));
    expect(screen.getByText("Heard 3 times")).toBeTruthy();

    fireEvent.change(field, { target: { value: "Les enfants son en retard" } });
    fireEvent.keyDown(field, { key: "Enter" });
    await screen.findByText("Hearing 4/5 · Spelling 5/5");
    expect(invoke).toHaveBeenCalledWith("check_dictation", {
      id: "0f1e2d3c4b5a6978",
      typed: "Les enfants son en retard",
    });
    const correct = screen.getByLabelText("Correct");
    const wrong = correct.querySelectorAll('[data-wrong="true"]');
    expect(wrong.length).toBe(1);
    expect(wrong[0]?.textContent).toBe("sont");
    expect(correct.querySelector('[data-mark="missing"]')?.textContent).toBe("t");
    expect(screen.getByRole("listitem").textContent).toBe("HearingLiaisonsontson");
    const hard = screen.getByRole("button", { name: /Hard/ });
    expect(hard.className).toContain("bg-accent");
    fireEvent.keyDown(window, { key: "2" });
    await screen.findByText("All done");
    expect(invoke).toHaveBeenCalledWith(
      "grade_card",
      expect.objectContaining({ id: "0f1e2d3c4b5a6978", rating: 2 }),
    );
  });

  it("inserts accents at the cursor and gives up with I don't know", async () => {
    const invoke = backend([LISTEN], { ...PREFERENCES, autoplay: false });
    show(invoke);
    fireEvent.click(await screen.findByRole("button", { name: "Dictation french" }));
    const field = (await screen.findByLabelText("Write what you heard")) as HTMLInputElement;
    expect(spoken().length).toBe(0);
    fireEvent.change(field, { target: { value: "caf" } });
    field.setSelectionRange(3, 3);
    fireEvent.click(screen.getByRole("button", { name: "é" }));
    expect(field.value).toBe("café");
    fireEvent.click(screen.getByRole("button", { name: "I don't know" }));
    await waitFor(() =>
      expect(invoke).toHaveBeenCalledWith("check_dictation", { id: LISTEN.id, typed: "" }),
    );
  });

  it("moves past a practice dictation without grading it", async () => {
    const invoke = backend([PRACTICE, null]);
    show(invoke);
    fireEvent.click(await screen.findByRole("button", { name: "Dictate all" }));
    expect(await screen.findByText("Practice")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: /Check/ }));
    fireEvent.click(await screen.findByRole("button", { name: "Next" }));
    await screen.findByText("All done");
    expect(invoke).not.toHaveBeenCalledWith("grade_card", expect.anything());
    expect(invoke).toHaveBeenLastCalledWith(
      "next_card",
      expect.objectContaining({
        deck: null,
        mode: "listen",
        practiced: ["french\nLes enfants sont en retard."],
      }),
    );
  });

  it("narrows a dictation to one sound", async () => {
    const invoke = backend([LISTEN, LISTEN]);
    show(invoke);
    fireEvent.click(await screen.findByRole("button", { name: "Dictation french" }));
    fireEvent.click(await screen.findByRole("button", { name: "Nasals" }));
    await waitFor(() =>
      expect(invoke).toHaveBeenCalledWith(
        "next_card",
        expect.objectContaining({ mode: "listen", sound: "nasal" }),
      ),
    );
  });

  it("says so when the system has no speech voice", async () => {
    vi.stubGlobal("speechSynthesis", undefined);
    const invoke = backend([LISTEN]);
    show(invoke);
    fireEvent.click(await screen.findByRole("button", { name: "Dictation french" }));
    expect(await screen.findByText(/no speech voice/)).toBeTruthy();
    expect(screen.queryByRole("button", { name: "Play" })).toBe(null);
  });

  it("speaks Spanish", async () => {
    const invoke = backend([]);
    show(invoke, "es");
    await screen.findByText("2 pendientes");
    expect(screen.getByRole("button", { name: "Importar" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "Dictado french" })).toBeTruthy();
  });
});
