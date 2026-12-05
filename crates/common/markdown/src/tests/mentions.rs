use crate::*;

#[test]
fn a_mention_is_a_coloured_link() {
    let mentions = [Mentioned {
        text: "@Bob".into(),
        at: vec![3],
        color: Some(0x123456),
        target: mention::Target::User("1".into()),
    }];
    let body = parse("hi @Bob!", &mentions, 0, "m", |_| false);
    let bob = body.parts[0]
        .runs
        .iter()
        .find(|run| run.text == "@Bob")
        .unwrap();
    assert_eq!(bob.color, Some(0x123456));
    assert!(Class::of(bob) == Class::Mention, "on a pill");
}

#[test]
fn a_notices_names_links_and_time_are_coloured_but_not_pilled() {
    use selixyyap_core::chat::{ChatMessage, Notice, NoticeKind};
    let message = ChatMessage {
        author: "Ann".into(),
        sender: "discord:5".into(),
        time: "12:01".into(),
        ..Default::default()
    };
    let pinned = Notice {
        kind: NoticeKind::Pinned(Some("m1".into())),
        text: String::new(),
    };
    let body = notice(&message, &pinned, 0xffffff, 0x808080);
    let coloured: Vec<_> = body.parts[0]
        .runs
        .iter()
        .filter(|run| run.color.is_some())
        .collect();
    assert!(coloured.len() >= 3, "{coloured:?}");
    assert!(
        coloured.iter().all(|run| Class::of(run) != Class::Mention),
        "none on a pill"
    );
}

#[test]
fn emoji_alone_show_large() {
    assert!(only_emoji("🎉 👍🏽"));
    assert!(!only_emoji("🎉 yes"));
}
