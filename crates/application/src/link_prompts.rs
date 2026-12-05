use super::{AppState, ROLE_PERMISSIONS};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EventPrompt {
    pub title: &'static str,
    pub found: bool,
    pub name: String,
    pub when: String,
    pub detail: String,
    pub description: String,
    pub confirm: &'static str,
    pub busy: bool,
    pub status: &'static str,
    pub error: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GiftPrompt {
    pub title: &'static str,
    pub found: bool,
    pub name: String,
    pub detail: String,
    pub confirm: &'static str,
    pub browser: bool,
    pub busy: bool,
    pub status: &'static str,
    pub error: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OAuthPrompt {
    pub title: String,
    pub found: bool,
    pub name: String,
    pub icon: Option<String>,
    pub detail: String,
    pub wants: String,
    pub warning: String,
    pub guilds: Vec<(String, String)>,
    pub guild_chosen: usize,
    pub guild_picker: bool,
    pub guild_name: String,
    pub address: String,
    pub confirm: &'static str,
    pub busy: bool,
    pub status: &'static str,
    pub error: String,
}

impl AppState {
    pub fn event_prompt(&self, twelve_hour: bool) -> Option<EventPrompt> {
        let dialog = self.scheduled_event.as_ref()?;
        let preview = dialog.preview.as_ref();
        let when = preview
            .filter(|preview| preview.starts_at > 0)
            .map(|preview| {
                selixyyap_i18n::clock::event(
                    preview.starts_at,
                    preview.ends_at,
                    selixyyap_i18n::clock::now_ms() / 1000,
                    twelve_hour,
                )
            });
        let detail = preview.map(|preview| {
            let mut parts = Vec::new();
            if let Some(location) = &preview.location {
                parts.push(location.clone());
            } else if let Some(room) = &preview.room
                && let Some(found) = self.rooms.iter().find(|known| &known.id == room)
            {
                parts.push(format!("#{}", found.name));
            }
            if let Some(creator) = &preview.creator {
                parts.push(format!("by {creator}"));
            }
            if let Some(count) = preview.interested_count {
                parts.push(format!("{count} interested"));
            }
            parts.join(" · ")
        });
        let confirm = match preview {
            Some(preview) if !preview.over && preview.interested => "Remove interest",
            Some(preview) if !preview.over => "Interested",
            _ => "",
        };
        let status = if dialog.resolving {
            "Looking up the event..."
        } else if dialog.marking {
            "Saving..."
        } else if preview.is_some_and(|preview| preview.over) {
            "This event has ended."
        } else if preview.is_some_and(|preview| preview.active) {
            "This event is going on now."
        } else if preview.is_some_and(|preview| preview.interested) {
            "You're interested in this event."
        } else {
            ""
        };
        Some(EventPrompt {
            title: "Event",
            found: preview.is_some(),
            name: preview.map_or_else(String::new, |preview| preview.name.clone()),
            when: when.unwrap_or_default(),
            detail: detail.unwrap_or_default(),
            description: preview
                .and_then(|preview| preview.description.clone())
                .unwrap_or_default(),
            confirm,
            busy: dialog.resolving || dialog.marking,
            status,
            error: dialog.error.clone().unwrap_or_default(),
        })
    }

}

pub fn permission_names(bits: u64) -> String {
    let mut named = 0u64;
    let mut names: Vec<&str> = Vec::new();
    for permission in ROLE_PERMISSIONS
        .iter()
        .flat_map(|group| group.permissions.iter())
    {
        let bit = 1u64 << permission.bit;
        if bits & bit != 0 && named & bit == 0 {
            named |= bit;
            names.push(permission.title);
        }
    }
    let more = (bits & !named).count_ones();
    let more = match (more, names.is_empty()) {
        (0, _) => None,
        (1, true) => Some("1 permission SelixyYap can't name".to_owned()),
        (count, true) => Some(format!("{count} permissions SelixyYap can't name")),
        (1, false) => Some("1 more permission".to_owned()),
        (count, false) => Some(format!("{count} more permissions")),
    };
    match (names.pop(), more) {
        (Some(last), Some(more)) => {
            names.push(last);
            format!("{} and {more}", names.join(", "))
        }
        (Some(last), None) if names.is_empty() => last.to_owned(),
        (Some(last), None) => format!("{} and {last}", names.join(", ")),
        (None, more) => more.unwrap_or_default(),
    }
}
