use super::super::*;
use super::common::{asks_for_feed, in_a_channel};
use crate::preview::preview_room;
use selixyyap_model::chat::*;

#[test]
fn asks_once_until_the_feed_is_due_again() {
    let mut app = in_a_channel();
    assert!(asks_for_feed(&app.ask_activity()));
    assert!(!asks_for_feed(&app.ask_activity()), "one is on its way");
    assert!(!asks_for_feed(&app.show_activity_feed(Arc::default())));
    assert!(!asks_for_feed(&app.ask_activity()), "not due yet");
    assert!(asks_for_feed(&app.activity_feed_due()));
}

#[test]
fn waits_while_it_could_not_be_seen() {
    let mut app = in_a_channel();
    app.window_focused(false);
    assert!(!asks_for_feed(&app.ask_activity()), "out of focus");
    assert!(asks_for_feed(&app.window_focused(true)));
    app.show_activity_feed(Arc::default());

    let long_ago = selixyyap_i18n::clock::now_ms() - FEED_IDLE_MS - 1;
    app.feed_quiet_since(Some(long_ago));
    assert!(!asks_for_feed(&app.activity_feed_due()), "long idle");
    assert!(asks_for_feed(&app.feed_quiet_since(None)));
    app.show_activity_feed(Arc::default());

    app.state.discord_online = false;
    assert!(!asks_for_feed(&app.activity_feed_due()), "disconnected");
    app.state.discord_online = true;
    assert!(asks_for_feed(&app.ask_activity()));
    app.show_activity_feed(Arc::default());

    app.set_activity_cards_hidden(true);
    assert!(
        !asks_for_feed(&app.activity_feed_due()),
        "hidden, feed held"
    );
    assert!(asks_for_feed(&app.set_activity_cards_hidden(false)));
}

#[test]
fn hidden_cards_still_fetch_a_first_feed_for_their_count() {
    let mut app = in_a_channel();
    app.set_activity_cards_hidden(true);
    assert!(asks_for_feed(&app.ask_activity()));
}

#[test]
fn only_a_server_channel_asks() {
    let mut app = in_a_channel();
    let dm = ChatRoom {
        thread_owner: None,
        id: selixyyap_protocol_discord::discord::room_id("@me", "3"),
        direct: true,
        ..preview_room("x", "Bob", true, 3)
    };
    app.state.selected = Some(dm.id.clone());
    app.state.rooms = [Arc::new(dm)].into();
    assert!(app.ask_activity().is_empty());
}
