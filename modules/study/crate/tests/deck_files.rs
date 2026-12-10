#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

use cadence_host::{ModuleStore, Profile, ProfileStores as _};
use cadence_module_study::card::CardKind;
use cadence_module_study::deck_files::{DeckFiles, DeckFilesError, DeckText, deck_file_name};

fn files() -> (tempfile::TempDir, ModuleStore, DeckFiles) {
    let dir = tempfile::tempdir().unwrap();
    let store = Profile::new(dir.path()).module_store("study");
    let files = DeckFiles::new(store.clone());
    (dir, store, files)
}

#[test]
fn an_empty_store_has_no_decks() {
    let (_dir, _store, files) = files();
    let scan = files.scan().unwrap();
    assert_eq!(scan.cards.len(), 0);
    assert_eq!(scan.errors.len(), 0);
    assert_eq!(scan.files.len(), 0);
}

#[test]
fn a_written_deck_lives_under_decks_and_scans_into_records() {
    let (_dir, store, files) = files();
    let name = files
        .write(
            "verbs",
            "---\ndeck: verbs\ntags: [es, a1]\n---\n\nQ: ser\nA: to be\n",
        )
        .unwrap();
    assert_eq!(name, "verbs.md");
    assert!(store.exists("decks/verbs.md").unwrap());

    let scan = files.scan().unwrap();
    assert_eq!(scan.files.len(), 1);
    assert_eq!(
        (scan.files[0].file.as_str(), scan.files[0].deck.as_str()),
        ("verbs.md", "verbs")
    );
    assert_eq!(scan.cards.len(), 1);
    let card = &scan.cards[0];
    assert_eq!(card.deck, "verbs");
    assert_eq!(card.kind, CardKind::Question);
    assert_eq!((card.front.as_str(), card.back.as_str()), ("ser", "to be"));
    assert_eq!(card.tags, vec!["es", "a1"]);
    assert_eq!(
        (card.source_file.as_str(), card.source_line),
        ("verbs.md", 6)
    );
}

#[test]
fn only_markdown_files_are_read_in_name_order_with_their_errors() {
    let (_dir, store, files) = files();
    store
        .write("decks/b.md", b"---\ndeck: b\n---\nQ: q\n")
        .unwrap();
    store
        .write("decks/a.md", b"---\ndeck: a\n---\nQ: q\nA: a\n")
        .unwrap();
    store.write("decks/notes.txt", b"Q: q\nA: a\n").unwrap();
    let scan = files.scan().unwrap();
    let names: Vec<&str> = scan.files.iter().map(|file| file.file.as_str()).collect();
    assert_eq!(names, vec!["a.md", "b.md"]);
    assert_eq!(scan.cards.len(), 1);
    assert_eq!(scan.errors.len(), 1);
    assert_eq!(scan.errors[0].file, "b.md");
}

#[test]
fn a_file_that_is_not_utf8_still_loads() {
    let (_dir, store, files) = files();
    store
        .write("decks/latin.md", b"---\ndeck: l\n---\nQ: caf\xe9\nA: x\n")
        .unwrap();
    let scan = files.scan().unwrap();
    assert_eq!(scan.cards[0].front, "caf\u{fffd}");
}

#[test]
fn a_removed_file_leaves_the_next_scan() {
    let (_dir, _store, files) = files();
    files
        .write("one.md", "---\ndeck: one\n---\nQ: q\nA: a\n")
        .unwrap();
    files.remove("one.md").unwrap();
    assert_eq!(files.scan().unwrap().files.len(), 0);
    assert!(matches!(
        files.remove("one.md"),
        Err(DeckFilesError::Missing(name)) if name == "one.md"
    ));
}

#[test]
fn file_names_are_plain_markdown_names() {
    assert_eq!(deck_file_name("verbs").unwrap(), "verbs.md");
    assert_eq!(deck_file_name("  Redes.MD ").unwrap(), "Redes.MD");
    assert_eq!(
        deck_file_name("verbos irregulares.md").unwrap(),
        "verbos irregulares.md"
    );
    for bad in [
        "",
        ".md",
        ".hidden.md",
        "a/b.md",
        "..\\b.md",
        "../b",
        "a:b.md",
        "tab\there",
    ] {
        assert!(
            matches!(deck_file_name(bad), Err(DeckFilesError::FileName(_))),
            "{bad}"
        );
    }
}

#[test]
fn every_markdown_file_reads_back_as_text_in_name_order() {
    let (_dir, store, files) = files();
    files.write("b", "FR: chat\n").unwrap();
    files.write("a.md", "Q: q\nA: a\n").unwrap();
    store.write("decks/notes.txt", b"skip").unwrap();
    let texts = files.read_all().unwrap();
    assert_eq!(
        texts,
        vec![
            DeckText {
                file: "a.md".to_owned(),
                text: "Q: q\nA: a\n".to_owned()
            },
            DeckText {
                file: "b.md".to_owned(),
                text: "FR: chat\n".to_owned()
            },
        ]
    );
}
