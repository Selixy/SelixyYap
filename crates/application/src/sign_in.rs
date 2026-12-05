use selixyyap_model::discord_link::{FieldError, Mfa, MfaMethod, Progress, SignIn};

use super::*;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DiscordSignIn {
    pub sending: bool,
    pub step: SignInStep,
    pub fields: Vec<FieldError>,
    pub note: Option<String>,
    pub captcha: Option<String>,
    pub sms_sent: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum SignInStep {
    #[default]
    Password,
    Mfa {
        mfa: Mfa,
        method: MfaMethod,
    },
    Disabled {
        deleting: bool,
    },
}

impl DiscordSignIn {
    pub fn error(&self, field: &str) -> Option<&str> {
        self.fields
            .iter()
            .find(|error| error.field == field)
            .map(|error| error.message.as_str())
    }
}

impl Application {
    pub(super) fn sign_in(&mut self, ask: SignIn) -> Vec<Effect> {
        let page = &mut self.state.discord_sign_in;
        let opens = !self.state.preview && cfg!(feature = "discord");
        if !opens || page.sending || self.state.discord_linked && !self.state.adding_account {
            return vec![];
        }
        let missing: Vec<FieldError> = match &ask {
            SignIn::Password {
                login, password, ..
            } => [("login", login), ("password", password)]
                .into_iter()
                .filter(|(_, typed)| typed.trim().is_empty())
                .map(|(field, _)| FieldError {
                    field: field.into(),
                    message: String::new(),
                })
                .collect(),
            SignIn::Confirm { code, .. } if code.trim().is_empty() => vec![FieldError {
                field: "code".into(),
                message: String::new(),
            }],
            _ => vec![],
        };
        page.note = None;
        page.fields = missing;
        if !page.fields.is_empty() {
            return vec![];
        }
        page.sending = true;
        vec![Effect::SignInDiscord(ask)]
    }

    pub(super) fn confirm_sign_in_code(&mut self, code: String) -> Vec<Effect> {
        let SignInStep::Mfa { mfa, method } = &self.state.discord_sign_in.step else {
            return vec![];
        };
        let (mfa, method) = (mfa.clone(), *method);
        self.sign_in(SignIn::Confirm { mfa, method, code })
    }

    pub(super) fn choose_mfa_method(&mut self, chosen: MfaMethod) -> Vec<Effect> {
        let page = &mut self.state.discord_sign_in;
        let SignInStep::Mfa { mfa, method } = &mut page.step else {
            return vec![];
        };
        *method = chosen;
        page.fields.clear();
        page.note = None;
        if chosen != MfaMethod::Sms || page.sms_sent.is_some() || page.sending {
            return vec![];
        }
        page.sending = true;
        vec![Effect::SignInDiscord(SignIn::SendSms(mfa.clone()))]
    }

    pub fn signing(&mut self, progress: Progress) -> Vec<Effect> {
        let page = &mut self.state.discord_sign_in;
        page.sending = matches!(progress, Progress::Captcha(_));
        match progress {
            Progress::Captcha(captcha) => {
                page.captcha = Some(captcha.clone());
                return vec![Effect::OpenPage(captcha)];
            }
            Progress::Mfa(mfa) => {
                let method = match (mfa.totp, mfa.sms) {
                    (true, _) => MfaMethod::Totp,
                    (false, true) => MfaMethod::Sms,
                    _ => MfaMethod::Backup,
                };
                *page = DiscordSignIn::default();
                page.step = SignInStep::Mfa { mfa, method };
            }
            Progress::SmsSent(phone) => page.sms_sent = Some(phone),
            Progress::Fields(fields) => page.fields = fields,
            Progress::NewLocation(message) => {
                page.fields = vec![FieldError {
                    field: "login".into(),
                    message,
                }];
            }
            Progress::Disabled { deleting } => page.step = SignInStep::Disabled { deleting },
            Progress::Failed(note) => page.note = Some(note),
            Progress::Linked => {
                self.state.discord_sign_in = DiscordSignIn::default();
                self.state.discord_link = None;
                return self.linked();
            }
            Progress::Code(_) | Progress::Scanned(_) | Progress::Expired => {}
        }
        page.captcha = None;
        vec![]
    }
}
