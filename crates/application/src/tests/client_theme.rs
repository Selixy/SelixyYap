use selixyyap_discord::client_theme::{ClientTheme, Standard};

use super::{ownership::account, *};

fn with_tier(premium_type: u8) -> Application {
    let mut app = discord_server();
    account(&mut app, false, false);
    let mut snapshot = selixyyap_discord::service::Snapshot::clone(app.discord.as_ref().unwrap());
    snapshot.account.as_mut().unwrap().premium_type = premium_type;
    app.apply(discord_event(snapshot));
    app
}

#[test]
fn only_nitro_unlocks_the_client_themes_and_an_unknown_tier_locks_nothing() {
    assert!(with_tier(0).client_themes_locked());
    assert!(with_tier(1).client_themes_locked());
    assert!(with_tier(3).client_themes_locked());
    assert!(!with_tier(2).client_themes_locked());
    assert!(!Application::default().client_themes_locked());
}

#[test]
fn a_gradient_tried_is_shown_and_kept_nowhere() {
    let mut app = with_tier(0);
    let tried = Some(Some(ClientTheme::Preset(9)));
    assert!(app.dispatch(Action::ShowClientTheme(tried)).is_empty());
    assert_eq!(app.client_theme(), Some(ClientTheme::Preset(9)));
    assert!(app.discord_gradient().is_some());
    assert!(app.dispatch(Action::ShowClientTheme(None)).is_empty());
    assert_eq!(app.client_theme(), None);
}

#[test]
fn a_gradient_chosen_is_asked_of_the_account_and_shown_at_once() {
    let mut app = with_tier(2);
    let effects = app.dispatch(Action::SetClientTheme {
        standard: Standard::Dark,
        client: Some(ClientTheme::Preset(9)),
    });
    assert!(matches!(
        <[_; 1]>::try_from(effects).ok(),
        Some([Effect::Backend(Command::Discord(
            DiscordCommand::SetClientTheme { .. }
        ))])
    ));
    assert_eq!(app.client_theme(), Some(ClientTheme::Preset(9)));
    assert_eq!(app.discord_standard_theme(), Some(Standard::Dark));
}
