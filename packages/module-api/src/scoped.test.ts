import { describe, expect, it, vi } from "vitest";
import { scopedInvoke } from "./index.ts";

describe("scoped invoke", () => {
  it("prefixes every command with the module plugin", async () => {
    const raw = vi.fn().mockResolvedValue("pong");
    const invoke = scopedInvoke("example", raw);
    await expect(invoke<string>("greet", { name: "Ada" })).resolves.toBe("pong");
    expect(raw).toHaveBeenCalledWith("plugin:example|greet", { name: "Ada" });
  });

  it("refuses commands that try to leave the module", async () => {
    const raw = vi.fn();
    const invoke = scopedInvoke("example", raw);
    await expect(invoke("other|greet")).rejects.toThrow("invalid command");
    await expect(invoke("plugin:core|x")).rejects.toThrow("invalid command");
    expect(raw).not.toHaveBeenCalled();
  });
});
