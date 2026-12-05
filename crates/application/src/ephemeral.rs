use super::*;

const EPHEMERAL: u64 = 1 << 6;

impl Application {
    pub(super) fn dismiss_ephemeral(&self, item: String) -> Vec<Effect> {
        if self.state.preview
            || !self
                .state
                .message(&item)
                .is_some_and(|message| message.flags & EPHEMERAL != 0)
        {
            return vec![];
        }
        let Some(room) = self.state.room_of(&item).cloned() else {
            return vec![];
        };
        vec![Effect::Backend(Command::Discord(
            DiscordCommand::DismissEphemeral { room, item },
        ))]
    }
}
