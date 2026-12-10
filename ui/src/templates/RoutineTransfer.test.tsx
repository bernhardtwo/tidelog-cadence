import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { ImportPreview } from "./model.ts";
import { RoutineTransfer, type RoutineTransferActions } from "./RoutineTransfer.tsx";

afterEach(cleanup);

const preview = (overrides: Partial<ImportPreview> = {}): ImportPreview => ({
  fileName: "sunday.json",
  routines: [{ id: "sunday", name: "Slow Sunday", days: ["sat", "sun"], blocks: 2 }],
  replacedDays: ["sat"],
  newActivities: ["Garden"],
  issues: [],
  ...overrides,
});

const actions = (overrides: Partial<RoutineTransferActions> = {}): RoutineTransferActions => ({
  pick: vi.fn(async () => preview()),
  confirm: vi.fn(async () => []),
  cancel: vi.fn(async () => undefined),
  export: vi.fn(async () => "week.tidelog-routine.json"),
  ...overrides,
});

describe("RoutineTransfer", () => {
  it("previews a file and imports it only when confirmed", async () => {
    const onImported = vi.fn();
    const given = actions();
    render(
      <RoutineTransfer locale="en" disabled={false} actions={given} onImported={onImported} />,
    );
    await userEvent.click(screen.getByRole("button", { name: "Import routine" }));
    const panel = screen.getByRole("region", { name: "Import sunday.json" });
    expect(panel.textContent).toContain("Slow Sunday");
    expect(panel.textContent).toContain("Sat, Sun · 2 blocks");
    expect(panel.textContent).toContain("Replaces Sat");
    expect(panel.textContent).toContain("New activities: Garden");
    expect(given.confirm).not.toHaveBeenCalled();
    await userEvent.click(screen.getByRole("button", { name: "Import" }));
    expect(given.confirm).toHaveBeenCalledOnce();
    expect(onImported).toHaveBeenCalledOnce();
    expect(screen.queryByRole("region", { name: "Import sunday.json" })).toBe(null);
  });

  it("shows the problems of an invalid file and does not let it be imported", async () => {
    const given = actions({
      pick: vi.fn(async () =>
        preview({
          issues: [
            { location: "routines[0].blocks[0]", message: "fixed blocks need a start time" },
          ],
        }),
      ),
    });
    render(<RoutineTransfer locale="en" disabled={false} actions={given} onImported={vi.fn()} />);
    await userEvent.click(screen.getByRole("button", { name: "Import routine" }));
    expect(screen.getByText("routines[0].blocks[0]: fixed blocks need a start time")).toBeTruthy();
    expect(screen.getByRole("button", { name: "Import" })).toHaveProperty("disabled", true);
    await userEvent.click(screen.getByRole("button", { name: "Cancel" }));
    expect(given.cancel).toHaveBeenCalledOnce();
    expect(screen.queryByRole("region")).toBe(null);
  });

  it("reports a file that cannot be read and does nothing when the dialog is closed", async () => {
    const given = actions({
      pick: vi
        .fn<RoutineTransferActions["pick"]>()
        .mockResolvedValueOnce(null)
        .mockRejectedValueOnce("not a Tidelog routine file"),
    });
    render(<RoutineTransfer locale="en" disabled={false} actions={given} onImported={vi.fn()} />);
    await userEvent.click(screen.getByRole("button", { name: "Import routine" }));
    expect(screen.queryByRole("region")).toBe(null);
    await userEvent.click(screen.getByRole("button", { name: "Import routine" }));
    expect(screen.getByText("not a Tidelog routine file")).toBeTruthy();
  });

  it("exports and names the file it wrote", async () => {
    const given = actions();
    render(<RoutineTransfer locale="es" disabled={false} actions={given} onImported={vi.fn()} />);
    await userEvent.click(screen.getByRole("button", { name: "Exportar rutinas" }));
    expect(screen.getByText("Guardado como week.tidelog-routine.json")).toBeTruthy();
  });

  it("asks to save or revert unsaved changes before importing", () => {
    render(<RoutineTransfer locale="en" disabled actions={actions()} onImported={vi.fn()} />);
    expect(screen.getByRole("button", { name: "Import routine" })).toHaveProperty("disabled", true);
    expect(screen.getByRole("button", { name: "Export routines" })).toHaveProperty(
      "disabled",
      true,
    );
  });
});
