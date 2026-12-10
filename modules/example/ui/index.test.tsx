import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import Example from "./index.tsx";

afterEach(cleanup);

describe("example module view", () => {
  it("greets through its own scoped commands", async () => {
    const invoke = vi.fn(async (command: string) => (command === "greet" ? "Hello, Ada" : ""));
    render(
      <Example invoke={invoke as never} channel={vi.fn() as never} locale="en" summoned={0} />,
    );
    await userEvent.type(screen.getByLabelText("Name"), "Ada");
    await userEvent.click(screen.getByRole("button", { name: "Greet" }));
    expect(invoke).toHaveBeenCalledWith("greet", { name: "Ada" });
    expect(await screen.findByText("Hello, Ada")).toBeTruthy();
  });

  it("speaks Spanish when asked", () => {
    render(
      <Example invoke={vi.fn() as never} channel={vi.fn() as never} locale="es" summoned={0} />,
    );
    expect(screen.getByRole("button", { name: "Saludar" })).toBeTruthy();
  });
});
