use selixyyap_core::chat::{ChatMember, Role};

use super::line::{Line, lines};

fn member(group: Option<&str>) -> ChatMember {
    ChatMember {
        id: String::new(),
        bot: false,
        verified_app: false,
        name: String::new(),
        username: None,
        role: Role::Member,
        avatar: None,
        decoration: None,
        nameplate: None,
        style: None,
        group: group.map(str::to_owned),
        group_icon: None,
        role_icon: None,
        presence: None,
        color: None,
        activity: None,
        activities: Default::default(),
        roles: Default::default(),
        timed_out_until: None,
        tag: None,
        boosting_since: None,
    }
}

#[test]
fn a_heading_opens_each_group() {
    let members = [
        member(Some("Online — 2")),
        member(Some("Online — 2")),
        member(Some("Offline — 1")),
    ];
    assert_eq!(
        lines(&members),
        [
            Line::Heading("Online — 2".into()),
            Line::Member(0),
            Line::Member(1),
            Line::Heading("Offline — 1".into()),
            Line::Member(2),
        ]
    );
}

#[test]
fn members_without_a_group_are_counted_by_role() {
    let found = lines(&[member(None), member(None)]);
    assert_eq!(found.len(), 3);
    assert!(matches!(&found[0], Line::Heading(text) if text.ends_with("— 2")));
}
