use super::*;
use selixyyap_model::chat::MfaMethod;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MfaPrompt {
    pub id: u64,
    pub methods: Vec<MfaMethod>,
    pub method: Option<MfaMethod>,
    pub code: String,
    pub phone: Option<String>,
    pub busy: bool,
    pub error: Option<String>,
    pub warned: bool,
}

impl MfaPrompt {
    pub fn warning(&self) -> bool {
        self.method == Some(MfaMethod::Backup) && !self.warned
    }

    pub fn usable(&self) -> impl Iterator<Item = MfaMethod> + '_ {
        self.methods
            .iter()
            .copied()
            .filter(|method| *method != MfaMethod::Passkey)
    }

    pub fn answer(&self) -> String {
        match self.method {
            Some(MfaMethod::Backup) => self.code.trim().replace('-', ""),
            Some(MfaMethod::Password) => self.code.clone(),
            _ => self.code.trim().replace(' ', ""),
        }
    }

    pub fn ready(&self) -> bool {
        let answer = self.answer();
        !self.busy
            && match self.method {
                Some(MfaMethod::App | MfaMethod::Sms) => {
                    answer.len() == 6 && answer.bytes().all(|byte| byte.is_ascii_digit())
                }
                Some(MfaMethod::Backup) => (8..=11).contains(&answer.chars().count()),
                Some(MfaMethod::Password) => !answer.is_empty(),
                Some(MfaMethod::Passkey) | None => false,
            }
    }
}

impl Application {
    pub fn mfa_prompt(&self) -> Option<&MfaPrompt> {
        self.state.mfa.first()
    }

    pub(super) fn mfa_required(&mut self, id: u64, methods: Vec<MfaMethod>) -> Vec<Effect> {
        let mut prompt = MfaPrompt {
            id,
            methods,
            method: None,
            code: String::new(),
            phone: None,
            busy: false,
            error: None,
            warned: false,
        };
        let first = prompt.usable().next();
        prompt.method = first;
        let text = prompt.method == Some(MfaMethod::Sms);
        self.state.mfa.push(prompt);
        if text && self.state.mfa.len() == 1 {
            return vec![Effect::Backend(Command::Discord(DiscordCommand::TextMfa(
                id,
            )))];
        }
        vec![]
    }

    pub(super) fn choose_mfa(&mut self, method: Option<MfaMethod>) -> Vec<Effect> {
        let Some(prompt) = self.state.mfa.first_mut().filter(|prompt| !prompt.busy) else {
            return vec![];
        };
        if method.is_some_and(|method| !prompt.usable().any(|usable| usable == method)) {
            return vec![];
        }
        prompt.method = method;
        prompt.code.clear();
        prompt.error = None;
        prompt.warned = false;
        if method == Some(MfaMethod::Sms) && prompt.phone.is_none() {
            return vec![Effect::Backend(Command::Discord(DiscordCommand::TextMfa(
                prompt.id,
            )))];
        }
        vec![]
    }

    pub(super) fn write_mfa(&mut self, code: String) {
        if let Some(prompt) = self.state.mfa.first_mut() {
            prompt.code = code;
        }
    }

    pub(super) fn resend_mfa(&mut self) -> Vec<Effect> {
        let Some(prompt) = self
            .state
            .mfa
            .first_mut()
            .filter(|prompt| prompt.method == Some(MfaMethod::Sms) && !prompt.busy)
        else {
            return vec![];
        };
        prompt.error = None;
        vec![Effect::Backend(Command::Discord(DiscordCommand::TextMfa(
            prompt.id,
        )))]
    }

    pub(super) fn confirm_mfa(&mut self) -> Vec<Effect> {
        if let Some(prompt) = self
            .state
            .mfa
            .first_mut()
            .filter(|prompt| prompt.warning() && !prompt.busy)
        {
            prompt.warned = true;
            return vec![];
        }
        let Some(prompt) = self.state.mfa.first_mut().filter(|prompt| prompt.ready()) else {
            return vec![];
        };
        let Some(method) = prompt.method else {
            return vec![];
        };
        prompt.busy = true;
        prompt.error = None;
        vec![Effect::Backend(Command::Discord(
            DiscordCommand::FinishMfa {
                id: prompt.id,
                method,
                code: prompt.answer(),
            },
        ))]
    }

    pub(super) fn cancel_mfa(&mut self) -> Vec<Effect> {
        if self.state.mfa.is_empty() {
            return vec![];
        }
        let prompt = self.state.mfa.remove(0);
        let mut effects = vec![Effect::Backend(Command::Discord(
            DiscordCommand::CancelMfa(prompt.id),
        ))];
        effects.extend(self.next_mfa());
        effects
    }

    pub(super) fn mfa_finished(&mut self, id: u64, result: Result<(), String>) -> Vec<Effect> {
        let Some(index) = self.state.mfa.iter().position(|prompt| prompt.id == id) else {
            return vec![];
        };
        match result {
            Ok(()) => {
                self.state.mfa.remove(index);
                if index == 0 {
                    return self.next_mfa();
                }
            }
            Err(error) => {
                let prompt = &mut self.state.mfa[index];
                prompt.busy = false;
                prompt.error = Some(error);
            }
        }
        vec![]
    }

    pub(super) fn mfa_texted(&mut self, id: u64, result: Result<String, String>) {
        let Some(prompt) = self.state.mfa.iter_mut().find(|prompt| prompt.id == id) else {
            return;
        };
        match result {
            Ok(phone) => prompt.phone = Some(phone),
            Err(error) => prompt.error = Some(error),
        }
    }

    fn next_mfa(&self) -> Vec<Effect> {
        match self.state.mfa.first() {
            Some(prompt) if prompt.method == Some(MfaMethod::Sms) && prompt.phone.is_none() => {
                vec![Effect::Backend(Command::Discord(DiscordCommand::TextMfa(
                    prompt.id,
                )))]
            }
            _ => vec![],
        }
    }
}
