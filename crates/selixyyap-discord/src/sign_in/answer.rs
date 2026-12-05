use reqwest::StatusCode;
use serde_json::Value;

use crate::captcha::Captcha;

const ACCOUNT_DISABLED: u64 = 20013;
const ACCOUNT_SCHEDULED_FOR_DELETION: u64 = 20011;
const NEW_LOCATION: &str = "ACCOUNT_LOGIN_VERIFICATION_EMAIL";

#[derive(Clone, PartialEq, Eq)]
pub struct Mfa {
    pub ticket: String,
    pub instance: Option<String>,
    pub totp: bool,
    pub sms: bool,
    pub backup: bool,
    pub webauthn: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldError {
    pub field: String,
    pub code: String,
    pub message: String,
}

#[derive(Clone, PartialEq, Eq)]
pub enum Answer {
    Token(String),
    Mfa(Mfa),
    Captcha(Captcha),
    NewLocation(String),
    Disabled { deleting: bool },
    Fields(Vec<FieldError>),
    Refused(String),
}

impl std::fmt::Debug for Mfa {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Mfa")
            .field("instance", &self.instance)
            .field("totp", &self.totp)
            .field("sms", &self.sms)
            .field("backup", &self.backup)
            .field("webauthn", &self.webauthn)
            .finish_non_exhaustive()
    }
}

impl std::fmt::Debug for Answer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Token(_) => f.debug_tuple("Token").finish_non_exhaustive(),
            Self::Mfa(mfa) => f.debug_tuple("Mfa").field(mfa).finish(),
            Self::Captcha(captcha) => f.debug_tuple("Captcha").field(captcha).finish(),
            Self::NewLocation(email) => f.debug_tuple("NewLocation").field(email).finish(),
            Self::Disabled { deleting } => f
                .debug_struct("Disabled")
                .field("deleting", deleting)
                .finish(),
            Self::Fields(fields) => f.debug_tuple("Fields").field(fields).finish(),
            Self::Refused(why) => f.debug_tuple("Refused").field(why).finish(),
        }
    }
}

impl Answer {
    pub fn read(status: StatusCode, body: &Value) -> Self {
        if let Some(token) = body["token"].as_str().filter(|token| !token.is_empty()) {
            return Self::Token(token.to_owned());
        }
        if body["mfa"].as_bool() == Some(true)
            && let Some(ticket) = body["ticket"].as_str()
        {
            return Self::Mfa(Mfa {
                ticket: ticket.to_owned(),
                instance: body["login_instance_id"].as_str().map(str::to_owned),
                totp: body["totp"].as_bool().unwrap_or(false),
                sms: body["sms"].as_bool().unwrap_or(false),
                backup: body["backup"].as_bool().unwrap_or(false),
                webauthn: body["webauthn"].is_string(),
            });
        }
        if let Some(captcha) = Captcha::from_body(body) {
            return Self::Captcha(captcha);
        }
        match body["code"].as_u64() {
            Some(ACCOUNT_DISABLED) => return Self::Disabled { deleting: false },
            Some(ACCOUNT_SCHEDULED_FOR_DELETION) => return Self::Disabled { deleting: true },
            _ => {}
        }
        let fields = field_errors(&body["errors"]);
        if let Some(found) = fields.iter().find(|error| error.code == NEW_LOCATION) {
            return Self::NewLocation(found.message.clone());
        }
        if !fields.is_empty() {
            return Self::Fields(fields);
        }
        Self::Refused(match (status, body["message"].as_str()) {
            (StatusCode::TOO_MANY_REQUESTS, _) => {
                let wait = body["retry_after"].as_f64().unwrap_or(1.0).ceil();
                format!("You are being rate limited. Try again in {wait} s.")
            }
            (_, Some(message)) => message.to_owned(),
            (status, None) => format!("Discord answered {status}."),
        })
    }
}

fn field_errors(errors: &Value) -> Vec<FieldError> {
    let Some(fields) = errors.as_object() else {
        return Vec::new();
    };
    fields
        .iter()
        .flat_map(|(field, value)| {
            value["_errors"]
                .as_array()
                .into_iter()
                .flatten()
                .map(move |error| FieldError {
                    field: field.clone(),
                    code: error["code"].as_str().unwrap_or_default().to_owned(),
                    message: error["message"].as_str().unwrap_or_default().to_owned(),
                })
        })
        .collect()
}
