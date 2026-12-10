const COMMANDS: &[&str] = &[
    "status",
    "connect",
    "disconnect",
    "profile",
    "player",
    "devices",
    "play",
    "pause",
    "next",
    "previous",
    "play_here",
    "play_playlist",
    "playlists",
    "activity_playlists",
    "set_activity_playlist",
    "clear_activity_playlist",
];

fn main() {
    tauri_plugin::Builder::new(COMMANDS).build();
}
