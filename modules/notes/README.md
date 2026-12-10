# Notes module

Quick notes for whatever crosses your mind during a block. Press Cmd+N on macOS or Ctrl+N on
Linux anywhere in Cadence to open the module with the cursor in a new note, then Cmd or Ctrl and
Enter to save it.

| Piece               | Where                                                                          |
| ------------------- | ------------------------------------------------------------------------------ |
| Manifest            | `module.toml`: four commands, the `mod+n` shortcut, no network, no permissions |
| Notebook with tests | `crate/src/notebook.rs`, `crate/tests/notes.rs`                                |
| Plugin and commands | `crate/src/lib.rs`                                                             |
| View with tests     | `ui/index.tsx`, `ui/index.test.tsx`                                            |

Notes live in `notes.json` inside the module's own store, as a versioned document. It needs no
permissions and reaches no host.
