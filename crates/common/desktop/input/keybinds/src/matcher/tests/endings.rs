use selixyyap_core::keybinds::Action;

use super::{D, M, V, watched};
use crate::matcher::Matcher;

#[test]
fn letting_everything_go_ends_what_holds() {
    let mut matcher = Matcher::new(&[
        watched(Action::PushToTalk, &[V]),
        watched(Action::PushToMute, &[M]),
    ]);
    let mut done = Vec::new();
    let mut out = |action, down| done.push((action, down));
    matcher.key(V, true, &mut out);
    matcher.key(M, true, &mut out);
    matcher.release_all(&mut out);
    matcher.key(V, true, &mut out);
    assert_eq!(
        done,
        [
            (Action::PushToTalk, true),
            (Action::PushToMute, true),
            (Action::PushToTalk, false),
            (Action::PushToMute, false),
            (Action::PushToTalk, true),
        ]
    );
}

#[test]
fn a_key_up_that_never_came_is_found() {
    let mut matcher = Matcher::new(&[watched(Action::PushToTalk, &[V])]);
    let mut done = Vec::new();
    let mut out = |action, down| done.push((action, down));
    matcher.key(V, true, &mut out);
    matcher.resync(None, |_| true, &mut out);
    matcher.resync(Some(V), |_| false, &mut out);
    assert!(matcher.holding());
    matcher.resync(None, |_| false, &mut out);
    assert!(!matcher.holding());
    assert_eq!(
        done,
        [(Action::PushToTalk, true), (Action::PushToTalk, false)]
    );
}

#[test]
fn the_desktop_runs_keybinds_by_name() {
    let mut matcher = Matcher::new(&[
        watched(Action::PushToTalk, &[V]),
        watched(Action::ToggleDeafen, &[D]),
    ]);
    let mut done = Vec::new();
    let mut out = |action, down| done.push((action, down));
    matcher.set(0, true, &mut out);
    matcher.set(0, true, &mut out);
    matcher.set(1, true, &mut out);
    matcher.set(1, false, &mut out);
    matcher.set(0, false, &mut out);
    matcher.set(7, true, &mut out);
    assert_eq!(
        done,
        [
            (Action::PushToTalk, true),
            (Action::ToggleDeafen, true),
            (Action::PushToTalk, false),
        ]
    );
}
