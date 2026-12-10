import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { NumberField, ToggleField } from "./fields.tsx";

describe("fields", () => {
  it("commits a number only inside its range", () => {
    const onCommit = vi.fn();
    render(<NumberField label="Reps" value={10} min={1} max={500} onCommit={onCommit} />);
    const input = screen.getByLabelText("Reps");
    fireEvent.change(input, { target: { value: "900" } });
    fireEvent.blur(input);
    fireEvent.change(input, { target: { value: "25" } });
    fireEvent.blur(input);
    expect(onCommit.mock.calls).toEqual([[25]]);
  });

  it("flips a switch", () => {
    const onChange = vi.fn();
    render(<ToggleField label="Sound" checked={false} onChange={onChange} />);
    fireEvent.click(screen.getByRole("switch", { name: "Sound" }));
    expect(onChange).toHaveBeenCalledWith(true);
  });
});
