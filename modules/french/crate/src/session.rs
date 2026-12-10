use std::collections::{BTreeMap, BTreeSet};

use crate::markup::{SpanKind, parse_markup};
use crate::note::{CardKind, FrenchNote, NoteType};

pub const SECONDS_PER_CARD: u32 = 30;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionCard {
    pub id: String,
    pub note: String,
    pub kind: CardKind,
    pub note_type: NoteType,
    pub is_new: bool,
    pub due: Option<i64>,
    pub playable: bool,
    pub order: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Full,
    Listen,
}

impl Mode {
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "full" => Some(Self::Full),
            "listen" => Some(Self::Listen),
            _ => None,
        }
    }

    fn includes(self, kind: CardKind) -> bool {
        self == Self::Full || kind == CardKind::Listen
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SessionInput {
    pub cards: Vec<SessionCard>,
    pub end_of_today: i64,
    pub new_cards_left: u32,
    pub seen_today: BTreeMap<String, BTreeSet<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionItem {
    pub id: String,
    pub note: String,
    pub kind: CardKind,
    pub practice: bool,
    pub is_new: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Plan {
    pub items: Vec<SessionItem>,
    pub due: u32,
    pub fresh: u32,
    pub practice: u32,
    pub unplayable: u32,
    pub buried: u32,
}

fn sibling_seen(input: &SessionInput, card: &SessionCard) -> bool {
    input
        .seen_today
        .get(&card.note)
        .is_some_and(|seen| seen.iter().any(|id| *id != card.id))
}

struct Builder<'a> {
    input: &'a SessionInput,
    plan: Plan,
    notes: BTreeSet<&'a str>,
    scheduled: BTreeSet<&'a str>,
}

impl<'a> Builder<'a> {
    fn take(&mut self, card: &'a SessionCard, is_new: bool) -> bool {
        if sibling_seen(self.input, card) || self.notes.contains(card.note.as_str()) {
            self.plan.buried += 1;
            return false;
        }
        if !card.playable {
            self.plan.unplayable += 1;
            return false;
        }
        self.notes.insert(&card.note);
        self.scheduled.insert(&card.id);
        self.plan.items.push(SessionItem {
            id: card.id.clone(),
            note: card.note.clone(),
            kind: card.kind,
            practice: false,
            is_new,
        });
        true
    }

    fn practice(&mut self) {
        let mut ordered: Vec<&SessionCard> = self.input.cards.iter().collect();
        ordered.sort_by_key(|card| card.order);
        let mut practiced: BTreeSet<&str> = BTreeSet::new();
        for card in ordered {
            if !practiced.insert(&card.note) {
                continue;
            }
            if !card.playable {
                self.plan.unplayable += 1;
                continue;
            }
            let own = self
                .input
                .cards
                .iter()
                .rev()
                .find(|sibling| sibling.note == card.note && sibling.kind == CardKind::Listen);
            if own.is_some_and(|own| self.scheduled.contains(own.id.as_str())) {
                continue;
            }
            self.plan.items.push(SessionItem {
                id: own.unwrap_or(card).id.clone(),
                note: card.note.clone(),
                kind: CardKind::Listen,
                practice: true,
                is_new: false,
            });
            self.plan.practice += 1;
        }
    }
}

#[must_use]
pub fn build_session(mode: Mode, input: &SessionInput) -> Plan {
    let mut due: Vec<&SessionCard> = Vec::new();
    let mut fresh: Vec<&SessionCard> = Vec::new();
    for card in input.cards.iter().filter(|card| mode.includes(card.kind)) {
        if card.is_new {
            fresh.push(card);
        } else if card.due.is_some_and(|due| due <= input.end_of_today) {
            due.push(card);
        }
    }
    due.sort_by(|left, right| {
        left.due
            .cmp(&right.due)
            .then_with(|| left.id.cmp(&right.id))
    });
    fresh.sort_by_key(|card| card.order);

    let mut builder = Builder {
        input,
        plan: Plan::default(),
        notes: BTreeSet::new(),
        scheduled: BTreeSet::new(),
    };
    for card in due {
        if builder.take(card, false) {
            builder.plan.due += 1;
        }
    }
    let mut left = input.new_cards_left;
    for card in fresh {
        if left == 0 {
            break;
        }
        if builder.take(card, true) {
            builder.plan.fresh += 1;
            left -= 1;
        }
    }
    if mode == Mode::Listen {
        builder.practice();
    }
    builder.plan
}

#[must_use]
pub fn note_exercises(note: &FrenchNote, category: &str) -> bool {
    let markup = || {
        let written = if note.markup.is_empty() {
            &note.french
        } else {
            &note.markup
        };
        parse_markup(written, note.note_type == NoteType::Vocabulary).ok()
    };
    match category {
        "other" => true,
        "liaison" => markup().is_some_and(|markup| !markup.liaisons.is_empty()),
        "nasal" => markup()
            .is_some_and(|markup| markup.spans.iter().any(|span| span.kind == SpanKind::Nasal)),
        "u_ou" => {
            let lower = note.french.to_ascii_lowercase();
            let bytes = lower.as_bytes();
            bytes.iter().enumerate().any(|(at, byte)| {
                let before = if at > 0 { bytes[at - 1] } else { b' ' };
                *byte == b'u' && (before == b'o' || !matches!(before, b'e' | b'a' | b'q'))
            })
        }
        "schwa" => note.ipa.contains('\u{259}'),
        _ => false,
    }
}

#[must_use]
pub fn estimate_minutes(cards: u32) -> u32 {
    if cards == 0 {
        return 0;
    }
    (cards * SECONDS_PER_CARD).div_ceil(60).max(1)
}
