use std::{
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};

use gpui::{App, AppContext, Context, Entity, Subscription};
use selixyyap_gpui_kit::TextInput;
use selixyyap_gpui_session::Session;
use selixyyap_plugins::Capability;
use selixyyap_words::{Bubble, Completion};

pub struct WordBubble {
    pub(super) session: Entity<Session>,
    pub(super) input: Entity<TextInput>,
    pub(super) bubble: Bubble,
    pub(super) covered: Rc<dyn Fn(&App) -> bool>,
    pub(super) seen: Option<(Option<String>, String, usize)>,
    asked: Arc<AtomicU64>,
    pub(super) listening: Option<Subscription>,
}

impl WordBubble {
    pub fn new(
        session: Entity<Session>,
        input: Entity<TextInput>,
        covered: impl Fn(&App) -> bool + 'static,
        cx: &mut Context<'_, Self>,
    ) -> Self {
        let offers = session.read(cx).offers();
        cx.observe(&offers, |bubble, offers, cx| bubble.listen(&offers, cx))
            .detach();
        let mut bubble = Self {
            session,
            input,
            bubble: Bubble::default(),
            covered: Rc::new(covered),
            seen: None,
            asked: Arc::default(),
            listening: None,
        };
        bubble.listen(&offers, cx);
        bubble
    }

    pub(super) fn follow(&mut self, cx: &mut Context<'_, Self>) {
        let input = self.input.read(cx);
        let state = self.session.read(cx).state();
        let now = (state.selected.as_ref(), input.text(), input.cursor());
        let same = self
            .seen
            .as_ref()
            .is_some_and(|(room, text, at)| (room.as_ref(), text.as_str(), *at) == now);
        if !same {
            self.seen = Some((now.0.cloned(), now.1.to_owned(), now.2));
            self.ask(cx);
        }
    }

    fn ask(&mut self, cx: &mut Context<'_, Self>) {
        let number = self.asked.fetch_add(1, Ordering::SeqCst) + 1;
        let session = self.session.read(cx);
        let Some((_, text, caret)) = self.seen.clone() else {
            return;
        };
        let commanding = session.state().command_draft().is_some();
        if text.is_empty() || commanding {
            self.bubble.clear();
            return self.show(cx);
        }
        let (words, asked) = (session.words(), self.asked.clone());
        let languages = selixyyap_spell::languages();
        let forced = self.bubble.language(&languages).map(str::to_owned);
        let found = cx.background_spawn(async move {
            let mut plugins = words.lock();
            let current = asked.load(Ordering::SeqCst) == number;
            let found = plugins
                .answering(Capability::Words)
                .filter(|_| current)
                .and_then(|words| words.suggest(&text, caret, &languages, forced.as_deref()));
            (text, found)
        });
        cx.spawn(async move |this, cx| {
            let (text, found) = found.await;
            this.update(cx, |bubble, cx| bubble.answered(number, text, found, cx))
                .ok();
        })
        .detach();
    }

    fn answered(
        &mut self,
        number: u64,
        text: String,
        found: Option<Completion>,
        cx: &mut Context<'_, Self>,
    ) {
        if self.asked.load(Ordering::SeqCst) == number {
            self.bubble.answered(text, found);
            self.show(cx);
        }
    }

    pub(super) fn show(&self, cx: &mut Context<'_, Self>) {
        let open = !self.bubble.words().is_empty();
        let floating = open.then(|| (self.bubble.start(), cx.entity().into()));
        self.input
            .update(cx, |input, cx| input.set_floating(floating, cx));
        cx.notify();
    }
}
