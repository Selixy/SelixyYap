use selixyyap_core::{
    application::MfaRule,
    i18n::{fill, tr},
};

use super::MODERATORS;

pub fn mfa_words(community: bool, rule: MfaRule) -> (String, &'static str) {
    let moderators = tr(MODERATORS);
    let only_owner = fill(
        tr("server_settings.moderation.only_the_server_owner_can_change_this_se"),
        &[&moderators],
    );
    match (community, rule) {
        (false, MfaRule::OwnerWithoutMfa) => (
            only_owner,
            tr("server_settings.moderation.in_order_to_change_this_setting_you_must"),
        ),
        (true, MfaRule::May) => (moderators.to_owned(), ""),
        (true, MfaRule::OwnerWithoutMfa) => (
            fill(
                tr("server_settings.moderation.to_change_this_setting_first_enable_2fa"),
                &[&moderators],
            ),
            "",
        ),
        (_, _) => (only_owner, ""),
    }
}
