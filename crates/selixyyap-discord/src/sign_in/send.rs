use anyhow::{Context, Result};
use serde_json::json;

use super::{Answer, Credentials, Mfa, MfaMethod};
use crate::{api::Api, captcha::Captcha};

pub async fn password(
    api: &Api,
    credentials: &Credentials,
    solved: Option<(&Captcha, &str)>,
) -> Result<Answer> {
    let (status, body) = api.answer("/auth/login", &credentials.body(), solved).await?;
    Ok(Answer::read(status, &body))
}

pub async fn confirm(api: &Api, mfa: &Mfa, method: MfaMethod, code: &str) -> Result<Answer> {
    let body = MfaMethod::body(code, &mfa.ticket, mfa.instance.as_deref());
    let (status, body) = api.answer(method.path(), &body, None).await?;
    Ok(Answer::read(status, &body))
}

pub async fn send_sms(api: &Api, mfa: &Mfa) -> Result<String> {
    let body = json!({"ticket": mfa.ticket});
    let (_, body) = api.answer("/auth/mfa/sms/send", &body, None).await?;
    body["phone"]
        .as_str()
        .map(str::to_owned)
        .context("Discord didn't send the code.")
}
