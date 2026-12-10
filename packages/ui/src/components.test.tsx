import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { Block, Button, Card, Label, Timer } from "./index.ts";

describe("Button", () => {
  it("is a real button that reports clicks", async () => {
    const onClick = vi.fn();
    render(<Button onClick={onClick}>Start</Button>);
    await userEvent.click(screen.getByRole("button", { name: "Start" }));
    expect(onClick).toHaveBeenCalledOnce();
  });

  it("does not report clicks when disabled", async () => {
    const onClick = vi.fn();
    render(
      <Button onClick={onClick} disabled>
        Start
      </Button>,
    );
    await userEvent.click(screen.getByRole("button", { name: "Start" }));
    expect(onClick).not.toHaveBeenCalled();
  });

  it("is outlined by default, like the Teams buttons", () => {
    render(<Button>Skip</Button>);
    const button = screen.getByRole("button");
    expect(button.className).toContain("font-display");
    expect(button.className).toContain("uppercase");
    expect(button.className).toContain("border-2");
    expect(button.className).toContain("border-line");
    expect(button.className).toContain("bg-transparent");
    expect(button.className).not.toMatch(/scale|#/);
  });

  it("fills the primary button and turns it to the accent on hover", () => {
    render(<Button kind="primary">Start</Button>);
    const button = screen.getByRole("button");
    expect(button.className).toContain("bg-text");
    expect(button.className).toContain("text-bg");
    expect(button.className).toContain("hover:bg-accent");
    expect(button.className).toContain("hover:text-on-accent");
  });

  it("outlines the strong button with the text color", () => {
    render(<Button kind="outline">Finish</Button>);
    expect(screen.getByRole("button").className).toContain("border-text");
  });

  it("is large and full width when asked", () => {
    render(<Button size="large">Start</Button>);
    const button = screen.getByRole("button");
    expect(button.className).toContain("h-16");
    expect(button.className).toContain("w-full");
    expect(button.className).toContain("text-title");
  });
});

describe("Label", () => {
  it("renders an uppercase tracked label", () => {
    render(<Label>Next block</Label>);
    const label = screen.getByText("Next block");
    expect(label.className).toContain("uppercase");
    expect(label.className).toContain("tracking-label");
    expect(label.className).toContain("text-label");
  });

  it("takes a tone", () => {
    render(<Label tone="alert">Overrun</Label>);
    expect(screen.getByText("Overrun").className).toContain("text-alert");
  });
});

describe("Card", () => {
  it("is a bordered panel with its label", () => {
    render(<Card title="Today">body</Card>);
    const region = screen.getByRole("region", { name: "Today" });
    expect(region).toHaveProperty("textContent", "Todaybody");
    expect(region.className).toContain("border-2");
    expect(region.className).toContain("border-line");
    expect(region.className).not.toContain("bg-surface");
  });
});

describe("Timer", () => {
  it("shows a countdown with tabular figures and an accessible name", () => {
    render(<Timer seconds={1499} label="Focus" />);
    const timer = screen.getByRole("timer", { name: "Focus" });
    expect(timer.textContent).toBe("24:59");
    expect(timer.className).toContain("tabular-nums");
    expect(timer.className).toContain("font-display");
  });
});

describe("Block", () => {
  const block = { name: "Deep work", start: 9 * 60, end: 11 * 60 };

  it("is a row with the start time, the name and the range", () => {
    render(<Block {...block} state="upcoming" />);
    const item = screen.getByRole("listitem");
    expect(screen.getByText("Deep work").className).toContain("uppercase");
    expect(screen.getByText("09:00").className).toContain("tabular-nums");
    expect(screen.getByText("09:00 - 11:00 · 2h").className).toContain("tabular-nums");
    expect(item.className).toContain("bg-surface");
    expect(item.className).toContain("border-transparent");
  });

  it("fills the current active block with the accent and marks it now", () => {
    render(<Block {...block} state="active" current nowLabel="Now" />);
    const item = screen.getByRole("listitem");
    expect(item.getAttribute("data-state")).toBe("active");
    expect(item.className).toContain("bg-accent");
    expect(item.className).toContain("text-on-accent");
    expect(screen.getByText("Now").className).toContain("uppercase");
  });

  it("outlines the current block with the text color while it waits", () => {
    render(<Block {...block} state="upcoming" current nowLabel="Now" />);
    expect(screen.getByRole("listitem").className).toContain("border-text");
    expect(screen.getByText("Now").className).toContain("bg-accent");
  });

  it("draws time that is not work with a dotted border and no fill", () => {
    render(<Block {...block} state="upcoming" work={false} />);
    const item = screen.getByRole("listitem");
    expect(item.className).toContain("border-dotted");
    expect(item.className).toContain("border-field");
    expect(item.className).toContain("bg-transparent");
    expect(item.className).not.toContain("bg-surface");
  });

  it("mutes done blocks and strikes skipped ones", () => {
    const { rerender } = render(<Block {...block} state="done" />);
    expect(screen.getByRole("listitem").className).toContain("bg-surface-muted");
    rerender(<Block {...block} state="skipped" />);
    expect(screen.getByText("Deep work").className).toContain("line-through");
  });

  it("shows a note when given", () => {
    render(<Block {...block} state="doesNotFit" note="Does not fit" />);
    expect(screen.getByText("Does not fit").className).toContain("text-alert");
  });

  it("is one row tall whatever its length, also when it is the current block", () => {
    const long = { name: "Deep work", start: 9 * 60, end: 15 * 60 };
    const { rerender } = render(<Block {...long} state="upcoming" />);
    const row = screen.getByRole("listitem").className;
    expect(screen.getByRole("listitem").style.minHeight).toBe("");
    rerender(<Block {...long} state="active" current nowLabel="Now" />);
    const current = screen.getByRole("listitem");
    expect(current.style.minHeight).toBe("");
    expect(current.className.replace(/border-\S+|bg-\S+|text-\S+/g, "")).toBe(
      row.replace(/border-\S+|bg-\S+|text-\S+/g, ""),
    );
    expect(screen.getByText("Deep work").className).toContain("text-heading");
    expect(screen.getByText("Now").className).toContain("uppercase");
  });
});
