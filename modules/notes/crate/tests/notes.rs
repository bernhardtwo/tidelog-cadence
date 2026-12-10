#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

use cadence_host::{Profile, ProfileStores as _};
use cadence_module_notes::{Notebook, NotesError};

fn notebook() -> (tempfile::TempDir, Notebook) {
    let dir = tempfile::tempdir().unwrap();
    let notebook = Notebook::new(Profile::new(dir.path()).module_store("notes"));
    (dir, notebook)
}

#[test]
fn an_empty_notebook_lists_nothing() {
    let (_dir, notebook) = notebook();
    assert_eq!(notebook.list().unwrap().len(), 0);
}

#[test]
fn notes_are_listed_newest_first_and_trimmed() {
    let (_dir, notebook) = notebook();
    notebook.add("  call the bank \n", 100).unwrap();
    notebook.add("buy rice", 200).unwrap();
    let notes = notebook.list().unwrap();
    assert_eq!(
        notes
            .iter()
            .map(|note| note.text.as_str())
            .collect::<Vec<_>>(),
        vec!["buy rice", "call the bank"]
    );
    assert_ne!(notes[0].id, notes[1].id);
}

#[test]
fn blank_notes_are_refused() {
    let (_dir, notebook) = notebook();
    assert!(matches!(notebook.add(" \n\t", 1), Err(NotesError::Empty)));
}

#[test]
fn a_note_can_be_edited_and_removed() {
    let (_dir, notebook) = notebook();
    let note = notebook.add("draft", 1).unwrap();
    let edited = notebook.update(note.id, "final", 5).unwrap();
    assert_eq!(
        (edited.text.as_str(), edited.created, edited.updated),
        ("final", 1, 5)
    );
    notebook.remove(note.id).unwrap();
    assert_eq!(notebook.list().unwrap().len(), 0);
    assert!(matches!(
        notebook.remove(note.id),
        Err(NotesError::Missing(_))
    ));
    assert!(matches!(
        notebook.update(note.id, "x", 6),
        Err(NotesError::Missing(_))
    ));
}

#[test]
fn ids_are_never_reused_after_a_removal() {
    let (_dir, notebook) = notebook();
    let first = notebook.add("one", 1).unwrap();
    let second = notebook.add("two", 2).unwrap();
    notebook.remove(second.id).unwrap();
    let third = notebook.add("three", 3).unwrap();
    assert!(third.id > second.id && second.id > first.id);
}

#[test]
fn notes_live_in_a_versioned_file_inside_the_module_store() {
    let (dir, notebook) = notebook();
    notebook.add("kept", 1).unwrap();
    let bytes = Profile::new(dir.path())
        .module_store("notes")
        .read("notes.json")
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(json["version"], 1);
    assert_eq!(json["notes"][0]["text"], "kept");
}

#[test]
fn a_document_from_a_newer_version_is_refused() {
    let (dir, notebook) = notebook();
    Profile::new(dir.path())
        .module_store("notes")
        .write("notes.json", br#"{"version":2,"next":1,"notes":[]}"#)
        .unwrap();
    assert!(matches!(notebook.list(), Err(NotesError::Version(2))));
}
