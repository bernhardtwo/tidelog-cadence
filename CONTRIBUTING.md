# Contributing

Thanks for helping. Read this file before opening a pull request.

## Developer Certificate of Origin

Every commit must carry a `Signed-off-by` line with your real name and email, which certifies the
[Developer Certificate of Origin 1.1](https://developercertificate.org/): you wrote the change or
have the right to submit it under the project's license. `git commit -s` adds the line.

## Workflow

- `just check` must pass before you push. It runs exactly what CI runs.
- Write the failing test first, then the code.
- Commits follow Conventional Commits in English (`feat:`, `fix:`, `test:`, `docs:`, `chore:`).
- No comments in code except tool directives, no dead code, no debugging output, no `unsafe`.
- Errors are typed with `thiserror` in libraries; `anyhow` only at the application edge.
- Logic lives outside React components and Tauri commands, where it can be tested.

## Modules

Every large feature is a module under `modules/<id>/`, with a manifest (`module.toml`), a Rust
crate and a UI package. The full rules are in `modules/README.md`. In short:

- copy `modules/example` and run `cargo xtask sync-modules`;
- declare every command, network host and permission in the manifest, and only the ones you use;
- reach the disk through `ModuleStore` and the network through `ScopedHttp`, never directly;
- `cargo xtask check-modules`, `check-permissions` and `check-deps` must pass.

## Design tokens

`packages/tokens/tokens.json` is the only source of colors, type, spacing and radii.

- Never write a hex color, a font family or a radius outside `packages/tokens`: `just lint` fails.
- After editing `tokens.json`, run `pnpm --filter @tidelog-cadence/tokens generate` and commit the
  generated files.
- Every text color must keep 4.5:1 contrast in dark and light with every accent preset; the
  contrast test enforces it.

### The Tidelog wave

The wave drawn next to "tidelog" is an invariant brand token: `brand.wave` in `tokens.json` (path,
viewBox, stroke width and caps), exported as `BRAND_WAVE` from `@tidelog-cadence/tokens`. It does
not depend on the scheme or on the chosen accent; it only takes the accent through `currentColor`.

- Never redraw, reshape, scale into a new path or copy the wave. Draw it from `BRAND_WAVE`, as
  `Brand` in `packages/ui` does.
- `just lint` fails when the wave path, or the old wave it replaced, appears anywhere outside
  `packages/tokens`.
- A test in `packages/tokens/src/brand.test.ts` pins its exact values. Changing the wave is a
  brand decision, not a refactor: it means changing that test on purpose.
