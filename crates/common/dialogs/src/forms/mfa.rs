use selixyyap_core::{
    application::MfaPrompt,
    chat::MfaMethod,
    i18n::{self, tr},
};

pub const MFA_WAIT: u32 = 10;

pub fn mfa_words(prompt: &MfaPrompt) -> (String, &'static str) {
    match prompt.method {
        Some(MfaMethod::App) => (
            tr("mfa.enter_the_6_digit_code_from_your_authent").to_owned(),
            tr("mfa.6_digit_code"),
        ),
        Some(MfaMethod::Sms) => (
            match &prompt.phone {
                Some(phone) => {
                    i18n::fill(tr("mfa.enter_the_6_digit_code_discord_sent_to"), &[&phone])
                }
                None => tr("mfa.discord_is_sending_a_code_to_your_phone").to_owned(),
            },
            tr("mfa.6_digit_code"),
        ),
        Some(MfaMethod::Password) => (
            tr("mfa.enter_your_password").to_owned(),
            tr("common.password"),
        ),
        Some(MfaMethod::Backup) => (
            tr("mfa.enter_one_of_your_8_digit_backup_codes_e").to_owned(),
            tr("mfa.backup_code"),
        ),
        Some(MfaMethod::Passkey) | None => (
            tr("mfa.discord_asks_for_a_passkey_or_security_k").to_owned(),
            "",
        ),
    }
}

pub fn mfa_method_label(method: MfaMethod) -> &'static str {
    match method {
        MfaMethod::App => tr("mfa.use_your_authenticator_app"),
        MfaMethod::Sms => tr("mfa.use_a_code_sent_to_your_phone"),
        MfaMethod::Password => tr("mfa.use_your_password"),
        MfaMethod::Backup => tr("mfa.use_a_backup_code"),
        MfaMethod::Passkey => tr("mfa.use_a_passkey_or_security_key"),
    }
}

pub fn mfa_countdown(left: u32) -> String {
    if left > 0 {
        i18n::fill(tr("mfa.if_you_do_not_have_access_to_any_other_m"), &[&left])
    } else {
        tr("mfa.if_you_do_not_have_access_to_any_other_m_2").to_owned()
    }
}
