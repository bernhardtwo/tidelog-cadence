const COMMANDS: &[&str] = &["greet", "pomodoro_log"];

fn main() {
    tauri_plugin::Builder::new(COMMANDS).build();
}
