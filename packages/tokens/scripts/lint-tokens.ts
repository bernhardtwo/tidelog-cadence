import { readdirSync, readFileSync } from "node:fs";
import { join, relative } from "node:path";
import { lintSource, lintWave } from "../src/lint.ts";

const root = new URL("../../..", import.meta.url).pathname;
const SKIP = new Set([".git", "node_modules", "dist", "generated", "target", "gen"]);
const EXTENSIONS = /\.(?:ts|tsx|css|html)$/;
const TEXT = /\.(?:ts|tsx|js|mjs|css|html|svg|json|md|rs|toml|ya?ml)$/;
const ROOTS = ["ui", "packages", "modules"];
const TOKENS = join("packages", "tokens");

function* walk(directory: string): Generator<string> {
  let entries: import("node:fs").Dirent[];
  try {
    entries = readdirSync(directory, { withFileTypes: true });
  } catch {
    return;
  }
  for (const entry of entries) {
    const path = join(directory, entry.name);
    if (entry.isDirectory()) {
      if (!SKIP.has(entry.name) && relative(root, path) !== TOKENS) {
        yield* walk(path);
      }
    } else {
      yield path;
    }
  }
}

const designViolations = ROOTS.flatMap((name) =>
  [...walk(join(root, name))]
    .filter((path) => EXTENSIONS.test(path) && !path.endsWith(".test.ts"))
    .flatMap((path) => lintSource(relative(root, path), readFileSync(path, "utf8"))),
);

const waveViolations = [...walk(root)]
  .filter((path) => TEXT.test(path))
  .flatMap((path) => lintWave(relative(root, path), readFileSync(path, "utf8")));

for (const violation of [...designViolations, ...waveViolations]) {
  process.stderr.write(
    `${violation.path}:${violation.line}: ${violation.kind} outside tokens: ${violation.text}\n`,
  );
}
process.exitCode = designViolations.length + waveViolations.length === 0 ? 0 : 1;
