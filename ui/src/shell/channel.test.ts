import { describe, expect, it, vi } from "vitest";

const created: { handler: ((message: unknown) => void) | undefined; id: number }[] = [];

vi.mock("@tauri-apps/api/core", () => ({
  Channel: class {
    readonly id: number;
    constructor(handler?: (message: unknown) => void) {
      this.id = created.length + 1;
      created.push({ handler, id: this.id });
    }
    toJSON() {
      return `__CHANNEL__:${this.id}`;
    }
  },
  invoke: vi.fn(),
}));

const { moduleChannel } = await import("./backend.ts");

describe("module channels", () => {
  it("wraps a Tauri channel that delivers every message to the handler", () => {
    const seen: string[] = [];
    const channel = moduleChannel<string>((message) => seen.push(message));
    expect(JSON.stringify({ channel })).toBe('{"channel":"__CHANNEL__:1"}');
    created[0]?.handler?.("first");
    created[0]?.handler?.("second");
    expect(seen).toEqual(["first", "second"]);
  });

  it("gives every call a channel of its own", () => {
    const first = moduleChannel(() => undefined);
    const second = moduleChannel(() => undefined);
    expect(first.toJSON()).not.toBe(second.toJSON());
  });
});
