const COMMANDS: &[&str] = &["list_notes", "add_note", "update_note", "remove_note"];

fn main() {
    tauri_plugin::Builder::new(COMMANDS).build();
}
