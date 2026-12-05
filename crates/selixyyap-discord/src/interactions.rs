use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use serde_json::{Value, json};

use crate::api::Upload;

pub const UNANSWERED: Duration = Duration::from_secs(15);

pub const AUTOCOMPLETE_PAUSE: Duration = Duration::from_millis(500);

const CHAT_BAR: &str = "slash_ui";

const ATTACHMENT: u64 = 11;

#[derive(Clone, Debug, PartialEq)]
pub enum Interaction {
    Component {
        nonce: String,
        guild: Option<String>,
        channel: String,
        message: String,
        message_flags: u64,
        application: String,
        component_type: u64,
        custom_id: String,
        values: Option<Vec<String>>,
    },
    Modal {
        nonce: String,
        guild: Option<String>,
        channel: String,
        application: String,
        id: String,
        custom_id: String,
        components: Value,
        files: Vec<String>,
    },
    Command(CommandUse),
    Autocomplete(CommandUse),
}

#[derive(Clone, Debug, PartialEq)]
pub struct CommandUse {
    pub nonce: String,
    pub guild: Option<String>,
    pub channel: String,
    pub application: String,
    pub command: Arc<Value>,
    pub options: Value,
    pub target: Option<String>,
    pub files: Vec<String>,
}

impl Interaction {
    pub fn nonce(&self) -> &str {
        match self {
            Self::Component { nonce, .. } | Self::Modal { nonce, .. } => nonce,
            Self::Command(run) | Self::Autocomplete(run) => &run.nonce,
        }
    }

    pub fn channel(&self) -> &str {
        match self {
            Self::Component { channel, .. } | Self::Modal { channel, .. } => channel,
            Self::Command(run) | Self::Autocomplete(run) => &run.channel,
        }
    }

    pub fn files(&self) -> &[String] {
        match self {
            Self::Component { .. } | Self::Autocomplete(_) => &[],
            Self::Modal { files, .. } => files,
            Self::Command(run) => &run.files,
        }
    }

    pub fn again_when_limited(&self) -> bool {
        matches!(self, Self::Modal { .. } | Self::Command(_))
    }

    pub fn body(&self, session: &str, uploads: &[Upload]) -> Value {
        match self {
            Self::Component {
                nonce,
                guild,
                channel,
                message,
                message_flags,
                application,
                component_type,
                custom_id,
                values,
            } => {
                let mut data = json!({"component_type": component_type, "custom_id": custom_id});
                if let Some(values) = values {
                    data["type"] = json!(component_type);
                    data["values"] = json!(values);
                }
                let mut body = json!({
                    "type": 3,
                    "nonce": nonce,
                    "application_id": application,
                    "channel_id": channel,
                    "message_flags": message_flags,
                    "message_id": message,
                    "session_id": session,
                    "data": data,
                });
                if let Some(guild) = guild {
                    body["guild_id"] = json!(guild);
                }
                body
            }
            Self::Modal {
                nonce,
                guild,
                channel,
                application,
                id,
                custom_id,
                components,
                files,
            } => {
                let mut body = json!({
                    "type": 5,
                    "nonce": nonce,
                    "application_id": application,
                    "channel_id": channel,
                    "session_id": session,
                    "data": {"id": id, "custom_id": custom_id, "components": components},
                });
                if !files.is_empty() {
                    body["data"]["attachments"] = attachments(uploads);
                }
                if let Some(guild) = guild {
                    body["guild_id"] = json!(guild);
                }
                body
            }
            Self::Command(run) => run.command_body(session, uploads),
            Self::Autocomplete(run) => run.autocomplete_body(session),
        }
    }
}

impl CommandUse {
    pub fn command_body(&self, session: &str, uploads: &[Upload]) -> Value {
        let mut body = self.body(2, session, self.options.clone());
        if !uploads.is_empty() {
            body["data"]["attachments"] = attachments(uploads);
        }
        body["analytics_location"] = json!(CHAT_BAR);
        body
    }

    pub fn autocomplete_body(&self, session: &str) -> Value {
        self.body(4, session, typed_so_far(&self.options))
    }

    fn body(&self, kind: u64, session: &str, options: Value) -> Value {
        let command = &*self.command;
        let command_type = command["type"].as_u64().unwrap_or(1);
        let mut data = json!({
            "version": command["version"],
            "id": command["id"],
            "name": command["name"],
            "type": command_type,
            "options": if options.is_array() { options } else { json!([]) },
            "application_command": command,
        });
        if let Some(guild) = command["guild_id"].as_str() {
            data["guild_id"] = json!(guild);
        }
        if let Some(target) = &self.target {
            data["target_id"] = json!(target);
        }
        let mut body = json!({
            "type": kind,
            "nonce": self.nonce,
            "application_id": self.application,
            "channel_id": self.channel,
            "session_id": session,
            "data": data,
        });
        if let Some(guild) = &self.guild {
            body["guild_id"] = json!(guild);
        }
        body
    }
}

fn attachments(uploads: &[Upload]) -> Value {
    uploads
        .iter()
        .enumerate()
        .map(|(index, upload)| {
            json!({
                "id": index.to_string(),
                "filename": upload.filename,
                "uploaded_filename": upload.uploaded_filename,
            })
        })
        .collect()
}

fn typed_so_far(options: &Value) -> Value {
    let Some(options) = options.as_array() else {
        return json!([]);
    };
    options
        .iter()
        .filter(|option| option["type"].as_u64() != Some(ATTACHMENT))
        .map(|option| {
            let mut option = option.clone();
            if option.get("options").is_some() {
                option["options"] = typed_so_far(&option["options"]);
            } else if option["focused"] == true {
                let value = match &option["value"] {
                    Value::String(_) => None,
                    Value::Null => Some(String::new()),
                    other => Some(other.to_string()),
                };
                if let Some(value) = value {
                    option["value"] = json!(value);
                }
            }
            option
        })
        .collect()
}

#[derive(Clone, Default, Debug)]
pub struct Autocompletes(Arc<Mutex<Turns>>);

#[derive(Default, Debug)]
struct Turns {
    newest: u64,
    quiet_until: Option<Instant>,
}

impl Autocompletes {
    fn turns(&self) -> std::sync::MutexGuard<'_, Turns> {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub fn start(&self, now: Instant) -> (u64, bool) {
        let mut turns = self.turns();
        turns.newest += 1;
        let at_once = turns.quiet_until.is_none_or(|until| until <= now);
        turns.quiet_until = Some(now + AUTOCOMPLETE_PAUSE);
        (turns.newest, at_once)
    }

    pub fn due(&self) -> Option<Instant> {
        self.turns().quiet_until
    }

    pub fn went(&self, turn: u64) {
        let mut turns = self.turns();
        if turns.newest == turn {
            turns.quiet_until = None;
        }
    }

    pub fn newest(&self, turn: u64) -> bool {
        self.turns().newest == turn
    }
}

pub fn failure_reason(code: u64) -> &'static str {
    match code {
        2 => "The application did not respond",
        _ => "This interaction failed",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn click(values: Option<Vec<String>>) -> Interaction {
        Interaction::Component {
            nonce: "5".into(),
            guild: Some("1".into()),
            channel: "2".into(),
            message: "3".into(),
            message_flags: 0,
            application: "7".into(),
            component_type: if values.is_some() { 3 } else { 2 },
            custom_id: "ok".into(),
            values,
        }
    }

    #[test]
    fn a_click_is_sent_as_discords_client_sends_it() {
        assert_eq!(
            click(None).body("s", &[]),
            json!({
                "type": 3, "nonce": "5", "guild_id": "1", "channel_id": "2",
                "message_id": "3", "message_flags": 0, "application_id": "7",
                "session_id": "s", "data": {"component_type": 2, "custom_id": "ok"},
            })
        );
        assert_eq!(
            click(Some(vec!["a".into()])).body("s", &[])["data"],
            json!({"component_type": 3, "custom_id": "ok", "type": 3, "values": ["a"]})
        );
    }

    #[test]
    fn failures_say_what_discords_client_says() {
        assert_eq!(failure_reason(2), "The application did not respond");
        assert_eq!(failure_reason(1), "This interaction failed");
        assert_eq!(failure_reason(17), "This interaction failed");
    }

    #[test]
    fn a_form_is_submitted_with_its_id_and_values() {
        let form = Interaction::Modal {
            nonce: "5".into(),
            guild: None,
            channel: "2".into(),
            application: "9".into(),
            id: "11".into(),
            custom_id: "notes".into(),
            components: json!([{"type": 18, "component": {"type": 4, "custom_id": "a", "value": "hi"}}]),
            files: Vec::new(),
        };
        let body = form.body("s", &[]);
        assert_eq!(body["type"], 5);
        assert!(body.get("guild_id").is_none());
        assert_eq!(body["data"]["id"], "11");
        assert_eq!(body["data"]["components"][0]["component"]["value"], "hi");
        assert!(body["data"].get("attachments").is_none());
    }

    #[test]
    fn a_forms_files_are_named_by_their_place() {
        let form = Interaction::Modal {
            nonce: "5".into(),
            guild: Some("1".into()),
            channel: "2".into(),
            application: "9".into(),
            id: "11".into(),
            custom_id: "proof".into(),
            components: json!([{"type": 18, "component": {"type": 19, "custom_id": "shots", "values": [0, 1]}}]),
            files: vec!["a.png".into(), "b.txt".into()],
        };
        assert_eq!(form.files(), ["a.png", "b.txt"]);
        let body = form.body("s", &[upload("a.png"), upload("b.txt")]);
        assert_eq!(
            body["data"]["attachments"],
            json!([
                {"id": "0", "filename": "a.png", "uploaded_filename": "uploads/a.png"},
                {"id": "1", "filename": "b.txt", "uploaded_filename": "uploads/b.txt"},
            ])
        );
    }

    fn upload(name: &str) -> Upload {
        Upload {
            filename: name.into(),
            uploaded_filename: format!("uploads/{name}"),
        }
    }

    fn echo(options: Value, files: &[&str]) -> CommandUse {
        CommandUse {
            nonce: "5".into(),
            guild: Some("1".into()),
            channel: "2".into(),
            application: "9".into(),
            command: Arc::new(json!({
                "id": "30", "application_id": "9", "version": "31", "type": 1,
                "name": "echo", "description": "Says it back",
            })),
            options,
            target: None,
            files: files.iter().map(|name| (*name).to_owned()).collect(),
        }
    }

    #[test]
    fn a_command_is_sent_with_its_index_entry_and_options() {
        let run = echo(json!([{"type": 3, "name": "text", "value": "hi"}]), &[]);
        assert_eq!(
            Interaction::Command(run.clone()).body("s", &[]),
            json!({
                "type": 2, "nonce": "5", "application_id": "9", "guild_id": "1",
                "channel_id": "2", "session_id": "s", "analytics_location": "slash_ui",
                "data": {
                    "version": "31", "id": "30", "name": "echo", "type": 1,
                    "application_command": *run.command,
                    "options": [{"type": 3, "name": "text", "value": "hi"}],
                },
            })
        );
    }

    #[test]
    fn a_subcommand_nests_and_a_file_is_named_by_its_index() {
        let options = json!([{"type": 1, "name": "set", "options": [
            {"type": 11, "name": "file", "value": 0},
        ]}]);
        let body = echo(options.clone(), &["a.png"]).command_body("s", &[upload("a.png")]);
        assert_eq!(body["data"]["options"], options);
        assert_eq!(
            body["data"]["attachments"],
            json!([{"id": "0", "filename": "a.png", "uploaded_filename": "uploads/a.png"}])
        );
    }

    #[test]
    fn a_context_menu_command_names_its_target_and_no_options() {
        let mut run = echo(Value::Null, &[]);
        run.command = Arc::new(json!({"id": "40", "version": "41", "type": 3, "name": "Quote"}));
        run.target = Some("77".into());
        let body = run.command_body("s", &[]);
        assert_eq!(body["data"]["target_id"], "77");
        assert_eq!(body["data"]["options"], json!([]));
        assert_eq!(body["analytics_location"], "slash_ui");
        assert!(body["data"].get("guild_id").is_none());
    }

    #[test]
    fn a_servers_own_command_names_its_server() {
        let mut run = echo(json!([]), &[]);
        run.command = Arc::new(
            json!({"id": "30", "version": "31", "type": 1, "name": "echo", "guild_id": "1"}),
        );
        assert_eq!(run.command_body("s", &[])["data"]["guild_id"], "1");
    }

    #[test]
    fn an_autocomplete_sends_the_focused_value_as_text_and_no_files() {
        let run = echo(
            json!([
                {"type": 4, "name": "times", "value": 3, "focused": true},
                {"type": 11, "name": "file", "value": 0},
            ]),
            &["a.png"],
        );
        let body = run.autocomplete_body("s");
        assert_eq!(body["type"], 4);
        assert_eq!(
            body["data"]["options"],
            json!([{"type": 4, "name": "times", "value": "3", "focused": true}])
        );
        assert!(body["data"].get("attachments").is_none());
        assert!(body.get("analytics_location").is_none());
    }

    #[test]
    fn autocompletes_go_first_and_last_and_only_the_newest_is_wanted() {
        let autocompletes = Autocompletes::default();
        let now = Instant::now();
        let (first, at_once) = autocompletes.start(now);
        assert!(at_once && autocompletes.newest(first));
        let (second, at_once) = autocompletes.start(now + Duration::from_millis(100));
        assert!(!at_once, "within the pause it waits");
        assert!(!autocompletes.newest(first) && autocompletes.newest(second));
        assert_eq!(
            autocompletes.due(),
            Some(now + Duration::from_millis(100) + AUTOCOMPLETE_PAUSE)
        );
        autocompletes.went(second);
        let (_, at_once) = autocompletes.start(now + Duration::from_millis(700));
        assert!(at_once, "after one went, the next goes at once");
        let (_, at_once) = autocompletes.start(now + Duration::from_secs(5));
        assert!(at_once, "and after a pause");
    }
}
