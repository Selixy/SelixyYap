use super::*;
use selixyyap_model::chat::{Sticker, StickerCollection};

const MAX_STICKER_BYTES: usize = 4 * 1024 * 1024;

pub(super) fn command(
    command: Command,
    discord: Result<&Discord, &str>,
    events: &UnboundedSender<Event>,
) -> Option<Command> {
    let Command::Discord(command) = command else {
        return Some(command);
    };
    let discord = match (&command, discord) {
        (
            DiscordCommand::StickerPacks
            | DiscordCommand::StickerPicture { .. }
            | DiscordCommand::SendSticker { .. },
            Ok(discord),
        ) => discord.clone(),
        (DiscordCommand::StickerPacks, Err(why)) => {
            let _ = events.send(Event::StickerPacks(Err(why.into())));
            return None;
        }
        (DiscordCommand::SendSticker { room, .. }, Err(why)) => {
            let _ = events.send(Event::StickerSent {
                room: room.clone(),
                result: Err(why.into()),
            });
            return None;
        }
        (DiscordCommand::StickerPicture { .. }, Err(_)) => return None,
        _ => return Some(Command::Discord(command)),
    };
    let events = events.clone();
    match command {
        DiscordCommand::StickerPacks => {
            tokio::spawn(async move {
                let mut ask = true;
                if let Some(kept) = discord.kept_sticker_packs().await {
                    ask = !selixyyap_discord::cache::sticker_packs_are_fresh(kept.fetched);
                    let _ = events.send(Event::KeptStickerPacks(
                        kept.packs.into_iter().map(collection).collect(),
                    ));
                }
                if !ask {
                    return;
                }
                let result = discord
                    .sticker_packs()
                    .await
                    .map(|packs| packs.into_iter().map(collection).collect())
                    .map_err(|error| format!("Couldn't load the stickers: {error}"));
                let _ = events.send(Event::StickerPacks(result));
            });
        }
        DiscordCommand::StickerPicture { url } => {
            tokio::spawn(async move {
                let picture = sticker_picture(&discord, &url).await;
                let _ = events.send(Event::StickerPicture {
                    url,
                    picture: picture.map(Arc::new),
                });
            });
        }
        DiscordCommand::SendSticker { room, id } => {
            tokio::spawn(async move {
                let result = match discord::parse_room(&room) {
                    Some((guild, channel)) => discord
                        .send_sticker(guild, channel, &id)
                        .await
                        .map_err(|error| format!("Couldn't send the sticker: {error}")),
                    None => Err("Stickers aren't on Matrix.".into()),
                };
                let _ = events.send(Event::StickerSent { room, result });
            });
        }
        _ => {}
    }
    None
}

fn sticker(sticker: selixyyap_discord::stickers::Sticker) -> Sticker {
    Sticker {
        picture: sticker.picture(),
        id: sticker.id,
        name: sticker.name,
        format: sticker.format,
        usable: true,
    }
}

fn collection(collection: selixyyap_discord::stickers::Collection) -> StickerCollection {
    StickerCollection {
        id: collection.id,
        name: collection.name,
        stickers: collection.stickers.into_iter().map(sticker).collect(),
    }
}

async fn sticker_picture(discord: &Discord, url: &str) -> Option<Picture> {
    let data = match discord.download(url, MAX_STICKER_BYTES).await {
        Ok(data) => data,
        Err(error) => {
            tracing::debug!(%error, %url, "could not download a sticker");
            return None;
        }
    };
    let lottie = selixyyap_discord::ready::lottie_sticker(url);
    let size = selixyyap_discord::stickers::TILE_SIZE;
    tokio::task::spawn_blocking(move || {
        if lottie {
            selixyyap_playback::moving::decode_lottie(&data, size, size)
        } else {
            selixyyap_model::chat::decode_picture(&data, size, size)
        }
    })
    .await
    .ok()
    .flatten()
}
