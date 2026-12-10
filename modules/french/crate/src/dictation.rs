use serde::Serialize;

use crate::markup::{Markup, SpanKind};
use crate::text::{
    base_letter, compose_french, is_apostrophe, is_hyphen, is_punctuation, is_space_char, is_vowel,
    lower_letter,
};

pub const HOMOPHONES: [(&str, &str); 6] = [
    ("a", "\u{e0}"),
    ("ou", "o\u{f9}"),
    ("et", "est"),
    ("ces", "ses"),
    ("c'est", "s'est"),
    ("leur", "leurs"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum DiffMark {
    Equal,
    Extra,
    Missing,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MarkedChar {
    pub text: String,
    pub mark: DiffMark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ErrorKind {
    Spelling,
    Hearing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HearingCategory {
    Liaison,
    UOu,
    Nasal,
    Schwa,
    Other,
}

impl HearingCategory {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Liaison => "liaison",
            Self::UOu => "u_ou",
            Self::Nasal => "nasal",
            Self::Schwa => "schwa",
            Self::Other => "other",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpellingReason {
    Silent,
    Diacritics,
    Apostrophe,
    Homophone,
    CaseOrPunctuation,
}

impl SpellingReason {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Silent => "silent",
            Self::Diacritics => "diacritics",
            Self::Apostrophe => "apostrophe",
            Self::Homophone => "homophone",
            Self::CaseOrPunctuation => "case",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DictationError {
    pub kind: ErrorKind,
    pub category: HearingCategory,
    pub reason: SpellingReason,
    pub expected: String,
    pub answered: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Outcome {
    pub answer: Vec<MarkedChar>,
    pub correct: Vec<MarkedChar>,
    pub errors: Vec<DictationError>,
    pub words: u32,
    pub words_heard: u32,
    pub words_spelled: u32,
    pub hearing_errors: u32,
    pub spelling_errors: u32,
}

#[must_use]
pub fn suggested_rating(outcome: &Outcome) -> u8 {
    match outcome.hearing_errors {
        0 => 3,
        1 => 2,
        _ => 1,
    }
}

#[derive(Debug, Clone, Default)]
struct Word {
    compare: Vec<char>,
    index: Vec<usize>,
    first: usize,
    end: usize,
}

struct Side {
    text: Vec<char>,
    words: Vec<Word>,
}

fn fold(character: char, ignore_case: bool) -> char {
    if is_apostrophe(character) {
        '\''
    } else if is_hyphen(character) {
        '-'
    } else if ignore_case {
        lower_letter(character)
    } else {
        character
    }
}

fn tokenize(text: Vec<char>, ignore: bool) -> Side {
    let mut words = Vec::new();
    let mut at = 0;
    while at < text.len() {
        if is_space_char(text[at]) {
            at += 1;
            continue;
        }
        let mut word = Word {
            first: at,
            ..Word::default()
        };
        while at < text.len() && !is_space_char(text[at]) {
            let character = text[at];
            if !(ignore && is_punctuation(character)) {
                word.compare.push(fold(character, ignore));
                word.index.push(at);
            }
            at += 1;
        }
        word.end = at;
        if !word.compare.is_empty() {
            words.push(word);
        }
    }
    Side { text, words }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op {
    Equal,
    Substitute,
    Missing,
    Extra,
}

#[derive(Debug, Clone, Copy)]
struct Step {
    op: Op,
    correct: Option<usize>,
    answer: Option<usize>,
}

fn align_letters(correct: &[char], answer: &[char]) -> Vec<Step> {
    let rows = correct.len();
    let columns = answer.len();
    let mut cost = vec![vec![0_usize; columns + 1]; rows + 1];
    for (row, line) in cost.iter_mut().enumerate() {
        line[0] = row;
    }
    for (column, cell) in cost[0].iter_mut().enumerate() {
        *cell = column;
    }
    for row in 1..=rows {
        for column in 1..=columns {
            let same = usize::from(correct[row - 1] != answer[column - 1]);
            cost[row][column] = (cost[row - 1][column - 1] + same)
                .min(cost[row - 1][column] + 1)
                .min(cost[row][column - 1] + 1);
        }
    }
    let mut steps = Vec::new();
    let (mut row, mut column) = (rows, columns);
    while row > 0 || column > 0 {
        let here = cost[row][column];
        if row > 0
            && column > 0
            && correct[row - 1] == answer[column - 1]
            && here == cost[row - 1][column - 1]
        {
            steps.push(Step {
                op: Op::Equal,
                correct: Some(row - 1),
                answer: Some(column - 1),
            });
            row -= 1;
            column -= 1;
        } else if column > 0 && here == cost[row][column - 1] + 1 {
            steps.push(Step {
                op: Op::Extra,
                correct: None,
                answer: Some(column - 1),
            });
            column -= 1;
        } else if row > 0 && here == cost[row - 1][column] + 1 {
            steps.push(Step {
                op: Op::Missing,
                correct: Some(row - 1),
                answer: None,
            });
            row -= 1;
        } else {
            steps.push(Step {
                op: Op::Substitute,
                correct: Some(row - 1),
                answer: Some(column - 1),
            });
            row -= 1;
            column -= 1;
        }
    }
    steps.reverse();
    steps
}

fn edit_distance(left: &[char], right: &[char]) -> usize {
    align_letters(left, right)
        .iter()
        .filter(|step| step.op != Op::Equal)
        .count()
}

fn lower_all(text: &[char]) -> Vec<char> {
    text.iter()
        .map(|character| lower_letter(*character))
        .collect()
}

fn without_punctuation(text: &[char]) -> Vec<char> {
    text.iter()
        .copied()
        .filter(|character| !is_punctuation(*character))
        .collect()
}

fn without_separators(text: &[char]) -> Vec<char> {
    text.iter()
        .copied()
        .filter(|character| *character != '\'' && *character != '-' && !is_space_char(*character))
        .collect()
}

fn base_form(text: &[char]) -> Vec<char> {
    text.iter()
        .map(|character| base_letter(lower_letter(*character)))
        .collect()
}

fn is_consonant(character: char) -> bool {
    let lower = lower_letter(character);
    lower.is_ascii_lowercase() && !is_vowel(lower)
}

#[allow(
    clippy::struct_field_names,
    reason = "each flag names what the markup says about a letter"
)]
#[derive(Default)]
struct Marks {
    silent: Vec<bool>,
    nasal: Vec<bool>,
    linking: Vec<bool>,
}

fn marks_of(markup: &Markup, origin: &[usize]) -> Marks {
    let length = markup.text.chars().count();
    let mut silent = vec![false; length];
    let mut nasal = vec![false; length];
    let mut linking = vec![false; length];
    for span in &markup.spans {
        let target = match span.kind {
            SpanKind::Silent => &mut silent,
            SpanKind::Nasal => &mut nasal,
            SpanKind::Text => continue,
        };
        for flag in target.iter_mut().skip(span.start).take(span.length) {
            *flag = true;
        }
    }
    for liaison in &markup.liaisons {
        if let Some(flag) = linking.get_mut(liaison.letter) {
            *flag = true;
        }
    }
    let mut marks = Marks::default();
    for &from in origin {
        marks
            .silent
            .push(silent.get(from).copied().unwrap_or(false));
        marks.nasal.push(nasal.get(from).copied().unwrap_or(false));
        marks
            .linking
            .push(linking.get(from).copied().unwrap_or(false));
    }
    marks
}

fn join_words(side: &Side, first: usize) -> Word {
    let left = &side.words[first];
    let right = &side.words[first + 1];
    let mut compare = left.compare.clone();
    compare.push(' ');
    compare.extend(&right.compare);
    let mut index = left.index.clone();
    index.push(left.end);
    index.extend(&right.index);
    Word {
        compare,
        index,
        first: left.first,
        end: right.end,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Pairing {
    Same,
    Substitute,
    Missing,
    Extra,
    Joined,
}

#[derive(Debug, Clone, Copy)]
struct Pair {
    pairing: Pairing,
    correct: Option<usize>,
    answer: Option<usize>,
}

#[allow(
    clippy::cast_precision_loss,
    reason = "word lengths are far below the 2^52 where f64 loses precision"
)]
fn ratio(distance: usize, longest: usize) -> f64 {
    distance as f64 / longest as f64
}

fn align_words(correct: &Side, answer: &Side) -> Vec<Pair> {
    let rows = correct.words.len();
    let columns = answer.words.len();
    let mut cost = vec![vec![f64::INFINITY; columns + 1]; rows + 1];
    let mut choice = vec![vec![Pairing::Same; columns + 1]; rows + 1];
    cost[0][0] = 0.0;
    let mut relax = |cost: &mut Vec<Vec<f64>>, row: usize, column: usize, value: f64, how| {
        if value < cost[row][column] - 1e-9 {
            cost[row][column] = value;
            choice[row][column] = how;
        }
    };
    for row in 0..=rows {
        for column in 0..=columns {
            let here = cost[row][column];
            if here.is_infinite() {
                continue;
            }
            if row < rows && column < columns {
                let written = &correct.words[row].compare;
                let typed = &answer.words[column].compare;
                if written == typed {
                    relax(&mut cost, row + 1, column + 1, here, Pairing::Same);
                } else {
                    let longest = written.len().max(typed.len());
                    let value = here + ratio(edit_distance(written, typed), longest);
                    relax(&mut cost, row + 1, column + 1, value, Pairing::Substitute);
                }
            }
            if row < rows && column + 1 < columns {
                let joined = join_words(answer, column);
                if without_separators(&base_form(&joined.compare))
                    == without_separators(&base_form(&correct.words[row].compare))
                {
                    relax(&mut cost, row + 1, column + 2, here + 0.05, Pairing::Joined);
                }
            }
            if row < rows {
                relax(&mut cost, row + 1, column, here + 1.0, Pairing::Missing);
            }
            if column < columns {
                relax(&mut cost, row, column + 1, here + 1.0, Pairing::Extra);
            }
        }
    }
    let mut pairs = Vec::new();
    let (mut row, mut column) = (rows, columns);
    while row > 0 || column > 0 {
        let pairing = choice[row][column];
        let (correct, answer) = match pairing {
            Pairing::Same | Pairing::Substitute => {
                row -= 1;
                column -= 1;
                (Some(row), Some(column))
            }
            Pairing::Joined => {
                row -= 1;
                column -= 2;
                (Some(row), Some(column))
            }
            Pairing::Missing => {
                row -= 1;
                (Some(row), None)
            }
            Pairing::Extra => {
                column -= 1;
                (None, Some(column))
            }
        };
        pairs.push(Pair {
            pairing,
            correct,
            answer,
        });
    }
    pairs.reverse();
    pairs
}

fn slice(text: &[char], mut first: usize, mut end: usize) -> String {
    while first < end && is_punctuation(text[first]) {
        first += 1;
    }
    while end > first && is_punctuation(text[end - 1]) {
        end -= 1;
    }
    text[first..end].iter().collect()
}

fn neighbour_correct(steps: &[Step], at: usize, forward: bool) -> Option<usize> {
    if forward {
        steps
            .get(at + 1..)
            .and_then(|rest| rest.iter().find_map(|step| step.correct))
    } else {
        steps[..at].iter().rev().find_map(|step| step.correct)
    }
}

fn count(flags: &[bool]) -> u32 {
    u32::try_from(flags.iter().filter(|flag| **flag).count()).unwrap_or(u32::MAX)
}

struct Comparer {
    marks: Marks,
    correct: Side,
    answer: Side,
    correct_marks: Vec<DiffMark>,
    answer_marks: Vec<DiffMark>,
    heard: Vec<bool>,
    spelled: Vec<bool>,
    errors: Vec<DictationError>,
}

impl Comparer {
    fn new(markup: &Markup, typed: &str, ignore: bool) -> Self {
        let written: Vec<char> = markup.text.chars().collect();
        let composed = compose_french(&written);
        let marks = marks_of(markup, &composed.origin);
        let correct = tokenize(composed.text, ignore);
        let typed: Vec<char> = typed.chars().collect();
        let answer = tokenize(compose_french(&typed).text, ignore);
        Self {
            marks,
            correct_marks: vec![DiffMark::Equal; correct.text.len()],
            answer_marks: vec![DiffMark::Equal; answer.text.len()],
            heard: vec![true; correct.words.len()],
            spelled: vec![true; correct.words.len()],
            correct,
            answer,
            errors: Vec::new(),
        }
    }

    fn run(mut self) -> Outcome {
        let pairs = align_words(&self.correct, &self.answer);
        let mut answer_for = vec![None; self.correct.words.len()];
        for pair in &pairs {
            if let (Some(correct), Some(answer)) = (pair.correct, pair.answer) {
                answer_for[correct] = Some(answer);
            }
        }
        for pair in &pairs {
            match (pair.pairing, pair.correct, pair.answer) {
                (Pairing::Substitute, Some(correct), Some(answer)) => {
                    let typed = self.answer.words[answer].clone();
                    self.compare_words(correct, &typed, answer, &answer_for);
                }
                (Pairing::Joined, Some(correct), Some(answer)) => {
                    let typed = join_words(&self.answer, answer);
                    self.compare_words(correct, &typed, answer, &answer_for);
                }
                (Pairing::Missing, Some(correct), _) => self.missing_word(correct),
                (Pairing::Extra, _, Some(answer)) => self.extra_word(answer),
                _ => {}
            }
        }
        let marked = |text: &[char], marks: &[DiffMark]| -> Vec<MarkedChar> {
            text.iter()
                .zip(marks)
                .map(|(character, mark)| MarkedChar {
                    text: character.to_string(),
                    mark: *mark,
                })
                .collect()
        };
        let hearing = self
            .errors
            .iter()
            .filter(|error| error.kind == ErrorKind::Hearing)
            .count();
        let total = self.errors.len();
        Outcome {
            answer: marked(&self.answer.text, &self.answer_marks),
            correct: marked(&self.correct.text, &self.correct_marks),
            words: u32::try_from(self.correct.words.len()).unwrap_or(u32::MAX),
            words_heard: count(&self.heard),
            words_spelled: count(&self.spelled),
            hearing_errors: u32::try_from(hearing).unwrap_or(u32::MAX),
            spelling_errors: u32::try_from(total - hearing).unwrap_or(u32::MAX),
            errors: self.errors,
        }
    }

    fn correct_text(&self, word: usize) -> String {
        let word = &self.correct.words[word];
        slice(&self.correct.text, word.first, word.end)
    }

    fn answer_text(&self, word: &Word) -> String {
        slice(&self.answer.text, word.first, word.end)
    }

    fn links_after(&self, word: usize) -> bool {
        self.correct.words[word]
            .index
            .last()
            .is_some_and(|last| self.marks.linking[*last])
    }

    fn silent_at(&self, written: &Word, position: usize) -> bool {
        self.marks.silent[written.index[position]]
    }

    fn nasal_at(&self, written: &Word, position: usize) -> bool {
        self.marks.nasal[written.index[position]]
    }

    fn compare_words(
        &mut self,
        correct: usize,
        typed: &Word,
        answer: usize,
        answer_for: &[Option<usize>],
    ) {
        let written = self.correct.words[correct].clone();
        let steps = align_letters(&written.compare, &typed.compare);
        for step in &steps {
            if matches!(step.op, Op::Missing | Op::Substitute)
                && let Some(position) = step.correct
            {
                self.correct_marks[written.index[position]] = DiffMark::Missing;
            }
            if matches!(step.op, Op::Extra | Op::Substitute)
                && let Some(position) = step.answer
            {
                self.answer_marks[typed.index[position]] = DiffMark::Extra;
            }
        }
        let mut error = DictationError {
            kind: ErrorKind::Hearing,
            category: HearingCategory::Other,
            reason: SpellingReason::Silent,
            expected: self.correct_text(correct),
            answered: self.answer_text(typed),
        };
        if let Some(reason) = self.spelling_reason(&written, typed) {
            error.kind = ErrorKind::Spelling;
            error.reason = reason;
            self.spelled[correct] = false;
            self.errors.push(error);
            return;
        }
        error.category = self.category_of(correct, &written, typed, &steps);
        self.heard[correct] = false;
        let starts_differ = steps.first().is_some_and(|step| step.op != Op::Equal);
        if error.category == HearingCategory::Liaison && correct > 0 && starts_differ {
            error.expected = format!("{} {}", self.correct_text(correct - 1), error.expected);
            if let Some(before) = answer_for[correct - 1].filter(|before| *before < answer) {
                let previous = self.answer_text(&self.answer.words[before]);
                error.answered = format!("{previous} {}", error.answered);
            }
        }
        self.errors.push(error);
    }

    fn spelling_reason(&self, written: &Word, typed: &Word) -> Option<SpellingReason> {
        let left: String = lower_all(&without_punctuation(&written.compare))
            .into_iter()
            .collect();
        let right: String = lower_all(&without_punctuation(&typed.compare))
            .into_iter()
            .collect();
        if HOMOPHONES.iter().any(|(one, other)| {
            (left == *one && right == *other) || (left == *other && right == *one)
        }) {
            return Some(SpellingReason::Homophone);
        }
        let loose = |text: &[char]| without_separators(&base_form(&without_punctuation(text)));
        if loose(&written.compare) == loose(&typed.compare) {
            if left == right {
                return Some(SpellingReason::CaseOrPunctuation);
            }
            if without_separators(&lower_all(&written.compare))
                == without_separators(&lower_all(&typed.compare))
            {
                return Some(SpellingReason::Apostrophe);
            }
            return Some(SpellingReason::Diacritics);
        }
        self.only_silent_letters(written, typed)
            .then_some(SpellingReason::Silent)
    }

    fn only_silent_letters(&self, written: &Word, typed: &Word) -> bool {
        let steps = align_letters(&base_form(&written.compare), &base_form(&typed.compare));
        let mut any = false;
        for (at, step) in steps.iter().enumerate() {
            if step.op == Op::Equal {
                continue;
            }
            any = true;
            if let Some(position) = step.correct {
                if !self.silent_at(written, position) {
                    return false;
                }
                continue;
            }
            let silent_beside = [false, true].into_iter().any(|forward| {
                neighbour_correct(&steps, at, forward)
                    .is_some_and(|position| self.silent_at(written, position))
            });
            if !silent_beside {
                return false;
            }
        }
        any
    }

    fn category_of(
        &self,
        correct: usize,
        written: &Word,
        typed: &Word,
        steps: &[Step],
    ) -> HearingCategory {
        let link_before = correct > 0 && self.links_after(correct - 1);
        let link_after = self.links_after(correct);
        let last_letter = written.compare.len().checked_sub(1);
        let mut liaison = false;
        let mut nasal = false;
        let mut schwa = false;
        let mut only_o = true;
        for (at, step) in steps.iter().enumerate() {
            if step.op == Op::Equal {
                continue;
            }
            let before = neighbour_correct(steps, at, false);
            let after = neighbour_correct(steps, at, true);
            let extra = step.op == Op::Extra;
            let at_start = if extra {
                before.is_none()
            } else {
                step.correct == Some(0)
            };
            let at_end = if extra {
                after.is_none()
            } else {
                step.correct.is_some() && step.correct == last_letter
            };
            let letter = match (step.correct, step.answer) {
                (Some(position), _) if !extra => written.compare[position],
                (_, Some(position)) => typed.compare[position],
                _ => continue,
            };
            let added_or_dropped = extra || step.op == Op::Missing;
            if (at_start && link_before)
                || (at_end && link_after)
                || ((at_start || at_end) && added_or_dropped && is_consonant(letter))
            {
                liaison = true;
            }
            let silent_here = step
                .correct
                .is_some_and(|position| self.silent_at(written, position));
            nasal = nasal
                || if extra {
                    [before, after]
                        .into_iter()
                        .flatten()
                        .any(|position| self.nasal_at(written, position))
                } else {
                    step.correct
                        .is_some_and(|position| self.nasal_at(written, position))
                };
            if lower_letter(letter) == 'e' && (extra || !silent_here) {
                schwa = true;
            }
            if step.op == Op::Substitute {
                if step
                    .answer
                    .is_some_and(|position| lower_letter(typed.compare[position]) == 'e')
                {
                    schwa = true;
                }
                only_o = false;
            } else if lower_letter(letter) != 'o' {
                only_o = false;
            }
        }
        let has_u = |text: &[char]| lower_all(text).contains(&'u');
        if liaison {
            HearingCategory::Liaison
        } else if nasal {
            HearingCategory::Nasal
        } else if only_o && (has_u(&written.compare) || has_u(&typed.compare)) {
            HearingCategory::UOu
        } else if schwa {
            HearingCategory::Schwa
        } else {
            HearingCategory::Other
        }
    }

    fn missing_word(&mut self, correct: usize) {
        let written = self.correct.words[correct].clone();
        let mut nasal = false;
        let mut vowels = 0;
        let mut only_e = true;
        for (position, character) in written.compare.iter().enumerate() {
            self.correct_marks[written.index[position]] = DiffMark::Missing;
            nasal = nasal || self.nasal_at(&written, position);
            let lower = lower_letter(*character);
            if is_vowel(lower) {
                vowels += 1;
                only_e = only_e && lower == 'e';
            }
        }
        let category = if nasal {
            HearingCategory::Nasal
        } else if vowels == 1 && only_e {
            HearingCategory::Schwa
        } else {
            HearingCategory::Other
        };
        self.heard[correct] = false;
        self.errors.push(DictationError {
            kind: ErrorKind::Hearing,
            category,
            reason: SpellingReason::Silent,
            expected: self.correct_text(correct),
            answered: String::new(),
        });
    }

    fn extra_word(&mut self, answer: usize) {
        let typed = self.answer.words[answer].clone();
        for &index in &typed.index {
            self.answer_marks[index] = DiffMark::Extra;
        }
        let category = match typed.compare.as_slice() {
            [single] if is_consonant(*single) => HearingCategory::Liaison,
            _ => HearingCategory::Other,
        };
        self.errors.push(DictationError {
            kind: ErrorKind::Hearing,
            category,
            reason: SpellingReason::Silent,
            expected: String::new(),
            answered: self.answer_text(&typed),
        });
    }
}

#[must_use]
pub fn compare_dictation(
    correct: &Markup,
    answer: &str,
    ignore_punctuation_and_case: bool,
) -> Outcome {
    Comparer::new(correct, answer, ignore_punctuation_and_case).run()
}
