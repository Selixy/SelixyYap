use std::rc::Rc;

use gpui::{AppContext, Context, Entity, Subscription};
use selixyyap_core::{bridges::BridgeStatus, network::Network};
use selixyyap_gpui_kit::{Qr, TextInput, TextInputEvent};

use crate::root::Settings;

pub(crate) struct LinkForm {
    pub(super) answer: Entity<TextInput>,
    pub(super) secret: Entity<TextInput>,
    pub(super) credentials: bool,
    pub(super) code: Option<(Network, String, Option<Rc<Qr>>)>,
    _watch: [Subscription; 2],
}

impl LinkForm {
    pub(crate) fn new(cx: &mut Context<'_, Settings>) -> Self {
        let answer = cx.new(TextInput::new);
        let secret = cx.new(|cx| TextInput::new(cx).masked());
        let watch = [&answer, &secret].map(|input| {
            cx.subscribe(input, |screen, _, event, cx| match event {
                TextInputEvent::Submitted => screen.submit_link(cx),
                TextInputEvent::Cancelled => screen.escape(cx),
                TextInputEvent::Changed => cx.notify(),
            })
        });
        Self {
            answer,
            secret,
            credentials: false,
            code: None,
            _watch: watch,
        }
    }

    pub(crate) fn clear(&self, cx: &mut Context<'_, Settings>) {
        for input in [&self.answer, &self.secret] {
            input.update(cx, |input, cx| input.clear(cx));
        }
    }

    pub(crate) fn follow<'a>(
        &mut self,
        statuses: impl Iterator<Item = (&'a Network, &'a BridgeStatus)>,
    ) {
        let shown = statuses
            .into_iter()
            .find_map(|(network, status)| match status {
                BridgeStatus::Qr(text) => Some((*network, text)),
                _ => None,
            });
        let Some((network, text)) = shown else {
            self.code = None;
            return;
        };
        let kept = self
            .code
            .as_ref()
            .is_some_and(|(known, code, _)| *known == network && code == text);
        if !kept {
            self.code = Some((network, text.clone(), Qr::of(text).map(Rc::new)));
        }
    }
}
