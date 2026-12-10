import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const fakes = vi.hoisted(() => {
  class FakeTerminal {
    cols = 80;
    rows = 24;
    options: Record<string, unknown>;
    written: string[] = [];
    data: ((data: string) => void)[] = [];
    binary: ((data: string) => void)[] = [];
    resized: ((size: { cols: number; rows: number }) => void)[] = [];
    opened: HTMLElement | null = null;
    disposed = false;
    constructor(options: Record<string, unknown>) {
      this.options = { ...options };
      fakes.terminals.push(this);
    }
    addons: unknown[] = [];
    loadAddon(addon: unknown) {
      if (addon instanceof fakes.FakeWebgl && this.opened === null) {
        throw new Error("webgl before open");
      }
      if (addon instanceof fakes.FakeWebgl && fakes.webglFails) {
        throw new Error("no webgl");
      }
      this.addons.push(addon);
    }
    open(element: HTMLElement) {
      this.opened = element;
    }
    write(data: string | Uint8Array) {
      this.written.push(typeof data === "string" ? data : new TextDecoder().decode(data));
    }
    onData(handler: (data: string) => void) {
      this.data.push(handler);
      return { dispose() {} };
    }
    onBinary(handler: (data: string) => void) {
      this.binary.push(handler);
      return { dispose() {} };
    }
    onResize(handler: (size: { cols: number; rows: number }) => void) {
      this.resized.push(handler);
      return { dispose() {} };
    }
    focus() {}
    dispose() {
      this.disposed = true;
    }
    text() {
      return this.written.join("");
    }
  }
  class FakeWebgl {
    dispose() {}
  }
  return { terminals: [] as FakeTerminal[], FakeTerminal, FakeWebgl, webglFails: false };
});

vi.mock("@xterm/xterm", () => ({ Terminal: fakes.FakeTerminal }));
vi.mock("@xterm/addon-fit", () => ({
  FitAddon: class {
    fit() {}
  },
}));
vi.mock("@xterm/addon-webgl", () => ({ WebglAddon: fakes.FakeWebgl }));
vi.mock("@xterm/xterm/css/xterm.css", () => ({}));

const { SessionStore, TerminalPanel } = await import("./index.tsx");

type Handler = (message: unknown) => void;

function backend(options: { fail?: boolean; states?: Record<number, string> } = {}) {
  let next = 7;
  const invoke = vi.fn(async (command: string) => {
    if (command === "open_session") {
      if (options.fail === true) {
        throw new Error("module terminal has no sidecar permission");
      }
      const id = next;
      next += 1;
      return id;
    }
    if (command === "list") {
      return Object.entries(options.states ?? {}).map(([id, state]) => ({
        id: Number(id),
        state,
        exited: state === "finished",
      }));
    }
    if (command === "write" || command === "resize" || command === "close") {
      return null;
    }
    throw new Error(command);
  });
  const handlers: Handler[] = [];
  const channel = vi.fn((handler: Handler) => {
    handlers.push(handler);
    return { toJSON: () => `channel-${handlers.length}` };
  });
  return { invoke, channel, handlers };
}

function show(fake: ReturnType<typeof backend>, locale: "en" | "es" = "en") {
  return render(
    <TerminalPanel
      store={new SessionStore()}
      invoke={fake.invoke as never}
      channel={fake.channel as never}
      locale={locale}
      summoned={0}
    />,
  );
}

function encoded(text: string): string {
  return btoa(String.fromCharCode(...new TextEncoder().encode(text)));
}

beforeEach(() => {
  fakes.terminals.length = 0;
  fakes.webglFails = false;
  vi.stubGlobal(
    "ResizeObserver",
    class {
      observe() {}
      disconnect() {}
    },
  );
});

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

describe("Terminal", () => {
  it("opens a shell on the first visit and streams its output", async () => {
    const fake = backend();
    show(fake);
    await screen.findByRole("tab", { name: /Shell 1/ });
    expect(fake.invoke).toHaveBeenCalledWith("open_session", {
      cols: 80,
      rows: 24,
      channel: expect.objectContaining({}),
    });
    const terminal = fakes.terminals[0];
    expect(terminal?.opened).not.toBeNull();
    act(() => fake.handlers[0]?.({ kind: "output", data: encoded("héllo\r\n") }));
    expect(terminal?.text()).toContain("héllo");
  });

  it("draws with the WebGL renderer so the page needs no inline styles", async () => {
    show(backend());
    await screen.findByRole("tab", { name: /Shell 1/ });
    expect(fakes.terminals[0]?.addons.some((addon) => addon instanceof fakes.FakeWebgl)).toBe(true);
  });

  it("keeps the default renderer when WebGL is not available", async () => {
    fakes.webglFails = true;
    const fake = backend();
    show(fake);
    await screen.findByRole("tab", { name: /Shell 1/ });
    expect(fakes.terminals[0]?.addons.some((addon) => addon instanceof fakes.FakeWebgl)).toBe(
      false,
    );
    act(() => fake.handlers[0]?.({ kind: "output", data: encoded("ok") }));
    expect(fakes.terminals[0]?.text()).toContain("ok");
  });

  it("sends keystrokes and size changes to its session", async () => {
    const fake = backend();
    show(fake);
    await waitFor(() =>
      expect(fake.invoke).toHaveBeenCalledWith("open_session", expect.anything()),
    );
    const terminal = fakes.terminals[0];
    await waitFor(() => expect(terminal?.data.length).toBe(1));
    terminal?.data[0]?.("ls\r");
    terminal?.resized[0]?.({ cols: 120, rows: 40 });
    expect(fake.invoke).toHaveBeenCalledWith("write", { id: 7, data: "ls\r" });
    expect(fake.invoke).toHaveBeenCalledWith("resize", { id: 7, cols: 120, rows: 40 });
  });

  it("forwards binary input such as mouse reports as base64", async () => {
    const fake = backend();
    show(fake);
    const terminal = await waitFor(() => {
      const found = fakes.terminals[0];
      expect(found?.binary.length).toBe(1);
      return found;
    });
    terminal?.binary[0]?.("\x1b[M !!\xff");
    expect(fake.invoke).toHaveBeenCalledWith("write", {
      id: 7,
      data: "G1tNICEh/w==",
      encoding: "base64",
    });
  });

  it("opens more sessions in tabs and closes the active one", async () => {
    const fake = backend();
    show(fake);
    await screen.findByRole("tab", { name: /Shell 1/ });
    fireEvent.click(screen.getByRole("button", { name: "New session" }));
    const second = await screen.findByRole("tab", { name: /Shell 2/ });
    expect(second.getAttribute("aria-selected")).toBe("true");
    await waitFor(() => expect(fakes.terminals[1]?.data.length).toBe(1));
    fireEvent.click(screen.getByRole("button", { name: "Close session" }));
    await waitFor(() => expect(screen.queryByRole("tab", { name: /Shell 2/ })).toBeNull());
    expect(fake.invoke).toHaveBeenCalledWith("close", { id: 8 });
    expect(fakes.terminals[1]?.disposed).toBe(true);
    const first = screen.getByRole("tab", { name: /Shell 1/ });
    expect(first.getAttribute("aria-selected")).toBe("true");
    fireEvent.click(screen.getByRole("button", { name: "Close session" }));
    await screen.findByText("No sessions. Press New to start a shell.");
    expect(fake.invoke).toHaveBeenCalledWith("close", { id: 7 });
  });

  it("switches between sessions by their tabs", async () => {
    const fake = backend();
    show(fake);
    await screen.findByRole("tab", { name: /Shell 1/ });
    fireEvent.click(screen.getByRole("button", { name: "New session" }));
    await screen.findByRole("tab", { name: /Shell 2/ });
    fireEvent.click(screen.getByRole("tab", { name: /Shell 1/ }));
    expect(screen.getByRole("tab", { name: /Shell 1/ }).getAttribute("aria-selected")).toBe("true");
    const panel = screen.getByRole("tabpanel");
    expect(panel.firstElementChild).toBe(fakes.terminals[0]?.opened);
  });

  it("marks an exited session and stops sending it keys", async () => {
    const fake = backend();
    show(fake);
    await screen.findByRole("tab", { name: /Shell 1/ });
    const terminal = fakes.terminals[0];
    await waitFor(() => expect(terminal?.data.length).toBe(1));
    act(() => fake.handlers[0]?.({ kind: "exit", code: 0 }));
    expect(terminal?.text()).toContain("Process exited");
    await screen.findByRole("tab", { name: /Shell 1.*Exited/ });
    terminal?.data[0]?.("x");
    expect(fake.invoke).not.toHaveBeenCalledWith("write", expect.anything());
  });

  it("says so in the terminal when a shell cannot start", async () => {
    const fake = backend({ fail: true });
    show(fake);
    await waitFor(() => expect(fakes.terminals[0]?.text()).toContain("Could not start a shell"));
    expect(fakes.terminals[0]?.text()).toContain("no sidecar permission");
  });

  it("shows what each session is doing", async () => {
    const fake = backend({ states: { 7: "working" } });
    show(fake);
    await screen.findByRole("tab", { name: /Shell 1.*Working/ });
  });

  it("speaks Spanish", async () => {
    const fake = backend();
    show(fake, "es");
    await screen.findByRole("tab", { name: /Sesión 1/ });
    expect(screen.getByRole("button", { name: "Nueva sesión" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "Cerrar sesión" })).toBeTruthy();
  });

  it("themes the terminal from the page tokens", async () => {
    document.documentElement.style.setProperty("--tc-text", "token-text");
    document.documentElement.style.setProperty("--tc-font-code", "token-code");
    const fake = backend();
    show(fake);
    await screen.findByRole("tab", { name: /Shell 1/ });
    const terminal = fakes.terminals[0];
    expect(terminal?.options["theme"]).toMatchObject({ foreground: "token-text" });
    expect(terminal?.options["fontFamily"]).toBe("token-code");
  });
});
