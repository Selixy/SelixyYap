use gpui::{App, Context, Entity, ParentElement, Styled, Window, px};
use selixyyap_core::{
    application::{Action, Application},
    i18n::tr,
};
use selixyyap_gpui_kit::{ButtonKind, Scroller, TextInput};
use selixyyap_gpui_session::Session;

use super::rows::rows;
use crate::common::{Answer, Dialog, FieldShape, Host, Sheet, closing, confirming, field, problem};

const LIST_HEIGHT: f32 = 336.0;

pub(crate) struct Direct {
    pub(super) search: Entity<TextInput>,
}

impl Dialog for Direct {
    type Key = ();

    fn key(app: &Application) -> Option<()> {
        app.state.new_dm.as_ref().map(|_| ())
    }

    fn open(_: &Entity<Session>, _: &mut Window, cx: &mut Context<'_, Host<Self>>) -> Self {
        let searched = |_: &mut Self, query| Some(Action::NewDmQuery(query));
        Self {
            search: field(
                (tr("contacts.header.search"), FieldShape::Line),
                "",
                searched,
                cx,
            ),
        }
    }

    fn input(&self) -> Option<Entity<TextInput>> {
        Some(self.search.clone())
    }

    fn answer(&mut self, answer: Answer, app: &Application, _: &App) -> Option<Action> {
        let asked = app.state.new_dm.as_ref()?;
        match answer {
            Answer::Dismiss => Some(Action::CloseNewDm),
            Answer::Submit if !asked.starting && !asked.chosen.is_empty() => {
                Some(Action::StartNewDm)
            }
            Answer::Submit | Answer::Step(_) => None,
        }
    }

    fn view(
        &mut self,
        session: &Entity<Session>,
        _: &mut Window,
        cx: &mut Context<'_, Host<Self>>,
    ) -> Sheet {
        let Some(asked) = session.read(cx).state().new_dm.clone() else {
            return Sheet::new("direct");
        };
        let list = Scroller::new("direct-list")
            .h(px(LIST_HEIGHT))
            .children(rows(&asked, session, cx));
        Sheet::new("direct")
            .title(tr("common.new_message"))
            .child(self.search.clone())
            .child(list)
            .children(asked.error.clone().map(|error| problem(error, cx)))
            .footer(closing(tr("common.cancel"), cx))
            .footer(confirming(
                if asked.chosen.len() > 1 {
                    tr("header_popovers.create_group_dm")
                } else {
                    tr("new_dm.create_dm")
                },
                ButtonKind::Primary,
                !asked.chosen.is_empty() && !asked.starting,
                cx,
            ))
    }
}
