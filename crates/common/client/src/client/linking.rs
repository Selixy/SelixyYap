use crate::client::*;

impl Client {
    pub fn linking(&mut self, step: Progress) {
        let effects = self.app.linking(step);
        self.execute(effects);
    }

    pub fn signing(&mut self, step: Progress) {
        if step == Progress::Linked {
            self.linking = None;
            self.link_stopped = true;
        }
        let effects = self.app.signing(step);
        self.execute(effects);
    }

    pub fn stopped(&mut self) {
        self.app.stopped();
        self.backend = None;
    }

    pub(crate) fn execute(&mut self, effects: Vec<Effect>) {
        for effect in effects {
            match effect {
                Effect::Start(start) => {
                    self.started = true;
                    self.backend = None;
                    let (backend, events) =
                        Backend::start(self.runtime.clone(), self.root.clone(), start);
                    self.backend = Some(backend);
                    self.events = Some(events);
                }
                Effect::Backend(selixyyap_core::chat::Command::Typing { .. })
                    if !self.share_typing => {}
                Effect::Backend(command) => {
                    #[cfg(any(test, feature = "test-fixtures"))]
                    self.sent.push(command.clone());
                    let result = match &self.backend {
                        Some(backend) => backend.send(command),
                        None => Err(command),
                    };
                    if let Err(command) = result {
                        self.app.backend_failed(&command);
                    }
                }
                Effect::LinkDiscord => self.link_discord(None),
                Effect::LinkDiscordToken(token) => self.link_discord(Some(token)),
                Effect::StopDiscordLink => {
                    self.linking = None;
                    self.link_progress = None;
                    self.link_stopped = true;
                }
                Effect::SignInDiscord(ask) => {
                    let (task, progress) =
                        selixyyap_core::discord_sign_in::start(&self.runtime, ask);
                    self.signing = Some(task);
                    self.sign_progress = Some(progress);
                }
                Effect::SavedAccounts(command) => {
                    let (task, events) =
                        selixyyap_core::saved_accounts::start(&self.runtime, command);
                    self.saved = Some(task);
                    self.saved_events = Some(events);
                }
                Effect::OpenPage(page) => crate::browser::open(&page),
                Effect::Sound(sound) => self.sounds.push(sound),
                Effect::Notify(alert) => self.alerts.push(alert),
                Effect::CopyPicture(bytes) => self.copied_picture = Some(bytes),
                _ => {}
            }
        }
    }

    pub(crate) fn link_discord(&mut self, token: Option<String>) {
        let (task, progress) = selixyyap_core::discord_link::start(&self.runtime, token);
        self.linking = Some(task);
        self.link_progress = Some(progress);
    }
}
