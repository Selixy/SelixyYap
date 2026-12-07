use selixyyap_core::chat::{ChatMessage, Delivery, Reaction};

use super::{Choice, Choices, Rights};

fn message() -> ChatMessage {
    ChatMessage {
        body: "Lorem ipsum".into(),
        can_edit: true,
        can_reply: true,
        can_pin: true,
        can_delete: true,
        can_react: true,
        can_forward: true,
        ..ChatMessage::default()
    }
}

const ALL: Rights = Rights {
    writes: true,
    reacts: true,
    linked: true,
    threads: true,
    unread: true,
    report: true,
};

#[test]
fn everything_allowed_lists_every_row() {
    let choices = Choices::allowed(&message(), ALL).map(|choices| choices.rows);
    let expected = vec![
        Choice::AddReaction,
        Choice::Edit,
        Choice::Reply,
        Choice::Forward,
        Choice::Thread,
        Choice::CopyText,
        Choice::Pin { pinned: false },
        Choice::MarkUnread,
        Choice::CopyLink,
        Choice::Delete,
        Choice::Report,
        Choice::CopyId,
    ];
    assert_eq!(choices, Some(expected));
}

#[test]
fn a_room_that_takes_no_writing_only_forwards_copies_and_pins() {
    let rights = Rights {
        writes: false,
        reacts: false,
        linked: false,
        threads: false,
        unread: false,
        report: false,
    };
    let choices = Choices::allowed(&message(), rights);
    assert!(choices.as_ref().is_some_and(|choices| !choices.reacts));
    let expected = vec![
        Choice::Forward,
        Choice::CopyText,
        Choice::Pin { pinned: false },
    ];
    assert_eq!(choices.map(|choices| choices.rows), Some(expected));
}

#[test]
fn nothing_allowed_opens_no_menu() {
    let message = ChatMessage {
        delivery: Delivery::Sending,
        ..ChatMessage::default()
    };
    assert!(Choices::allowed(&message, Rights::default()).is_none());
}

#[test]
fn report_is_offered_only_when_the_flag_is_set() {
    let without = Choices::allowed(
        &message(),
        Rights {
            report: false,
            ..ALL
        },
    );
    let rows = without.map(|choices| choices.rows).unwrap_or_default();
    assert!(!rows.contains(&Choice::Report));
    let with = Choices::allowed(&message(), ALL).map(|choices| choices.rows);
    assert!(with.is_some_and(|rows| rows.contains(&Choice::Report)));
}

#[test]
fn reactions_are_listed_only_when_the_message_has_some() {
    let mut reacted = message();
    reacted.reactions.push(Reaction {
        key: "x".into(),
        count: 1,
        mine: false,
    });
    let with = Choices::allowed(&reacted, ALL).map(|choices| choices.rows);
    assert!(with.is_some_and(|rows| rows.contains(&Choice::ViewReactions)));
    let without = Choices::allowed(&message(), ALL).map(|choices| choices.rows);
    assert!(without.is_some_and(|rows| !rows.contains(&Choice::ViewReactions)));
}

#[test]
fn a_message_that_failed_is_resent_or_deleted() {
    let message = ChatMessage {
        delivery: Delivery::Failed,
        ..ChatMessage::default()
    };
    let rows = Choices::allowed(&message, Rights::default()).map(|choices| choices.rows);
    assert_eq!(rows, Some(vec![Choice::Resend, Choice::Discard]));
}
