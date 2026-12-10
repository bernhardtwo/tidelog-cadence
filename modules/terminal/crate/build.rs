const COMMANDS: &[&str] = &["open_session", "write", "resize", "close", "list"];

fn main() {
    tauri_plugin::Builder::new(COMMANDS).build();
}
