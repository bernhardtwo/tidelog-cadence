const COMMANDS: &[&str] = &[
    "list_decks",
    "import_deck",
    "delete_deck",
    "next_card",
    "reveal_card",
    "grade_card",
    "undo_grade",
];

fn main() {
    tauri_plugin::Builder::new(COMMANDS).build();
}
