use gpui::{App, Context, Entity, Window};
use selixyyap_core::application::{Action, Application};
use selixyyap_gpui_kit::TextInput;
use selixyyap_gpui_session::Session;

use super::Host;
use crate::common::Sheet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Answer {
    Dismiss,
    Submit,
    Step(isize),
}

pub(crate) trait Dialog: Sized + 'static {
    type Key: Clone + PartialEq + 'static;

    const LAYER: usize = 1;

    fn key(app: &Application) -> Option<Self::Key>;

    fn open(
        session: &Entity<Session>,
        window: &mut Window,
        cx: &mut Context<'_, Host<Self>>,
    ) -> Self;

    fn input(&self) -> Option<Entity<TextInput>> {
        None
    }

    fn answer(&mut self, answer: Answer, app: &Application, cx: &App) -> Option<Action>;

    fn view(
        &mut self,
        session: &Entity<Session>,
        window: &mut Window,
        cx: &mut Context<'_, Host<Self>>,
    ) -> Sheet;
}
