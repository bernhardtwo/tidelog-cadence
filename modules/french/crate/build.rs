const COMMANDS: &[&str] = &[
    "list_decks",
    "import_deck",
    "delete_deck",
    "preferences",
    "next_card",
    "check_dictation",
    "grade_card",
    "undo_grade",
];

fn main() {
    tauri_plugin::Builder::new(COMMANDS).build();
}
