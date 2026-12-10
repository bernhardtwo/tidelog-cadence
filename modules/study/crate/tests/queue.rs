use cadence_module_study::queue::{answer_matches, interleave_by_deck};

#[test]
fn decks_take_turns_in_order_of_first_appearance() {
    assert_eq!(
        interleave_by_deck(&["a", "a", "b", "a", "c", "b"]),
        vec![0, 2, 4, 1, 5, 3]
    );
    assert_eq!(interleave_by_deck::<&str>(&[]).len(), 0);
    assert_eq!(interleave_by_deck(&["only"]), vec![0]);
}

#[test]
fn typed_answers_match_after_whitespace_normalization_only() {
    assert!(answer_matches(
        "  tcp.flags.syn == 1   && tcp.flags.ack == 0 ",
        "tcp.flags.syn == 1 && tcp.flags.ack == 0"
    ));
    assert!(answer_matches("a\nb", "a b"));
    assert!(!answer_matches("TCP", "tcp"));
    assert!(!answer_matches("", "x"));
}
