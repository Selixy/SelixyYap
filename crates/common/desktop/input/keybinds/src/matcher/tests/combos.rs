use selixyyap_core::keybinds::Action;

use super::{D, LEFT_CTRL, M, RIGHT_CTRL, SHIFT, V, run, watched};

#[test]
#[cfg(any(target_os = "linux", windows))]
fn a_combination_needs_its_keys_held_together_and_either_ctrl() {
    let keybinds = [watched(Action::ToggleMute, &[LEFT_CTRL, M])];
    assert_eq!(run(&keybinds, &[(M, true), (M, false)]), []);
    assert_eq!(
        run(&keybinds, &[(M, true), (LEFT_CTRL, true)]),
        [(Action::ToggleMute, true)],
        "in either order"
    );
    assert_eq!(
        run(&keybinds, &[(RIGHT_CTRL, true), (M, true)]),
        [(Action::ToggleMute, true)]
    );
    let right = [watched(Action::PushToTalk, &[RIGHT_CTRL])];
    assert_eq!(run(&right, &[(LEFT_CTRL, true)]), []);
}

#[test]
#[cfg(any(target_os = "linux", windows))]
fn push_to_talk_holds_while_other_keys_go_down_too() {
    let done = run(
        &[watched(Action::PushToTalk, &[LEFT_CTRL, V])],
        &[
            (LEFT_CTRL, true),
            (V, true),
            (M, true),
            (D, true),
            (M, false),
            (LEFT_CTRL, false),
            (V, false),
        ],
    );
    assert_eq!(
        done,
        [(Action::PushToTalk, true), (Action::PushToTalk, false)]
    );
}

#[test]
#[cfg(any(target_os = "linux", windows))]
fn a_shorter_toggle_gives_way_to_a_longer_one_its_keys_complete() {
    let keybinds = [
        watched(Action::ToggleMute, &[LEFT_CTRL, D]),
        watched(Action::ToggleDeafen, &[LEFT_CTRL, SHIFT, D]),
        watched(Action::PushToTalk, &[D]),
    ];
    assert_eq!(
        run(&keybinds, &[(LEFT_CTRL, true), (SHIFT, true), (D, true)]),
        [(Action::ToggleDeafen, true), (Action::PushToTalk, true)],
        "a holding keybind still holds"
    );
    assert_eq!(
        run(&keybinds, &[(LEFT_CTRL, true), (D, true)]),
        [(Action::ToggleMute, true), (Action::PushToTalk, true)]
    );
}
