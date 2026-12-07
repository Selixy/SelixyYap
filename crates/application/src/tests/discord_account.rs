use super::*;

#[test]
#[cfg(feature = "discord")]
fn links_discord_by_qr_code_and_unlinks_it() {
    use selixyyap_model::discord_link::Progress;
    use selixyyap_discord::service::{Snapshot, Status};
    let mut app = connected();
    assert!(matches!(
        app.dispatch(Action::LinkDiscord).as_slice(),
        [Effect::LinkDiscord]
    ));
    assert_eq!(app.state.discord_link, Some(DiscordLink::Starting));
    app.linking(Progress::Code("https://discord.com/ra/one".into()));
    assert_eq!(
        app.state.discord_link,
        Some(DiscordLink::Code("https://discord.com/ra/one".into()))
    );
    assert!(matches!(
        app.linking(Progress::Expired).as_slice(),
        [Effect::LinkDiscord]
    ));
    assert_eq!(app.state.discord_link, Some(DiscordLink::Starting));
    assert!(app.linking(Progress::Expired).is_empty());
    assert!(matches!(
        app.state.discord_link,
        Some(DiscordLink::Failed(_))
    ));
    app.dispatch(Action::LinkDiscord);
    app.linking(Progress::Scanned("alice".into()));
    assert_eq!(
        app.state.discord_link,
        Some(DiscordLink::Scanned("alice".into()))
    );
    let page = "http://127.0.0.1:9/captcha/1".to_owned();
    assert!(matches!(
        app.linking(Progress::Captcha(page.clone())).as_slice(),
        [Effect::OpenPage(opened)] if *opened == page
    ));
    assert_eq!(
        app.state.discord_link,
        Some(DiscordLink::Captcha(page.clone()))
    );
    assert!(matches!(
        app.dispatch(Action::OpenDiscordCaptcha).as_slice(),
        [Effect::OpenPage(opened)] if *opened == page
    ));
    assert!(matches!(
        app.linking(Progress::Linked).as_slice(),
        [Effect::Backend(Command::Discord(DiscordCommand::Start))]
    ));
    assert_eq!(app.state.discord_link, None);
    assert!(app.state.discord_linked);
    assert!(
        app.dispatch(Action::LinkDiscord).is_empty(),
        "already linked"
    );

    app.apply(discord_event(Snapshot {
        status: Status::Online,
        user_id: Some("1".into()),
        friends: vec!["2".into()].into(),
        ..Default::default()
    }));
    assert!(matches!(
        app.dispatch(Action::UnlinkDiscord).as_slice(),
        [Effect::Backend(Command::Discord(DiscordCommand::Unlink))]
    ));
    app.apply(Event::DiscordUnlinked);
    assert!(!app.state.discord_linked);
    assert_eq!(app.state.discord_user, None);
    assert!(app.state.discord_friends.is_empty());

    app.dispatch(Action::LinkDiscord);
    assert!(matches!(
        app.dispatch(Action::CancelDiscordLink).as_slice(),
        [Effect::StopDiscordLink]
    ));
    assert!(app.linking(Progress::Linked).is_empty());
    assert!(!app.state.discord_linked);

    let mut app = Application::default();
    app.dispatch(Action::LinkDiscord);
    assert!(matches!(
        app.linking(Progress::Linked).as_slice(),
        [Effect::Start(chat::Start::Restore)]
    ));
    assert!(app.state.busy);
}

#[test]
#[cfg(feature = "discord")]
fn links_discord_by_token() {
    use selixyyap_model::discord_link::Progress;
    let mut app = Application::default();
    assert!(
        app.dispatch(Action::LinkDiscordToken("  ".into()))
            .is_empty(),
        "nothing pasted"
    );
    assert!(matches!(
        app.dispatch(Action::LinkDiscordToken("abc.def".into())).as_slice(),
        [Effect::LinkDiscordToken(token)] if token == "abc.def"
    ));
    assert_eq!(app.state.discord_link, Some(DiscordLink::Checking));
    app.linking(Progress::Failed("Discord didn't accept that token.".into()));
    assert!(matches!(
        app.state.discord_link,
        Some(DiscordLink::Failed(_))
    ));
    app.dispatch(Action::LinkDiscordToken("abc.def".into()));
    assert!(matches!(
        app.linking(Progress::Linked).as_slice(),
        [Effect::Start(chat::Start::Restore)]
    ));
    assert!(app.state.discord_linked);
}

#[test]
#[cfg(feature = "discord")]
fn the_add_friend_page_goes_when_the_friends_screen_does() {
    use selixyyap_discord::service::{Snapshot, Status};
    let mut app = Application::default();
    app.apply(discord_event(Snapshot {
        status: Status::Online,
        user_id: Some("1".into()),
        ..Default::default()
    }));
    app.dispatch(Action::Navigate(Navigation::DirectMessages));
    app.dispatch(Action::OpenDmScreen(DmScreen::Contacts));
    app.dispatch(Action::OpenAddFriend);
    assert!(app.state.add_friend.is_some());
    app.dispatch(Action::OpenDmScreen(DmScreen::Contacts));
    assert!(app.state.add_friend.is_some());
    app.dispatch(Action::OpenDmScreen(DmScreen::Requests));
    assert!(app.state.add_friend.is_none());
}

#[test]
#[cfg(feature = "discord")]
fn adds_friends_by_username_and_sets_the_custom_status() {
    use selixyyap_discord::service::{Snapshot, Status};
    let mut app = Application::default();
    app.apply(discord_event(Snapshot {
        status: Status::Online,
        user_id: Some("1".into()),
        ..Default::default()
    }));

    app.dispatch(Action::OpenAddFriend);
    assert!(matches!(
        app.dispatch(Action::AddFriend(" @Erin ".into())).as_slice(),
        [Effect::Backend(Command::Discord(DiscordCommand::AddFriend { username }))] if username == "erin"
    ));
    assert!(
        app.dispatch(Action::AddFriend("erin".into())).is_empty(),
        "one request at a time"
    );
    app.apply(Event::FriendAdded(Err(
        "Discord has nobody by that username.".into(),
    )));
    let dialog = app.state.add_friend.as_ref().expect("still open");
    assert!(!dialog.sending);
    assert!(matches!(&dialog.outcome, Some(Err(_))));

    app.dispatch(Action::OpenStatusEditor);
    assert_eq!(
        app.dispatch(Action::SetCustomStatus {
            emoji: Some(":pog:".into()),
            text: "Hi".into(),
            clear_after: ClearAfter::Never,
        })
        .len(),
        0
    );
    assert_eq!(
        app.state
            .status_editor
            .as_ref()
            .and_then(|editor| editor.error.as_deref()),
        Some("A custom emoji in a status needs Discord Nitro.")
    );
    let effects = app.dispatch(Action::SetCustomStatus {
        emoji: Some("🔧".into()),
        text: " Fixing the bridge ".into(),
        clear_after: ClearAfter::Minutes(30),
    });
    let [Effect::Backend(Command::Discord(DiscordCommand::SetCustomStatus(Some(status))))] =
        effects.as_slice()
    else {
        panic!("the status goes to Discord");
    };
    assert_eq!(status.text, "Fixing the bridge");
    assert_eq!(status.emoji.as_deref(), Some("🔧"));
    let left = status.expires_at_ms.unwrap() as i64 - chrono::Local::now().timestamp_millis();
    assert!((29 * 60_000..=30 * 60_000).contains(&left));
    app.apply(Event::CustomStatusSet(Ok(())));
    assert!(app.state.status_editor.is_none());

    app.dispatch(Action::OpenStatusEditor);
    assert!(matches!(
        app.dispatch(Action::SetCustomStatus {
            emoji: None,
            text: " ".into(),
            clear_after: ClearAfter::Today,
        })
        .as_slice(),
        [Effect::Backend(Command::Discord(
            DiscordCommand::SetCustomStatus(None)
        ))]
    ));
}

#[test]
#[cfg(feature = "discord")]
fn discord_dialogs_stop_waiting_when_the_backend_cant_answer() {
    use selixyyap_discord::service::{Snapshot, Status};
    let mut app = Application::default();
    app.apply(discord_event(Snapshot {
        status: Status::Online,
        user_id: Some("1".into()),
        ..Default::default()
    }));
    app.dispatch(Action::OpenAddFriend);
    let effects = app.dispatch(Action::AddFriend("erin".into()));
    let [Effect::Backend(command)] = effects.as_slice() else {
        panic!("the request goes to Discord");
    };
    app.backend_failed(command);
    let dialog = app.state.add_friend.as_ref().expect("still open");
    assert!(!dialog.sending);
    assert!(matches!(&dialog.outcome, Some(Err(_))));

    app.dispatch(Action::OpenStatusEditor);
    app.dispatch(Action::SetCustomStatus {
        emoji: None,
        text: "Hi".into(),
        clear_after: ClearAfter::Never,
    });
    assert!(
        app.state
            .status_editor
            .as_ref()
            .is_some_and(|editor| editor.saving)
    );
    app.state.profile = Some(Arc::new(ProfileView {
        profile: Profile {
            id: "2".into(),
            ..Default::default()
        },
        large: false,
        loading: true,
        kept: false,
        note: None,
        ..Default::default()
    }));
    app.stopped();
    let editor = app.state.status_editor.as_ref().expect("still open");
    assert!(!editor.saving && editor.error.is_some());
    let profile = app.state.profile.as_ref().expect("still open");
    assert!(!profile.loading && profile.note.is_some());
}

#[test]
fn clears_a_status_today_at_midnight() {
    use chrono::{Datelike, Local, TimeZone, Timelike};
    let evening = Local.with_ymd_and_hms(2026, 10, 7, 21, 30, 0).unwrap();
    let at = ClearAfter::Today.at(evening).unwrap();
    let midnight = Local.timestamp_millis_opt(at as i64).unwrap();
    assert_eq!(
        (midnight.day(), midnight.hour(), midnight.minute()),
        (8, 0, 0)
    );
    assert_eq!(ClearAfter::Never.at(evening), None);
}

#[test]
#[cfg(feature = "discord")]
fn stream_previews_follow_the_account_settings() {
    use selixyyap_discord::service::{Snapshot, Status};
    let mut app = Application::default();
    let snapshot = |disabled: bool| Snapshot {
        status: Status::Online,
        user_id: Some("1".into()),
        stream_previews_disabled: disabled,
        ..Default::default()
    };
    app.apply(discord_event(snapshot(false)));
    assert!(!app.state.stream_previews_disabled);
    assert!(
        app.dispatch(Action::StreamPreviews(true)).is_empty(),
        "they're shown already"
    );
    assert!(matches!(
        app.dispatch(Action::StreamPreviews(false)).as_slice(),
        [Effect::Backend(Command::Discord(
            DiscordCommand::StreamPreviews(false)
        ))]
    ));
    assert!(
        app.state.stream_previews_disabled,
        "the switch moves at once"
    );
    app.apply(Event::StreamPreviewsSet(Err("Discord said no.".into())));
    assert!(
        !app.state.stream_previews_disabled,
        "and back when Discord refuses"
    );
    assert!(app.state.notice.is_some());
}

#[test]
#[cfg(feature = "discord")]
fn shares_the_game_as_the_account_settings_say() {
    use selixyyap_discord::{
        own_activity::Playing,
        service::{Snapshot, Status},
    };
    let mut app = Application::default();
    let snapshot = |show_game: bool, playing: Option<&str>| Snapshot {
        status: Status::Online,
        user_id: Some("1".into()),
        show_game,
        playing: playing.map(|name| {
            Arc::new(Playing {
                name: name.into(),
                started_ms: Some(5),
            })
        }),
        ..Default::default()
    };
    app.apply(discord_event(snapshot(true, Some("Game"))));
    assert!(app.state.discord_show_game);
    assert_eq!(
        app.state.discord_playing,
        Some(chat::Playing {
            name: "Game".into(),
            started_ms: Some(5)
        })
    );
    assert!(
        app.dispatch(Action::ShowGame(true)).is_empty(),
        "it's shared already"
    );
    assert!(matches!(
        app.dispatch(Action::ShowGame(false)).as_slice(),
        [Effect::Backend(Command::Discord(DiscordCommand::ShowGame(
            false
        )))]
    ));
    assert!(!app.state.discord_show_game, "the switch moves at once");
    app.apply(Event::ShowGameSet(Err("Discord said no.".into())));
    assert!(app.state.discord_show_game, "and back when Discord refuses");
    assert!(app.state.notice.is_some());
    app.apply(discord_event(snapshot(false, None)));
    assert!(!app.state.discord_show_game);
    assert_eq!(app.state.discord_playing, None);
}

#[test]
#[cfg(feature = "discord")]
fn changes_how_things_show_on_the_account_and_goes_back_when_refused() {
    use selixyyap_discord::{
        display_settings::{Display, Edit},
        service::{Snapshot, Status},
    };
    let mut app = Application::default();
    let snapshot = |display: Display| Snapshot {
        status: Status::Online,
        user_id: Some("1".into()),
        display,
        ..Default::default()
    };
    app.apply(discord_event(snapshot(Display {
        hour_cycle: Some(1),
        ..Default::default()
    })));
    assert_eq!(app.state.discord_display.hour_cycle, Some(1));
    assert!(matches!(
        app.dispatch(Action::Display(Edit::GifAutoPlay(false))).as_slice(),
        [Effect::Backend(Command::Discord(DiscordCommand::Display(
            Edit::GifAutoPlay(false)
        )))]
    ));
    assert_eq!(app.state.discord_display.gif_auto_play, Some(false));
    assert_eq!(app.state.discord_display.hour_cycle, Some(1), "the rest stays");
    app.apply(Event::DisplaySet(Err("Discord said no.".into())));
    assert_eq!(app.state.discord_display.gif_auto_play, None);
    assert!(app.state.notice.is_some());
}

#[test]
#[cfg(feature = "discord")]
fn the_mobile_notification_delay_is_the_accounts_afk_timeout() {
    use selixyyap_discord::service::{Snapshot, Status};
    let mut app = Application::default();
    app.apply(discord_event(Snapshot {
        status: Status::Online,
        user_id: Some("1".into()),
        afk_timeout: Some(300),
        ..Default::default()
    }));
    assert_eq!(app.state.discord_afk_timeout, 300);
    assert!(
        app.dispatch(Action::AfkTimeout(300)).is_empty(),
        "it's that long already"
    );
    assert!(matches!(
        app.dispatch(Action::AfkTimeout(600)).as_slice(),
        [Effect::Backend(Command::Discord(
            DiscordCommand::AfkTimeout(600)
        ))]
    ));
    assert_eq!(app.state.discord_afk_timeout, 600);
}

#[test]
#[cfg(feature = "discord")]
fn the_account_page_asks_and_keeps_the_number_of_devices() {
    let mut app = Application::default();
    assert!(matches!(
        app.dispatch(Action::CountDevices).as_slice(),
        [Effect::Backend(Command::Discord(
            DiscordCommand::CountDevices
        ))]
    ));
    app.apply(Event::DevicesCounted(16));
    assert_eq!(app.state.account_devices, Some(16));
}

#[test]
#[cfg(feature = "discord")]
fn an_email_category_changes_at_once_and_is_sent() {
    let mut app = Application::default();
    app.apply(Event::EmailsRead(vec![("tips".into(), true)]));
    let change = vec![("tips".to_owned(), false)];
    assert!(app.dispatch(Action::SetEmails(change.clone())).is_empty());
    app.state.discord_user = Some("me".into());
    assert!(matches!(
        app.dispatch(Action::SetEmails(change.clone())).as_slice(),
        [Effect::Backend(Command::Discord(DiscordCommand::SetEmails(_)))]
    ));
    assert_eq!(app.state.account_emails, change);
}

#[test]
#[cfg(feature = "discord")]
fn the_account_page_asks_and_keeps_the_standing() {
    let mut app = Application::default();
    assert!(matches!(
        app.dispatch(Action::ReadStanding).as_slice(),
        [Effect::Backend(Command::Discord(
            DiscordCommand::ReadStanding
        ))]
    ));
    app.apply(Event::StandingRead(100));
    assert_eq!(app.state.account_standing, Some(100));
}

#[test]
#[cfg(feature = "discord")]
fn developer_mode_follows_the_account_and_goes_back_when_refused() {
    use selixyyap_discord::service::Snapshot;
    let mut app = Application::default();
    let snapshot = |developer_mode| Snapshot {
        user_id: Some("1".into()),
        developer_mode,
        ..Default::default()
    };
    app.apply(discord_event(snapshot(Some(false))));
    assert_eq!(app.state.discord_developer_mode, Some(false));
    assert!(matches!(
        app.dispatch(Action::DeveloperMode(true)).as_slice(),
        [Effect::Backend(Command::Discord(
            DiscordCommand::DeveloperMode(true)
        ))]
    ));
    assert_eq!(app.state.discord_developer_mode, Some(true));
    assert!(app.dispatch(Action::DeveloperMode(true)).is_empty());
    app.apply(Event::DeveloperModeSet(Err("Discord said no.".into())));
    assert_eq!(app.state.discord_developer_mode, Some(false));
    assert!(app.state.notice.is_some());
    app.apply(discord_event(snapshot(Some(true))));
    assert_eq!(app.state.discord_developer_mode, Some(true));
}

#[test]
#[cfg(feature = "discord")]
fn privacy_changes_show_at_once_and_come_back_when_discord_refuses() {
    use selixyyap_discord::{
        privacy::{Change, Privacy, Scope},
        service::{Snapshot, Status},
    };
    let mut app = Application::default();
    app.apply(discord_event(Snapshot {
        status: Status::Online,
        user_id: Some("1".into()),
        ..Default::default()
    }));
    let change = Change::DirectMessages(Scope::Server("5".into()), false);
    assert!(matches!(
        app.dispatch(Action::ChangePrivacy(change.clone())).as_slice(),
        [Effect::Backend(Command::Discord(DiscordCommand::Privacy(sent)))] if *sent == change
    ));
    assert!(!app.state.discord_privacy.dms_allowed(Some("5")));
    app.apply(Event::PrivacySet(Err("Discord said no.".into())));
    assert!(app.state.discord_privacy.dms_allowed(Some("5")));
    assert!(app.state.notice.is_some());
    let mut sent = Privacy::default();
    sent.apply(&change);
    app.apply(discord_event(Snapshot {
        status: Status::Online,
        user_id: Some("1".into()),
        privacy: sent,
        ..Default::default()
    }));
    assert!(!app.state.discord_privacy.dms_allowed(Some("5")));
}

#[test]
#[cfg(feature = "discord")]
fn sets_the_status_and_holds_notifications_while_busy() {
    use selixyyap_discord::service::{Snapshot, Status};
    let mut app = Application::default();
    let snapshot = |presence: &str| Snapshot {
        status: Status::Online,
        user_id: Some("1".into()),
        presence: presence.into(),
        ..Default::default()
    };
    app.apply(discord_event(snapshot("online")));
    assert!(
        app.dispatch(Action::SetStatus("online".into())).is_empty(),
        "it's already online"
    );
    assert!(matches!(
        app.dispatch(Action::SetStatus("dnd".into())).as_slice(),
        [Effect::Backend(Command::Discord(DiscordCommand::SetStatus(status)))] if status == "dnd"
    ));
    assert!(matches!(
        app.dispatch(Action::SetStatusFor("online".into(), 900_000)).as_slice(),
        [Effect::Backend(Command::Discord(DiscordCommand::SetStatusUntil { status, until_ms }))]
            if status == "online" && *until_ms > 900_000
    ));
    app.apply(Event::StatusSet(Ok(())));
    app.apply(discord_event(snapshot("dnd")));
    assert_eq!(app.state.discord_presence.as_deref(), Some("dnd"));
    let notify = |app: &mut Application| {
        app.apply(Event::Notify(chat::Notification {
            room: "dm".into(),
            author: "Sam".into(),
            body: "Around?".into(),
            avatar: None,
            mention: false,
        }))
    };
    assert!(
        notify(&mut app).is_empty(),
        "Do Not Disturb holds them back"
    );
    app.apply(discord_event(snapshot("idle")));
    assert_eq!(notify(&mut app).len(), 1);
    app.apply(Event::StatusSet(Err("Discord said no.".into())));
    assert_eq!(
        app.state.notice.as_deref(),
        Some(
            crate::notice::said(
                "notice.couldn_t_change_your_status",
                &[&"Discord said no."],
            )
            .as_str()
        )
    );
}

#[test]
fn going_idle_while_signed_out_tells_nobody() {
    let inactive = || Action::Inactive {
        since: Some(1),
        show_idle: true,
    };
    let mut app = Application::default();
    assert!(app.dispatch(inactive()).is_empty());
    let mut app = connected();
    assert!(matches!(
        app.dispatch(inactive()).as_slice(),
        [Effect::Backend(Command::Discord(
            DiscordCommand::Inactive { .. }
        ))]
    ));
}
