import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { describe, expect, it, vi } from "vitest";
import { Select, type SelectOption } from "./index.ts";

const FRUITS: readonly SelectOption[] = [
  { value: "apple", label: "Apple" },
  { value: "banana", label: "Banana" },
  { value: "cherry", label: "Cherry" },
  { value: "date", label: "Date" },
];

function Labelled({
  initial = "banana",
  onChange,
}: {
  readonly initial?: string | null;
  readonly onChange?: (value: string) => void;
}) {
  const [value, setValue] = useState<string | null>(initial);
  return (
    <>
      <label htmlFor="fruit">Fruit</label>
      <Select
        id="fruit"
        value={value}
        options={FRUITS}
        placeholder="Pick one"
        onChange={(next) => {
          setValue(next);
          onChange?.(next);
        }}
      />
      <button type="button">After</button>
    </>
  );
}

const combobox = () => screen.getByRole("combobox", { name: "Fruit" });

describe("Select", () => {
  it("is a labelled combobox that shows the chosen option", () => {
    render(<Labelled />);
    expect(combobox().textContent).toContain("Banana");
    expect(combobox().getAttribute("aria-expanded")).toBe("false");
    expect(screen.queryByRole("listbox")).toBeNull();
  });

  it("shows the placeholder when nothing is chosen", () => {
    render(<Labelled initial={null} />);
    expect(combobox().textContent).toContain("Pick one");
  });

  it("opens on click and picks an option with the mouse", async () => {
    const onChange = vi.fn();
    render(<Labelled onChange={onChange} />);
    await userEvent.click(combobox());
    expect(combobox().getAttribute("aria-expanded")).toBe("true");
    const selected = screen.getByRole("option", { name: "Banana" });
    expect(selected.getAttribute("aria-selected")).toBe("true");
    await userEvent.click(screen.getByRole("option", { name: "Cherry" }));
    expect(onChange).toHaveBeenCalledWith("cherry");
    expect(screen.queryByRole("listbox")).toBeNull();
    expect(document.activeElement).toBe(combobox());
  });

  it("works with the keyboard alone", async () => {
    const onChange = vi.fn();
    render(<Labelled onChange={onChange} />);
    await userEvent.tab();
    expect(document.activeElement).toBe(combobox());
    await userEvent.keyboard("{ArrowDown}");
    expect(screen.getByRole("listbox")).toBeTruthy();
    const active = () => combobox().getAttribute("aria-activedescendant");
    expect(active()).toBe(screen.getByRole("option", { name: "Banana" }).id);
    await userEvent.keyboard("{ArrowDown}");
    expect(active()).toBe(screen.getByRole("option", { name: "Cherry" }).id);
    await userEvent.keyboard("{End}");
    expect(active()).toBe(screen.getByRole("option", { name: "Date" }).id);
    await userEvent.keyboard("{ArrowDown}");
    expect(active()).toBe(screen.getByRole("option", { name: "Date" }).id);
    await userEvent.keyboard("{Home}");
    expect(active()).toBe(screen.getByRole("option", { name: "Apple" }).id);
    await userEvent.keyboard("{Enter}");
    expect(onChange).toHaveBeenLastCalledWith("apple");
    expect(screen.queryByRole("listbox")).toBeNull();
    expect(combobox().textContent).toContain("Apple");
  });

  it("jumps to the option that starts with a typed letter", async () => {
    const onChange = vi.fn();
    render(<Labelled onChange={onChange} />);
    combobox().focus();
    await userEvent.keyboard("{ArrowDown}d{ }");
    expect(onChange).toHaveBeenLastCalledWith("date");
  });

  it("closes without choosing on Escape, Tab and a click outside", async () => {
    const onChange = vi.fn();
    render(<Labelled onChange={onChange} />);
    combobox().focus();
    await userEvent.keyboard("{ArrowDown}{ArrowDown}{Escape}");
    expect(screen.queryByRole("listbox")).toBeNull();
    expect(document.activeElement).toBe(combobox());
    await userEvent.keyboard("{ArrowDown}");
    await userEvent.tab();
    expect(screen.queryByRole("listbox")).toBeNull();
    await userEvent.click(combobox());
    await userEvent.click(document.body);
    expect(screen.queryByRole("listbox")).toBeNull();
    expect(onChange).not.toHaveBeenCalled();
  });

  it("does not open when disabled", async () => {
    render(
      <Select aria-label="Fruit" value="apple" options={FRUITS} onChange={() => {}} disabled />,
    );
    await userEvent.click(combobox());
    expect(screen.queryByRole("listbox")).toBeNull();
  });

  it("uses only token classes", async () => {
    render(<Labelled />);
    await userEvent.click(combobox());
    const classes = [
      combobox().className,
      screen.getByRole("listbox").className,
      ...screen.getAllByRole("option").map((option) => option.className),
    ].join(" ");
    expect(classes).not.toMatch(/#|rgb|\[/);
    expect(classes).toContain("border-field");
  });
});
