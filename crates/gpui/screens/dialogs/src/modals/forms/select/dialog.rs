use gpui::{App, Context, Entity, ParentElement, Window};
use selixyyap_core::{
    application::{Action, Application},
    i18n::tr,
};
use selixyyap_dialogs::{select_matches, select_searchable};
use selixyyap_gpui_kit::{ButtonKind, TextInput};
use selixyyap_gpui_session::Session;

use super::rows::rows;
use crate::common::{Answer, Dialog, FieldShape, Host, Sheet, field, note, sending};

const LAYER: usize = 2;

pub(crate) struct Select {
    search: Entity<TextInput>,
    searchable: bool,
}

impl Dialog for Select {
    type Key = (String, String, Option<usize>);

    const LAYER: usize = LAYER;

    fn key(app: &Application) -> Option<Self::Key> {
        let menu = app.state.select_menu.as_ref()?;
        Some((menu.item.clone(), menu.custom_id.clone(), menu.modal_field))
    }

    fn open(session: &Entity<Session>, _: &mut Window, cx: &mut Context<'_, Host<Self>>) -> Self {
        let menu = session.read(cx).app().state.select_menu.as_ref();
        let searchable = menu.is_some_and(|menu| select_searchable(menu.kind));
        let typed = |_: &mut Self, query| Some(Action::SearchSelect(query));
        Self {
            search: field((tr("common.search"), FieldShape::Line), "", typed, cx),
            searchable,
        }
    }

    fn input(&self) -> Option<Entity<TextInput>> {
        self.searchable.then(|| self.search.clone())
    }

    fn answer(&mut self, answer: Answer, app: &Application, _: &App) -> Option<Action> {
        let several = app.state.select_menu.as_ref()?.max > 1;
        match answer {
            Answer::Dismiss => Some(Action::CloseSelect),
            Answer::Submit if several => Some(Action::CloseSelect),
            Answer::Submit | Answer::Step(_) => None,
        }
    }

    fn view(
        &mut self,
        session: &Entity<Session>,
        _: &mut Window,
        cx: &mut Context<'_, Host<Self>>,
    ) -> Sheet {
        let Some(menu) = session.read(cx).app().state.select_menu.clone() else {
            return Sheet::new("select");
        };
        let matching = select_matches(&menu);
        let nothing = matching
            .is_empty()
            .then(|| note(tr("bot_select.no_matching_options"), cx));
        let done = (menu.max > 1).then(|| {
            let done = sending("select-done", tr("common.done"), || Action::CloseSelect, cx);
            done.kind(ButtonKind::Primary)
        });
        let modal = Sheet::new("select")
            .title(menu.label.clone())
            .children(self.searchable.then(|| self.search.clone()))
            .children(rows(&menu, &matching, cx))
            .children(nothing);
        match done {
            Some(done) => modal.footer(done),
            None => modal,
        }
    }
}
