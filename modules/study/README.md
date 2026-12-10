# Study module

Spaced repetition over Markdown decks, ported from Cadence. Import a deck by pasting its Markdown
or picking a `.md` file, then review the cards due today: Space or Enter reveals the answer and
the keys 1 to 4 grade it as Again, Hard, Good or Easy. Each grade button shows when the card would
come back.

| Piece              | Where                                                                       |
| ------------------ | --------------------------------------------------------------------------- |
| Manifest           | `module.toml`: seven commands, two settings, no network, no permissions     |
| Scheduler          | `crate/src/fsrs.rs`: FSRS-5 in f64 behind the `MemoryModel` trait           |
| Deck format        | `crate/src/card.rs`, `crate/src/deck_parser.rs`                             |
| Deck files         | `crate/src/deck_files.rs`: `decks/*.md` inside the module store             |
| Database           | `crate/src/database.rs`, `crate/src/repository.rs`: SQLite, `study.sqlite3` |
| Queue and commands | `crate/src/queue.rs`, `crate/src/study.rs`, `crate/src/lib.rs`              |
| View               | `ui/index.tsx`, `ui/decks.tsx`, `ui/review.tsx`                             |
| Tests              | `crate/tests/`, `ui/index.test.tsx`                                         |

## Decks

```text
---
deck: networks/transport
tags: [stage-4]
---

Q: Why does DNS use UDP?
A: It avoids the handshake for small queries.

T: Wireshark filter for SYN without ACK
A: tcp.flags.syn == 1 && tcp.flags.ack == 0

C: The TCP handshake has {{3}} packets: {{SYN}}, SYN-ACK and ACK.

@id: dns-port
Q: Which port does DNS use?
A: 53
```

`Q:` cards are self graded, `T:` cards compare the typed answer with the expected one after
collapsing whitespace (case and accents count), and `C:` cards make one card per gap. A card's id
is the hash Cadence uses, so ids match decks studied there; `@id:` pins it so the front can be
edited. Cadence's image occlusion (`IMG:`) and French notes (`FR:`, `PHRASE:`) are reported as
unsupported and skipped. A malformed card is reported with its line and the rest of the deck
still loads.

## Scheduling

The scheduler is a port of Cadence's `fsrs.cpp`: FSRS-5 with its 19 default weights, learning
steps of 1 and 10 minutes, a relearning step of 10 minutes and whole day intervals up to 36500
days. It reproduces 3000 reference steps generated with `fsrs.cpp` with no interval differences
(`crate/tests/golden.rs`). See ADR 0002.

The review queue takes the cards due now and the new cards the day still allows, decks taking
turns; cards still in learning come back once those are done.

## Settings

| Key                 | Meaning                                        | Default |
| ------------------- | ---------------------------------------------- | ------- |
| `new_cards_per_day` | New cards introduced per day, across all decks | 10      |
| `retention`         | Desired retention in percent, from 70 to 99    | 90      |

## Storage

Everything lives in the module store: deck files under `decks/`, written only by an import, and
the scheduling state and review log in `study.sqlite3`. Deleting a deck removes its files; its
cards keep their history, so importing the deck again picks up where it left off. The module
needs no permissions and reaches no host.
