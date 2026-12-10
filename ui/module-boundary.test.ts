import { execFileSync } from "node:child_process";
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { afterAll, describe, expect, it } from "vitest";

const root = resolve(import.meta.dirname, "..");
const biome = resolve(root, "node_modules", ".bin", "biome");
const probeRoot = resolve(root, "modules", `probe_${process.pid}`);
const SOURCE = 'import { invoke } from "@tauri-apps/api/core";\nexport const x = invoke;\n';

function lint(path: string): string {
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, SOURCE);
  try {
    execFileSync(biome, ["lint", path], { cwd: root, stdio: ["ignore", "pipe", "pipe"] });
    return "";
  } catch (error) {
    const failure = error as { stdout?: Buffer; stderr?: Buffer };
    return `${failure.stdout?.toString() ?? ""}${failure.stderr?.toString() ?? ""}`;
  }
}

afterAll(() => rmSync(probeRoot, { recursive: true, force: true }));

describe("module UI boundary", () => {
  it("forbids modules from importing the Tauri API", () => {
    expect(lint(resolve(probeRoot, "ui", "view.ts"))).toContain("noRestrictedImports");
  });

  it("lets the rest of the module folder alone", () => {
    expect(lint(resolve(probeRoot, "tools", "view.ts"))).not.toContain("noRestrictedImports");
  });
});
