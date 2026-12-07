use anyhow::Result;
use selixyyap_discord::service::Discord;
use selixyyap_model::{
    chat::{Command, DiscordCommand, Event, ServerSettingsPage},
    template::TemplateAction,
};
use tokio::sync::mpsc::UnboundedSender;

use super::parse::template;

pub(in crate::discord_text) async fn load(
    discord: &Discord,
    guild: &str,
) -> Result<ServerSettingsPage> {
    let list = discord.templates(guild).await?;
    Ok(ServerSettingsPage::Template(template(&list[0])))
}

pub(in crate::discord_text) async fn save(
    discord: &Discord,
    guild: &str,
    (code, name, about): (&str, &str, &str),
) -> Result<ServerSettingsPage> {
    let saved = discord.edit_template((guild, code), name, about).await?;
    Ok(ServerSettingsPage::Template(template(&saved)))
}

async fn act(discord: &Discord, guild: &str, action: TemplateAction) -> Result<ServerSettingsPage> {
    let left = match action {
        TemplateAction::Create { name, description } => {
            template(&discord.create_template(guild, &name, &description).await?)
        }
        TemplateAction::Sync(code) => template(&discord.sync_template(guild, &code).await?),
        TemplateAction::Delete(code) => {
            discord.delete_template(guild, &code).await?;
            None
        }
    };
    Ok(ServerSettingsPage::Template(left))
}

pub(in crate::discord_text) fn command(
    command: Command,
    discord: Result<&Discord, &str>,
    events: &UnboundedSender<Event>,
) -> Option<Command> {
    let Command::Discord(DiscordCommand::ServerTemplate { server, action }) = command else {
        return Some(command);
    };
    let events = events.clone();
    let guild = crate::discord::parse_server(&server).map(str::to_owned);
    match (discord.cloned(), guild) {
        (Ok(discord), Some(guild)) => {
            tokio::spawn(async move {
                let result = act(&discord, &guild, action).await.map_err(|error| {
                    tracing::warn!(
                        error = format!("{error:#}"),
                        "could not change the template"
                    );
                    error.to_string()
                });
                let _ = events.send(Event::ServerSettingsSaved { server, result });
            });
        }
        (discord, _) => {
            let why = discord.err().unwrap_or_default().to_owned();
            let result = Err(why);
            let _ = events.send(Event::ServerSettingsSaved { server, result });
        }
    }
    None
}
