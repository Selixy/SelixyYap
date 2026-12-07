use selixyyap_discord::api::{DiscordError, Refused};
use selixyyap_i18n::i18n::language;

use super::reason::reason;

#[derive(Debug)]
pub struct SendError {
    pub text: String,
    pub code: Option<u64>,
}

#[derive(Debug)]
pub struct Clyde {
    pub after: String,
    pub text: String,
    pub at: u64,
}

impl SendError {
    pub fn of(error: &anyhow::Error) -> Self {
        let refused = error
            .downcast_ref::<Refused>()
            .is_some_and(|Refused(status)| status.is_client_error());
        Self {
            text: error.to_string(),
            code: error
                .downcast_ref::<DiscordError>()
                .filter(|_| refused)
                .map(|refusal| refusal.code),
        }
    }

    pub fn clyde(&self, nonce: &str, guild: &str) -> Option<Clyde> {
        let text = reason(language(), self.code?, guild)?;
        let at = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |since| since.as_secs());
        Some(Clyde {
            after: nonce.to_owned(),
            text,
            at,
        })
    }
}

impl From<String> for SendError {
    fn from(text: String) -> Self {
        Self { text, code: None }
    }
}

#[cfg(test)]
mod tests {
    use reqwest::StatusCode;
    use selixyyap_discord::api::{DiscordError, Refused};

    use super::SendError;

    #[test]
    fn only_a_client_refusal_keeps_its_code() {
        let code_of = |status| {
            let refusal = DiscordError {
                code: 50007,
                message: "Cannot send messages to this user".to_owned(),
                field_message: None,
            };
            SendError::of(&anyhow::Error::new(Refused(status)).context(refusal)).code
        };
        assert_eq!(code_of(StatusCode::FORBIDDEN), Some(50007));
        assert_eq!(code_of(StatusCode::BAD_GATEWAY), None);
    }
}
