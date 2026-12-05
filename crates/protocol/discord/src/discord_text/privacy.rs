use super::*;

pub(super) fn command(
    command: Command,
    discord: Result<&Discord, &str>,
    events: &UnboundedSender<Event>,
) -> Option<Command> {
    let Command::Discord(DiscordCommand::Privacy(change)) = command else {
        return Some(command);
    };
    match discord {
        Ok(discord) => {
            let (discord, events) = (discord.clone(), events.clone());
            tokio::spawn(async move {
                let result = discord.change_privacy(&change).await.map_err(|error| {
                    tracing::warn!(
                        error = format!("{error:#}"),
                        "could not change the privacy settings"
                    );
                    error.to_string()
                });
                let _ = events.send(Event::PrivacySet(result));
            });
        }
        Err(why) => {
            let _ = events.send(Event::PrivacySet(Err(why.into())));
        }
    }
    None
}
