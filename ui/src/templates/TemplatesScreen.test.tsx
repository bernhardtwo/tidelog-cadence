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

  it("loads the template changed outside when asked, dropping the draft", async () => {
    const onSave = vi.fn(async () => []);
    const { rerender } = render(<TemplatesScreen locale="en" saved={TEMPLATE} onSave={onSave} />);
    await userEvent.click(screen.getByRole("button", { name: "Make free day" }));
    rerender(<TemplatesScreen locale="en" saved={changedOutside(TEMPLATE)} onSave={onSave} />);
    const notice = screen.getByRole("alert");
    expect(notice.textContent).toContain("The template changed outside this screen.");
    expect(screen.getByRole("button", { name: "Save" })).toHaveProperty("disabled", false);
    await userEvent.click(screen.getByRole("button", { name: "Load the new one" }));
    expect(screen.queryByRole("alert")).toBe(null);
    expect(screen.getByRole("button", { name: "Save" })).toHaveProperty("disabled", true);
    await userEvent.click(screen.getByRole("button", { name: "Sun" }));
    expect(screen.queryByRole("button", { name: "Plan this day" })).toBe(null);
    expect(onSave).not.toHaveBeenCalled();
  });

  it("saves the draft over the change made outside only after confirming", async () => {
    let saved = TEMPLATE;
    const onSave = vi.fn(async (draft: EditableTemplate) => {
      saved = draft;
      return [];
    });
    const { rerender } = render(<TemplatesScreen locale="en" saved={saved} onSave={onSave} />);
    await userEvent.click(screen.getByRole("button", { name: "Make free day" }));
    saved = changedOutside(TEMPLATE);
    rerender(<TemplatesScreen locale="en" saved={saved} onSave={onSave} />);

    await userEvent.click(screen.getByRole("button", { name: "Save mine over it" }));
    expect(
      screen.getByText("This replaces the change made outside. Save your version anyway?"),
    ).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: "Cancel" }));
    expect(onSave).not.toHaveBeenCalled();

    await userEvent.click(screen.getByRole("button", { name: "Save" }));
    await userEvent.click(screen.getByRole("button", { name: "Replace it" }));
    expect(onSave).toHaveBeenCalledOnce();
    const written = onSave.mock.calls[0]?.[0];
    expect(written?.days.mon).toBe(null);
    expect(written?.days.sun).toBe(TEMPLATE.days.sun);
    rerender(<TemplatesScreen locale="en" saved={saved} onSave={onSave} />);
    expect(screen.queryByRole("alert")).toBe(null);
    expect(screen.getByRole("button", { name: "Save" })).toHaveProperty("disabled", true);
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
