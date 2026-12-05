use gpui::{Context, PromptLevel};
use selixyyap_chat::ChatEvent;
use selixyyap_core::i18n::tr;
use selixyyap_desktop_policy::{Routed, link_ready, route_link};

use crate::session::Session;

impl Session {
    pub fn link_ready(&self) -> bool {
        link_ready(self.state())
    }

    pub fn open_link(&mut self, link: &str, cx: &mut Context<'_, Self>) {
        match route_link(self.state(), link) {
            Some(Routed::Send(action)) => self.dispatch(action, cx),
            Some(Routed::Person(user)) => cx.emit(ChatEvent::Person(user)),
            None => tracing::info!("SelixyYap has no place for the link it was handed"),
        }
    }

    pub fn confirm_leave(&mut self, link: String, cx: &mut Context<'_, Self>) {
        let Some(window) = cx.active_window() else {
            return;
        };
        cx.spawn(async move |_, cx| {
            let detail = format!("{} {link}", tr("dialogs.this_link_goes_to"));
            let answers = [tr("dialogs.visit_site"), tr("dialogs.go_back")];
            let Ok(answer) = window.update(cx, |_, window, cx| {
                window.prompt(
                    PromptLevel::Warning,
                    &tr("dialogs.leaving_selixyyap"),
                    Some(&detail),
                    &answers,
                    cx,
                )
            }) else {
                return;
            };
            if answer.await == Ok(0) {
                cx.update(|cx| cx.open_url(&link)).ok();
            }
        })
        .detach();
    }
}
