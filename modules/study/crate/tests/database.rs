#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

use cadence_host::{Profile, ProfileStores as _};
use cadence_module_study::database::{Database, DatabaseError, SCHEMA_VERSION};

const CARD: &str = "INSERT INTO cards (id, deck, kind, front, back, created_at, updated_at) \
                    VALUES ('a', 'd', 'question', 'f', 'b', 1, 1)";

fn tables(database: &Database) -> Vec<String> {
    let mut statement = database
        .connection()
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name")
        .unwrap();
    statement
        .query_map([], |row| row.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

#[test]
fn an_empty_database_migrates_to_the_current_schema() {
    let database = Database::open_in_memory().unwrap();
    assert_eq!(database.version().unwrap(), SCHEMA_VERSION);
    let tables = tables(&database);
    assert!(tables.contains(&"cards".to_owned()));
    assert!(tables.contains(&"review_log".to_owned()));
}

#[test]
fn a_file_database_keeps_its_rows_and_version_across_reopens() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("study.sqlite3");
    {
        let database = Database::open(&path).unwrap();
        database.connection().execute(CARD, []).unwrap();
    }
    let database = Database::open(&path).unwrap();
    assert_eq!(database.version().unwrap(), SCHEMA_VERSION);
    let front: String = database
        .connection()
        .query_row("SELECT front FROM cards WHERE id = 'a'", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(front, "f");
}

#[test]
fn foreign_keys_are_enforced() {
    let database = Database::open_in_memory().unwrap();
    let orphan = database.connection().execute(
        "INSERT INTO review_log (card_id, reviewed_at, rating, state, stability, difficulty, \
         prev_state, prev_stability, prev_difficulty, prev_reps, prev_lapses, prev_step) \
         VALUES ('missing', 1, 3, 'review', 1, 1, 'new', 0, 0, 0, 0, 0)",
        [],
    );
    assert!(orphan.is_err());
}

#[test]
fn a_database_from_a_newer_build_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("future.sqlite3");
    {
        let database = Database::open(&path).unwrap();
        database
            .connection()
            .pragma_update(None, "user_version", SCHEMA_VERSION + 1)
            .unwrap();
    }
    let refused = Database::open(&path);
    assert!(matches!(
        refused,
        Err(DatabaseError::Newer { found, known }) if found == SCHEMA_VERSION + 1 && known == SCHEMA_VERSION
    ));
}

#[test]
fn an_empty_file_is_an_empty_database() {
    let dir = tempfile::tempdir().unwrap();
    let store = Profile::new(dir.path()).module_store("study");
    let path = store.write("blank.sqlite3", b"").unwrap();
    let database = Database::open(&path).unwrap();
    assert_eq!(database.version().unwrap(), SCHEMA_VERSION);
}

#[test]
fn two_databases_open_side_by_side() {
    let first = Database::open_in_memory().unwrap();
    let second = Database::open_in_memory().unwrap();
    first.connection().execute(CARD, []).unwrap();
    let count: i64 = second
        .connection()
        .query_row("SELECT COUNT(*) FROM cards", [], |row| row.get(0))
        .unwrap();
    assert_eq!(count, 0);
}
