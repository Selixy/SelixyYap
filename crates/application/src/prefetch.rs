use super::*;

impl Application {
    pub(super) fn prefetch_history(&mut self, room: String) -> Vec<Effect> {
        if self.state.preview
            || !self.state.discord_online
            || self.state.selected.as_ref() == Some(&room)
            || !self.state.rooms.iter().any(|known| known.id == room && known.prefetchable())
        {
            return vec![];
        }
        vec![Effect::Backend(Command::Discord(
            DiscordCommand::PrefetchHistory(room),
        ))]
    }

    pub(super) fn prefetch_server(&mut self, server: String) -> Vec<Effect> {
        match self.server_landing(&server) {
            Some(room) => self.prefetch_history(room),
            None => vec![],
        }
    }

    fn server_landing(&self, server: &str) -> Option<String> {
        let place = self.state.servers.iter().find(|place| place.id == server)?;
        let remembered = self
            .last_selected
            .get(&Navigation::Server(server.to_owned()));
        remembered
            .filter(|room| place.channels.contains(room))
            .or_else(|| {
                place.channels.iter().find(|room| {
                    self.state
                        .rooms
                        .iter()
                        .any(|known| &known.id == *room && known.prefetchable() && !known.request)
                })
            })
            .cloned()
    }
}
