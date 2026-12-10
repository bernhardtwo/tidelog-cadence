mod activities;
mod api;
mod auth;
mod block_music;
mod client;
mod error;
mod pkce;

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use cadence_host::ModuleContext;
use cadence_manifest::SettingValue;
use serde::Serialize;
use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Manager, Runtime, State};

pub use activities::{Activities, ActivityPlaylist, autoplay_uri};
pub use api::{
    ApiError, Classification, Command, Device, Outcome, PlayerState, Playlist, PlaylistPage,
    Profile, SCOPES, Track, classify, missing_scopes, parse_devices, parse_error,
    parse_player_state, parse_playlist_page, parse_profile, parse_scopes,
};
pub use auth::{Login, REDIRECT_PATH, REDIRECT_PORT, REDIRECT_URI, Tokens};
pub use block_music::BlockMusic;
pub use client::{Clock, Endpoints, Sleep, Spotify, is_playlist_uri, system_sleep};
pub use error::SpotifyError;
pub use pkce::{base64_url, code_challenge, code_verifier, is_valid_verifier, sha256};

pub const CLIENT_ID: &str = "client_id";
pub const AUTOPLAY: &str = "autoplay";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Connection {
    Disconnected,
    Connected,
    NeedsReconsent,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub configured: bool,
    pub connection: Connection,
    pub redirect_uri: &'static str,
    pub autoplay: bool,
}

#[must_use]
pub fn client_id(settings: &BTreeMap<String, SettingValue>) -> String {
    match settings.get(CLIENT_ID) {
        Some(SettingValue::Text(text)) => text.trim().to_owned(),
        _ => String::new(),
    }
}

#[must_use]
pub fn autoplay(settings: &BTreeMap<String, SettingValue>) -> bool {
    matches!(settings.get(AUTOPLAY), Some(SettingValue::Toggle(true)))
}

pub fn status_for(
    settings: &BTreeMap<String, SettingValue>,
    spotify: &Spotify,
) -> Result<Status, SpotifyError> {
    Ok(Status {
        configured: !client_id(settings).is_empty(),
        connection: if !spotify.connected()? {
            Connection::Disconnected
        } else if spotify.needs_reconsent()? {
            Connection::NeedsReconsent
        } else {
            Connection::Connected
        },
        redirect_uri: REDIRECT_URI,
        autoplay: autoplay(settings),
    })
}

struct Module {
    context: ModuleContext,
    spotify: Arc<Spotify>,
    activities: Activities,
}

impl Module {
    fn status(&self) -> Result<Status, SpotifyError> {
        status_for(&self.context.settings()?, &self.spotify)
    }
}

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| {
            i64::try_from(elapsed.as_secs()).unwrap_or(i64::MAX)
        })
}

#[tauri::command]
fn status(module: State<'_, Module>) -> Result<Status, SpotifyError> {
    module.status()
}

#[tauri::command]
async fn connect(module: State<'_, Module>) -> Result<Status, SpotifyError> {
    let login = Login::random(&client_id(&module.context.settings()?))?;
    let redirect = module
        .context
        .oauth_loopback(REDIRECT_PORT, REDIRECT_PATH)
        .await?;
    module
        .context
        .open_external(&module.spotify.authorize_url(&login))?;
    let params = redirect.wait().await?;
    module.spotify.finish_login(&login, &params).await?;
    module.status()
}

#[tauri::command]
fn disconnect(module: State<'_, Module>) -> Result<Status, SpotifyError> {
    module.spotify.disconnect()?;
    module.status()
}

#[tauri::command]
async fn profile(module: State<'_, Module>) -> Result<Profile, SpotifyError> {
    module.spotify.profile().await
}

#[tauri::command]
async fn player(module: State<'_, Module>) -> Result<PlayerState, SpotifyError> {
    module.spotify.player().await
}

#[tauri::command]
async fn devices(module: State<'_, Module>) -> Result<Vec<Device>, SpotifyError> {
    module.spotify.devices().await
}

#[tauri::command]
async fn play(module: State<'_, Module>) -> Result<(), SpotifyError> {
    module.spotify.play().await
}

#[tauri::command]
async fn pause(module: State<'_, Module>) -> Result<(), SpotifyError> {
    module.spotify.pause().await
}

#[tauri::command]
async fn next(module: State<'_, Module>) -> Result<(), SpotifyError> {
    module.spotify.next().await
}

#[tauri::command]
async fn previous(module: State<'_, Module>) -> Result<(), SpotifyError> {
    module.spotify.previous().await
}

#[tauri::command]
async fn play_here(module: State<'_, Module>) -> Result<(), SpotifyError> {
    module.spotify.play_here().await
}

#[tauri::command]
async fn play_playlist(module: State<'_, Module>, uri: String) -> Result<(), SpotifyError> {
    module.spotify.play_playlist(&uri).await
}

#[tauri::command]
async fn playlists(module: State<'_, Module>, offset: u32) -> Result<PlaylistPage, SpotifyError> {
    module.spotify.playlists(offset).await
}

#[tauri::command]
fn activity_playlists(module: State<'_, Module>) -> Result<Vec<ActivityPlaylist>, SpotifyError> {
    module.activities.list()
}

#[tauri::command]
fn set_activity_playlist(
    module: State<'_, Module>,
    activity: String,
    uri: String,
    name: String,
) -> Result<ActivityPlaylist, SpotifyError> {
    module.activities.set(&activity, &uri, &name)
}

#[tauri::command]
fn clear_activity_playlist(
    module: State<'_, Module>,
    activity: String,
) -> Result<(), SpotifyError> {
    module.activities.clear(&activity)
}

#[must_use]
pub fn plugin<R: Runtime>(context: ModuleContext) -> TauriPlugin<R> {
    let handler = context.gated(tauri::generate_handler![
        status,
        connect,
        disconnect,
        profile,
        player,
        devices,
        play,
        pause,
        next,
        previous,
        play_here,
        play_playlist,
        playlists,
        activity_playlists,
        set_activity_playlist,
        clear_activity_playlist
    ]);
    Builder::new("spotify")
        .invoke_handler(handler)
        .setup(move |app, _api| {
            let spotify = Arc::new(Spotify::new(
                context.http().clone(),
                context.secrets().clone(),
                Endpoints::spotify(),
                Arc::new(now),
            ));
            let activities = Activities::new(context.store().clone());
            let (events, player, choices) =
                (context.clone(), Arc::clone(&spotify), activities.clone());
            let music = Arc::new(BlockMusic::default());
            context.on_event(move |event| {
                let on = events.settings().is_ok_and(|settings| autoplay(&settings));
                let uri = autoplay_uri(&event, on, &choices).ok().flatten();
                let (player, music) = (Arc::clone(&player), Arc::clone(&music));
                tauri::async_runtime::spawn(async move {
                    let _ = music.follow(&event, &player).await;
                    if let Some(uri) = uri {
                        let _ = player.play_playlist(&uri).await;
                    }
                });
            });
            app.manage(Module {
                context,
                spotify,
                activities,
            });
            Ok(())
        })
        .build()
}
