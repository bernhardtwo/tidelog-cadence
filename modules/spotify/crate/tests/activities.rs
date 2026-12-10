#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

use cadence_host::{BlockEvent, CoreEvent, Phase, PomodoroEvent, Profile, ProfileStores as _};
use cadence_module_spotify::{Activities, ActivityPlaylist, SpotifyError, autoplay_uri};

fn activities() -> (tempfile::TempDir, Activities) {
    let dir = tempfile::tempdir().unwrap();
    let activities = Activities::new(Profile::new(dir.path()).module_store("spotify"));
    (dir, activities)
}

fn started(name: &str) -> CoreEvent {
    CoreEvent::Block(BlockEvent::Started {
        name: name.to_owned(),
        at: 1,
    })
}

#[test]
fn nothing_is_listed_at_first() {
    let (_dir, activities) = activities();
    assert_eq!(activities.list().unwrap().len(), 0);
}

#[test]
fn seen_activities_are_listed_by_name_without_a_playlist() {
    let (_dir, activities) = activities();
    activities.seen(" Deep work ").unwrap();
    activities.seen("Admin").unwrap();
    activities.seen("Deep work").unwrap();
    assert_eq!(
        activities.list().unwrap(),
        vec![
            ActivityPlaylist {
                activity: "Admin".to_owned(),
                uri: None,
                name: None,
            },
            ActivityPlaylist {
                activity: "Deep work".to_owned(),
                uri: None,
                name: None,
            },
        ]
    );
}

#[test]
fn a_playlist_can_be_chosen_and_cleared_for_an_activity() {
    let (_dir, activities) = activities();
    let chosen = activities
        .set("Deep work", "spotify:playlist:p1", "Focus")
        .unwrap();
    assert_eq!(chosen.uri.as_deref(), Some("spotify:playlist:p1"));
    assert_eq!(
        activities.uri_for("Deep work").unwrap().as_deref(),
        Some("spotify:playlist:p1")
    );
    activities.clear("Deep work").unwrap();
    assert_eq!(activities.uri_for("Deep work").unwrap(), None);
    assert_eq!(activities.list().unwrap().len(), 1);
}

#[test]
fn only_playlist_uris_and_named_activities_are_accepted() {
    let (_dir, activities) = activities();
    assert!(matches!(
        activities.set("Deep work", "spotify:track:t1", "x"),
        Err(SpotifyError::InvalidPlaylist(_))
    ));
    assert!(matches!(
        activities.set("  ", "spotify:playlist:p1", "x"),
        Err(SpotifyError::InvalidActivity)
    ));
}

#[test]
fn the_choices_live_in_a_versioned_file_inside_the_module_store() {
    let (dir, activities) = activities();
    activities
        .set("Admin", "spotify:playlist:p2", "Lists")
        .unwrap();
    let store = Profile::new(dir.path()).module_store("spotify");
    let json: serde_json::Value =
        serde_json::from_slice(&store.read("playlists.json").unwrap()).unwrap();
    assert_eq!(json["version"], 1);
    assert_eq!(json["activities"]["Admin"]["uri"], "spotify:playlist:p2");
    store
        .write("playlists.json", br#"{"version":2,"activities":{}}"#)
        .unwrap();
    assert!(matches!(activities.list(), Err(SpotifyError::Version(2))));
}

#[test]
fn a_started_block_plays_its_activity_playlist_only_when_autoplay_is_on() {
    let (_dir, activities) = activities();
    activities
        .set("Deep work", "spotify:playlist:p1", "Focus")
        .unwrap();
    assert_eq!(
        autoplay_uri(&started("Deep work"), true, &activities)
            .unwrap()
            .as_deref(),
        Some("spotify:playlist:p1")
    );
    assert_eq!(
        autoplay_uri(&started("Deep work"), false, &activities).unwrap(),
        None
    );
    assert_eq!(
        autoplay_uri(&started("Admin"), true, &activities).unwrap(),
        None
    );
    let ended = CoreEvent::Block(BlockEvent::Ended {
        name: "Deep work".to_owned(),
        at: 2,
    });
    assert_eq!(autoplay_uri(&ended, true, &activities).unwrap(), None);
    let pomodoro = CoreEvent::Pomodoro(PomodoroEvent::Started {
        phase: Phase::ShortBreak,
        at: 3,
    });
    assert_eq!(autoplay_uri(&pomodoro, true, &activities).unwrap(), None);
}

#[test]
fn a_started_block_is_remembered_as_an_activity() {
    let (_dir, activities) = activities();
    autoplay_uri(&started("Reading"), false, &activities).unwrap();
    assert_eq!(activities.list().unwrap()[0].activity, "Reading");
}
