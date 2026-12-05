use selixyyap_model::discord_link::{FieldError, Mfa, MfaMethod, Progress, SignIn};

use super::*;

fn mfa() -> Mfa {
    Mfa {
        ticket: "ticket".into(),
        instance: None,
        totp: true,
        sms: true,
        backup: true,
        webauthn: false,
    }
}

fn password(app: &mut Application, login: &str, password: &str) -> Vec<Effect> {
    app.dispatch(Action::SignInDiscord {
        login: login.into(),
        password: password.into(),
        undelete: false,
    })
}

fn saved(ids: &[&str]) -> Event {
    Event::DiscordAccounts {
        accounts: ids
            .iter()
            .map(|id| chat::SavedAccount {
                id: (*id).into(),
                ..Default::default()
            })
            .collect(),
        active: ids.first().map(|id| (*id).to_owned()),
    }
}

#[test]
#[cfg(feature = "discord")]
fn signs_in_with_a_password_and_a_second_factor() {
    let mut app = connected();
    assert!(password(&mut app, " ", "").is_empty());
    assert_eq!(app.state.discord_sign_in.error("login"), Some(""));
    assert_eq!(app.state.discord_sign_in.error("password"), Some(""));
    assert!(matches!(
        password(&mut app, "a@b.c", "secret").as_slice(),
        [Effect::SignInDiscord(SignIn::Password { login, .. })] if login == "a@b.c"
    ));
    assert!(password(&mut app, "a@b.c", "secret").is_empty(), "one at a time");
    app.signing(Progress::Fields(vec![FieldError {
        field: "password".into(),
        message: "Login or password is invalid.".into(),
    }]));
    assert!(!app.state.discord_sign_in.sending);
    assert_eq!(
        app.state.discord_sign_in.error("password"),
        Some("Login or password is invalid.")
    );
    password(&mut app, "a@b.c", "secret");
    app.signing(Progress::Mfa(mfa()));
    assert!(matches!(
        &app.state.discord_sign_in.step,
        SignInStep::Mfa { method: MfaMethod::Totp, .. }
    ));
    assert!(matches!(
        app.dispatch(Action::ChooseMfaMethod(MfaMethod::Sms)).as_slice(),
        [Effect::SignInDiscord(SignIn::SendSms(_))]
    ));
    app.signing(Progress::SmsSent("**-1234".into()));
    assert_eq!(app.state.discord_sign_in.sms_sent.as_deref(), Some("**-1234"));
    assert!(matches!(
        app.dispatch(Action::ConfirmDiscordMfa("123 456".into())).as_slice(),
        [Effect::SignInDiscord(SignIn::Confirm { method: MfaMethod::Sms, code, .. })]
            if code == "123 456"
    ));
    assert!(matches!(
        app.signing(Progress::Linked).as_slice(),
        [Effect::Backend(Command::Discord(DiscordCommand::Start))]
    ));
    assert!(app.state.discord_linked);
    assert_eq!(app.state.discord_sign_in, DiscordSignIn::default());
}

#[test]
#[cfg(feature = "discord")]
fn shows_a_captcha_a_new_place_and_a_disabled_account() {
    let mut app = connected();
    password(&mut app, "a@b.c", "secret");
    let page = "http://127.0.0.1:9/captcha/1".to_owned();
    assert!(matches!(
        app.signing(Progress::Captcha(page.clone())).as_slice(),
        [Effect::OpenPage(opened)] if *opened == page
    ));
    assert!(app.state.discord_sign_in.sending);
    assert!(matches!(
        app.dispatch(Action::OpenDiscordCaptcha).as_slice(),
        [Effect::OpenPage(opened)] if *opened == page
    ));
    app.signing(Progress::NewLocation("New login location detected.".into()));
    assert_eq!(app.state.discord_sign_in.step, SignInStep::Password);
    assert_eq!(
        app.state.discord_sign_in.error("login"),
        Some("New login location detected.")
    );
    assert_eq!(app.state.discord_sign_in.captcha, None);
    app.dispatch(Action::SignInBack);
    password(&mut app, "a@b.c", "secret");
    app.signing(Progress::Disabled { deleting: true });
    assert_eq!(
        app.state.discord_sign_in.step,
        SignInStep::Disabled { deleting: true }
    );
    assert!(matches!(
        app.dispatch(Action::SignInDiscord {
            login: "a@b.c".into(),
            password: "secret".into(),
            undelete: true,
        })
        .as_slice(),
        [Effect::SignInDiscord(SignIn::Password { undelete: true, .. })]
    ));
    app.signing(Progress::Failed("Discord answered 500.".into()));
    assert_eq!(
        app.state.discord_sign_in.note.as_deref(),
        Some("Discord answered 500.")
    );
}

#[test]
#[cfg(feature = "discord")]
fn adds_switches_and_signs_out_saved_accounts() {
    let mut app = connected();
    app.signing(Progress::Linked);
    assert!(
        password(&mut app, "a@b.c", "secret").is_empty(),
        "linked already"
    );
    app.apply(saved(&["1", "2"]));
    assert!(app.dispatch(Action::SwitchDiscordAccount("1".into())).is_empty());
    assert!(app.dispatch(Action::SwitchDiscordAccount("9".into())).is_empty());
    assert!(matches!(
        app.dispatch(Action::SwitchDiscordAccount("2".into())).as_slice(),
        [Effect::Backend(Command::Discord(DiscordCommand::SwitchAccount(Some(id))))] if id == "2"
    ));
    app.apply(Event::DiscordSwitched);
    assert!(app.state.discord_linked);
    assert_eq!(app.state.account_name, None);
    app.dispatch(Action::ManageDiscordAccounts(true));
    assert!(app.state.manage_accounts);
    app.dispatch(Action::AddDiscordAccount(true));
    assert!(app.state.adding_account && !app.state.manage_accounts);
    assert!(matches!(
        app.dispatch(Action::LinkDiscord).as_slice(),
        [Effect::LinkDiscord]
    ));
    assert!(matches!(
        password(&mut app, "c@d.e", "secret").as_slice(),
        [Effect::SignInDiscord(_)]
    ));
    assert!(matches!(
        app.signing(Progress::Linked).as_slice(),
        [Effect::Backend(Command::Discord(DiscordCommand::SwitchAccount(None)))]
    ));
    assert!(!app.state.adding_account);
    assert_eq!(app.state.discord_link, None);
    app.apply(saved(&["3", "1", "2"]));
    assert!(matches!(
        app.dispatch(Action::ForgetDiscordAccount("1".into())).as_slice(),
        [Effect::Backend(Command::Discord(DiscordCommand::ForgetAccount(id)))] if id == "1"
    ));
    assert!(matches!(
        app.dispatch(Action::ForgetDiscordAccount("3".into())).as_slice(),
        [Effect::Backend(Command::Discord(DiscordCommand::Unlink))]
    ));
    app.apply(saved(&["1", "2", "3", "4", "5"]));
    assert!(app.dispatch(Action::AddDiscordAccount(true)).is_empty());
    assert!(!app.state.adding_account, "five at most");
}
