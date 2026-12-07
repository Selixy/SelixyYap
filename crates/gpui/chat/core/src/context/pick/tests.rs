use super::{PollPick, PollStage};

#[test]
fn a_single_choice_replaces_and_a_second_tap_clears() {
    let mut pick = PollPick::default();
    pick.tap(1, false);
    pick.tap(2, false);
    assert_eq!(pick.selected, [2]);
    pick.tap(2, false);
    assert!(pick.selected.is_empty());
}

#[test]
fn several_choices_add_up() {
    let mut pick = PollPick::default();
    pick.tap(1, true);
    pick.tap(2, true);
    assert_eq!(pick.selected, [1, 2]);
}

#[test]
fn peeking_at_results_forgets_the_choice() {
    let mut pick = PollPick::default();
    pick.tap(1, false);
    pick.toggle_results();
    assert!(pick.results && pick.selected.is_empty());
}

#[test]
fn counts_show_once_voted_closed_or_peeked() {
    assert!(!PollStage::of(false, false, false).counts_shown());
    assert_eq!(PollStage::of(false, false, true), PollStage::Peeking);
    assert_eq!(PollStage::of(false, true, true), PollStage::Voted);
    assert_eq!(PollStage::of(true, true, false), PollStage::Closed);
}
