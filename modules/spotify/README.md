# Spotify module

Controls Spotify from Cadence with your own Spotify app: now playing, previous, play, pause and
next, "Play here" to move playback to this computer, a full screen focus view, and a default
playlist per activity that can start on its own when the activity's block starts.

## Setup

1. Create an app at developer.spotify.com and select the Web API.
2. Add exactly this redirect URI to the app: `http://127.0.0.1:43821/callback`.
3. Paste the app's Client ID in Settings, Modules, Spotify. No client secret is needed.
4. Open the Spotify view and press Connect. Spotify Premium is required to control playback.
5. Development Mode apps allow up to five users; each user registers their own app.

## How it works

| Piece                    | Where                                                            |
| ------------------------ | ---------------------------------------------------------------- |
| Manifest                 | `module.toml`                                                    |
| PKCE (RFC 7636)          | `crate/src/pkce.rs`, `crate/tests/pkce.rs`                       |
| Login, tokens            | `crate/src/auth.rs`, `crate/src/client.rs`                       |
| Web API shapes, outcomes | `crate/src/api.rs`, `crate/tests/api.rs`, `crate/tests/fixtures` |
| Player calls             | `crate/src/client.rs`, `crate/tests/client.rs`                   |
| Playlist per activity    | `crate/src/activities.rs`, `crate/tests/activities.rs`           |
| Plugin and commands      | `crate/src/lib.rs`                                               |
| View with tests          | `ui/index.tsx`, `ui/index.test.tsx`                              |

Connect binds `127.0.0.1:43821` first, then opens the authorize page in the browser with a PKCE
challenge and a random state. The answer must carry the same state; the code is exchanged at
`accounts.spotify.com` with the verifier. The access and refresh tokens live only in the system
keychain through `ModuleContext::secrets()`, never in a file. A token that expires within a
minute is refreshed before a call, and an unexpected 401 refreshes once and retries.

When a block starts, the module remembers the activity name. With "Start the activity's playlist
when its block starts" on and a playlist chosen for that activity, it starts the playlist on the
active device, or on this computer when nothing is active. Pomodoro breaks do nothing, as in
Cadence. The choices live in `playlists.json` in the module store.

The fixtures in `crate/tests/fixtures` come from Cadence, recorded from a Development Mode app
with names and ids replaced. Tests run against a local mock server, an in-memory keychain and a
recording browser opener; they never reach Spotify.

## Permissions

| Asks for               | Why                                                       |
| ---------------------- | --------------------------------------------------------- |
| `accounts.spotify.com` | the authorize page in the browser, and the token endpoint |
| `api.spotify.com`      | player, devices, profile and playlists                    |

No microphone, sidecar or files permission. Album covers are not shown: they come from
`i.scdn.co`, and the app's content security policy only loads its own images.

## Extra dependencies

Listed for `spotify` in `MODULE_EXTRA_DEPENDENCIES` in `xtask/src/modules.rs`:

| Crate       | Why                                                      |
| ----------- | -------------------------------------------------------- |
| `sha2`      | the S256 code challenge of PKCE                          |
| `base64`    | base64url without padding for the verifier and challenge |
| `getrandom` | 32 random bytes each for the verifier and the state      |
