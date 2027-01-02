use crate::network::stand_ins;
use super::{Capability, Direction, Entry, Request, Social, SocialEvent};

fn entry(id: &str) -> Entry {
    Entry {
        id: id.into(),
        name: id.into(),
        avatar: None,
    }
}

#[test]
fn blocked_accounts_are_replaced_added_and_removed() {
    let mut social = Social::default();
    social.apply(SocialEvent::Blocked {
        network: stand_ins::WA,
        entries: vec![entry("a")],
    });
    social.apply(SocialEvent::BlockUpsert {
        network: stand_ins::WA,
        entry: Entry {
            name: "Lorem".into(),
            ..entry("a")
        },
    });
    social.apply(SocialEvent::BlockUpsert {
        network: stand_ins::MS,
        entry: entry("b"),
    });
    let names: Vec<_> = social
        .blocked()
        .map(|(_, entry)| entry.name.as_str())
        .collect();
    assert_eq!(names, ["Lorem", "b"]);
    social.apply(SocialEvent::BlockRemove {
        network: stand_ins::WA,
        id: "a".into(),
    });
    assert_eq!(social.blocked().count(), 1);
}

#[test]
fn requests_keep_their_direction_and_go_with_their_messenger() {
    let mut social = Social::default();
    let request = |id: &str, direction| Request {
        entry: entry(id),
        direction,
    };
    social.apply(SocialEvent::Requests {
        network: stand_ins::IG,
        requests: vec![request("a", Direction::Incoming)],
    });
    social.apply(SocialEvent::RequestUpsert {
        network: stand_ins::IG,
        request: request("b", Direction::Outgoing),
    });
    assert_eq!(social.requests().count(), 2);
    social.apply(SocialEvent::RequestRemove {
        network: stand_ins::IG,
        id: "a".into(),
    });
    assert_eq!(
        social.requests().next().map(|(_, found)| found.direction),
        Some(Direction::Outgoing)
    );
    social.apply(SocialEvent::Cleared {
        network: stand_ins::IG,
    });
    assert_eq!(social.requests().count(), 0);
}

#[test]
fn a_messenger_supports_everything_until_it_says_or_answers_otherwise() {
    let mut social = Social::default();
    assert!(social.supports(stand_ins::WA, Capability::Block));
    social.apply(SocialEvent::Capabilities {
        network: stand_ins::WA,
        list: vec![Capability::Block],
    });
    assert!(social.supports(stand_ins::WA, Capability::Block));
    assert!(!social.supports(stand_ins::WA, Capability::Requests));
    social.apply(SocialEvent::Unsupported {
        network: stand_ins::MS,
        capability: Capability::Block,
    });
    assert!(!social.supports(stand_ins::MS, Capability::Block));
    assert!(social.supports(stand_ins::MS, Capability::Requests));
}
