# French module

French vocabulary, everyday phrases and dictation for Spanish speakers, ported from Cadence and
scheduled with the Study module's FSRS. Import a deck by pasting its Markdown or picking a `.md`
file. Review shows a word or a phrase; Space or Enter reveals the meaning, the IPA, the silent
letters, the nasal vowels and the liaisons, and the keys 1 to 4 grade it. Dictation speaks the
phrase with the system's French voice, at normal speed or slower, and compares what you type word
by word, telling hearing errors from spelling errors.

| Piece             | Where                                                                       |
| ----------------- | --------------------------------------------------------------------------- |
| Manifest          | `module.toml`: eight commands, eight settings, no network, no permissions   |
| Markup            | `crate/src/markup.rs`, `crate/src/text.rs`: silent letters, nasals, liaison |
| Notes and decks   | `crate/src/note.rs`, `crate/src/deck.rs`: `FR:` and `PHRASE:` notes         |
| Dictation         | `crate/src/dictation.rs`: word by word comparison and error kinds           |
| Session           | `crate/src/session.rs`: due and new cards, sibling burying, listen practice |
| Service and views | `crate/src/french.rs`, `crate/src/view.rs`, `crate/src/lib.rs`              |
| View              | `ui/index.tsx`, `ui/decks.tsx`, `ui/session.tsx`, `ui/card.tsx`             |
| Dictation view    | `ui/dictation.tsx`, `ui/markup.tsx`, `ui/speech.ts`                         |
| Tests             | `crate/tests/`, `ui/index.test.tsx`                                         |

## Decks

```text
---
deck: french
tags: [fr]
---

@id: boulangerie
FR: boulangerie
ES: la panadería
GENDER: f
IPA: bu.lɑ̃ʒ.ʁi
SPELL: bou.l{an}g[e].ri[e]
HINT: lan | ɑ̃ | Nasal: di «a» con la boca abierta.
EX: Je vais à la boulangerie. | Voy a la panadería.

PHRASE: Les‿z {en}f{an}[ts] s{on}t‿t? {en} retar[d].
ES: Los niños llegan tarde.
LIT: los niños están en retraso
IPA: le.z‿ɑ̃.fɑ̃ sɔ̃.(t‿)ɑ̃ ʁə.taʁ
NOTE: les‿enfants: tras les la s se pega a la vocal y suena z.
```

`FR:` starts a vocabulary note and needs `GENDER:` (`m`, `f` or `mf`); `ART:` overrides the
article. `PHRASE:` starts a phrase and may carry its own markup. Both need `ES:`, and take `IPA:`,
`LIT:`, `HINT: fragment | ipa | text`, `EX: french | spanish`, `NOTE:`, `SOURCE:`, `AUDIO:` and
`CARDS:`. In the markup, `[e]` is a silent letter, `{an}` a nasal vowel, `‿z` a liaison sounding
z and `‿t?` an optional one; `SPELL:` adds the same marks and syllable dots to a word. Words get a
`read` card and phrases a `read` and a `listen` card unless `CARDS:` says otherwise. Card ids are
the hashes Cadence uses; `@id:` pins them. A malformed note is reported with its line and the
rest of the deck still loads; `Q:`, `T:`, `C:` and `IMG:` cards belong to the Study module.

## Sessions

Review takes the cards due now and the new cards the day still allows, one card per note at a
time. Dictation takes the `listen` cards and can narrow them to one sound (liaison, nasals, u and
ou, mute e); when nothing is due it offers practice rounds that are not graded. After a dictation
the suggested grade counts hearing errors only. `shadow` cards need a microphone, so they are
stored and counted but left out of the sessions. Speech uses the browser's speech synthesis; when
the system has no voice, dictation says so.

## Settings

| Key                  | Meaning                                         | Default |
| -------------------- | ----------------------------------------------- | ------- |
| `new_cards_per_day`  | New cards introduced per day, across all decks  | 10      |
| `variant`            | Voice to prefer, `fr-FR` or `fr-CA`             | `fr-FR` |
| `slow_rate`          | Slow speed, in percent of normal, from 50 to 90 | 75      |
| `autoplay`           | Play a dictation when the card shows            | on      |
| `show_ipa`           | IPA `always`, on `flip` or `never`              | `flip`  |
| `hints`              | Show the hints for Spanish speakers             | on      |
| `mark_liaisons`      | Mark silent letters, nasals and liaisons        | on      |
| `ignore_punctuation` | Punctuation and case do not count in dictation  | on      |

## Storage

Everything lives in the module store: deck files under `decks/`, written only by an import, and
the scheduling state and review log in `french.sqlite3`, which uses the Study module's schema.
Deleting a deck removes its files; its cards keep their history. The module needs no permissions
and reaches no host.
