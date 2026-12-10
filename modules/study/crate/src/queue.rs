use crate::card::normalize_text;

#[must_use]
pub fn interleave_by_deck<S: AsRef<str>>(decks: &[S]) -> Vec<usize> {
    let mut order: Vec<(&str, Vec<usize>)> = Vec::new();
    for (index, deck) in decks.iter().enumerate() {
        let deck = deck.as_ref();
        match order.iter_mut().find(|(name, _)| *name == deck) {
            Some((_, members)) => members.push(index),
            None => order.push((deck, vec![index])),
        }
    }
    let longest = order
        .iter()
        .map(|(_, members)| members.len())
        .max()
        .unwrap_or(0);
    (0..longest)
        .flat_map(|turn| {
            order
                .iter()
                .filter_map(move |(_, members)| members.get(turn).copied())
        })
        .collect()
}

#[must_use]
pub fn answer_matches(typed: &str, expected: &str) -> bool {
    normalize_text(typed) == normalize_text(expected)
}
