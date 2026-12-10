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

  it("uses display type, uppercase and only token classes", () => {
    render(<Button kind="primary">Start</Button>);
    const button = screen.getByRole("button");
    expect(button.className).toContain("font-display");
    expect(button.className).toContain("uppercase");
    expect(button.className).toContain("bg-accent");
    expect(button.className).not.toMatch(/scale|#/);
  });

  it("is large when asked", () => {
    render(<Button size="large">Start</Button>);
    expect(screen.getByRole("button").className).toContain("h-16");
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
  it("wraps content on a surface", () => {
    render(<Card title="Today">body</Card>);
    expect(screen.getByRole("region", { name: "Today" })).toHaveProperty(
      "textContent",
      "Todaybody",
    );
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

  it("shows the name, the range and the state", () => {
    render(<Block {...block} state="upcoming" />);
    expect(screen.getByText("Deep work").className).toContain("uppercase");
    expect(screen.getByText("09:00 - 11:00").className).toContain("tabular-nums");
  });

  it("fills the current active block with the accent", () => {
    render(<Block {...block} state="active" current />);
    const item = screen.getByRole("listitem");
    expect(item.getAttribute("data-state")).toBe("active");
    expect(item.className).toContain("bg-accent");
    expect(item.className).toContain("text-on-accent");
  });

  it("outlines the current block while it waits", () => {
    render(<Block {...block} state="upcoming" current />);
    expect(screen.getByRole("listitem").className).toContain("border-accent");
  });

  it("dims done blocks and strikes skipped ones", () => {
    const { rerender } = render(<Block {...block} state="done" />);
    expect(screen.getByRole("listitem").className).toContain("opacity-50");
    rerender(<Block {...block} state="skipped" />);
    expect(screen.getByText("Deep work").className).toContain("line-through");
  });

  it("shows a note when given", () => {
    render(<Block {...block} state="doesNotFit" note="Does not fit" />);
    expect(screen.getByText("Does not fit").className).toContain("text-alert");
  });

  it("grows to the height it is given", () => {
    render(<Block {...block} state="upcoming" height={180} />);
    expect(screen.getByRole("listitem").style.minHeight).toBe("180px");
  });
});
