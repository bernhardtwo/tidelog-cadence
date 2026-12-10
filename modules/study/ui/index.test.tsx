import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import Study from "./index.tsx";
import { formatInterval } from "./interval.ts";

interface CardView {
  id: string;
  deck: string;
  kind: string;
  prompt: string;
  isNew: boolean;
  intervals: [number, number, number, number];
  left: number;
}

const OVERVIEW = {
  decks: [
    { name: "networks", files: ["networks.md"], cards: 12, due: 3, newCards: 5 },
    { name: "spanish", files: ["spanish.md"], cards: 4, due: 0, newCards: 0 },
  ],
  newToday: 2,
  newLimit: 10,
  dueTomorrow: 7,
  orphaned: 0,
  errors: [{ file: "networks.md", line: 9, message: "missing answer (A:)" }],
};

const QUESTION: CardView = {
  id: "q1",
  deck: "networks",
  kind: "question",
  prompt: "DNS port",
  isNew: true,
  intervals: [60, 330, 600, 1_382_400],
  left: 8,
};

const TYPED: CardView = { ...QUESTION, id: "t1", kind: "typein", prompt: "gato", isNew: false };

const CLOZE: CardView = { ...QUESTION, id: "c1", kind: "cloze", prompt: "el sol y la [...]" };

function backend(cards: (CardView | null)[]) {
  const queue = [...cards];
  return vi.fn(async (command: string, args?: Record<string, unknown>) => {
    switch (command) {
      case "list_decks":
        return OVERVIEW;
      case "next_card":
        return queue.shift() ?? null;
      case "reveal_card":
        return args?.["id"] === "t1"
          ? { answer: "cat", full: "gato", correct: args?.["typed"] === "cat" }
          : args?.["id"] === "c1"
            ? { answer: "luna", full: "el sol y la luna", correct: null }
            : { answer: "53", full: "DNS port", correct: null };
      case "grade_card":
        return { log: 41, state: "learning", due: 0, interval: 600 };
      case "import_deck":
        return { file: "verbs.md", deck: "verbs", cards: 2, errors: [] };
      case "delete_deck":
      case "undo_grade":
        return null;
      default:
        throw new Error(command);
    }
  });
}

function show(invoke: ReturnType<typeof backend>, locale: "en" | "es" = "en") {
  render(
    <Study invoke={invoke as never} channel={vi.fn() as never} locale={locale} summoned={0} />,
  );
}

async function startReview() {
  fireEvent.click(await screen.findByRole("button", { name: "Study networks" }));
}

afterEach(cleanup);

describe("formatInterval", () => {
  it("speaks in minutes, hours, days and months", () => {
    expect(formatInterval(30, "en")).toBe("1 min");
    expect(formatInterval(600, "en")).toBe("10 min");
    expect(formatInterval(7200, "en")).toBe("2 h");
    expect(formatInterval(86_400 * 3, "en")).toBe("3 d");
    expect(formatInterval(86_400 * 65, "en")).toBe("2 mo");
    expect(formatInterval(86_400 * 65, "es")).toBe("2 meses");
  });
});

describe("Study", () => {
  it("lists the decks with their due and new counts for today", async () => {
    const invoke = backend([]);
    show(invoke);
    const deck = await screen.findByRole("listitem", { name: "networks" });
    expect(within(deck).getByText("3 due")).toBeTruthy();
    expect(within(deck).getByText("5 new")).toBeTruthy();
    expect(screen.getByText("networks.md:9 missing answer (A:)")).toBeTruthy();
    expect(screen.getByText("New today 2 of 10")).toBeTruthy();
    const call = invoke.mock.calls.find(([command]) => command === "list_decks");
    const today = call?.[1]?.["today"] as { start: number; end: number };
    expect(today.end - today.start).toBeGreaterThanOrEqual(82_800);
  });

  it("imports pasted Markdown under a file name and reloads the list", async () => {
    const invoke = backend([]);
    show(invoke);
    fireEvent.change(await screen.findByLabelText("File name"), { target: { value: "verbs" } });
    fireEvent.change(screen.getByLabelText("Markdown"), { target: { value: "Q: ser\nA: to be" } });
    fireEvent.click(screen.getByRole("button", { name: "Import" }));
    await screen.findByText("2 cards imported into verbs");
    expect(invoke).toHaveBeenCalledWith("import_deck", {
      fileName: "verbs",
      text: "Q: ser\nA: to be",
    });
    expect(invoke.mock.calls.filter(([command]) => command === "list_decks").length).toBe(2);
  });

  it("reads a picked Markdown file into the import area", async () => {
    const invoke = backend([]);
    show(invoke);
    const file = new File(["Q: hola\nA: hello"], "greetings.md", { type: "text/markdown" });
    fireEvent.change(await screen.findByLabelText("Markdown file"), { target: { files: [file] } });
    await waitFor(() =>
      expect((screen.getByLabelText("Markdown") as HTMLTextAreaElement).value).toBe(
        "Q: hola\nA: hello",
      ),
    );
    expect((screen.getByLabelText("File name") as HTMLInputElement).value).toBe("greetings.md");
  });

  it("deletes a deck", async () => {
    const invoke = backend([]);
    show(invoke);
    fireEvent.click(await screen.findByRole("button", { name: "Delete spanish" }));
    await waitFor(() => expect(invoke).toHaveBeenCalledWith("delete_deck", { deck: "spanish" }));
  });

  it("reveals with Space and grades with the number keys, showing each interval", async () => {
    const invoke = backend([QUESTION, null]);
    show(invoke);
    await startReview();
    await screen.findByText("DNS port");
    expect(invoke).toHaveBeenCalledWith("next_card", expect.objectContaining({ deck: "networks" }));
    fireEvent.keyDown(window, { key: " " });
    await screen.findByText("53");
    const good = screen.getByRole("button", { name: /Good/ });
    expect(good.textContent).toContain("10 min");
    expect(screen.getByRole("button", { name: /Easy/ }).textContent).toContain("16 d");
    fireEvent.keyDown(window, { key: "3" });
    await screen.findByText("All done");
    expect(invoke).toHaveBeenCalledWith(
      "grade_card",
      expect.objectContaining({ id: "q1", rating: 3 }),
    );
  });

  it("takes a key pressed as soon as the card or its answer is drawn", async () => {
    const invoke = backend([QUESTION, null]);
    show(invoke);
    const pressed = new Set<string>();
    const observer = new MutationObserver(() => {
      if (!pressed.has(" ") && document.body.textContent?.includes("DNS port")) {
        pressed.add(" ");
        fireEvent.keyDown(window, { key: " " });
      }
      if (!pressed.has("3") && document.body.textContent?.includes("53")) {
        pressed.add("3");
        fireEvent.keyDown(window, { key: "3" });
      }
    });
    observer.observe(document.body, { childList: true, subtree: true, characterData: true });
    await startReview();
    await screen.findByText("All done");
    observer.disconnect();
    expect(invoke).toHaveBeenCalledWith(
      "grade_card",
      expect.objectContaining({ id: "q1", rating: 3 }),
    );
  });

  it("checks a typed answer and marks it wrong", async () => {
    const invoke = backend([TYPED]);
    show(invoke);
    await startReview();
    const field = await screen.findByLabelText("Your answer");
    fireEvent.change(field, { target: { value: "Cat" } });
    fireEvent.keyDown(field, { key: "Enter" });
    await screen.findByText("Wrong");
    expect(invoke).toHaveBeenCalledWith("reveal_card", { id: "t1", typed: "Cat" });
    expect(screen.getByText("cat")).toBeTruthy();
  });

  it("marks a right typed answer", async () => {
    const invoke = backend([TYPED]);
    show(invoke);
    await startReview();
    const field = await screen.findByLabelText("Your answer");
    fireEvent.change(field, { target: { value: "cat" } });
    fireEvent.keyDown(field, { key: "Enter" });
    await screen.findByText("Right");
  });

  it("shows the cloze gap as a blank until the answer is revealed", async () => {
    const invoke = backend([CLOZE]);
    show(invoke);
    await startReview();
    expect(await screen.findByLabelText("blank")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: /Show answer/ }));
    await screen.findByText("el sol y la luna");
    expect(screen.queryByLabelText("blank")).toBe(null);
  });

  it("takes the last grade back", async () => {
    const invoke = backend([QUESTION, null, QUESTION]);
    show(invoke);
    await startReview();
    await screen.findByText("DNS port");
    fireEvent.keyDown(window, { key: "Enter" });
    await screen.findByText("53");
    fireEvent.keyDown(window, { key: "1" });
    await screen.findByText("All done");
    fireEvent.click(screen.getByRole("button", { name: "Undo" }));
    await screen.findByText("DNS port");
    expect(invoke).toHaveBeenCalledWith("undo_grade", { log: 41 });
  });

  it("speaks Spanish", async () => {
    const invoke = backend([]);
    show(invoke, "es");
    await screen.findByText("3 pendientes");
    expect(screen.getByRole("button", { name: "Importar" })).toBeTruthy();
  });
});
