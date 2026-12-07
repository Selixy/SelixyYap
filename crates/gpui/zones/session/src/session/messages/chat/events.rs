use std::{collections::HashMap, rc::Rc};

use gpui::{App, Context, Entity, EventEmitter};
use selixyyap_chat::{ChatContext, ChatEvent, Places, ReactionHover, Surface};
use selixyyap_core::{
    application::Action,
    emoji as names,
    i18n::tr,
    links::{masked, openable},
};
use selixyyap_desktop_policy::{PlaceNames, route_link};
use selixyyap_layout::Animate;

use crate::session::Session;

const QUICK: usize = 4;

impl EventEmitter<ChatEvent> for Session {}

impl Session {
    pub fn chat(session: &Entity<Self>, surface: Surface, cx: &App) -> ChatContext {
        let state = session.read(cx);
        let target = session.clone();
        let mut context = ChatContext::new(
            state.pictures.clone(),
            Rc::new(move |event, _window, cx| {
                target.update(cx, |session, cx| session.handle(event, cx));
            }),
        );
        context.revealed = state.revealed.clone();
        context.picks = state.picks.clone();
        context.starred = state.starred.get_or_init(|| state.starred_gifs()).clone();
        context.places = state.places.get_or_init(|| state.room_names()).clone();
        context.clock = state.clock();
        context.hover = state.app().state.reaction_tip().map(|(tip, count)| {
            Rc::new(ReactionHover {
                item: tip.item.clone(),
                key: tip.key.clone(),
                names: tip.names.clone().unwrap_or_default(),
                count,
            })
        });
        context.reduced_motion = state.layout().prefs.animate == Animate::Never;
        context.quick = Rc::new(state.quick_reactions());
        context.on(surface)
    }

    fn quick_reactions(&self) -> Vec<String> {
        let app = self.app();
        let named = names::discord_keys(&app.state.discord_emojis.reactions, &HashMap::new());
        let mut quick: Vec<String> = named
            .into_iter()
            .map(|(key, _)| key)
            .filter(|key| !key.contains(':'))
            .collect();
        for key in app.frequent_reactions(QUICK) {
            if !quick.contains(&key) {
                quick.push(key);
            }
        }
        quick.truncate(QUICK);
        quick
    }

    fn room_names(&self) -> Places {
        let places = PlaceNames::of(self.state(), tr("common.unknown"));
        Rc::new(move |link| places.label(link))
    }

    fn follow_link(&mut self, link: &str, cx: &mut Context<'_, Self>) {
        if route_link(self.state(), link).is_some() {
            self.open_link(link, cx);
        } else if let Some(dest) = masked(link) {
            self.confirm_leave(dest.to_owned(), cx);
        } else if openable(link) {
            cx.open_url(link);
        }
    }

    fn handle(&mut self, event: &ChatEvent, cx: &mut Context<'_, Self>) {
        match event.clone() {
            ChatEvent::Url(url) => self.follow_link(&url, cx),
            ChatEvent::Reveal { item, index } => {
                Rc::make_mut(&mut self.revealed).insert((item, index));
                cx.notify();
            }
            ChatEvent::Toggle { item, index } => {
                let shown = Rc::make_mut(&mut self.revealed);
                let key = (item, index);
                if !shown.remove(&key) {
                    shown.insert(key);
                }
                cx.notify();
            }
            ChatEvent::FavoriteGif { item, index } => {
                self.dispatch(Action::FavoriteMessageGif { item, index }, cx);
            }
            ChatEvent::React { item, key } => self.dispatch(Action::React { item, key }, cx),
            ChatEvent::HoverReaction(hovered) => self.hover_reaction(hovered, cx),
            ChatEvent::ShowReactions { item, key } => {
                let key = Some(key);
                self.dispatch(Action::ShowReactions { item, key }, cx);
            }
            ChatEvent::Reply(item) => self.dispatch(Action::Reply(item), cx),
            ChatEvent::Edit(item) => self.dispatch(Action::Edit(item), cx),
            ChatEvent::Forward(item) => self.dispatch(Action::StartForward(item), cx),
            ChatEvent::CancelSend(item) => self.dispatch(Action::CancelSend(item), cx),
            ChatEvent::Jump(item) | ChatEvent::ReplyJump { item, .. } => {
                self.dispatch(Action::Jump(item), cx)
            }
            ChatEvent::Thread(room) => self.dispatch(Action::OpenAside(room), cx),
            ChatEvent::Channel(room) => self.dispatch(Action::Open(room), cx),
            ChatEvent::ShowVoters { item, answer } => {
                self.dispatch(Action::ShowVoters { item, answer }, cx);
            }
            event @ (ChatEvent::PickAnswer { .. }
            | ChatEvent::PeekPoll(_)
            | ChatEvent::Vote(_)
            | ChatEvent::Unvote(_)) => self.handle_poll(event, cx),
            other => cx.emit(other),
        }
    }
}
