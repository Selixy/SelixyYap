use super::{
    render::{hits_in, sent_id},
    *,
};
use selixyyap_model::chat::SearchHit;

pub(super) fn command(
    command: Command,
    discord: Result<&Discord, &str>,
    events: &UnboundedSender<Event>,
) -> Option<Command> {
    if let Command::Discord(DiscordCommand::DeleteMention { item }) = &command {
        delete(item, discord);
        return None;
    }
    if !matches!(command, Command::Discord(DiscordCommand::RecentMentions)) {
        return Some(command);
    }
    match discord {
        Ok(discord) => {
            let (discord, events) = (discord.clone(), events.clone());
            tokio::spawn(async move {
                let result = match discord.recent_mentions().await {
                    Ok(found) => Ok(hits(&discord, found)),
                    Err(error) => {
                        tracing::warn!(error = format!("{error:#}"), "could not list mentions");
                        Err(error.to_string())
                    }
                };
                let _ = events.send(Event::Mentions { result });
            });
        }
        Err(why) => {
            let _ = events.send(Event::Mentions {
                result: Err(why.into()),
            });
        }
    }
    None
}

fn delete(item: &str, discord: Result<&Discord, &str>) {
    let (Ok(discord), Some(id)) = (discord, sent_id(item)) else {
        return;
    };
    let (discord, id) = (discord.clone(), id.to_owned());
    tokio::spawn(async move {
        if let Err(error) = discord.delete_mention(&id).await {
            tracing::warn!(error = format!("{error:#}"), "could not remove the mention");
        }
    });
}

fn hits(discord: &Discord, found: Vec<(String, Message)>) -> Vec<SearchHit> {
    let mut by_guild: BTreeMap<String, Vec<Message>> = BTreeMap::new();
    for (guild, message) in found {
        by_guild.entry(guild).or_default().push(message);
    }
    let mut hits: Vec<SearchHit> = by_guild
        .iter()
        .flat_map(|(guild, messages)| hits_in(discord, guild, messages))
        .collect();
    hits.sort_by_key(|hit| std::cmp::Reverse(hit.message.item.parse::<u64>().unwrap_or_default()));
    hits
}
