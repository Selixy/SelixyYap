use std::rc::Rc;

use gpui::Context;
use selixyyap_chat::ChatEvent;
use selixyyap_core::application::Action;

use crate::session::Session;

impl Session {
    pub(super) fn handle_poll(&mut self, event: ChatEvent, cx: &mut Context<'_, Self>) {
        let picks = Rc::make_mut(&mut self.picks);
        match event {
            ChatEvent::PickAnswer {
                item,
                answer,
                multiselect,
            } => picks.entry(item).or_default().tap(answer, multiselect),
            ChatEvent::PeekPoll(item) => picks.entry(item).or_default().toggle_results(),
            ChatEvent::Vote(item) => {
                let answers = picks.get(&item).map(|pick| pick.selected.clone());
                if let Some(answers) = answers.filter(|answers| !answers.is_empty()) {
                    picks.entry(item.clone()).or_default().sent = true;
                    self.dispatch(Action::Vote { item, answers }, cx);
                }
            }
            ChatEvent::Unvote(item) => {
                picks.remove(&item);
                let answers = Vec::new();
                self.dispatch(Action::Vote { item, answers }, cx);
            }
            _ => {}
        }
        cx.notify();
    }
}
