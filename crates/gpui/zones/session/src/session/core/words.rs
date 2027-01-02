use gpui::{AppContext, Context, Entity};
use selixyyap_core::{application::Action, bridges::plugin};
use selixyyap_plugins::{Capability, Offers};

use super::{Session, SharedWords};

impl Session {
    pub fn words(&self) -> SharedWords {
        self.words.clone()
    }

    pub fn offers(&self) -> Entity<Offers> {
        self.offers.clone()
    }

    pub fn reconcile_plugins(&mut self, cx: &mut Context<'_, Self>) {
        plugin::register(self.root());
        let offers = Offers::read(&self.layout.prefs.plugins);
        self.dispatch(Action::BridgePlugins(plugin::offered(&offers)), cx);
        self.offers.update(cx, |known, cx| {
            known.clone_from(&offers);
            cx.notify();
        });
        self.load_plugin_emojis(cx);
        let words = self.words();
        cx.background_spawn(async move { words.lock().offer(offers) })
            .detach();
    }

    pub(super) fn learn_sent(&self, action: &Action, cx: &Context<'_, Self>) {
        if self.offers.read(cx).of(Capability::Learn).is_none() {
            return;
        }
        let state = self.state();
        let text = match action {
            Action::Send if state.command_draft().is_none() => state.draft(),
            Action::SendAside => state.aside_draft(),
            _ => return,
        };
        if text.trim().is_empty() {
            return;
        }
        let (words, text) = (self.words(), text.to_owned());
        cx.background_spawn(async move {
            if let Some(plugin) = words.lock().answering(Capability::Learn) {
                plugin.learn(&text);
            }
        })
        .detach();
    }
}
