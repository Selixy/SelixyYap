use gpui::{App, Hsla};
use selixyyap_chat::ChatContext;
use selixyyap_core::{
    application::Application,
    theme::{Colour, Theme},
};
use selixyyap_gpui_kit::{color, plain_theme};

use super::Handle;

pub struct Ui<'a, S> {
    pub screen: &'a S,
    pub app: &'a Application,
    pub chat: &'a ChatContext,
    pub handle: &'a Handle<S>,
    pub cx: &'a App,
}

impl<S> Clone for Ui<'_, S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for Ui<'_, S> {}

impl<'a, S> Ui<'a, S> {
    pub fn new(
        screen: &'a S,
        app: &'a Application,
        chat: &'a ChatContext,
        handle: &'a Handle<S>,
        cx: &'a App,
    ) -> Self {
        Self {
            screen,
            app,
            chat,
            handle,
            cx,
        }
    }

    pub fn ink(&self, pick: fn(&Theme) -> Colour) -> Hsla {
        color(pick(&plain_theme(self.cx)))
    }
}
