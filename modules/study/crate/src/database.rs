use std::path::Path;
use std::time::Duration;

use rusqlite::Connection;

pub const SCHEMA_VERSION: i32 = 1;

const MIGRATIONS: &[(i32, &str)] = &[(
    1,
    "CREATE TABLE cards (
        id TEXT PRIMARY KEY,
        deck TEXT NOT NULL,
        kind TEXT NOT NULL,
        front TEXT NOT NULL,
        back TEXT NOT NULL,
        cloze_index INTEGER NOT NULL DEFAULT 0,
        tags TEXT NOT NULL DEFAULT '',
        source_file TEXT NOT NULL DEFAULT '',
        source_line INTEGER NOT NULL DEFAULT 0,
        orphaned INTEGER NOT NULL DEFAULT 0,
        seen_at INTEGER NOT NULL DEFAULT 0,
        state TEXT NOT NULL DEFAULT 'new',
        stability REAL NOT NULL DEFAULT 0,
        difficulty REAL NOT NULL DEFAULT 0,
        due INTEGER,
        last_review INTEGER,
        reps INTEGER NOT NULL DEFAULT 0,
        lapses INTEGER NOT NULL DEFAULT 0,
        step INTEGER NOT NULL DEFAULT 0,
        created_at INTEGER NOT NULL,
        updated_at INTEGER NOT NULL);
    CREATE INDEX cards_due ON cards(due);
    CREATE INDEX cards_deck ON cards(deck);
    CREATE TABLE review_log (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        card_id TEXT NOT NULL REFERENCES cards(id),
        reviewed_at INTEGER NOT NULL,
        rating INTEGER NOT NULL,
        elapsed_ms INTEGER NOT NULL DEFAULT 0,
        state TEXT NOT NULL,
        stability REAL NOT NULL,
        difficulty REAL NOT NULL,
        due INTEGER,
        step INTEGER NOT NULL DEFAULT 0,
        prev_state TEXT NOT NULL,
        prev_stability REAL NOT NULL,
        prev_difficulty REAL NOT NULL,
        prev_due INTEGER,
        prev_last_review INTEGER,
        prev_reps INTEGER NOT NULL,
        prev_lapses INTEGER NOT NULL,
        prev_step INTEGER NOT NULL);
    CREATE INDEX review_log_card ON review_log(card_id, reviewed_at);
    CREATE INDEX review_log_time ON review_log(reviewed_at);",
)];

#[derive(Debug, thiserror::Error)]
pub enum DatabaseError {
    #[error(transparent)]
    Sqlite(#[from] rusqlite::Error),
    #[error("the study database has schema version {found}, this build knows {known}")]
    Newer { found: i32, known: i32 },
}

#[derive(Debug)]
pub struct Database {
    connection: Connection,
}

impl Database {
    pub fn open(path: &Path) -> Result<Self, DatabaseError> {
        let connection = Connection::open(path)?;
        connection.busy_timeout(Duration::from_secs(5))?;
        connection.pragma_update_and_check(None, "journal_mode", "WAL", |_| Ok(()))?;
        Self::prepare(connection)
    }

    pub fn open_in_memory() -> Result<Self, DatabaseError> {
        Self::prepare(Connection::open_in_memory()?)
    }

    fn prepare(connection: Connection) -> Result<Self, DatabaseError> {
        connection.pragma_update(None, "foreign_keys", true)?;
        let database = Self { connection };
        database.migrate()?;
        Ok(database)
    }

    pub fn version(&self) -> Result<i32, DatabaseError> {
        Ok(self
            .connection
            .pragma_query_value(None, "user_version", |row| row.get(0))?)
    }

    #[must_use]
    pub fn connection(&self) -> &Connection {
        &self.connection
    }

    fn migrate(&self) -> Result<(), DatabaseError> {
        let current = self.version()?;
        if current > SCHEMA_VERSION {
            return Err(DatabaseError::Newer {
                found: current,
                known: SCHEMA_VERSION,
            });
        }
        for (version, statements) in MIGRATIONS {
            if *version <= current {
                continue;
            }
            let transaction = self.connection.unchecked_transaction()?;
            transaction.execute_batch(statements)?;
            transaction.pragma_update(None, "user_version", version)?;
            transaction.commit()?;
        }
        Ok(())
    }
}
