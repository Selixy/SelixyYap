use super::*;
use selixyyap_model::bridges::{BridgeCommand, BridgeEvent, BridgeStatus};

impl Application {
    pub(super) fn bridge_warn(&mut self, network: Network) -> Vec<Effect> {
        if network.is_bridged() {
            self.state.bridge_warning = Some(network);
        }
        vec![]
    }

    pub(super) fn bridge_link(&mut self, network: Network) -> Vec<Effect> {
        self.state.bridge_warning = None;
        if !network.is_bridged() || self.state.preview {
            return vec![];
        }
        if !selixyyap_model::bridges::AVAILABLE {
            self.state.bridges.insert(
                network,
                BridgeStatus::Failed("This build of SelixyYap has no other messengers.".into()),
            );
            return vec![];
        }
        self.state.bridges.insert(network, BridgeStatus::Starting);
        vec![Effect::Backend(Command::Bridge(BridgeCommand::Link(network)))]
    }

    pub(super) fn bridge_answer(&mut self, network: Network, answer: String) -> Vec<Effect> {
        if !self.state.bridges.get(&network).is_some_and(BridgeStatus::linking) {
            return vec![];
        }
        self.state.bridges.insert(network, BridgeStatus::Starting);
        vec![Effect::Backend(Command::Bridge(BridgeCommand::Answer {
            network,
            answer,
        }))]
    }

    pub(super) fn bridge_cancel(&mut self, network: Network) -> Vec<Effect> {
        if self.state.bridge_warning == Some(network) {
            self.state.bridge_warning = None;
        }
        if self.state.bridges.get(&network).is_some_and(|status| {
            status.linking() || matches!(status, BridgeStatus::Failed(_))
        }) {
            self.state.bridges.remove(&network);
        }
        vec![]
    }

    pub(super) fn bridge_unlink(&mut self, network: Network) -> Vec<Effect> {
        self.state.bridges.remove(&network);
        self.state.social.apply(selixyyap_model::social::SocialEvent::Cleared { network });
        self.state.pinned.retain(|id| Network::of(id) != network);
        vec![Effect::Backend(Command::Bridge(BridgeCommand::Unlink(network)))]
    }

    pub(super) fn bridge_plugin_changed(&mut self, id: String) -> Vec<Effect> {
        vec![Effect::Backend(Command::Bridge(BridgeCommand::PluginChanged(id)))]
    }

    pub(super) fn bridge_resync(&mut self, network: Network) -> Vec<Effect> {
        let connected = self.state.bridges.get(&network) == Some(&BridgeStatus::Connected);
        if !connected || self.state.bridge_resync.contains(&network) {
            return vec![];
        }
        self.state.bridge_resync.insert(network);
        vec![Effect::Backend(Command::Bridge(BridgeCommand::Resync(network)))]
    }

    pub(super) fn bridge_fetch(&self, item: String, index: usize) -> Vec<Effect> {
        let Some(room) = self.state.room_of(&item).cloned().filter(|room| Network::of(room).is_bridged()) else {
            return vec![];
        };
        vec![Effect::Backend(Command::Bridge(BridgeCommand::Media {
            room,
            items: vec![(item, index)],
        }))]
    }

    pub(super) fn bridge_media_wanted(&self) -> Vec<Effect> {
        const NEAR: usize = 6;
        let Some(room) = self.state.selected.as_ref().filter(|room| Network::of(room).is_bridged()) else {
            return vec![];
        };
        let Some(range) = super::visible_range(&self.state.messages, &self.visible_messages) else {
            return vec![];
        };
        let from = range.start().saturating_sub(NEAR);
        let to = (range.end() + NEAR).min(self.state.messages.len() - 1);
        let items: Vec<(String, usize)> = self.state.messages[from..=to]
            .iter()
            .flat_map(|message| {
                message
                    .attachments
                    .iter()
                    .enumerate()
                    .filter(|(_, file)| file.fetch == chat::Fetch::Wanted)
                    .map(|(index, _)| (message.item.clone(), index))
            })
            .collect();
        if items.is_empty() || self.state.preview {
            return vec![];
        }
        vec![Effect::Backend(Command::Bridge(BridgeCommand::Media {
            room: room.clone(),
            items,
        }))]
    }

    pub(super) fn bridge_directory(&self, room: &str) -> Vec<Effect> {
        let Some(known) = self
            .state
            .rooms
            .iter()
            .find(|known| known.id == room && known.network.is_bridged())
            .filter(|_| !self.state.preview)
        else {
            return vec![];
        };
        let command = if self.state.one_to_one_of(known) {
            BridgeCommand::Person(room.to_owned())
        } else {
            BridgeCommand::Members(room.to_owned())
        };
        vec![Effect::Backend(Command::Bridge(command))]
    }

    fn bridge_person(
        &mut self,
        room: String,
        info: Result<selixyyap_model::bridges::PersonInfo, &'static str>,
    ) {
        let (Ok(info), Some(view)) = (info, self.state.panel_profile.as_ref()) else {
            return;
        };
        if self.state.selected.as_ref() != Some(&room) {
            return;
        }
        let mut view = ProfileView::clone(view);
        let profile = &mut view.profile;
        if !info.handle.is_empty() {
            profile.handle = info.handle;
        }
        if !info.about.trim().is_empty() {
            profile.bio = selixyyap_model::links::escape_markdown(info.about.trim());
        }
        match info.online {
            Some(true) => profile.presence = Some(selixyyap_model::chat::Presence::Online),
            Some(false) => profile.presence = Some(selixyyap_model::chat::Presence::Offline),
            None => {}
        }
        if let Some(at) = info.last_seen {
            profile.last_seen = format!("{} {}", selixyyap_i18n::clock::profile_day(at), selixyyap_i18n::clock::time(at));
        }
        self.state.panel_profile = Some(Arc::new(view));
    }

    pub(super) fn own_face(&self, room: &str, messages: Vec<Arc<ChatMessage>>) -> Vec<Arc<ChatMessage>> {
        let Some(name) = self.state.account_name.as_ref().filter(|_| Network::of(room).is_bridged()) else {
            return messages;
        };
        let avatar = self.state.account_avatar.clone();
        messages
            .into_iter()
            .map(|mut message| {
                if message.own && message.author == selixyyap_model::bridges::OWN_AUTHOR {
                    let own = Arc::make_mut(&mut message);
                    own.author = name.clone();
                    own.avatar = avatar.clone();
                }
                let quotes_own = message
                    .reply
                    .as_ref()
                    .is_some_and(|reply| reply.author == selixyyap_model::bridges::OWN_AUTHOR);
                if quotes_own {
                    if let Some(reply) = Arc::make_mut(&mut message).reply.as_mut() {
                        reply.author = name.clone();
                        reply.avatar = avatar.clone();
                    }
                }
                message
            })
            .collect()
    }

    pub(super) fn bridge_trust(&self, room: String, trusted: bool) -> Vec<Effect> {
        if !Network::of(&room).is_bridged() {
            return vec![];
        }
        vec![Effect::Backend(Command::Bridge(BridgeCommand::Trust { room, trusted }))]
    }

    pub(super) fn bridge_event(&mut self, event: BridgeEvent) -> Vec<Effect> {
        match event {
            BridgeEvent::Status { network, status } => {
                if status == BridgeStatus::Unlinked {
                    self.state.bridges.remove(&network);
                    self.state.bridge_resync.remove(&network);
                } else {
                    self.state.bridges.insert(network, status);
                }
                vec![]
            }
            BridgeEvent::Resynced(network) => {
                self.state.bridge_resync.remove(&network);
                vec![]
            }
            BridgeEvent::MediaTrust(rooms) => {
                self.state.media_trusted = rooms;
                vec![]
            }
            BridgeEvent::Person { room, info } => {
                self.bridge_person(room, info);
                vec![]
            }
            BridgeEvent::Social(event) => {
                self.state.social.apply(event);
                vec![]
            }
            BridgeEvent::Rooms(rooms) => {
                chat::share_list(&mut self.bridge_rooms, Self::settle_places(rooms));
                self.show_lists()
            }
        }
    }
}
