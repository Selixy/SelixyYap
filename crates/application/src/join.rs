use super::*;
use selixyyap_model::chat::{InvitePreview, JoinedServer};
use super::server_create::NewServer;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct JoinDialog {
    pub code: Option<String>,
    pub preview: Option<InvitePreview>,
    pub member: bool,
    pub from_link: bool,
    pub resolving: bool,
    pub joining: bool,
    pub captcha: Option<String>,
    pub form: Option<String>,
    pub error: Option<String>,
    pub creating: Option<NewServer>,
}

impl Application {
    pub(super) fn open_join(&mut self) -> Vec<Effect> {
        if self.state.discord_online || self.state.preview {
            self.state.join = Some(JoinDialog::default());
        }
        vec![]
    }

    pub(super) fn find_invite(&mut self, typed: String) -> Vec<Effect> {
        let Some(join) = self.state.join.as_mut().filter(|join| !join.joining) else {
            return vec![];
        };
        let Some(code) = typed_code(&typed) else {
            join.error = Some("Paste an invite link, such as https://discord.gg/yapfast.".into());
            return vec![];
        };
        *join = JoinDialog {
            code: Some(code.clone()),
            resolving: true,
            ..JoinDialog::default()
        };
        self.resolve(code, Some(typed))
    }

    pub(super) fn open_invite_link(&mut self, code: String) -> Vec<Effect> {
        if !self.state.discord_online && !self.state.preview {
            return vec![];
        }
        self.state.join = Some(JoinDialog {
            code: Some(code.clone()),
            from_link: true,
            resolving: true,
            ..JoinDialog::default()
        });
        self.resolve(code, None)
    }

    fn resolve(&self, code: String, typed: Option<String>) -> Vec<Effect> {
        if self.state.preview {
            return vec![];
        }
        vec![Effect::Backend(Command::Discord(
            DiscordCommand::ResolveInvite { code, typed },
        ))]
    }

    pub(super) fn invite_resolved(
        &mut self,
        code: String,
        result: Result<InvitePreview, String>,
    ) -> Vec<Effect> {
        let Some(join) = self
            .state
            .join
            .as_mut()
            .filter(|join| join.resolving && join.code.as_ref() == Some(&code))
        else {
            return vec![];
        };
        join.resolving = false;
        let preview = match result {
            Ok(preview) => preview,
            Err(error) => {
                join.error = Some(error);
                return vec![];
            }
        };
        join.member = self
            .state
            .servers
            .iter()
            .any(|server| server.id == preview.server);
        if join.member && join.from_link {
            return self.open_joined(&preview.server, preview.room);
        }
        join.preview = Some(preview);
        vec![]
    }

    pub(super) fn join_server(&mut self) -> Vec<Effect> {
        let Some(join) = self
            .state
            .join
            .as_mut()
            .filter(|join| !join.joining && join.form.is_none())
        else {
            return vec![];
        };
        let Some(preview) = join.preview.clone() else {
            return vec![];
        };
        if join.member {
            return self.open_joined(&preview.server, preview.room);
        }
        if self.state.preview {
            return vec![];
        }
        join.joining = true;
        join.error = None;
        vec![Effect::Backend(Command::Discord(
            DiscordCommand::JoinServer {
                preview: Box::new(preview),
                from_link: join.from_link,
            },
        ))]
    }

    pub(super) fn join_captcha(&mut self, code: String, page: String) -> Vec<Effect> {
        let Some(join) = self
            .state
            .join
            .as_mut()
            .filter(|join| join.joining && join.code.as_ref() == Some(&code))
        else {
            return vec![];
        };
        join.captcha = Some(page.clone());
        vec![Effect::OpenPage(page)]
    }

    pub(super) fn open_join_captcha(&self) -> Vec<Effect> {
        match self
            .state
            .join
            .as_ref()
            .and_then(|join| join.captcha.clone())
        {
            Some(page) => vec![Effect::OpenPage(page)],
            None => vec![],
        }
    }

    pub(super) fn server_joined(
        &mut self,
        code: String,
        result: Result<JoinedServer, String>,
    ) -> Vec<Effect> {
        let Some(join) = self
            .state
            .join
            .as_mut()
            .filter(|join| join.joining && join.code.as_ref() == Some(&code))
        else {
            return vec![];
        };
        join.joining = false;
        join.captcha = None;
        let joined = match result {
            Ok(joined) => joined,
            Err(error) => {
                join.error = Some(error);
                return vec![];
            }
        };
        if joined.form {
            join.form = Some(match discord::parse_room(&joined.room) {
                Some((guild, channel)) => {
                    format!("https://discord.com/channels/{guild}/{channel}")
                }
                None => "https://discord.com/app".into(),
            });
            self.pending_open = Some(joined.room);
            return vec![];
        }
        self.open_joined(&joined.server, joined.room)
    }

    pub(super) fn open_join_form(&mut self) -> Vec<Effect> {
        match self.state.join.take().and_then(|join| join.form) {
            Some(page) => vec![Effect::OpenPage(page)],
            None => vec![],
        }
    }

    pub(super) fn open_joined(&mut self, server: &str, room: String) -> Vec<Effect> {
        self.state.join = None;
        if self.state.rooms.iter().any(|listed| listed.id == room) {
            return self.dispatch(Action::Open(room));
        }
        if self.state.servers.iter().any(|listed| listed.id == server) {
            return self.dispatch(Action::Navigate(Navigation::Server(server.to_owned())));
        }
        self.pending_open = Some(room);
        vec![]
    }
}

fn typed_code(typed: &str) -> Option<String> {
    #[cfg(feature = "discord")]
    {
        selixyyap_discord::invite::typed_code(typed).map(str::to_owned)
    }
    #[cfg(not(feature = "discord"))]
    {
        let _ = typed;
        None
    }
}
