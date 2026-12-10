import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { Brand, TabButton, Tag, TIDELOG_WAVE } from "./index.ts";

describe("Brand", () => {
  it("draws the Tidelog wave in the accent, the word and the product capsule", () => {
    const { container } = render(<Brand product="Cadence" />);
    const path = container.querySelector("svg path");
    expect(path?.getAttribute("d")).toBe(TIDELOG_WAVE);
    expect(container.querySelector("svg")?.getAttribute("class")).toContain("text-accent");
    expect(container.querySelector("svg")?.getAttribute("aria-hidden")).toBe("true");
    expect(screen.getByText("tidelog").className).toContain("font-display");
    const tag = screen.getByText("Cadence");
    expect(tag.className).toContain("bg-accent");
    expect(tag.className).toContain("text-on-accent");
    expect(tag.className).toContain("uppercase");
  });
});

describe("TabButton", () => {
  it("is a bordered capsule, filled with the accent when it is the current page", async () => {
    const onClick = vi.fn();
    const { rerender } = render(<TabButton onClick={onClick}>Today</TabButton>);
    const tab = screen.getByRole("button", { name: "Today" });
    expect(tab.className).toContain("rounded-pill");
    expect(tab.className).toContain("border-2");
    expect(tab.className).toContain("border-line");
    expect(tab.getAttribute("aria-current")).toBe(null);
    await userEvent.click(tab);
    expect(onClick).toHaveBeenCalledOnce();
    rerender(
      <TabButton active onClick={onClick}>
        Today
      </TabButton>,
    );
    expect(tab.getAttribute("aria-current")).toBe("page");
    expect(tab.className).toContain("bg-accent");
    expect(tab.className).toContain("text-on-accent");
  });
});

describe("Tag", () => {
  it("is a hairline label, or an accent capsule for now", () => {
    render(
      <>
        <Tag>Flexible</Tag>
        <Tag tone="now">Now</Tag>
      </>,
    );
    expect(screen.getByText("Flexible").className).toContain("border-line");
    expect(screen.getByText("Flexible").className).toContain("uppercase");
    expect(screen.getByText("Now").className).toContain("bg-accent");
  });
});
