use anyhow::Result;
use selixyyap_discord::{
    api::Api,
    captcha,
    sign_in::{self, Answer, Credentials},
    token,
};
use selixyyap_model::discord_link::{FieldError, Mfa, MfaMethod, Progress, SignIn};
use tokio::sync::mpsc::{self, UnboundedReceiver};

use crate::runtime::{BackgroundRuntime, BackgroundTask};

pub fn start(
    runtime: &BackgroundRuntime,
    ask: SignIn,
) -> (BackgroundTask<()>, UnboundedReceiver<Progress>) {
    let (sender, progress) = mpsc::unbounded_channel();
    let task = runtime.spawn(async move {
        let report = |step| {
            let _ = sender.send(step);
        };
        let answered = send(ask, &report).await;
        report(match answered {
            Ok(step) => step,
            Err(error) => {
                tracing::warn!(error = format!("{error:#}"), "could not sign in to Discord");
                Progress::Failed(format!("SelixyYap couldn't sign in to Discord: {error}"))
            }
        });
    });
    (task, progress)
}

async fn send(ask: SignIn, report: &impl Fn(Progress)) -> Result<Progress> {
    let api = Api::anonymous()?;
    let shown = |page: &str| report(Progress::Captcha(page.to_owned()));
    let answer = match ask {
        SignIn::Password {
            login,
            password,
            undelete,
        } => {
            let credentials = Credentials {
                login,
                password,
                undelete,
            };
            let api = &api;
            let credentials = &credentials;
            captcha::solving(
                |solved| async move {
                    let solved = solved.as_ref().map(|(captcha, key)| (captcha, key.as_str()));
                    match sign_in::password(api, credentials, solved).await? {
                        Answer::Captcha(captcha) => Err(captcha.into()),
                        answer => Ok(answer),
                    }
                },
                shown,
            )
            .await?
        }
        SignIn::Confirm { mfa, method, code } => {
            sign_in::confirm(&api, &ticket(&mfa), kind(method), &code).await?
        }
        SignIn::SendSms(mfa) => {
            return Ok(Progress::SmsSent(sign_in::send_sms(&api, &ticket(&mfa)).await?));
        }
    };
    Ok(step(answer))
}

fn step(answer: Answer) -> Progress {
    match answer {
        Answer::Token(login) => match token::store(&login) {
            Ok(()) => Progress::Linked,
            Err(error) => Progress::Failed(error.to_string()),
        },
        Answer::Mfa(mfa) => Progress::Mfa(Mfa {
            ticket: mfa.ticket,
            instance: mfa.instance,
            totp: mfa.totp,
            sms: mfa.sms,
            backup: mfa.backup,
            webauthn: mfa.webauthn,
        }),
        Answer::Captcha(_) => Progress::Failed("Discord didn't take the captcha. Try again.".into()),
        Answer::NewLocation(message) => Progress::NewLocation(message),
        Answer::Disabled { deleting } => Progress::Disabled { deleting },
        Answer::Fields(fields) => Progress::Fields(
            fields
                .into_iter()
                .map(|error| FieldError {
                    field: error.field,
                    message: error.message,
                })
                .collect(),
        ),
        Answer::Refused(message) => Progress::Failed(message),
    }
}

fn ticket(mfa: &Mfa) -> sign_in::Mfa {
    sign_in::Mfa {
        ticket: mfa.ticket.clone(),
        instance: mfa.instance.clone(),
        totp: mfa.totp,
        sms: mfa.sms,
        backup: mfa.backup,
        webauthn: mfa.webauthn,
    }
}

fn kind(method: MfaMethod) -> sign_in::MfaMethod {
    match method {
        MfaMethod::Totp => sign_in::MfaMethod::Totp,
        MfaMethod::Sms => sign_in::MfaMethod::Sms,
        MfaMethod::Backup => sign_in::MfaMethod::Backup,
    }
}
