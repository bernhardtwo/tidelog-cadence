use std::collections::BTreeSet;

use crate::card::{
    CardKind, ParseError, ParsedCard, card_id, cloze_gaps, normalize_text, pinned_card_id,
};

const MUST_START: &str = "a card must start with Q:, T: or C:";
const KEYS: [&str; 7] = ["Q", "T", "C", "A", "IMG", "MASK", "@id"];

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DeckParseResult {
    pub deck: String,
    pub tags: Vec<String>,
    pub cards: Vec<ParsedCard>,
    pub errors: Vec<ParseError>,
}

struct Line<'a> {
    number: usize,
    text: &'a str,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Last {
    #[default]
    Nothing,
    Front,
    Answer,
}

#[derive(Default)]
struct Block {
    line: usize,
    kind: Option<CardKind>,
    kind_line: usize,
    front: String,
    answer: Option<String>,
    id: Option<String>,
    last: Last,
    unsupported: bool,
    errors: Vec<ParseError>,
}

struct Parser<'a> {
    file: &'a str,
    deck: String,
    seen: BTreeSet<String>,
    cards: Vec<ParsedCard>,
    errors: Vec<ParseError>,
}

fn trim(text: &str) -> &str {
    text.trim_matches(|character| character == ' ' || character == '\t')
}

fn split_lines(text: &str) -> Vec<Line<'_>> {
    text.split('\n')
        .enumerate()
        .map(|(index, line)| Line {
            number: index + 1,
            text: line.strip_suffix('\r').unwrap_or(line),
        })
        .collect()
}

fn field_of(line: &str) -> Option<(&'static str, &str)> {
    KEYS.into_iter().find_map(|key| {
        line.strip_prefix(key)
            .and_then(|rest| rest.strip_prefix(':'))
            .map(|value| (key, trim(value)))
    })
}

fn starts_french(line: &str) -> bool {
    line.starts_with("FR:") || line.starts_with("PHRASE:")
}

fn stem_of(file_name: &str) -> String {
    let name = file_name.rsplit(['/', '\\']).next().unwrap_or(file_name);
    match name.rfind('.') {
        Some(dot) if dot > 0 => name[..dot].to_owned(),
        _ => name.to_owned(),
    }
}

fn parse_tags(value: &str) -> Vec<String> {
    let inner = trim(value);
    let inner = inner
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
        .unwrap_or(inner);
    inner
        .split(',')
        .map(trim)
        .filter(|tag| !tag.is_empty())
        .map(str::to_owned)
        .collect()
}

fn append(target: &mut String, text: &str) {
    if !target.is_empty() {
        target.push('\n');
    }
    target.push_str(text);
}

impl Parser<'_> {
    fn error(&mut self, line: usize, message: impl Into<String>) {
        self.errors.push(ParseError {
            file: self.file.to_owned(),
            line,
            message: message.into(),
        });
    }

    fn block_error(&self, block: &mut Block, line: usize, message: impl Into<String>) {
        block.errors.push(ParseError {
            file: self.file.to_owned(),
            line,
            message: message.into(),
        });
    }

    fn unsupported(&self, block: &mut Block, line: usize, message: &str) {
        self.block_error(block, line, message);
        block.unsupported = true;
    }

    fn read_line(&self, block: &mut Block, line: &Line<'_>, trimmed: &str) {
        if block.unsupported {
            return;
        }
        if block.kind.is_none() && starts_french(trimmed) {
            self.unsupported(
                block,
                line.number,
                "French notes (FR: and PHRASE:) are not supported",
            );
            return;
        }
        let Some((key, value)) = field_of(trimmed) else {
            match block.last {
                Last::Front => append(&mut block.front, trimmed),
                Last::Answer => {
                    if let Some(answer) = block.answer.as_mut() {
                        append(answer, trimmed);
                    }
                }
                Last::Nothing => self.block_error(block, line.number, MUST_START),
            }
            return;
        };
        match key {
            "Q" | "T" | "C" | "IMG" if block.kind.is_some() => {
                self.block_error(block, line.number, "a card has one of Q:, T: or C:");
            }
            "IMG" => {
                self.unsupported(
                    block,
                    line.number,
                    "image occlusion cards (IMG:) are not supported",
                );
            }
            "Q" | "T" | "C" => {
                block.kind = Some(match key {
                    "Q" => CardKind::Question,
                    "T" => CardKind::TypeIn,
                    _ => CardKind::Cloze,
                });
                block.kind_line = line.number;
                value.clone_into(&mut block.front);
                block.last = Last::Front;
            }
            "A" if block.answer.is_some() => {
                self.block_error(block, line.number, "a card has one A: line");
            }
            "A" => {
                block.answer = Some(value.to_owned());
                block.last = Last::Answer;
            }
            "MASK" => {
                self.block_error(
                    block,
                    line.number,
                    "MASK: belongs to image occlusion cards (IMG:), which are not supported",
                );
                block.last = Last::Nothing;
            }
            _ if block.id.is_some() => {
                self.block_error(block, line.number, "a card has one @id: line");
            }
            _ => {
                block.id = Some(value.to_owned());
                block.last = Last::Nothing;
            }
        }
    }

    fn finish(&mut self, block: Block) {
        if !block.errors.is_empty() {
            self.errors.extend(block.errors);
            return;
        }
        let Some(kind) = block.kind else {
            if block.answer.is_some() || block.id.is_some() {
                self.error(block.line, MUST_START);
            }
            return;
        };
        if normalize_text(&block.front).is_empty() {
            self.error(block.kind_line, "the card has an empty front");
            return;
        }
        if block
            .id
            .as_deref()
            .is_some_and(|id| normalize_text(id).is_empty())
        {
            self.error(block.kind_line, "@id: needs a slug");
            return;
        }
        let made = match kind {
            CardKind::Question | CardKind::TypeIn => {
                let Some(answer) = block
                    .answer
                    .filter(|answer| !normalize_text(answer).is_empty())
                else {
                    self.error(block.kind_line, "missing answer (A:)");
                    return;
                };
                vec![(block.front.clone(), answer, 0)]
            }
            CardKind::Cloze => {
                if block.answer.is_some() {
                    self.error(
                        block.kind_line,
                        "a cloze card takes no A: line, its gaps are the answers",
                    );
                    return;
                }
                let gaps = cloze_gaps(&block.front);
                if gaps.is_empty() {
                    self.error(block.kind_line, "cloze has no {{gap}}");
                    return;
                }
                if let Some(empty) = (1..)
                    .zip(&gaps)
                    .find(|(_, gap)| normalize_text(&gap.answer).is_empty())
                    .map(|(index, _)| index)
                {
                    self.error(block.kind_line, format!("cloze gap {empty} is empty"));
                    return;
                }
                (1..)
                    .zip(gaps)
                    .map(|(index, gap)| (block.front.clone(), gap.answer, index))
                    .collect()
            }
        };
        for (front, back, cloze_index) in made {
            let id = match &block.id {
                Some(slug) => pinned_card_id(slug, cloze_index),
                None => card_id(&self.deck, &front, cloze_index),
            };
            if !self.seen.insert(id.clone()) {
                self.error(block.kind_line, format!("duplicate card id \"{id}\""));
                return;
            }
            self.cards.push(ParsedCard {
                id,
                kind,
                front,
                back,
                cloze_index,
                line: block.kind_line,
                pinned_id: block.id.is_some(),
            });
        }
    }
}

fn front_matter(lines: &[Line<'_>], file_name: &str, result: &mut DeckParseResult) -> usize {
    if lines.first().is_none_or(|line| trim(line.text) != "---") {
        return 0;
    }
    let Some(close) = lines
        .iter()
        .skip(1)
        .position(|line| trim(line.text) == "---")
        .map(|at| at + 1)
    else {
        result.errors.push(ParseError {
            file: file_name.to_owned(),
            line: 1,
            message: "front matter is not closed with ---".to_owned(),
        });
        return 0;
    };
    for line in &lines[1..close] {
        let text = trim(line.text);
        if text.is_empty() {
            continue;
        }
        let Some((key, value)) = text.split_once(':') else {
            result.errors.push(ParseError {
                file: file_name.to_owned(),
                line: line.number,
                message: "front matter lines are key: value".to_owned(),
            });
            continue;
        };
        match trim(key) {
            "deck" => trim(value).clone_into(&mut result.deck),
            "tags" => result.tags = parse_tags(value),
            _ => {}
        }
    }
    close + 1
}

#[must_use]
pub fn parse_deck(text: &str, file_name: &str) -> DeckParseResult {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let lines = split_lines(text);
    let mut result = DeckParseResult::default();
    let start = front_matter(&lines, file_name, &mut result);
    if result.deck.is_empty() {
        result.deck = stem_of(file_name);
        result.errors.push(ParseError {
            file: file_name.to_owned(),
            line: 1,
            message: format!("no deck in the front matter, using \"{}\"", result.deck),
        });
    }
    let mut parser = Parser {
        file: file_name,
        deck: result.deck.clone(),
        seen: BTreeSet::new(),
        cards: Vec::new(),
        errors: std::mem::take(&mut result.errors),
    };
    let mut block: Option<Block> = None;
    for line in &lines[start.min(lines.len())..] {
        let trimmed = trim(line.text);
        if trimmed.is_empty() {
            if let Some(done) = block.take() {
                parser.finish(done);
            }
            continue;
        }
        if block.is_none() && trimmed.starts_with('#') {
            continue;
        }
        let open = block.get_or_insert_with(|| Block {
            line: line.number,
            ..Block::default()
        });
        parser.read_line(open, line, trimmed);
    }
    if let Some(done) = block.take() {
        parser.finish(done);
    }
    result.cards = parser.cards;
    result.errors = parser.errors;
    result
}
