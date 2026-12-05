// Creating a server from the Add a Server dialog: its steps, icon and request.
use std::path::PathBuf;

use super::*;
use selixyyap_model::chat::JoinedServer;

const NAME_MIN: usize = 2;
const NAME_MAX: usize = 100;

pub const TEMPLATES: [(&str, &str); 8] = [
    ("fVfBazbqjhXg", "Classroom"),
    ("64UDvRNCC52Y", "Local Communities"),
    ("6exdzMgjZgah", "Creators & Hobbies"),
    ("4sgbPdCjzAYU", "Global Communities"),
    ("hgM48av5Q69A", "Friends & Family"),
    ("FbwUwRp4j8Es", "Study Group"),
    ("Ctg7PUHcQmZu", "Campus Clubs & Organizations"),
    ("PJ6VvgEJYg45", "League of Legends Club"),
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ServerStep {
    #[default]
    Template,
    Purpose,
    Details,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ServerPurpose {
    Friends,
    Club,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NewServer {
    pub step: ServerStep,
    pub template: Option<String>,
    pub purpose: Option<ServerPurpose>,
    pub icon: Option<PathBuf>,
    pub saving: bool,
    pub error: Option<String>,
}

impl Application {
    pub(super) fn open_create_server(&mut self) -> Vec<Effect> {
        if self.state.discord_online {
            self.state.join = Some(JoinDialog {
                creating: Some(NewServer::default()),
                ..JoinDialog::default()
            });
        }
        vec![]
    }

    fn new_server_mut(&mut self) -> Option<&mut NewServer> {
        self.state
            .join
            .as_mut()?
            .creating
            .as_mut()
            .filter(|new| !new.saving)
    }

    pub(super) fn close_create_server(&mut self) -> Vec<Effect> {
        if let Some(join) = &mut self.state.join {
            join.creating = None;
        }
        vec![]
    }

    pub(super) fn choose_server_template(&mut self, template: Option<String>) -> Vec<Effect> {
        if let Some(new) = self.new_server_mut() {
            new.template = template;
            new.step = ServerStep::Purpose;
        }
        vec![]
    }

    pub(super) fn choose_server_purpose(&mut self, purpose: ServerPurpose) -> Vec<Effect> {
        if let Some(new) = self.new_server_mut() {
            new.purpose = Some(purpose);
            new.step = ServerStep::Details;
        }
        vec![]
    }

    pub(super) fn back_server_step(&mut self) -> Vec<Effect> {
        if let Some(new) = self.new_server_mut() {
            new.step = match new.step {
                ServerStep::Details => ServerStep::Purpose,
                ServerStep::Purpose | ServerStep::Template => ServerStep::Template,
            };
            new.error = None;
        }
        vec![]
    }

    pub(super) fn pick_server_icon(&mut self, paths: Vec<PathBuf>) -> Vec<Effect> {
        if let Some(new) = self.new_server_mut() {
            new.icon = paths.into_iter().next();
            new.error = None;
        }
        vec![]
    }

    pub(super) fn create_server(&mut self, name: String) -> Vec<Effect> {
        let name = name.trim().to_owned();
        let Some(new) = self.new_server_mut() else {
            return vec![];
        };
        if !(NAME_MIN..=NAME_MAX).contains(&name.chars().count()) {
            new.error = Some(format!(
                "Server names must be {NAME_MIN} to {NAME_MAX} characters."
            ));
            return vec![];
        }
        new.saving = true;
        new.error = None;
        let command = DiscordCommand::CreateServer {
            name,
            template: new.template.clone(),
            icon: new.icon.clone(),
        };
        vec![Effect::Backend(Command::Discord(command))]
    }

    pub(super) fn server_created(&mut self, result: Result<JoinedServer, String>) -> Vec<Effect> {
        match result {
            Ok(joined) => self.open_joined(&joined.server, joined.room),
            Err(error) => {
                match self.state.join.as_mut().and_then(|join| join.creating.as_mut()) {
                    Some(new) => {
                        new.saving = false;
                        new.error = Some(error);
                    }
                    None => self.state.notice = Some(error),
                }
                vec![]
            }
        }
    }
}
