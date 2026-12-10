use std::collections::BTreeSet;

use serde::Serialize;
use serde_json::Value;

use crate::error::SpotifyError;

pub const SCOPES: [&str; 6] = [
    "user-read-private",
    "user-read-playback-state",
    "user-modify-playback-state",
    "user-read-currently-playing",
    "playlist-read-private",
    "playlist-read-collaborative",
];

const PREFERRED_IMAGE_WIDTH: i64 = 300;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub id: String,
    pub display_name: String,
    pub product: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub is_active: bool,
    pub volume_percent: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Track {
    pub uri: String,
    pub name: String,
    pub artists: String,
    pub album_name: String,
    pub image_url: String,
    pub duration_ms: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerState {
    pub active: bool,
    pub is_playing: bool,
    pub progress_ms: i64,
    pub device: Option<Device>,
    pub track: Option<Track>,
    pub context_uri: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Playlist {
    pub id: String,
    pub uri: String,
    pub name: String,
    pub owner_name: String,
    pub image_url: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistPage {
    pub items: Vec<Playlist>,
    pub total: i64,
    pub offset: i64,
    pub limit: i64,
    pub has_next: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ApiError {
    pub status: i64,
    pub message: String,
    pub reason: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Read,
    Play,
    Pause,
    Next,
    Previous,
    Transfer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Ok,
    NoActiveDevice,
    NothingToPause,
    PremiumRequired,
    Unauthorized,
    RateLimited,
    Forbidden,
    NotFound,
    ServerError,
    Other,
}

impl Outcome {
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::NoActiveDevice => "no_active_device",
            Self::NothingToPause => "nothing_to_pause",
            Self::PremiumRequired => "premium_required",
            Self::Unauthorized => "unauthorized",
            Self::RateLimited => "rate_limited",
            Self::Forbidden => "forbidden",
            Self::NotFound => "not_found",
            Self::ServerError => "server_error",
            Self::Other => "other",
        }
    }

    #[must_use]
    pub fn is_success(self) -> bool {
        matches!(self, Self::Ok | Self::NothingToPause)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Classification {
    pub outcome: Outcome,
    pub retry_after_seconds: u32,
    pub message: String,
}

fn parse(json: &str, what: &str) -> Result<Value, SpotifyError> {
    let value: Value = serde_json::from_str(json)
        .map_err(|error| SpotifyError::Parse(format!("{what}: {error}")))?;
    if value.is_object() {
        Ok(value)
    } else {
        Err(SpotifyError::Parse(format!("{what}: expected an object")))
    }
}

fn text(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

fn number(value: &Value, key: &str) -> i64 {
    value.get(key).and_then(Value::as_i64).unwrap_or_default()
}

fn flag(value: &Value, key: &str) -> bool {
    value.get(key).and_then(Value::as_bool).unwrap_or_default()
}

fn image_rank(width: i64) -> (bool, i64) {
    if width >= PREFERRED_IMAGE_WIDTH {
        (true, -width)
    } else {
        (false, width)
    }
}

fn pick_image(images: Option<&Value>) -> String {
    let mut best: Option<(String, (bool, i64))> = None;
    for image in images.and_then(Value::as_array).into_iter().flatten() {
        let url = text(image, "url");
        if url.is_empty() {
            continue;
        }
        let rank = image_rank(number(image, "width"));
        if best.as_ref().is_none_or(|(_, best_rank)| rank > *best_rank) {
            best = Some((url, rank));
        }
    }
    best.map_or_else(String::new, |(url, _)| url)
}

fn device(value: &Value) -> Device {
    Device {
        id: text(value, "id"),
        name: text(value, "name"),
        kind: text(value, "type"),
        is_active: flag(value, "is_active"),
        volume_percent: number(value, "volume_percent"),
    }
}

fn track(item: &Value) -> Track {
    let artists = item
        .get("artists")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|artist| text(artist, "name"))
        .filter(|name| !name.is_empty())
        .collect::<Vec<_>>()
        .join(", ");
    let album = item.get("album").filter(|album| album.is_object());
    Track {
        uri: text(item, "uri"),
        name: text(item, "name"),
        artists,
        album_name: album.map_or_else(String::new, |album| text(album, "name")),
        image_url: pick_image(album.and_then(|album| album.get("images"))),
        duration_ms: number(item, "duration_ms"),
    }
}

pub fn parse_profile(json: &str) -> Result<Profile, SpotifyError> {
    let root = parse(json, "profile")?;
    let product = text(&root, "product");
    Ok(Profile {
        id: text(&root, "id"),
        display_name: text(&root, "display_name"),
        product: (!product.is_empty()).then_some(product),
    })
}

pub fn parse_devices(json: &str) -> Result<Vec<Device>, SpotifyError> {
    let root = parse(json, "devices")?;
    Ok(root
        .get("devices")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(device)
        .collect())
}

pub fn parse_player_state(json: &str) -> Result<PlayerState, SpotifyError> {
    if json.trim().is_empty() {
        return Ok(PlayerState::default());
    }
    let root = parse(json, "player")?;
    Ok(PlayerState {
        active: true,
        is_playing: flag(&root, "is_playing"),
        progress_ms: number(&root, "progress_ms"),
        device: root
            .get("device")
            .filter(|value| value.is_object())
            .map(device),
        track: root
            .get("item")
            .filter(|value| value.is_object())
            .map(track),
        context_uri: root
            .get("context")
            .map_or_else(String::new, |context| text(context, "uri")),
    })
}

pub fn parse_playlist_page(json: &str) -> Result<PlaylistPage, SpotifyError> {
    let root = parse(json, "playlists")?;
    let items = root
        .get("items")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|value| value.is_object())
        .map(|value| Playlist {
            id: text(value, "id"),
            uri: text(value, "uri"),
            name: text(value, "name"),
            owner_name: value
                .get("owner")
                .map_or_else(String::new, |owner| text(owner, "display_name")),
            image_url: pick_image(value.get("images")),
        })
        .collect();
    Ok(PlaylistPage {
        items,
        total: number(&root, "total"),
        offset: number(&root, "offset"),
        limit: number(&root, "limit"),
        has_next: root
            .get("next")
            .and_then(Value::as_str)
            .is_some_and(|next| !next.is_empty()),
    })
}

#[must_use]
pub fn parse_error(json: &str) -> Option<ApiError> {
    let root: Value = serde_json::from_str(json).ok()?;
    let error = root.get("error").filter(|error| error.is_object())?;
    Some(ApiError {
        status: number(error, "status"),
        message: text(error, "message"),
        reason: text(error, "reason"),
    })
}

#[must_use]
pub fn classify(
    command: Command,
    status: u16,
    body: &str,
    retry_after: Option<&str>,
) -> Classification {
    let error = parse_error(body).unwrap_or_default();
    let mut retry_after_seconds = 0;
    let outcome = match status {
        200..=299 => Outcome::Ok,
        401 => Outcome::Unauthorized,
        429 => {
            retry_after_seconds = retry_after
                .and_then(|value| value.trim().parse::<u32>().ok())
                .unwrap_or_default()
                .max(1);
            Outcome::RateLimited
        }
        404 if error.reason == "NO_ACTIVE_DEVICE" => Outcome::NoActiveDevice,
        403 if error.reason == "PREMIUM_REQUIRED" => Outcome::PremiumRequired,
        403 if command == Command::Pause => Outcome::NothingToPause,
        403 => Outcome::Forbidden,
        404 => Outcome::NotFound,
        500.. => Outcome::ServerError,
        _ => Outcome::Other,
    };
    Classification {
        outcome,
        retry_after_seconds,
        message: if outcome == Outcome::Ok {
            String::new()
        } else {
            error.message
        },
    }
}

#[must_use]
pub fn parse_scopes(space_separated: &str) -> BTreeSet<String> {
    space_separated
        .split_whitespace()
        .map(str::to_owned)
        .collect()
}

#[must_use]
pub fn missing_scopes(granted: &BTreeSet<String>) -> Vec<String> {
    SCOPES
        .iter()
        .filter(|scope| !granted.contains(**scope))
        .map(|scope| (*scope).to_owned())
        .collect()
}
