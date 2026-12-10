# Modules

Every large feature of Tidelog Cadence is a module: a folder under `modules/<id>/` with a manifest,
a Rust crate compiled into the app as a Tauri plugin, and a React view. Modules are off until the
user turns them on in Settings.

## Layout

```
modules/<id>/
  module.toml          the manifest
  README.md            what the module does and why it needs each permission
  crate/               Rust: Cargo.toml, build.rs, src/, tests/, permissions/
  ui/                  React: index.tsx (default export), tests, package.json
```

Start by copying `modules/example`, rename `example` everywhere, then run:

```sh
cargo xtask sync-modules   # adds the crate to app/Cargo.toml
pnpm install
just check
```

Nothing else in the core needs editing: `app/build.rs` registers the plugin and the UI builds a
route from the same manifest.

## The manifest

```toml
id = "example"                      # folder name, [a-z][a-z0-9_]*
title = "Example"
version = "0.1.0"                   # MAJOR.MINOR.PATCH
author = "Your name"
license = "MPL-2.0"                 # MPL-2.0 or a permissive license compatible with it
crate = "cadence-module-example"    # always cadence-module-<id>
route = "/example"                  # always /<id>
platforms = ["macos", "linux"]
commands = ["greet"]                # every command the UI may call
network = ["api.example.com"]       # exact https hosts, nothing else is reachable
permissions = []                    # microphone, sidecar, files

[[settings]]
key = "greeting"
label = "Greeting"
kind = "text"                       # text, toggle, number (min, max), choice (options)
default = "Hello"
```

Unknown keys are rejected. Ask only for what the module uses: reviewers read the manifest first.

## Rules

- **Disk.** Use `ModuleContext::store()`, rooted at `<profile>/modules/<id>/`. It rejects absolute
  paths, `..` and symlinks that leave the folder. `std::fs` is forbidden in module crates.
- **Network.** Use `ModuleContext::http()`. It only speaks https to the hosts in `network`, and
  checks every redirect. `reqwest` and every other network crate are forbidden.
- **Secrets.** Keep tokens and passwords in `ModuleContext::secrets()`, never in files. It is the
  system keychain (macOS Keychain, the Secret Service on Linux) under the service
  `app.tidelog.cadence` and the account `<id>/<key>`, so a module only ever sees its own entries.
  Keys are 1 to 64 characters from `a-z`, `0-9`, `_` and `-`.
- **Browser.** `ModuleContext::open_external(url)` opens an https URL in the system browser, only
  when its host is in `network`.
- **OAuth redirect.** `ModuleContext::oauth_loopback(port, path)` binds `127.0.0.1:<port>` (1024
  or above) before the browser opens; `wait()` then returns the query of the first GET on `path`,
  answers a short "you can close this tab" page and closes the port. Other paths get a 404. It
  gives up after five minutes, or after `within(duration)`.
- **Events.** Subscribe with `ModuleContext::on_event()`. The core publishes on its own typed bus;
  modules cannot publish, and they only receive what was published while they were on. Tauri's
  global `emit` and `listen` are forbidden.
- **Commands.** Wrap the handler with `ModuleContext::gated(...)` so turning the module off takes
  effect at once. Keep commands thin: logic lives in plain functions with tests.
- **UI.** The view gets `invoke`, already scoped to `plugin:<id>|*`, and the locale. Importing
  `@tauri-apps/*` or the app shell is a lint error. Use `@tidelog-cadence/ui-kit` and the design
  tokens; colors, font families and radii outside the tokens fail `just lint`.
- **Dependencies.** Module crates may depend on `cadence-host`, `cadence-manifest`, `serde`,
  `serde_json`, `tauri` and `thiserror`, and build with `tauri-plugin`. A module that needs more
  gets an entry in `MODULE_EXTRA_DEPENDENCIES` in `xtask/src/modules.rs`, reviewed like any code.
- **Lints.** `modules/clippy.toml` forbids processes, `std::fs`, `std::net`, environment reads,
  window and webview access, script injection, capability changes and the host's own keychain
  and browser backends.
- **Tests.** Add `cadence-host` with `features = ["test-support"]` to `dev-dependencies` only.
  It brings `ScopedHttp::allowing_plain_http`, `MockServer` (a local http server with scripted
  answers that records every request), `SecretStore::in_memory`, `HostBackends::fake`,
  `MemorySecrets` and `RecordingOpener`. Tests never touch the real keychain, open a browser or
  reach a real service.

## What CI checks

| Check                           | Fails when                                                                        |
| ------------------------------- | --------------------------------------------------------------------------------- |
| `cargo xtask check-modules`     | `app/Cargo.toml` does not list exactly the modules on disk                        |
| `cargo xtask check-permissions` | `commands`, `build.rs`, `generate_handler!` and `permissions/default.toml` differ |
| `cargo xtask check-deps`        | a module crate depends on something outside the allowlist                         |
| `cargo clippy`                  | a module uses a forbidden API                                                     |
| `cargo deny`                    | a banned crate (network, shell, fs plugins, OpenSSL) enters the tree              |
| `biome`                         | a module view imports the Tauri API or the app shell                              |

These are guard rails, not a sandbox: modules run in the app's process, and code review is the
real boundary.

## How turning a module on and off works

The first time a module is turned on in a run of the app, the core grants its `<id>:default`
capability to the main window. A gate in the core then turns the module's commands and events on
and off without a restart. Tauri cannot take a capability back while the app runs, so the gate is
what keeps a module off until the next start, when only enabled modules get a capability.
Capabilities are only ever built from ids compiled into the app.
