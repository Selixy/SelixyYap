use super::*;
use selixyyap_model::chat::{Permission, PollAnswer, Reactor};

pub const TIP_PEOPLE: u32 = 3;
const REACTOR_PAGE: u32 = 100;
const KEPT_TIPS: usize = 32;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReactionTip {
    pub item: String,
    pub key: String,
    count: usize,
    pub names: Option<Vec<String>>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReactionsWindow {
    pub room: String,
    pub item: String,
    pub poll: bool,
    pub key: String,
    pub people: Vec<Reactor>,
    pub loading: bool,
    ended: bool,
    pub error: Option<String>,
    pub can_remove: bool,
}

impl ReactionsWindow {
    fn page(&self, after: Option<String>) -> Command {
        let (room, item) = (self.room.clone(), self.item.clone());
        match self.key.parse() {
            Ok(answer) if self.poll => Command::Voters {
                room,
                item,
                answer,
                after,
                limit: REACTOR_PAGE,
            },
            _ => Command::Reactors {
                room,
                item,
                key: self.key.clone(),
                after,
                limit: REACTOR_PAGE,
            },
        }
    }
}

impl AppState {
    pub fn reaction_tip(&self) -> Option<(&ReactionTip, &Reaction)> {
        let (item, key) = self.hovered_reaction.as_ref()?;
        let reaction = self.reaction(item, key)?;
        let tip = self
            .reaction_tips
            .iter()
            .find(|tip| &tip.item == item && &tip.key == key)?;
        tip.names.as_ref().filter(|names| !names.is_empty())?;
        Some((tip, reaction))
    }

    pub fn window_reactions(&self) -> Vec<&Reaction> {
        let Some(window) = &self.reactions else {
            return vec![];
        };
        let mut reactions: Vec<&Reaction> = self
            .message(&window.item)
            .map(|message| message.reactions.iter().collect())
            .unwrap_or_default();
        reactions.sort_by_key(|reaction| std::cmp::Reverse(reaction.count));
        reactions
    }

    pub fn window_answers(&self) -> &[PollAnswer] {
        self.reactions
            .as_ref()
            .filter(|window| window.poll)
            .and_then(|window| self.message(&window.item)?.poll.as_ref())
            .map_or(&[], |poll| &poll.answers)
    }

    pub fn more_reactors(&self) -> bool {
        self.reactions.as_ref().is_some_and(|window| {
            let count = if window.poll {
                self.window_answers()
                    .iter()
                    .find(|answer| answer.id.to_string() == window.key)
                    .map(|answer| answer.votes)
            } else {
                self.reaction(&window.item, &window.key)
                    .map(|reaction| reaction.count)
            };
            !window.ended && count.is_some_and(|count| count > window.people.len())
        })
    }

    fn reaction(&self, item: &str, key: &str) -> Option<&Reaction> {
        self.message(item)?
            .reactions
            .iter()
            .find(|reaction| reaction.key == key)
    }
}

impl Application {
    pub(super) fn hover_reaction(&mut self, hovered: Option<(String, String)>) -> Vec<Effect> {
        self.state.hovered_reaction.clone_from(&hovered);
        let Some((item, key)) = hovered else {
            return vec![];
        };
        let Some(room) = self.state.room_of(&item).cloned() else {
            return vec![];
        };
        let Some(count) = self
            .state
            .reaction(&item, &key)
            .map(|reaction| reaction.count)
        else {
            return vec![];
        };
        let tips = &mut self.state.reaction_tips;
        if let Some(at) = tips
            .iter()
            .position(|tip| tip.item == item && tip.key == key)
        {
            let tip = tips.remove(at);
            let fresh = tip.count == count;
            tips.push(tip);
            if fresh {
                return vec![];
            }
        }
        tips.retain(|tip| tip.item != item || tip.key != key);
        if tips.len() >= KEPT_TIPS {
            tips.remove(0);
        }
        tips.push(ReactionTip {
            item: item.clone(),
            key: key.clone(),
            count,
            names: None,
        });
        if self.state.preview {
            return vec![];
        }
        vec![Effect::Backend(Command::Reactors {
            room,
            item,
            key,
            after: None,
            limit: TIP_PEOPLE,
        })]
    }

    pub(super) fn show_reactions(&mut self, item: String, key: Option<String>) -> Vec<Effect> {
        let Some(room) = self.state.room_of(&item).cloned() else {
            return vec![];
        };
        self.state.hovered_reaction = None;
        self.state.reactions = Some(ReactionsWindow {
            can_remove: Network::of(&room) == Network::Discord
                && self.may(&room, Permission::ManageMessages),
            room,
            item,
            ..Default::default()
        });
        let key = key.or_else(|| {
            self.state
                .window_reactions()
                .first()
                .map(|reaction| reaction.key.clone())
        });
        match key {
            Some(key) => self.show_reactors(key),
            None => {
                self.state.reactions = None;
                vec![]
            }
        }
    }

    pub(super) fn show_voters(&mut self, item: String, answer: Option<u64>) -> Vec<Effect> {
        let Some(room) = self.state.room_of(&item).cloned() else {
            return vec![];
        };
        let Some(first) = self
            .state
            .message(&item)
            .and_then(|message| message.poll.as_ref()?.answers.first())
            .map(|answer| answer.id)
        else {
            return vec![];
        };
        self.state.hovered_reaction = None;
        self.state.reactions = Some(ReactionsWindow {
            room,
            item,
            poll: true,
            ..Default::default()
        });
        self.show_reactors(answer.unwrap_or(first).to_string())
    }

    pub(super) fn close_reactions(&mut self) -> Vec<Effect> {
        self.state.reactions = None;
        vec![]
    }

    pub(super) fn show_reactors(&mut self, key: String) -> Vec<Effect> {
        let preview = self.state.preview;
        let Some(window) = &mut self.state.reactions else {
            return vec![];
        };
        window.key = key;
        window.people.clear();
        window.ended = false;
        window.error = None;
        window.loading = !preview;
        if preview {
            return vec![];
        }
        vec![Effect::Backend(window.page(None))]
    }

    pub(super) fn more_reactors(&mut self) -> Vec<Effect> {
        let more = self.state.more_reactors();
        let Some(window) = &mut self.state.reactions else {
            return vec![];
        };
        if window.loading || window.error.is_some() || !more {
            return vec![];
        }
        window.loading = true;
        let after = window.people.last().map(|person| person.id.clone());
        vec![Effect::Backend(window.page(after))]
    }

    pub(super) fn remove_reactor(&mut self, user: String) -> Vec<Effect> {
        let Some(window) = &mut self.state.reactions else {
            return vec![];
        };
        let Some(at) = window.people.iter().position(|person| person.id == user) else {
            return vec![];
        };
        let mine = window.people[at].me;
        if window.poll || (!mine && !window.can_remove) {
            return vec![];
        }
        window.people.remove(at);
        let (room, item, key) = (window.room.clone(), window.item.clone(), window.key.clone());
        if mine {
            return self.react(item, key);
        }
        vec![Effect::Backend(Command::RemoveReactor {
            room,
            item,
            key,
            user,
        })]
    }

    pub(super) fn reactors_came(
        &mut self,
        item: String,
        key: String,
        after: Option<String>,
        limit: u32,
        result: Result<Vec<Reactor>, String>,
    ) {
        if limit == REACTOR_PAGE
            && let Some(window) = &mut self.state.reactions
            && window.item == item
            && window.key == key
            && window.loading
            && window.people.last().map(|person| &person.id) == after.as_ref()
        {
            window.loading = false;
            match &result {
                Ok(people) => {
                    for person in people {
                        if !window.people.iter().any(|known| known.id == person.id) {
                            window.people.push(person.clone());
                        }
                    }
                }
                Err(error) => window.error = Some(error.clone()),
            }
            window.ended = result
                .as_ref()
                .is_ok_and(|people| people.len() < REACTOR_PAGE as usize);
        }
        if limit == TIP_PEOPLE
            && after.is_none()
            && let Some(tip) = self
                .state
                .reaction_tips
                .iter_mut()
                .find(|tip| tip.item == item && tip.key == key)
        {
            tip.names = result.ok().map(|people| {
                people
                    .into_iter()
                    .take(TIP_PEOPLE as usize)
                    .map(|person| person.name)
                    .collect()
            });
        }
    }
}
