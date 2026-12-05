use super::*;

#[test]
fn a_server_offers_privacy_always_and_events_only_with_the_permission() {
    use MenuChoice::*;
    let mut app = discord_server();
    let listed = app.menu_choices("discord:10");
    assert!(listed.contains(&ServerPrivacy));
    assert!(!listed.contains(&CreateEvent));
    change_server(&mut app, |server| server.owner_id = Some("1".into()));
    assert!(app.menu_choices("discord:10").contains(&CreateEvent));
}

#[test]
fn a_new_event_is_created_with_its_name_place_and_times() {
    let mut app = discord_server();
    change_server(&mut app, |server| server.owner_id = Some("1".into()));
    app.dispatch(Action::OpenNewEvent("discord:10".into()));
    assert_eq!(
        app.state
            .new_event
            .as_ref()
            .map(|event| event.guild.as_str()),
        Some("10")
    );
    for (field, text) in [
        (EventField::Name, " Game night "),
        (EventField::Location, "Discord"),
        (EventField::Starts, "2031-03-01 20:00"),
        (EventField::Ends, "2031-03-01 22:00"),
    ] {
        app.dispatch(Action::WriteNewEvent {
            field,
            text: text.into(),
        });
    }
    let Some(Effect::Backend(Command::Discord(DiscordCommand::CreateEvent {
        guild,
        name,
        location,
        starts_ms,
        ends_ms,
    }))) = app.dispatch(Action::CreateNewEvent).into_iter().next()
    else {
        panic!("not a create-event command");
    };
    assert_eq!(guild, "10");
    assert_eq!(name, "Game night");
    assert_eq!(location, "Discord");
    assert_eq!(ends_ms - starts_ms, 7_200_000);
    app.apply(Event::EventCreated {
        result: Ok("55".into()),
    });
    assert!(app.state.new_event.is_none());
}

#[test]
fn an_event_that_ends_before_it_starts_is_refused_with_why() {
    let mut app = discord_server();
    change_server(&mut app, |server| server.owner_id = Some("1".into()));
    app.dispatch(Action::OpenNewEvent("discord:10".into()));
    for (field, text) in [
        (EventField::Name, "Late"),
        (EventField::Location, "Here"),
        (EventField::Starts, "2031-03-01 22:00"),
        (EventField::Ends, "2031-03-01 20:00"),
    ] {
        app.dispatch(Action::WriteNewEvent {
            field,
            text: text.into(),
        });
    }
    assert!(app.dispatch(Action::CreateNewEvent).is_empty());
    let event = app.state.new_event.as_ref().expect("still open");
    assert!(!event.creating);
    assert_eq!(
        event.error.as_deref(),
        Some("The end must be after the start")
    );
}

#[test]
fn privacy_and_report_open_their_own_places() {
    let mut app = discord_server();
    app.dispatch(Action::OpenServerPrivacy("discord:10".into()));
    assert_eq!(app.state.server_privacy.as_deref(), Some("10"));
    app.dispatch(Action::CloseServerPrivacy);
    assert_eq!(app.state.server_privacy, None);
    let effects = app.dispatch(Action::ReportMessage);
    assert!(matches!(
        effects.as_slice(),
        [Effect::OpenPage(page)] if page == selixyyap_model::links::REPORT
    ));
}
