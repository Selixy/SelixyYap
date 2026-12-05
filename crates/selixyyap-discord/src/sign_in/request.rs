use serde_json::{Value, json};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Credentials {
    pub login: String,
    pub password: String,
    pub undelete: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MfaMethod {
    Totp,
    Sms,
    Backup,
}

impl Credentials {
    pub(super) fn body(&self) -> Value {
        json!({
            "login": self.login.trim(),
            "password": self.password,
            "undelete": self.undelete,
            "login_source": null,
            "gift_code_sku_id": null,
        })
    }
}

impl MfaMethod {
    pub(super) fn path(self) -> &'static str {
        match self {
            Self::Totp => "/auth/mfa/totp",
            Self::Sms => "/auth/mfa/sms",
            Self::Backup => "/auth/mfa/backup",
        }
    }

    pub(super) fn body(code: &str, ticket: &str, instance: Option<&str>) -> Value {
        json!({
            "code": code.trim().replace([' ', '-'], ""),
            "ticket": ticket,
            "login_source": null,
            "gift_code_sku_id": null,
            "login_instance_id": instance,
        })
    }
}
