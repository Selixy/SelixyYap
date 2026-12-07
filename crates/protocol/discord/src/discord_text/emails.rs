use super::*;

pub(super) fn command(
    command: Command,
    discord: Result<&Discord, &str>,
    events: &UnboundedSender<Event>,
) -> Option<Command> {
    let changes = match command {
        Command::Discord(DiscordCommand::ReadEmails) => Vec::new(),
        Command::Discord(DiscordCommand::SetEmails(changes)) => changes,
        other => return Some(other),
    };
    if let Ok(discord) = discord {
        tokio::spawn(exchange(discord.clone(), changes, events.clone()));
    }
    None
}

async fn exchange(discord: Discord, changes: Vec<(String, bool)>, events: UnboundedSender<Event>) {
    let mut answer = if changes.is_empty() {
        discord.email_settings().await
    } else {
        discord.set_email_settings(&changes).await
    };
    if let Err(error) = &answer {
        tracing::warn!(
            error = format!("{error:#}"),
            "could not reach the email settings"
        );
        if !changes.is_empty() {
            answer = discord.email_settings().await;
        }
    }
    if let Ok(categories) = answer {
        let _ = events.send(Event::EmailsRead(categories));
    }
}
