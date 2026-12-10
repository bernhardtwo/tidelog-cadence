# Tidelog Cadence

Tidelog Cadence structures your day into blocks. Each block can carry alarms, pomodoro cycles and
movement breaks, so the rhythm of work and rest is planned once and then simply followed. It is the
open source rewrite of Cadence in Rust with Tauri 2, wearing the Tidelog visual identity.

Every large feature lives in a module under `modules/<id>/`. See `modules/README.md`.

## Build and run

Requirements: Rust (pinned in `rust-toolchain.toml`), Node 24 with pnpm, and `just`. On Linux, the
WebKitGTK development packages that Tauri 2 needs.

```sh
pnpm install
just dev                       # runs the app with a throwaway profile
just check                     # everything CI runs
```

All data lives under one profile directory. Pass `--profile <dir>` to keep it somewhere else.

## License

The code is under the Mozilla Public License 2.0 (`LICENSE`). The name, the icon and the mascots are
not licensed with the code: see `TRADEMARKS.md`. The bundled fonts are under the SIL Open Font
License 1.1, next to each font file.
