import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { useState } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { DayAction } from "./backend.ts";
import { FocusScreen } from "./FocusScreen.tsx";
import { currentView, NO_ACTIONS, sampleDay } from "./fixtures.ts";
import type { DayView } from "./view.ts";

afterEach(cleanup);

const RUNNING = sampleDay();
const PAUSED = sampleDay({
  current: currentView({ paused: true }),
  actions: { ...NO_ACTIONS, canResume: true },
});

const live: { update: (day: DayView) => void } = { update: () => undefined };

function Live({ onAction }: { readonly onAction: (action: DayAction) => void }) {
  const [day, setDay] = useState(RUNNING);
  live.update = setDay;
  return <FocusScreen day={day} locale="en" onAction={onAction} onExit={() => undefined} />;
}

describe("FocusScreen", () => {
  it("resumes with Space pressed as soon as a paused day is drawn", async () => {
    const onAction = vi.fn((_action: DayAction) => undefined);
    render(<Live onAction={onAction} />);
    expect(screen.getByText("Space to pause")).toBeTruthy();
    let pressed = false;
    const observer = new MutationObserver(() => {
      if (!pressed && document.body.textContent?.includes("Paused, Space to resume")) {
        pressed = true;
        fireEvent.keyDown(window, { key: " " });
      }
    });
    observer.observe(document.body, { childList: true, subtree: true, characterData: true });
    await Promise.resolve().then(() => live.update(PAUSED));
    await waitFor(() => expect(pressed).toBe(true));
    observer.disconnect();
    expect(onAction.mock.calls).toEqual([[{ kind: "resume" }]]);
  });
});
