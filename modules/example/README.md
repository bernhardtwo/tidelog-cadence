# Example module

The smallest complete module, meant to be copied. It greets a name using its two settings and
keeps a log of the pomodoro events it receives from the core.

| Piece               | Where                                                                 |
| ------------------- | --------------------------------------------------------------------- |
| Manifest            | `module.toml`: two commands, two settings, no network, no permissions |
| Logic with tests    | `crate/src/logic.rs`, `crate/tests/logic.rs`                          |
| Plugin and commands | `crate/src/lib.rs`                                                    |
| Permissions         | `crate/permissions/default.toml`, one `allow-` per command            |
| View with tests     | `ui/index.tsx`, `ui/index.test.tsx`                                   |

It needs no permissions: it writes only `pomodoro.log` in its own store and reaches no host.
