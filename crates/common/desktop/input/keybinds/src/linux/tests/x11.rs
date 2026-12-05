use std::time::{Duration, Instant};

use selixyyap_core::keybinds::Action;

use super::{sink, wait_held, watched};
use crate::{linux::X11, matcher::Matcher};

#[test]
#[ignore = "needs DISPLAY on a private X server and xdotool"]
fn x11_hears_the_keys_whatever_has_the_focus() {
    let (sink, toggles) = sink();
    let matcher = Matcher::new(&[
        watched("talk", Action::PushToTalk, &[(47, "v")]),
        watched("mute", Action::ToggleMute, &[(29, "Control_L"), (50, "m")]),
    ]);
    let x11 = X11::start(matcher, sink, std::sync::Arc::new(|_| {})).unwrap();
    let xdotool = |args: &[&str]| {
        let status = std::process::Command::new("xdotool")
            .args(args)
            .status()
            .unwrap();
        assert!(status.success());
    };
    xdotool(&["keydown", "v"]);
    wait_held(true);
    xdotool(&["keyup", "v"]);
    wait_held(false);
    xdotool(&["key", "b"]);
    std::thread::sleep(Duration::from_millis(100));
    assert!(!selixyyap_core::push_to_talk::held());
    xdotool(&["key", "Control_R+m"]);
    xdotool(&["key", "m"]);
    let until = Instant::now() + Duration::from_secs(2);
    while toggles.lock().unwrap().is_empty() {
        assert!(Instant::now() < until, "Ctrl+M didn't toggle");
        std::thread::sleep(Duration::from_millis(10));
    }
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(*toggles.lock().unwrap(), [Action::ToggleMute], "M alone");
    drop(x11);
}
