use gpui::Context;
use selixyyap_core::{
    application::Action,
    bridges::{AskKind, BridgeStatus},
    network::Network,
};

use crate::root::Settings;

const PIN_LENGTH: usize = 6;

impl Settings {
    pub(super) fn with_password(&self, kind: &AskKind) -> bool {
        match kind {
            AskKind::Password => true,
            AskKind::Cookies => self.plugins.link.credentials,
            _ => false,
        }
    }

    pub(super) fn link_ready(&self, kind: &AskKind, cx: &gpui::App) -> bool {
        let form = &self.plugins.link;
        let answer = form.answer.read(cx).text();
        let complete = !self.with_password(kind) || !form.secret.read(cx).text().is_empty();
        let digits = answer.len() == PIN_LENGTH && answer.bytes().all(|byte| byte.is_ascii_digit());
        !answer.is_empty() && complete && (*kind != AskKind::Pin || digits)
    }

    pub(super) fn submit_link(&mut self, cx: &mut Context<'_, Self>) {
        let asked =
            self.session.read(cx).state().bridges.iter().find_map(
                |(network, status)| match status {
                    BridgeStatus::Ask { kind, .. } => Some((*network, kind.clone())),
                    _ => None,
                },
            );
        if let Some((network, kind)) = asked
            && self.link_ready(&kind, cx)
        {
            self.answer_link(network, &kind, cx);
        }
    }

    pub(super) fn answer_link(
        &mut self,
        network: Network,
        kind: &AskKind,
        cx: &mut Context<'_, Self>,
    ) {
        let form = &self.plugins.link;
        let mut answer = form.answer.read(cx).text().to_owned();
        if self.with_password(kind) {
            answer = format!("{answer}\n{}", form.secret.read(cx).text());
        }
        self.send_link(Action::BridgeAnswer { network, answer }, cx);
    }

    pub(super) fn send_link(&mut self, action: Action, cx: &mut Context<'_, Self>) {
        self.plugins.link.clear(cx);
        self.dispatch(action, cx);
    }
}
