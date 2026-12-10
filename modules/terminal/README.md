# Terminal module

Shells inside Tidelog Cadence: each tab runs your login shell in a pseudo terminal, drawn with
xterm.js and themed from the design tokens. New opens another session, Close ends the one in
front, and each tab says when its session is working, done or has exited.

## Why it needs the sidecar permission

A module cannot start processes. The shells run in `cadence-terminal-host`, a small program of
its own that the manifest names as its sidecar, so the app's process never forks a shell and the
view never waits on one (Cadence kept shells in a separate host process for the same reason).
The module starts one host per session through `ModuleContext::sidecar()`; it asks for no
network and no files.

## How it works

| Piece                          | Where                                                                  |
| ------------------------------ | ---------------------------------------------------------------------- |
| Manifest                       | `module.toml`                                                          |
| Line protocol                  | `protocol/src/lib.rs`, `protocol/tests/protocol.rs`                    |
| Host binary (PTY, shell)       | `host/src/session.rs`, `host/src/main.rs`, `host/tests/binary.rs`      |
| Shell environment              | `host/src/environment.rs`, `host/tests/environment.rs`                 |
| Sessions and output pump       | `crate/src/sessions.rs`, `crate/tests/sessions.rs`                     |
| Working, done, exited          | `crate/src/activity.rs`, `crate/tests/activity.rs`                     |
| Plugin and commands            | `crate/src/lib.rs`                                                     |
| End to end, real host and `sh` | `host/tests/end_to_end.rs`                                             |
| View, theme, with tests        | `ui/index.tsx`, `ui/theme.ts`, `ui/index.test.tsx`, `ui/theme.test.ts` |

The host speaks one JSON object per line. The module sends `open` (`cols`, `rows`) first, then
`input` (`data`, with `encoding` `utf8` or `base64`), `resize` and `close`. The host answers
with `output` (`data` in base64, raw bytes from the terminal), `exit` (`code`, or null when it
is unknown) and `error` (`message`). Unknown types and fields are refused. When its stdin
closes, because the app quit or the session was dropped, the host ends the shell and exits.

The shell is the login shell from the user's account, started as a login shell (`-zsh`) in the
home folder. Its environment follows Cadence's rules: `TERM=xterm-256color`,
`COLORTERM=truecolor`, `TERM_PROGRAM=tidelog-cadence` and its version; tokens, passwords and
the app's own variables (`CADENCE_*`, `TIDELOG_*`, `JIRA_*`, `CLOCKIFY_*`, `SPOTIFY_*`) never
reach it, except Claude Code's own key; another terminal's identity and Claude Code's nesting
markers are dropped, as is the state of the shell the app may have been started from (`PWD`,
`OLDPWD`, `SHLVL`, `_`). `SHELL` comes from the account, `HOME`, `USER` and `LOGNAME` from it
when missing, and on macOS a session without a UTF-8 character type gets `en_US.UTF-8`.
`TIDELOG_TERMINAL_SHELL` in the app's environment picks another shell; the tests use it to run
`/bin/sh`.

The module keeps the sessions, writes to each host from the command that asked and reads its
output on a thread of its own, so every command returns at once. Output goes to the view through
the `tauri::ipc::Channel` that `open_session` receives, never through global events.
Activity follows Cadence: output that keeps coming for 1.5 seconds, apart from the echo of
typing, is work, and 3 seconds of quiet after it is done.

## Commands

| Command        | Arguments               | Answer                              |
| -------------- | ----------------------- | ----------------------------------- |
| `open_session` | `cols`, `rows`, channel | session id; messages on the channel |
| `write`        | `id`, `data`            | nothing                             |
| `resize`       | `id`, `cols`, `rows`    | nothing                             |
| `close`        | `id`                    | nothing                             |
| `list`         |                         | `[{ id, state, exited }]`           |

Channel messages are `{ kind: "output", data }` (base64), `{ kind: "exit", code }` and
`{ kind: "error", message }`. `state` is `idle`, `working` or `finished`.

## Limits

- Sessions live until they are closed or the app quits; turning the module off stops its
  commands but not the shells already running.
- Release bundles must ship `cadence-terminal-host` next to the app's executable; the bundle
  configuration does not do that yet.
- xterm.js draws with its DOM renderer, which adds `<style>` elements at runtime. The app's
  `style-src 'self'` policy blocks them, so colors, the cursor and row sizes may be wrong in the
  app until that is settled (a canvas renderer such as `@xterm/addon-webgl`, or a policy
  change).
