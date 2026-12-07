use crate::ChatEvent;

#[test]
fn picking_and_peeking_redraw_the_message() {
    let pick = ChatEvent::PickAnswer {
        item: "m".into(),
        answer: 1,
        multiselect: false,
    };
    assert!(pick.changes_view());
    assert!(ChatEvent::PeekPoll("m".into()).changes_view());
}

#[test]
fn sending_or_removing_a_vote_redraws_the_message() {
    assert!(ChatEvent::Vote("m".into()).changes_view());
    assert!(ChatEvent::Unvote("m".into()).changes_view());
}
