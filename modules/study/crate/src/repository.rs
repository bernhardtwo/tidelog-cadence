use rusqlite::{OptionalExtension, Row, ToSql, named_params};

use crate::card::CardKind;
use crate::database::Database;
use crate::fsrs::{CardState, Memory, Rating};

const CARD_COLUMNS: &str = "id, deck, kind, front, back, cloze_index, tags, source_file, \
                            source_line, orphaned, state, stability, difficulty, due, last_review, \
                            reps, lapses, step";

#[derive(Debug, thiserror::Error)]
pub enum RepositoryError {
    #[error(transparent)]
    Sqlite(#[from] rusqlite::Error),
    #[error("there is no review {0} to take back")]
    MissingLog(i64),
}

#[derive(Debug, Clone, PartialEq)]
pub struct CardRecord {
    pub id: String,
    pub deck: String,
    pub kind: CardKind,
    pub front: String,
    pub back: String,
    pub cloze_index: u32,
    pub tags: Vec<String>,
    pub source_file: String,
    pub source_line: usize,
    pub orphaned: bool,
    pub memory: Memory,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CardCounts {
    pub cards: u32,
    pub new_cards: u32,
    pub due: u32,
    pub orphaned: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeckCounts {
    pub deck: String,
    pub cards: u32,
    pub new_cards: u32,
    pub due: u32,
}

pub struct Repository<'a> {
    database: &'a Database,
}

fn index(row: &Row<'_>, column: usize) -> rusqlite::Result<usize> {
    Ok(usize::try_from(row.get::<_, i64>(column)?).unwrap_or(0))
}

fn stored(index: usize) -> i64 {
    i64::try_from(index).unwrap_or(i64::MAX)
}

fn read_card(row: &Row<'_>) -> rusqlite::Result<CardRecord> {
    let kind: String = row.get(2)?;
    let tags: String = row.get(6)?;
    let state: String = row.get(10)?;
    Ok(CardRecord {
        id: row.get(0)?,
        deck: row.get(1)?,
        kind: CardKind::parse(&kind).unwrap_or(CardKind::Question),
        front: row.get(3)?,
        back: row.get(4)?,
        cloze_index: row.get(5)?,
        tags: if tags.is_empty() {
            Vec::new()
        } else {
            tags.split(',').map(str::to_owned).collect()
        },
        source_file: row.get(7)?,
        source_line: index(row, 8)?,
        orphaned: row.get(9)?,
        memory: Memory {
            state: CardState::parse(&state).unwrap_or_default(),
            stability: row.get(11)?,
            difficulty: row.get(12)?,
            due: row.get(13)?,
            last_review: row.get(14)?,
            reps: row.get(15)?,
            lapses: row.get(16)?,
            step: index(row, 17)?,
        },
    })
}

impl<'a> Repository<'a> {
    #[must_use]
    pub fn new(database: &'a Database) -> Self {
        Self { database }
    }

    fn cards(
        &self,
        filter: &str,
        params: &[(&str, &dyn ToSql)],
    ) -> Result<Vec<CardRecord>, RepositoryError> {
        let mut statement = self
            .database
            .connection()
            .prepare(&format!("SELECT {CARD_COLUMNS} FROM cards WHERE {filter}"))?;
        let rows = statement.query_map(params, read_card)?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    fn count(&self, sql: &str, params: &[(&str, &dyn ToSql)]) -> Result<u32, RepositoryError> {
        Ok(self
            .database
            .connection()
            .query_row(sql, params, |row| row.get(0))?)
    }

    pub fn sync_cards(
        &self,
        present: &[CardRecord],
        scanned_at: i64,
    ) -> Result<(), RepositoryError> {
        let transaction = self.database.connection().unchecked_transaction()?;
        {
            let mut upsert = transaction.prepare(
                "INSERT INTO cards (id, deck, kind, front, back, cloze_index, tags, source_file,
                                    source_line, orphaned, seen_at, created_at, updated_at)
                 VALUES (:id, :deck, :kind, :front, :back, :cloze, :tags, :file, :line, 0, :now,
                         :now, :now)
                 ON CONFLICT(id) DO UPDATE SET deck = excluded.deck, kind = excluded.kind,
                     front = excluded.front, back = excluded.back,
                     cloze_index = excluded.cloze_index, tags = excluded.tags,
                     source_file = excluded.source_file, source_line = excluded.source_line,
                     orphaned = 0, seen_at = excluded.seen_at, updated_at = excluded.updated_at",
            )?;
            for card in present {
                upsert.execute(named_params! {
                    ":id": card.id,
                    ":deck": card.deck,
                    ":kind": card.kind.name(),
                    ":front": card.front,
                    ":back": card.back,
                    ":cloze": card.cloze_index,
                    ":tags": card.tags.join(","),
                    ":file": card.source_file,
                    ":line": stored(card.source_line),
                    ":now": scanned_at,
                })?;
            }
        }
        transaction.execute(
            "UPDATE cards SET orphaned = 1, updated_at = :now WHERE seen_at <> :now AND orphaned = 0",
            named_params! { ":now": scanned_at },
        )?;
        transaction.commit()?;
        Ok(())
    }

    pub fn card(&self, id: &str) -> Result<Option<CardRecord>, RepositoryError> {
        Ok(self
            .database
            .connection()
            .query_row(
                &format!("SELECT {CARD_COLUMNS} FROM cards WHERE id = :id"),
                named_params! { ":id": id },
                read_card,
            )
            .optional()?)
    }

    pub fn present_cards(&self) -> Result<Vec<CardRecord>, RepositoryError> {
        self.cards(
            "orphaned = 0 ORDER BY deck, source_file, source_line, id",
            &[],
        )
    }

    pub fn reviewed_between(&self, from: i64, to: i64) -> Result<Vec<String>, RepositoryError> {
        let mut statement = self.database.connection().prepare(
            "SELECT DISTINCT card_id FROM review_log \
             WHERE reviewed_at >= :from AND reviewed_at < :to ORDER BY card_id",
        )?;
        let rows =
            statement.query_map(named_params! { ":from": from, ":to": to }, |row| row.get(0))?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn counts(&self, due_until: i64) -> Result<CardCounts, RepositoryError> {
        Ok(self.database.connection().query_row(
            "SELECT
                COALESCE(SUM(orphaned = 0), 0),
                COALESCE(SUM(orphaned = 0 AND state = 'new'), 0),
                COALESCE(SUM(orphaned = 0 AND state <> 'new' AND due <= :until), 0),
                COALESCE(SUM(orphaned = 1), 0)
             FROM cards",
            named_params! { ":until": due_until },
            |row| {
                Ok(CardCounts {
                    cards: row.get(0)?,
                    new_cards: row.get(1)?,
                    due: row.get(2)?,
                    orphaned: row.get(3)?,
                })
            },
        )?)
    }

    pub fn deck_counts(&self, due_until: i64) -> Result<Vec<DeckCounts>, RepositoryError> {
        let mut statement = self.database.connection().prepare(
            "SELECT deck, COUNT(*), SUM(state = 'new'), SUM(state <> 'new' AND due <= :until)
             FROM cards WHERE orphaned = 0 GROUP BY deck ORDER BY deck",
        )?;
        let rows = statement.query_map(named_params! { ":until": due_until }, |row| {
            Ok(DeckCounts {
                deck: row.get(0)?,
                cards: row.get(1)?,
                new_cards: row.get(2)?,
                due: row.get(3)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn due_cards(
        &self,
        due_until: i64,
        deck: Option<&str>,
    ) -> Result<Vec<CardRecord>, RepositoryError> {
        self.cards(
            "orphaned = 0 AND state <> 'new' AND due <= :until \
             AND (:deck IS NULL OR deck = :deck) ORDER BY due, id",
            named_params! { ":until": due_until, ":deck": deck },
        )
    }

    pub fn new_cards(
        &self,
        limit: u32,
        deck: Option<&str>,
    ) -> Result<Vec<CardRecord>, RepositoryError> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        self.cards(
            "orphaned = 0 AND state = 'new' AND (:deck IS NULL OR deck = :deck) \
             ORDER BY deck, source_file, source_line, cloze_index LIMIT :limit",
            named_params! { ":limit": limit, ":deck": deck },
        )
    }

    pub fn new_cards_introduced(&self, from: i64, to: i64) -> Result<u32, RepositoryError> {
        self.count(
            "SELECT COUNT(*) FROM review_log WHERE prev_state = 'new' \
             AND reviewed_at >= :from AND reviewed_at < :to",
            named_params! { ":from": from, ":to": to },
        )
    }

    pub fn due_between(&self, after: i64, until: i64) -> Result<u32, RepositoryError> {
        self.count(
            "SELECT COUNT(*) FROM cards WHERE orphaned = 0 AND state <> 'new' \
             AND due > :after AND due <= :until",
            named_params! { ":after": after, ":until": until },
        )
    }

    pub fn record_review(
        &self,
        before: &CardRecord,
        after: &Memory,
        rating: Rating,
        elapsed_ms: i64,
        reviewed_at: i64,
    ) -> Result<i64, RepositoryError> {
        let transaction = self.database.connection().unchecked_transaction()?;
        transaction.execute(
            "UPDATE cards SET state = :state, stability = :stability, difficulty = :difficulty,
                 due = :due, last_review = :last, reps = :reps, lapses = :lapses, step = :step,
                 updated_at = :now
             WHERE id = :id",
            named_params! {
                ":state": after.state.name(),
                ":stability": after.stability,
                ":difficulty": after.difficulty,
                ":due": after.due,
                ":last": after.last_review,
                ":reps": after.reps,
                ":lapses": after.lapses,
                ":step": stored(after.step),
                ":now": reviewed_at,
                ":id": before.id,
            },
        )?;
        let previous = &before.memory;
        transaction.execute(
            "INSERT INTO review_log (card_id, reviewed_at, rating, elapsed_ms, state, stability,
                 difficulty, due, step, prev_state, prev_stability, prev_difficulty, prev_due,
                 prev_last_review, prev_reps, prev_lapses, prev_step)
             VALUES (:card, :at, :rating, :elapsed, :state, :stability, :difficulty, :due, :step,
                 :pstate, :pstability, :pdifficulty, :pdue, :plast, :preps, :plapses, :pstep)",
            named_params! {
                ":card": before.id,
                ":at": reviewed_at,
                ":rating": rating.grade(),
                ":elapsed": elapsed_ms,
                ":state": after.state.name(),
                ":stability": after.stability,
                ":difficulty": after.difficulty,
                ":due": after.due,
                ":step": stored(after.step),
                ":pstate": previous.state.name(),
                ":pstability": previous.stability,
                ":pdifficulty": previous.difficulty,
                ":pdue": previous.due,
                ":plast": previous.last_review,
                ":preps": previous.reps,
                ":plapses": previous.lapses,
                ":pstep": stored(previous.step),
            },
        )?;
        let id = transaction.last_insert_rowid();
        transaction.commit()?;
        Ok(id)
    }

    pub fn undo_review(&self, log: i64) -> Result<(), RepositoryError> {
        let transaction = self.database.connection().unchecked_transaction()?;
        let card: Option<String> = transaction
            .query_row(
                "SELECT card_id FROM review_log WHERE id = :log",
                named_params! { ":log": log },
                |row| row.get(0),
            )
            .optional()?;
        let Some(card) = card else {
            return Err(RepositoryError::MissingLog(log));
        };
        transaction.execute(
            "UPDATE cards SET (state, stability, difficulty, due, last_review, reps, lapses, step,
                 updated_at) =
                 (SELECT prev_state, prev_stability, prev_difficulty, prev_due, prev_last_review,
                     prev_reps, prev_lapses, prev_step, reviewed_at
                  FROM review_log WHERE id = :log)
             WHERE id = :card",
            named_params! { ":log": log, ":card": card },
        )?;
        transaction.execute(
            "DELETE FROM review_log WHERE id = :log",
            named_params! { ":log": log },
        )?;
        transaction.commit()?;
        Ok(())
    }
}
