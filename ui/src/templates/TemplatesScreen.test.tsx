import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import { TEMPLATE } from "../../e2e/scenario.ts";
import type { EditableTemplate } from "./model.ts";
import { TemplatesScreen } from "./TemplatesScreen.tsx";

afterEach(cleanup);

const changedOutside = (template: EditableTemplate): EditableTemplate => ({
  ...template,
  days: { ...template.days, sun: template.days.mon },
});

describe("TemplatesScreen", () => {
  it("takes a template changed outside when there is nothing unsaved", async () => {
    const onSave = vi.fn(async () => []);
    const { rerender } = render(<TemplatesScreen locale="en" saved={TEMPLATE} onSave={onSave} />);
    const outside = changedOutside(TEMPLATE);
    rerender(<TemplatesScreen locale="en" saved={outside} onSave={onSave} />);
    expect(screen.getByRole("button", { name: "Save" })).toHaveProperty("disabled", true);
    expect(screen.queryByText(/changed outside/)).toBe(null);
    await userEvent.click(screen.getByRole("button", { name: "Sun" }));
    expect(screen.queryByRole("button", { name: "Plan this day" })).toBe(null);
  });

  it("never saves a stale draft over a change made outside", async () => {
    const onSave = vi.fn(async () => []);
    const { rerender } = render(<TemplatesScreen locale="en" saved={TEMPLATE} onSave={onSave} />);
    await userEvent.click(screen.getByRole("button", { name: "Make free day" }));
    expect(screen.getByRole("button", { name: "Save" })).toHaveProperty("disabled", false);
    rerender(<TemplatesScreen locale="en" saved={changedOutside(TEMPLATE)} onSave={onSave} />);
    expect(
      screen.getByText("The template changed outside this screen. Revert to see it."),
    ).toBeTruthy();
    expect(screen.getByRole("button", { name: "Save" })).toHaveProperty("disabled", true);
    await userEvent.click(screen.getByRole("button", { name: "Revert" }));
    expect(screen.queryByText(/changed outside/)).toBe(null);
    expect(onSave).not.toHaveBeenCalled();
  });

  it("treats its own save as the new base", async () => {
    let saved = TEMPLATE;
    const onSave = vi.fn(async (draft: EditableTemplate) => {
      saved = draft;
      return [];
    });
    const { rerender } = render(<TemplatesScreen locale="en" saved={saved} onSave={onSave} />);
    await userEvent.click(screen.getByRole("button", { name: "Make free day" }));
    await userEvent.click(screen.getByRole("button", { name: "Save" }));
    rerender(<TemplatesScreen locale="en" saved={saved} onSave={onSave} />);
    expect(screen.queryByText(/changed outside/)).toBe(null);
    expect(screen.getByRole("button", { name: "Save" })).toHaveProperty("disabled", true);
  });
});
