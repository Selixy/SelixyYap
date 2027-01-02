use selixyyap_model::network::stand_ins;
use super::*;
use selixyyap_model::contacts::{Account, ProfileSource, identity};

pub(super) fn friend(id: &str, name: &str) -> chat::Friend {
    chat::Friend {
        username: None,
        id: id.into(),
        name: name.into(),
        nickname: None,
        avatar: Some(format!("avatar:{id}")),
        decoration: None,
        presence: None,
        activity: None,
        activities: Default::default(),
        since: None,
        style: None,
        tag: None,
    }
}

pub(super) fn messenger_room(id: &str, name: &str, contact: bool) -> ChatRoom {
    let mut room = preview_room(id, name, true, 2);
    room.network = stand_ins::WA;
    room.group.contact = contact;
    room
}

#[test]
fn a_run_opens_on_contacts_whatever_the_last_one_ended_on() {
    let mut app = connected();
    app.dispatch(Action::Navigate(Navigation::Server("friends".into())));
    let mut kept = app.last_channels();
    kept.insert("@place".into(), "friends".into());
    let mut next = connected();
    next.remember_channels(kept);
    assert_eq!(next.state.navigation, Navigation::DirectMessages);
    assert_eq!(next.state.dm_screen, Some(DmScreen::Contacts));
    assert_eq!(next.state.selected, None);
}

#[test]
fn a_card_takes_the_discord_profile_unless_another_account_is_chosen_or_its_own_name_is_set() {
    let mut app = connected();
    app.state.friends = vec![friend("1", "Lorem")];
    app.apply(Event::Rooms(RoomIndex {
        rooms: vec![messenger_room("wa:acc:ipsum", "Ipsum", true)],
        servers: vec![],
    }));
    let whatsapp = Account::new(stand_ins::WA, "wa:acc:ipsum");
    let discord = Account::new(Network::Discord, "1");
    app.dispatch(Action::Contacts(ContactEdit::CreateFrom(whatsapp.clone())));
    let id = app.state.contacts.contacts.last().unwrap().id.clone();
    let shown = |app: &Application| identity(app.state.contacts.get(&id).unwrap(), &app.state);
    assert_eq!(
        shown(&app).name,
        "Ipsum",
        "the account the card starts from"
    );
    app.dispatch(Action::Contacts(ContactEdit::Link {
        contact: id.clone(),
        account: discord.clone(),
    }));
    app.dispatch(Action::Contacts(ContactEdit::Main {
        contact: id.clone(),
        account: None,
    }));
    assert_eq!(shown(&app).name, "Lorem", "Discord makes the card");
    assert_eq!(shown(&app).photo.as_deref(), Some("avatar:1"));
    app.dispatch(Action::Contacts(ContactEdit::Main {
        contact: id.clone(),
        account: Some(whatsapp),
    }));
    assert_eq!(shown(&app).name, "Ipsum");
    app.dispatch(Action::Contacts(ContactEdit::Rename {
        contact: id.clone(),
        name: "Dolor".into(),
    }));
    assert_eq!(shown(&app).name, "Dolor");
    assert_eq!(
        app.state.profile(&discord).map(|profile| profile.name),
        Some("Lorem".into())
    );
}

#[test]
fn a_new_contact_takes_its_identity_from_the_account_it_starts_from() {
    let mut app = connected();
    app.state.friends = vec![friend("1", "Lorem")];
    let discord = Account::new(Network::Discord, "1");
    app.dispatch(Action::Contacts(ContactEdit::CreateFrom(discord.clone())));
    let card = app.state.contacts.contacts.last().unwrap().clone();
    assert_eq!(card.accounts, [discord.clone()]);
    assert_eq!(card.main, Some(discord));
    let shown = identity(&card, &app.state);
    assert_eq!(shown.name, "Lorem");
    assert_eq!(shown.photo.as_deref(), Some("avatar:1"));
}

#[test]
fn an_account_added_to_a_contact_leaves_the_card_that_held_it() {
    let mut app = connected();
    app.state.friends = vec![friend("1", "Lorem")];
    let (discord, other) = (
        Account::new(Network::Discord, "1"),
        Account::new(stand_ins::WA, "wa:acc:ipsum"),
    );
    app.dispatch(Action::Contacts(ContactEdit::CreateFrom(discord.clone())));
    app.dispatch(Action::Contacts(ContactEdit::CreateFrom(other.clone())));
    let (first, second) = (
        app.state.contacts.contacts[0].id.clone(),
        app.state.contacts.contacts[1].id.clone(),
    );
    app.dispatch(Action::Contacts(ContactEdit::Link {
        contact: first.clone(),
        account: other.clone(),
    }));
    let holder = app
        .state
        .contacts
        .holding(&other)
        .map(|card| card.id.clone());
    assert_eq!(holder, Some(first.clone()));
    assert!(app.state.contacts.get(&second).unwrap().accounts.is_empty());
    app.dispatch(Action::Contacts(ContactEdit::Unlink {
        contact: first,
        account: other.clone(),
    }));
    assert!(app.state.contacts.holding(&other).is_none());
}
