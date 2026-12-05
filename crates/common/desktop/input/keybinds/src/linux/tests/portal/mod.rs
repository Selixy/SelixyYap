mod fake;
mod signals;

use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use selixyyap_core::{
    keybinds::{Action, Reach},
    runtime::BackgroundRuntime,
};
use zbus::zvariant::OwnedObjectPath;

use self::{fake::FakePortal, signals::press};
use super::{sink, wait_held, watched};
use crate::{
    linux::{
        Wanted,
        portal::{PATH, PORTAL, portal},
    },
    matcher::Matcher,
    watcher::Report,
};

#[test]
#[ignore = "needs a private session bus"]
fn the_portal_binds_the_keybinds_and_runs_them() {
    let bound = Arc::new(Mutex::new(Vec::new()));
    let server = zbus::blocking::connection::Builder::session()
        .unwrap()
        .name(PORTAL)
        .unwrap()
        .serve_at(
            PATH,
            FakePortal {
                bound: bound.clone(),
            },
        )
        .unwrap()
        .build()
        .unwrap();
    let keybinds = [
        watched(
            selixyyap_core::keybinds::TALK_SHORTCUT,
            Action::PushToTalk,
            &[(47, "v")],
        ),
        watched(
            "keybind-3",
            Action::ToggleDeafen,
            &[(29, "Control_L"), (42, "Shift_L"), (32, "d")],
        ),
    ];
    let told = Arc::new(Mutex::new(Vec::new()));
    let heard = told.clone();
    let report: Report = Arc::new(move |status| heard.lock().unwrap().push(status));
    let (sink, toggles) = sink();
    let wanted = keybinds
        .iter()
        .map(|watched| Wanted {
            id: watched.id.clone(),
            description: watched.action.label(),
            trigger: watched.keys.trigger(),
        })
        .collect();
    let mut matcher = Matcher::new(&keybinds);
    let runtime = BackgroundRuntime::new().unwrap();
    let _task = runtime.spawn(async move { portal(wanted, &mut matcher, &sink, &report).await });
    let until = Instant::now() + Duration::from_secs(5);
    while !selixyyap_core::push_to_talk::held() {
        assert!(
            Instant::now() < until,
            "the shortcut wasn't held: {:?}",
            told.lock().unwrap()
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(
        *bound.lock().unwrap(),
        [
            ("push-to-talk".to_owned(), "v".to_owned()),
            ("keybind-3".to_owned(), "CTRL+SHIFT+d".to_owned())
        ]
    );
    let status = told.lock().unwrap().last().cloned().unwrap();
    assert_eq!(status.reach, Reach::Desktop);
    assert!(status.talk_note().contains("shortcut V."));
    assert_eq!(
        status.given_note("keybind-3").as_deref(),
        Some("Your desktop gave it the shortcut CTRL+SHIFT+D.")
    );
    let session = OwnedObjectPath::try_from(format!("{PATH}/session/test/1")).unwrap();
    zbus::block_on(press(
        server.inner(),
        &session,
        selixyyap_core::keybinds::TALK_SHORTCUT,
        "Deactivated",
    ));
    wait_held(false);
    zbus::block_on(press(server.inner(), &session, "keybind-3", "Activated"));
    zbus::block_on(press(server.inner(), &session, "keybind-3", "Deactivated"));
    let until = Instant::now() + Duration::from_secs(2);
    while toggles.lock().unwrap().is_empty() {
        assert!(Instant::now() < until, "the toggle wasn't heard");
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(*toggles.lock().unwrap(), [Action::ToggleDeafen]);
}
