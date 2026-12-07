use selixyyap_discord::service::Discord;
use selixyyap_model::{
    boost::BoostOffer,
    chat::{Command, DiscordCommand, Event},
    gift::GiftOffer,
};
use tokio::sync::mpsc::UnboundedSender;

use super::{gift::gift_offer, offer::offer};

async fn read(discord: &Discord) -> Result<BoostOffer, String> {
    let sources = discord.boost_sources().await.map_err(|error| {
        tracing::warn!(
            error = format!("{error:#}"),
            "could not fetch the boost offer"
        );
        error.to_string()
    })?;
    offer(
        &sources.slots,
        &sources.subscription,
        &sources.plans,
        sources.premium,
    )
    .ok_or_else(|| "Discord sent no boost price.".to_owned())
}

async fn read_gift(discord: &Discord) -> Result<GiftOffer, String> {
    let sources = discord
        .gift_sources(selixyyap_i18n::i18n::language().code())
        .await
        .map_err(|error| {
            tracing::warn!(
                error = format!("{error:#}"),
                "could not fetch the gift prices"
            );
            error.to_string()
        })?;
    gift_offer(&sources).ok_or_else(|| "Discord sent no gift price.".to_owned())
}

async fn answer(wanted: DiscordCommand, discord: Result<Discord, String>) -> Event {
    if matches!(wanted, DiscordCommand::GiftOffer) {
        Event::GiftOfferLoaded(match discord {
            Ok(discord) => read_gift(&discord).await,
            Err(why) => Err(why),
        })
    } else {
        Event::BoostOfferLoaded(match discord {
            Ok(discord) => read(&discord).await,
            Err(why) => Err(why),
        })
    }
}

pub(in crate::discord_text) fn command(
    command: Command,
    discord: Result<&Discord, &str>,
    events: &UnboundedSender<Event>,
) -> Option<Command> {
    let wanted = match command {
        Command::Discord(wanted @ (DiscordCommand::BoostOffer | DiscordCommand::GiftOffer)) => {
            wanted
        }
        other => return Some(other),
    };
    let discord = discord.cloned().map_err(str::to_owned);
    let events = events.clone();
    tokio::spawn(async move {
        let _ = events.send(answer(wanted, discord).await);
    });
    None
}
