#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Progress {
    Code(String),
    Scanned(String),
    Captcha(String),
    Mfa(Mfa),
    SmsSent(String),
    Fields(Vec<FieldError>),
    NewLocation(String),
    Disabled {
        deleting: bool,
    },
    Linked,
    Expired,
    Failed(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mfa {
    pub ticket: String,
    pub instance: Option<String>,
    pub totp: bool,
    pub sms: bool,
    pub backup: bool,
    pub webauthn: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MfaMethod {
    Totp,
    Sms,
    Backup,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldError {
    pub field: String,
    pub message: String,
}

#[derive(Clone)]
pub enum SignIn {
    Password {
        login: String,
        password: String,
        undelete: bool,
    },
    Confirm {
        mfa: Mfa,
        method: MfaMethod,
        code: String,
    },
    SendSms(Mfa),
}
