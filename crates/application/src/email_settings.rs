use super::*;

impl Application {
    pub(super) fn set_emails(&mut self, changes: Vec<(String, bool)>) -> Vec<Effect> {
        if self.state.preview || self.state.discord_user.is_none() {
            return vec![];
        }
        for (name, on) in &changes {
            let emails = &mut self.state.account_emails;
            match emails.iter_mut().find(|(known, _)| known == name) {
                Some(kept) => kept.1 = *on,
                None => emails.push((name.clone(), *on)),
            }
        }
        vec![Effect::Backend(Command::Discord(
            DiscordCommand::SetEmails(changes),
        ))]
    }
}
