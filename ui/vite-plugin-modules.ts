import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { parse } from "smol-toml";
import type { Plugin } from "vite";

export const VIRTUAL_ID = "virtual:cadence-modules";
const RESOLVED_ID = `\0${VIRTUAL_ID}`;
const ID_PATTERN = /^[a-z][a-z0-9_]*$/;

export interface DiscoveredModule {
  readonly id: string;
  readonly title: string;
  readonly route: string;
  readonly entry: string;
}

export class ModuleManifestError extends Error {
  override name = "ModuleManifestError";
}

function field(table: Record<string, unknown>, key: string, path: string): string {
  const value = table[key];
  if (typeof value !== "string" || value.length === 0) {
    throw new ModuleManifestError(`${path}: missing string field ${key}`);
  }
  return value;
}

export function discoverModules(modulesRoot: string): DiscoveredModule[] {
  const found: DiscoveredModule[] = [];
  for (const folder of readdirSync(modulesRoot)) {
    const path = join(modulesRoot, folder, "module.toml");
    if (!existsSync(path)) {
      continue;
    }
    const table = parse(readFileSync(path, "utf8")) as Record<string, unknown>;
    const id = field(table, "id", path);
    if (!ID_PATTERN.test(id)) {
      throw new ModuleManifestError(`${path}: invalid id ${id}`);
    }
    if (id !== folder) {
      throw new ModuleManifestError(`${path}: id ${id} does not match folder ${folder}`);
    }
    const entry = join(modulesRoot, folder, "ui", "index.tsx");
    if (!existsSync(entry)) {
      throw new ModuleManifestError(`${path}: no ui/index.tsx`);
    }
    found.push({
      id,
      title: field(table, "title", path),
      route: field(table, "route", path),
      entry,
    });
  }
  return found.sort((a, b) => a.id.localeCompare(b.id));
}

export function renderRegistry(modules: readonly DiscoveredModule[]): string {
  const items = modules.map(
    (m) =>
      `  { id: ${JSON.stringify(m.id)}, title: ${JSON.stringify(m.title)}, route: ${JSON.stringify(m.route)}, load: () => import(${JSON.stringify(m.entry)}) },`,
  );
  return `export const modules = [\n${items.join("\n")}\n];\n`;
}

export function cadenceModules(modulesRoot: string): Plugin {
  return {
    name: "cadence-modules",
    resolveId(id) {
      return id === VIRTUAL_ID ? RESOLVED_ID : null;
    },
    load(id) {
      if (id !== RESOLVED_ID) {
        return null;
      }
      const modules = discoverModules(modulesRoot);
      for (const module of modules) {
        this.addWatchFile(join(modulesRoot, module.id, "module.toml"));
      }
      return renderRegistry(modules);
    },
  };
}
