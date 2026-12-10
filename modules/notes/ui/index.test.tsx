import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import Notes from "./index.tsx";

interface Note {
  id: number;
  text: string;
  created: number;
  updated: number;
}

function backend(initial: Note[]) {
  let notes = [...initial];
  let next = 100;
  return vi.fn(async (command: string, args?: Record<string, unknown>) => {
    if (command === "list_notes") {
      return [...notes].sort((a, b) => b.created - a.created);
    }
    if (command === "add_note") {
      const note = { id: next, text: String(args?.["text"]).trim(), created: next, updated: next };
      next += 1;
      notes.push(note);
      return note;
    }
    if (command === "remove_note") {
      notes = notes.filter((note) => note.id !== args?.["id"]);
      return null;
    }
    if (command === "update_note") {
      notes = notes.map((note) =>
        note.id === args?.["id"] ? { ...note, text: String(args?.["text"]) } : note,
      );
      return null;
    }
    throw new Error(command);
  });
}

afterEach(cleanup);

describe("Notes", () => {
  it("lists the saved notes newest first", async () => {
    const invoke = backend([
      { id: 1, text: "older", created: 1, updated: 1 },
      { id: 2, text: "newer", created: 2, updated: 2 },
    ]);
    render(<Notes invoke={invoke as never} channel={vi.fn() as never} locale="en" summoned={0} />);
    const items = await screen.findAllByRole("listitem");
    expect(items.map((item) => item.textContent?.includes("newer"))).toEqual([true, false]);
  });

  it("saves a note with Cmd or Ctrl and Enter and clears the field", async () => {
    const invoke = backend([]);
    render(<Notes invoke={invoke as never} channel={vi.fn() as never} locale="en" summoned={0} />);
    const field = screen.getByLabelText("New note");
    fireEvent.change(field, { target: { value: "buy rice" } });
    fireEvent.keyDown(field, { key: "Enter", ctrlKey: true });
    await screen.findByText("buy rice");
    expect(invoke).toHaveBeenCalledWith("add_note", { text: "buy rice" });
    expect((field as HTMLTextAreaElement).value).toBe("");
  });

  it("does not save a blank note", async () => {
    const invoke = backend([]);
    render(<Notes invoke={invoke as never} channel={vi.fn() as never} locale="en" summoned={0} />);
    fireEvent.click(screen.getByRole("button", { name: "Save" }));
    await waitFor(() => expect(invoke).toHaveBeenCalledWith("list_notes"));
    expect(invoke).not.toHaveBeenCalledWith("add_note", expect.anything());
  });

  it("removes a note", async () => {
    const invoke = backend([{ id: 1, text: "gone soon", created: 1, updated: 1 }]);
    render(<Notes invoke={invoke as never} channel={vi.fn() as never} locale="en" summoned={0} />);
    fireEvent.click(await screen.findByRole("button", { name: "Delete gone soon" }));
    await waitFor(() => expect(screen.queryByText("gone soon")).toBe(null));
  });

  it("focuses the field each time the shortcut summons it", async () => {
    const invoke = backend([]);
    const { rerender } = render(
      <Notes invoke={invoke as never} channel={vi.fn() as never} locale="es" summoned={0} />,
    );
    screen.getByRole("button", { name: "Guardar" }).focus();
    rerender(
      <Notes invoke={invoke as never} channel={vi.fn() as never} locale="es" summoned={1} />,
    );
    expect(document.activeElement).toBe(screen.getByLabelText("Nota nueva"));
  });
});
