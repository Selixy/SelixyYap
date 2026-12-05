use super::*;
use selixyyap_model::chat::Permission;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventField {
    Name,
    Location,
    Starts,
    Ends,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NewEvent {
    pub guild: String,
    pub name: String,
    pub location: String,
    pub starts: String,
    pub ends: String,
    pub creating: bool,
    pub error: Option<String>,
}

impl Application {
    pub(super) fn can_create_event(&self, place: &str) -> bool {
        self.state.discord_online
            && !self.state.preview
            && self.may(place, Permission::CreateEvents)
    }

    pub(super) fn open_new_event(&mut self, place: String) {
        if !self.can_create_event(&place) {
            return;
        }
        let Some(guild) = discord::parse_server(&place) else {
            return;
        };
        self.state.new_event = Some(NewEvent {
            guild: guild.to_owned(),
            ..NewEvent::default()
        });
    }

    pub(super) fn write_new_event(&mut self, field: EventField, text: String) {
        let Some(event) = self
            .state
            .new_event
            .as_mut()
            .filter(|event| !event.creating)
        else {
            return;
        };
        match field {
            EventField::Name => event.name = text,
            EventField::Location => event.location = text,
            EventField::Starts => event.starts = text,
            EventField::Ends => event.ends = text,
        }
        event.error = None;
    }

    pub(super) fn close_new_event(&mut self) {
        self.state.new_event = None;
    }
}
