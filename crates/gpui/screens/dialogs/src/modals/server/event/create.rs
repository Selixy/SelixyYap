use gpui::{App, Context, Entity, ParentElement, Window};
use selixyyap_core::{
    application::{Action, Application, EventField, NewEvent},
    i18n::tr,
};
use selixyyap_gpui_kit::{ButtonKind, TextInput};
use selixyyap_gpui_session::Session;

use crate::common::{
    Answer, Dialog, FieldShape, Host, Sheet, closing, confirming, field, labeled, problem,
};

pub(crate) struct CreateEvent {
    name: Entity<TextInput>,
    location: Entity<TextInput>,
    starts: Entity<TextInput>,
    ends: Entity<TextInput>,
}

fn shown(session: &Entity<Session>, cx: &App) -> Option<NewEvent> {
    session.read(cx).app().state.new_event.clone()
}

fn typed(field: EventField, text: String) -> Option<Action> {
    Some(Action::WriteNewEvent { field, text })
}

impl Dialog for CreateEvent {
    type Key = String;

    fn key(app: &Application) -> Option<String> {
        app.state
            .new_event
            .as_ref()
            .map(|event| event.guild.clone())
    }

    fn open(session: &Entity<Session>, _: &mut Window, cx: &mut Context<'_, Host<Self>>) -> Self {
        let event = shown(session, cx).unwrap_or_default();
        let name = field(
            (tr("events.name_label"), FieldShape::Line),
            &event.name,
            |_: &mut CreateEvent, text| typed(EventField::Name, text),
            cx,
        );
        let location = field(
            (tr("events.location_label"), FieldShape::Line),
            &event.location,
            |_: &mut CreateEvent, text| typed(EventField::Location, text),
            cx,
        );
        let starts = field(
            (tr("events.time_example"), FieldShape::Line),
            &event.starts,
            |_: &mut CreateEvent, text| typed(EventField::Starts, text),
            cx,
        );
        let ends = field(
            (tr("events.time_example"), FieldShape::Line),
            &event.ends,
            |_: &mut CreateEvent, text| typed(EventField::Ends, text),
            cx,
        );
        Self {
            name,
            location,
            starts,
            ends,
        }
    }

    fn answer(&mut self, answer: Answer, app: &Application, _: &App) -> Option<Action> {
        let event = app.state.new_event.as_ref()?;
        match answer {
            Answer::Dismiss => Some(Action::CloseNewEvent),
            Answer::Submit if !event.creating => Some(Action::CreateNewEvent),
            Answer::Submit | Answer::Step(_) => None,
        }
    }

    fn view(
        &mut self,
        session: &Entity<Session>,
        _: &mut Window,
        cx: &mut Context<'_, Host<Self>>,
    ) -> Sheet {
        let Some(event) = shown(session, cx) else {
            return Sheet::new("create-event");
        };
        Sheet::new("create-event")
            .title(tr("place_menus.create_event"))
            .child(labeled(tr("events.name_label"), self.name.clone()))
            .child(labeled(tr("events.location_label"), self.location.clone()))
            .child(labeled(tr("events.start_label"), self.starts.clone()))
            .child(labeled(tr("events.end_label"), self.ends.clone()))
            .children(event.error.clone().map(|error| problem(error, cx)))
            .footer(closing(tr("common.cancel"), cx))
            .footer(confirming(
                tr("header_popovers.create"),
                ButtonKind::Primary,
                !event.creating,
                cx,
            ))
    }
}
