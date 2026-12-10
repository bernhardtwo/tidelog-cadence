import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import { SponsorsLine } from "./SponsorsLine.tsx";

afterEach(cleanup);

describe("SponsorsLine", () => {
  it("asks the core to open the sponsors page and names it", async () => {
    const onOpen = vi.fn();
    render(
      <SponsorsLine
        text="Support it on GitHub Sponsors."
        url="https://github.com/sponsors/bernhardtwo"
        onOpen={onOpen}
      />,
    );
    const link = screen.getByRole("button", { name: "https://github.com/sponsors/bernhardtwo" });
    await userEvent.click(link);
    expect(onOpen).toHaveBeenCalledOnce();
    expect(onOpen).toHaveBeenCalledWith();
  });
});
