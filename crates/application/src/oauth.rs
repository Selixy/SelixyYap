use super::*;
use selixyyap_model::chat::OAuthPreview;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OAuthDialog {
    pub query: Option<String>,
    pub preview: Option<OAuthPreview>,
    pub guild: Option<String>,
    pub resolving: bool,
    pub authorizing: bool,
    pub done: bool,
    pub next: Option<String>,
    pub error: Option<String>,
}

impl Application {
    pub(super) fn open_oauth_link(&mut self, query: String) -> Vec<Effect> {
        if !self.state.discord_online && !self.state.preview {
            return vec![];
        }
        self.state.oauth = Some(OAuthDialog {
            query: Some(query.clone()),
            resolving: true,
            ..OAuthDialog::default()
        });
        if self.state.preview {
            return vec![];
        }
        vec![Effect::Backend(Command::Discord(
            DiscordCommand::ResolveOAuth { query },
        ))]
    }

    pub(super) fn oauth_resolved(
        &mut self,
        query: String,
        result: Result<OAuthPreview, String>,
    ) -> Vec<Effect> {
        let Some(dialog) = self
            .state
            .oauth
            .as_mut()
            .filter(|dialog| dialog.resolving && dialog.query.as_ref() == Some(&query))
        else {
            return vec![];
        };
        dialog.resolving = false;
        match result {
            Ok(preview) => {
                dialog.guild = preview.wanted_guild.clone().filter(|wanted| {
                    preview
                        .guilds
                        .iter()
                        .any(|guild| &guild.id == wanted && guild.can_add)
                });
                if preview.guild_install && preview.guild_locked {
                    if dialog.guild.is_none() {
                        dialog.error =
                            Some("The link adds it only to a server you can't add apps to.".into());
                    }
                } else if dialog.guild.is_none() {
                    dialog.guild = preview
                        .guilds
                        .iter()
                        .find(|guild| guild.can_add)
                        .map(|guild| guild.id.clone());
                }
                dialog.preview = Some(preview);
            }
            Err(error) => dialog.error = Some(error),
        }
        vec![]
    }

    pub(super) fn choose_oauth_guild(&mut self, guild: String) -> Vec<Effect> {
        if let Some(dialog) = self.state.oauth.as_mut()
            && let Some(preview) = dialog.preview.as_ref()
            && !preview.guild_locked
            && preview
                .guilds
                .iter()
                .any(|found| found.id == guild && found.can_add)
        {
            dialog.guild = Some(guild);
        }
        vec![]
    }

    pub(super) fn authorize_oauth(&mut self) -> Vec<Effect> {
        let Some(dialog) = self
            .state
            .oauth
            .as_mut()
            .filter(|dialog| !dialog.authorizing && !dialog.done)
        else {
            return vec![];
        };
        let Some(preview) = dialog.preview.clone() else {
            return vec![];
        };
        if self.state.preview {
            return vec![];
        }
        if preview.guild_install && dialog.guild.is_none() {
            if !preview.guild_locked {
                dialog.error =
                    Some("Pick a server you manage first, or ask its admin to add it.".into());
            }
            return vec![];
        }
        dialog.authorizing = true;
        dialog.error = None;
        vec![Effect::Backend(Command::Discord(
            DiscordCommand::AuthorizeOAuth {
                query: preview.query.clone(),
                guild: dialog.guild.clone().filter(|_| preview.guild_install),
            },
        ))]
    }

    pub(super) fn oauth_authorized(
        &mut self,
        query: String,
        result: Result<String, String>,
    ) -> Vec<Effect> {
        let Some(dialog) = self
            .state
            .oauth
            .as_mut()
            .filter(|dialog| dialog.authorizing && dialog.query.as_ref() == Some(&query))
        else {
            return vec![];
        };
        dialog.authorizing = false;
        match result {
            Ok(url) if on_discord(&url) => {
                dialog.done = true;
                vec![]
            }
            Ok(url) if selixyyap_model::links::openable(&url) => {
                self.state.oauth = None;
                vec![Effect::OpenPage(url)]
            }
            Ok(url) => {
                dialog.done = true;
                dialog.next = Some(url);
                vec![]
            }
            Err(error) => {
                dialog.error = Some(error);
                vec![]
            }
        }
    }
}

#[cfg(feature = "discord")]
fn on_discord(url: &str) -> bool {
    selixyyap_discord::link::on_discord(url)
}

#[cfg(not(feature = "discord"))]
fn on_discord(_url: &str) -> bool {
    false
}
