use super::super::*;
use super::common::{asks_for_feed, entry, in_a_channel};
use selixyyap_model::chat::FeedEntry;

#[test]
fn asks_who_may_show_once_per_room_and_feed() {
    let mut app = in_a_channel();
    app.ask_activity();
    let entries: Arc<[FeedEntry]> = vec![entry("7"), entry("5"), entry("7")].into();
    let effects = app.show_activity_feed(entries.clone());
    let [Effect::Backend(Command::Discord(DiscordCommand::ActivityPeople { room, users }))] =
        &effects[..]
    else {
        panic!("should ask who may show");
    };
    assert_eq!(*room, selixyyap_protocol_discord::discord::room_id("1", "2"));
    let users: Vec<&str> = users.iter().map(|user| &**user).collect();
    assert_eq!(users, ["5", "7"]);
    assert!(app.ask_activity().is_empty(), "asked already");

    app.activity_feed_due();
    assert_eq!(
        app.show_activity_feed(entries).len(),
        1,
        "a new feed asks again"
    );
}

#[test]
fn an_answer_for_another_room_or_account_is_dropped() {
    let mut app = in_a_channel();
    app.show_activity_people(selixyyap_protocol_discord::discord::room_id("1", "9"), Arc::default());
    assert!(app.state.activity_people.is_none());
    app.show_activity_people(selixyyap_protocol_discord::discord::room_id("1", "2"), Arc::default());
    assert!(app.state.activity_people.is_some());

    assert!(asks_for_feed(&app.ask_activity()));
    app.forget_activity_feed();
    assert!(app.state.activity_people.is_none());
    app.show_activity_feed(vec![entry("7")].into());
    assert!(app.state.activity_feed.is_empty(), "the old account's");
}
