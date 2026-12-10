import { readdirSync, readFileSync } from "node:fs";
import { join, relative } from "node:path";
import { lintSource } from "../src/lint.ts";

const root = new URL("../../..", import.meta.url).pathname;
const SKIP = new Set(["node_modules", "dist", "generated", "target", "gen"]);
const EXTENSIONS = /\.(?:ts|tsx|css|html)$/;
const ROOTS = ["ui", "packages", "modules"];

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
      if (!SKIP.has(entry.name) && relative(root, path) !== join("packages", "tokens")) {
        yield* walk(path);
      }
    } else if (EXTENSIONS.test(entry.name) && !entry.name.endsWith(".test.ts")) {
      yield path;
    }
  }
}

const violations = ROOTS.flatMap((name) =>
  [...walk(join(root, name))].flatMap((path) =>
    lintSource(relative(root, path), readFileSync(path, "utf8")),
  ),
);

for (const violation of violations) {
  process.stderr.write(
    `${violation.path}:${violation.line}: ${violation.kind} outside tokens: ${violation.text}\n`,
  );
}
process.exitCode = violations.length === 0 ? 0 : 1;
