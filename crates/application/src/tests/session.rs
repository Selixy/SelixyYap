use super::*;

#[test]
fn stopped_transport_unblocks_retry_and_failed_logout_keeps_session() {
    let mut app = connected();
    app.dispatch(Action::SetDraft("Retry me".into()));
    let first = send_command(app.dispatch(Action::Send));
    app.backend_failed(&first);
    assert!(app.state.sending.is_none());
    assert_eq!(app.state.draft(), "Retry me");
    let retry = send_command(app.dispatch(Action::Send));
    app.backend_failed(&retry);
    assert!(matches!(
        app.dispatch(Action::Logout).as_slice(),
        [Effect::Backend(Command::Logout)]
    ));
    app.backend_failed(&Command::Logout);
    assert!(!app.state.busy);
    assert_eq!(app.state.account.as_deref(), Some("@alice:test"));
    app.dispatch(Action::Logout);
    app.apply(Event::Error(
        "Sign-out failed. Your session is kept.".into(),
    ));
    assert_eq!(app.state.account.as_deref(), Some("@alice:test"));
    app.dispatch(Action::Logout);
    app.apply(Event::LoggedOut);
    assert!(app.state.account.is_none());
    assert!(app.state.rooms.is_empty());
    assert!(app.state.draft().is_empty());
    assert_eq!(app.state.reset_version, 1);
}

#[test]
fn security_gates_are_shared_by_every_ui_adapter() {
    let mut app = connected();
    app.dispatch(Action::SetDraft("Hello".into()));
    app.state.discord_online = false;
    assert!(app.dispatch(Action::Send).is_empty());
    assert!(
        app.dispatch(Action::RequestJoinVoice("lounge".into()))
            .is_empty()
    );
    app.state.discord_online = true;
    app.state.busy = true;
    assert!(app.dispatch(Action::Send).is_empty());
    assert!(
        app.dispatch(Action::RequestJoinVoice("lounge".into()))
            .is_empty()
    );
    app.state.busy = false;
    app.dispatch(Action::Navigate(Navigation::Server("friends".into())));
    app.dispatch(Action::SelectRoom("party-voice".into()));
    app.dispatch(Action::SetDraft("Never send text to voice".into()));
    assert!(app.dispatch(Action::Send).is_empty());
    assert!(matches!(
        app.dispatch(Action::RequestJoinVoice("party-voice".into()))
            .as_slice(),
        [Effect::Backend(Command::Voice(voice::Command::Join(_)))]
    ));
}

#[test]
fn errors_and_a_stopped_stream_keep_the_notice() {
    let mut app = Application::default();
    app.state.busy = true;
    app.apply(Event::Error("Wrong credentials".into()));
    app.stopped();
    assert_eq!(app.state.notice.as_deref(), Some("Wrong credentials"));
    assert!(!app.state.busy);
}

#[test]
fn signing_out_keeps_the_drafts_like_discord() {
    let mut app = connected();
    let room = app.state.selected.clone().expect("a room is open");
    app.dispatch(Action::SetDraft("Not sent yet".into()));
    app.apply(Event::LoggedOut);
    assert!(app.state.account.is_none());
    assert_eq!(app.state.draft_in(&room), "Not sent yet");
}

#[test]
#[cfg(feature = "discord")]
fn signed_out_accounts_are_checked_switched_to_and_forgotten_without_a_session() {
    let mut app = Application::default();
    app.apply(Event::DiscordAccounts {
        accounts: ["1", "2"]
            .map(|id| chat::SavedAccount {
                id: id.into(),
                ..Default::default()
            })
            .to_vec(),
        active: None,
    });
    assert!(matches!(
        app.dispatch(Action::CheckDiscordAccounts).as_slice(),
        [Effect::SavedAccounts(chat::SavedAccountsCommand::Check)]
    ));
    assert_eq!(app.state.discord_logins["1"], chat::AccountLogin::Checking);
    app.apply(Event::DiscordAccountChecked {
        id: "1".into(),
        valid: false,
    });
    assert_eq!(app.state.discord_logins["1"], chat::AccountLogin::Invalid);
    assert!(matches!(
        app.dispatch(Action::ForgetDiscordAccount("1".into())).as_slice(),
        [Effect::SavedAccounts(chat::SavedAccountsCommand::Forget(id))] if id == "1"
    ));
    assert!(matches!(
        app.dispatch(Action::SwitchDiscordAccount("2".into())).as_slice(),
        [Effect::Start(chat::Start::Switch(id))] if id == "2"
    ));
    assert!(app.state.busy);
}

#[test]
fn pictures_asked_while_signed_out_are_asked_again_once_connected() {
    let mut app = Application::default();
    let avatar = vec!["avatar.png".to_owned()];
    assert!(
        app.dispatch(Action::LoadPictures(avatar.clone()))
            .is_empty()
    );
    assert!(
        app.dispatch(Action::LoadPicturesFirst(avatar.clone()))
            .is_empty()
    );
    app.apply(Event::Connected {
        user: "@alice:test".into(),
        trusted: true,
        storage: "test",
    });
    assert!(!app.dispatch(Action::LoadPictures(avatar)).is_empty());
}
