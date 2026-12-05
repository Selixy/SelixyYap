use selixyyap_core::keybinds::Action;

use super::{M, V, run, watched};

#[test]
fn a_key_holds_while_down_and_repeats_change_nothing() {
    let done = run(
        &[watched(Action::PushToTalk, &[V])],
        &[
            (V, true),
            (V, true),
            (M, true),
            (M, false),
            (V, false),
            (V, false),
        ],
    );
    assert_eq!(
        done,
        [(Action::PushToTalk, true), (Action::PushToTalk, false)]
    );
}

#[test]
fn a_toggle_happens_once_a_press() {
    let done = run(
        &[watched(Action::ToggleMute, &[M])],
        &[(M, true), (M, true), (M, false), (M, true)],
    );
    assert_eq!(
        done,
        [(Action::ToggleMute, true), (Action::ToggleMute, true)]
    );
}

#[test]
fn two_push_to_talk_keybinds_hold_until_both_are_up() {
    let done = run(
        &[
            watched(Action::PushToTalk, &[V]),
            watched(Action::PushToTalk, &[M]),
        ],
        &[(V, true), (M, true), (V, false), (M, false)],
    );
    assert_eq!(
        done,
        [(Action::PushToTalk, true), (Action::PushToTalk, false)]
    );
}
