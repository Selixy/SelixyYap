use super::*;
use chrono::{Local, NaiveDateTime, TimeZone};

const EVENT_TIME: &str = "%Y-%m-%d %H:%M";

impl Application {
    pub(super) fn create_new_event(&mut self) -> Vec<Effect> {
        let Some(event) = self
            .state
            .new_event
            .as_mut()
            .filter(|event| !event.creating)
        else {
            return vec![];
        };
        let name = event.name.trim().to_owned();
        let location = event.location.trim().to_owned();
        let starts = local_ms(&event.starts);
        let ends = local_ms(&event.ends);
        let problem = match (starts, ends) {
            _ if name.is_empty() => Some("A name is required"),
            _ if location.is_empty() => Some("A location is required"),
            (None, _) => Some("The start must be a date and time"),
            (_, None) => Some("The end must be a date and time"),
            (Some(starts), Some(ends)) if ends <= starts => Some("The end must be after the start"),
            _ => None,
        };
        if let Some(problem) = problem {
            event.error = Some(problem.into());
            return vec![];
        }
        let (Some(starts_ms), Some(ends_ms)) = (starts, ends) else {
            return vec![];
        };
        event.creating = true;
        event.error = None;
        vec![Effect::Backend(Command::Discord(
            DiscordCommand::CreateEvent {
                guild: event.guild.clone(),
                name,
                location,
                starts_ms,
                ends_ms,
            },
        ))]
    }

    pub(super) fn event_created(&mut self, result: Result<String, String>) -> Vec<Effect> {
        match result {
            Ok(_) => self.state.new_event = None,
            Err(error) => {
                if let Some(event) = self.state.new_event.as_mut() {
                    event.creating = false;
                    event.error = Some(error);
                }
            }
        }
        vec![]
    }
}

fn local_ms(text: &str) -> Option<u64> {
    let naive = NaiveDateTime::parse_from_str(text.trim(), EVENT_TIME).ok()?;
    let at = Local.from_local_datetime(&naive).earliest()?;
    u64::try_from(at.timestamp_millis()).ok()
}
