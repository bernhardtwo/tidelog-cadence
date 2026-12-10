import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { describe, expect, it } from "vitest";
import { discoverModules, ModuleManifestError, renderRegistry } from "./vite-plugin-modules.ts";

function modulesRoot(entries: Record<string, string>, withUi = true): string {
  const root = mkdtempSync(join(tmpdir(), "cadence-modules-"));
  for (const [folder, toml] of Object.entries(entries)) {
    mkdirSync(join(root, folder, "ui"), { recursive: true });
    writeFileSync(join(root, folder, "module.toml"), toml);
    if (withUi) {
      writeFileSync(join(root, folder, "ui", "index.tsx"), "export default () => null;\n");
    }
  }
  return root;
}

const manifest = (id: string) =>
  `id = "${id}"\ntitle = "${id.toUpperCase()}"\nroute = "/${id}"\nversion = "0.1.0"\n`;

describe("module discovery for the UI", () => {
  it("finds every module with its route, sorted by id", () => {
    const root = modulesRoot({ zeta: manifest("zeta"), alpha: manifest("alpha") });
    const found = discoverModules(root);
    expect(found.map((m) => m.id)).toEqual(["alpha", "zeta"]);
    expect(found[0]?.route).toBe("/alpha");
    expect(found[0]?.entry).toBe(join(root, "alpha", "ui", "index.tsx"));
  });

  it("rejects a manifest whose id does not match its folder", () => {
    const root = modulesRoot({ gamma: manifest("alpha") });
    expect(() => discoverModules(root)).toThrow(ModuleManifestError);
  });

  it("rejects a module without a UI entry", () => {
    const root = modulesRoot({ alpha: manifest("alpha") }, false);
    expect(() => discoverModules(root)).toThrow(/no ui\/index.tsx/);
  });

  it("discovers the same modules the Rust build registers", () => {
    const found = discoverModules(resolve(import.meta.dirname, "..", "modules"));
    expect(found.map((m) => m.id)).toContain("example");
  });

  it("renders lazy imports keyed by id", () => {
    const code = renderRegistry([
      { id: "alpha", title: "Alpha", route: "/alpha", entry: "/m/alpha/ui/index.tsx" },
    ]);
    expect(code).toContain('id: "alpha"');
    expect(code).toContain('load: () => import("/m/alpha/ui/index.tsx")');
  });
});
