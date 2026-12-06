use reqwest::StatusCode;
use serde_json::json;

use super::{Answer, Credentials, FieldError, Mfa, MfaMethod};

#[test]
fn sends_what_the_web_client_sends() {
    let credentials = Credentials {
        login: " someone@example.com ".into(),
        password: "pass word".into(),
        undelete: false,
    };
    assert_eq!(
        credentials.body(),
        json!({
            "login": "someone@example.com",
            "password": "pass word",
            "undelete": false,
            "login_source": null,
            "gift_code_sku_id": null,
        })
    );
    assert_eq!(MfaMethod::Totp.path(), "/auth/mfa/totp");
    assert_eq!(MfaMethod::body("123 456", "t", Some("i"))["code"], "123456");
    assert_eq!(MfaMethod::body("abcd-efgh", "t", None)["code"], "abcdefgh");
}

#[test]
fn debug_leaves_the_secrets_out() {
    let credentials = Credentials {
        login: "someone@example.com".into(),
        password: "pass word".into(),
        undelete: false,
    };
    let mfa = Mfa {
        ticket: "the-ticket".into(),
        instance: None,
        totp: true,
        sms: false,
        backup: false,
        webauthn: false,
    };
    let shown = format!(
        "{credentials:?} {:?} {:?}",
        Answer::Token("the-token".into()),
        Answer::Mfa(mfa)
    );
    for secret in ["pass word", "the-ticket", "the-token"] {
        assert!(!shown.contains(secret), "{shown}");
    }
}

#[test]
fn reads_a_login_and_a_second_factor() {
    let ok = json!({"user_id": "1", "token": "tok", "user_settings": {}});
    assert_eq!(Answer::read(StatusCode::OK, &ok), Answer::Token("tok".into()));
    let mfa = json!({
        "user_id": "1",
        "mfa": true,
        "sms": false,
        "webauthn": null,
        "ticket": "tick",
        "backup": true,
        "totp": true,
        "login_instance_id": "inst",
    });
    assert_eq!(
        Answer::read(StatusCode::OK, &mfa),
        Answer::Mfa(Mfa {
            ticket: "tick".into(),
            instance: Some("inst".into()),
            totp: true,
            sms: false,
            backup: true,
            webauthn: false,
        })
    );
}

#[test]
fn reads_refusals_as_discord_shows_them() {
    let invalid = json!({
        "code": 50035,
        "message": "Invalid Form Body",
        "errors": {
            "login": {
                "_errors": [
                    {
                        "code": "INVALID_LOGIN",
                        "message": "Login or password is invalid.",
                    },
                ],
            },
        },
    });
    assert_eq!(
        Answer::read(StatusCode::BAD_REQUEST, &invalid),
        Answer::Fields(vec![FieldError {
            field: "login".into(),
            code: "INVALID_LOGIN".into(),
            message: "Login or password is invalid.".into(),
        }])
    );
    let location = json!({
        "code": 50035,
        "errors": {
            "login": {
                "_errors": [
                    {
                        "code": "ACCOUNT_LOGIN_VERIFICATION_EMAIL",
                        "message": "New login location detected, please check your e-mail.",
                    },
                ],
            },
        },
    });
    assert!(matches!(
        Answer::read(StatusCode::BAD_REQUEST, &location),
        Answer::NewLocation(_)
    ));
    let disabled = json!({"code": 20013, "message": "This account is disabled"});
    assert_eq!(
        Answer::read(StatusCode::BAD_REQUEST, &disabled),
        Answer::Disabled { deleting: false }
    );
    let deleting = json!({"code": 20011, "message": "scheduled"});
    assert_eq!(
        Answer::read(StatusCode::BAD_REQUEST, &deleting),
        Answer::Disabled { deleting: true }
    );
    let captcha = json!({
        "captcha_key": ["captcha-required"],
        "captcha_sitekey": "k",
        "captcha_service": "hcaptcha",
    });
    assert!(matches!(
        Answer::read(StatusCode::BAD_REQUEST, &captcha),
        Answer::Captcha(_)
    ));
    let slow = json!({"retry_after": 2.4, "message": "rate"});
    assert_eq!(
        Answer::read(StatusCode::TOO_MANY_REQUESTS, &slow),
        Answer::Refused("You are being rate limited. Try again in 3 s.".into())
    );
}
