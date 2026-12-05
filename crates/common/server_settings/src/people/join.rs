use selixyyap_core::{
    chat::JoinMethod,
    i18n::{self, tr},
};

pub fn join_method(joined: &JoinMethod) -> (String, bool) {
    let label = match joined {
        JoinMethod::Unknown => return (tr("common.unknown").to_owned(), true),
        JoinMethod::Bot => tr("server_settings.people.bot_invite").to_owned(),
        JoinMethod::Integration(kind) => match kind.as_deref() {
            Some("twitch") => tr("server_settings.people.twitch_integration").to_owned(),
            Some("youtube") => tr("server_settings.people.youtube_integration").to_owned(),
            _ => tr("server_settings.people.integration").to_owned(),
        },
        JoinMethod::Discovery => tr("server_settings.people.server_discovery").to_owned(),
        JoinMethod::Hub => tr("server_settings.people.student_hub").to_owned(),
        JoinMethod::Invite(code) | JoinMethod::Vanity(code) => code.clone(),
        JoinMethod::Manual(Some(code)) => {
            i18n::fill(tr("server_settings.people.manual_verification_2"), &[&code])
        }
        JoinMethod::Manual(None) => tr("server_settings.people.manual_verification").to_owned(),
        JoinMethod::LinkedChannel => tr("server_settings.people.linked_channel").to_owned(),
    };
    (label, false)
}
