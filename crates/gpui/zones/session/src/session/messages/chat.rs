use std::{collections::HashMap, rc::Rc};

use gpui::{App, Context, Entity, EventEmitter};
use selixyyap_chat::{ChatContext, ChatEvent, Places, ReactionHover, Surface};
use selixyyap_core::{application::Action, emoji as names, links::{masked, openable}};
use selixyyap_desktop_policy::route_link;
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
        context.places = state.places.get_or_init(|| state.room_names()).clone();
        context.clock = state.clock();
        context.hover = state.app().state.reaction_tip().map(|(tip, reaction)| {
            Rc::new(ReactionHover {
                item: tip.item.clone(),
                key: tip.key.clone(),
                names: tip.names.clone().unwrap_or_default(),
                count: reaction.count,
            })
        });
        context.still_emoji = state.layout().prefs.animate == Animate::Never
            || state.state().discord_display.animate_emoji == Some(false);
        context.always_moving = state.layout().prefs.animate == Animate::Always;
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
        let names: HashMap<String, String> = self
            .state()
            .rooms
            .iter()
            .map(|room| (room.id.clone(), room.name.clone()))
            .collect();
        Rc::new(move |link| names.get(link).map(|name| format!("#{name}")))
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
            ChatEvent::React { item, key } => self.dispatch(Action::React { item, key }, cx),
            ChatEvent::HoverReaction(hovered) => {
                self.dispatch(Action::HoverReaction(hovered), cx);
            }
            ChatEvent::Reply(item) => self.dispatch(Action::Reply(item), cx),
            ChatEvent::CancelSend(item) => self.dispatch(Action::CancelSend(item), cx),
            ChatEvent::Jump(item) => self.dispatch(Action::Jump(item), cx),
            ChatEvent::Thread(room) => self.dispatch(Action::OpenAside(room), cx),
            ChatEvent::Channel(room) => self.dispatch(Action::Open(room), cx),
            ChatEvent::Vote { item, answer } => {
                let answers = vec![answer];
                self.dispatch(Action::Vote { item, answers }, cx);
            }
            other => cx.emit(other),
        }
    }
}
