# Tidelog Cadence

> Pre-release version, ahead of the January 2027 launch.

Tidelog Cadence structures your day into blocks. Each block can carry alarms, pomodoro cycles and
movement breaks, so the rhythm of work and rest is planned once and then simply followed. It is the
open source rewrite of Cadence in Rust with Tauri 2, wearing the Tidelog visual identity.

Every large feature lives in a module under `modules/<id>/`. See `modules/README.md`.

## Build and run

Requirements: Rust (pinned in `rust-toolchain.toml`), Node 24 with pnpm, and `just`. On Linux, the
WebKitGTK development packages that Tauri 2 needs.

```sh
pnpm install
just dev                       # Vite and the app together, with a throwaway profile
just check                     # everything CI runs
```

All data lives under one profile directory. `just dev` makes a new temporary one on every run and
prints its path. To keep your data between runs, give it a fixed directory, either as an argument
or through `CADENCE_PROFILE`:

```sh
just dev ~/cadence-dev-profile
CADENCE_PROFILE=~/cadence-dev-profile just dev
```

A built app takes the same flag: `tidelog-cadence --profile <dir>`. Without it, the app uses the
system data directory (`~/Library/Application Support/app.tidelog.cadence` on macOS,
`$XDG_DATA_HOME/app.tidelog.cadence` on Linux).

## Routines and the MCP server

Routines travel as open `tidelog-routine` files (`docs/formats/tidelog-routine-v1.md`). The
Templates screen imports one, with a preview first, and exports the whole week.

The app also ships `cadence-mcp`, a Model Context Protocol server that speaks over stdio and opens
no network port. It offers four tools: `list_routines`, `create_routine`, `import_routine` and
`export_routine`. When the app is running on the same profile, the server hands every change to the
app, which checks it and saves it; otherwise the server checks it and writes the template itself,
atomically and under a lock. An invalid routine never changes the template.

The binary sits next to the app: `/Applications/Tidelog Cadence.app/Contents/MacOS/cadence-mcp` on
macOS, or `target/release/cadence-mcp` after `cargo build --release -p cadence-mcp`. It takes the
same `--profile <dir>` flag as the app and uses the same default.

Claude Code:

```sh
claude mcp add cadence -- "/Applications/Tidelog Cadence.app/Contents/MacOS/cadence-mcp"
claude mcp add cadence-dev -- /path/to/cadence-mcp --profile ~/cadence-dev-profile
```

Other clients that read an `mcpServers` JSON file (Claude Desktop, Cursor and similar):

```json
{
  "mcpServers": {
    "cadence": {
      "command": "/Applications/Tidelog Cadence.app/Contents/MacOS/cadence-mcp",
      "args": []
    }
  }
}
```

## License

The code is under the Mozilla Public License 2.0 (`LICENSE`). The name, the icon and the mascots are
not licensed with the code: see `TRADEMARKS.md`. The bundled fonts are under the SIL Open Font
License 1.1, next to each font file.
