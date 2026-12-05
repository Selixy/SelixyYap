use super::*;
use selixyyap_model::chat::{ChannelKind, ChannelSettings, Command, Contact, DiscordCommand, JoinedServer};

fn named(name: &str) -> ChannelSettings {
    ChannelSettings {
        name: name.into(),
        ..Default::default()
    }
}

fn contact(id: u32) -> Contact {
    Contact {
        id: id.to_string(),
        name: format!("Friend {id}"),
        avatar: None,
        detail: String::new(),
        discord: true,
    }
}

#[test]
fn a_server_is_made_from_a_template_and_opens_its_first_channel() {
    let mut app = discord_server();
    app.dispatch(Action::OpenCreateServer);
    assert!(app.state.join.as_ref().and_then(|join| join.creating.as_ref()).is_some());
    app.dispatch(Action::ChooseServerTemplate(Some("fVfBazbqjhXg".into())));
    app.dispatch(Action::ChooseServerPurpose(ServerPurpose::Friends));
    assert!(app.dispatch(Action::CreateServer("a".into())).is_empty());
    assert!(
        app.state
            .join
            .as_ref()
            .and_then(|join| join.creating.as_ref())
            .and_then(|new| new.error.as_deref())
            .is_some(),
        "a name needs two characters"
    );
    let effects = app.dispatch(Action::CreateServer("  Plans  ".into()));
    assert!(matches!(
        effects.as_slice(),
        [Effect::Backend(Command::Discord(DiscordCommand::CreateServer {
            name, template, icon: None
        }))] if name == "Plans" && template.as_deref() == Some("fVfBazbqjhXg")
    ));
    app.apply(Event::ServerCreated(Ok(JoinedServer {
        server: "discord:30".into(),
        room: "discord:30:31".into(),
        form: false,
    })));
    assert!(app.state.join.is_none());
    assert_eq!(app.pending_open.as_deref(), Some("discord:30:31"));
}

#[test]
fn the_new_message_dialog_makes_a_group_of_up_to_nine_friends() {
    let mut app = discord_server();
    app.state.new_dm = Some(NewDm {
        discord: (1..=10).map(contact).collect(),
        ..NewDm::default()
    });
    for id in 1..=10 {
        app.dispatch(Action::ToggleNewDm(id.to_string()));
    }
    let chosen = &app.state.new_dm.as_ref().unwrap().chosen;
    assert_eq!(chosen.len(), 9, "nine friends besides the account");
    app.dispatch(Action::ToggleNewDm("1".into()));
    assert_eq!(app.state.new_dm.as_ref().unwrap().chosen.len(), 8);
    let effects = app.dispatch(Action::StartNewDm);
    assert!(matches!(
        effects.as_slice(),
        [Effect::Backend(Command::Discord(DiscordCommand::AddToGroup { room: None, users }))]
            if users.len() == 8
    ));
    assert!(app.state.new_dm.as_ref().unwrap().starting);
    app.apply(Event::GroupChanged(Ok("discord:@me:99".into())));
    assert!(app.state.new_dm.is_none());
    assert_eq!(app.pending_open.as_deref(), Some("discord:@me:99"));
}

#[test]
fn a_channel_can_be_forum_or_private_and_announcements_need_a_community() {
    use selixyyap_discord::ready::permission;
    let mut app = discord_server();
    change_server(&mut app, |server| {
        let bits =
            permission::VIEW_CHANNEL | permission::SEND_MESSAGES | permission::MANAGE_CHANNELS;
        server.put_role(&serde_json::json!({"id": "10", "name": "@everyone", "position": 0,
                                            "permissions": bits.to_string()}));
    });
    app.dispatch(Action::NewChannel {
        place: "discord:10".into(),
        kind: ChannelKind::Text,
    });
    assert!(
        app.dispatch(Action::SaveChannel {
            kind: ChannelKind::Announcement,
            settings: named("news"),
            private: false,
        })
        .is_empty()
    );
    assert_eq!(
        app.state.channel_dialog.as_ref().unwrap().error.as_deref(),
        Some("Announcement channels need a community server.")
    );
    assert!(matches!(
        app.dispatch(Action::SaveChannel {
            kind: ChannelKind::Forum,
            settings: named("ideas"),
            private: true,
        })
        .as_slice(),
        [Effect::Backend(Command::Discord(DiscordCommand::CreateChannel {
            kind: ChannelKind::Forum,
            private: true,
            ..
        }))]
    ));
}
