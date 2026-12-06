use super::*;
use selixyyap_model::chat::{FavoriteGif, Gif, GifCategory};

const MAX_GIF_BYTES: usize = 8 * 1024 * 1024;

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
            DiscordCommand::GifCategories
            | DiscordCommand::Gifs(_)
            | DiscordCommand::GifSuggestions(_)
            | DiscordCommand::GifPicked { .. }
            | DiscordCommand::FavoriteGifs
            | DiscordCommand::SetFavoriteGifs(_)
            | DiscordCommand::SetFavoriteEmojis(_)
            | DiscordCommand::GifPicture { .. }
            | DiscordCommand::PrefetchFavorites(_),
            Ok(discord),
        ) => discord.clone(),
        (DiscordCommand::GifCategories, Err(why)) => {
            let _ = events.send(Event::GifCategories(Err(why.into())));
            return None;
        }
        (DiscordCommand::Gifs(query), Err(why)) => {
            let _ = events.send(Event::Gifs {
                query: query.clone(),
                result: Err(why.into()),
            });
            return None;
        }
        (DiscordCommand::FavoriteGifs, Err(why)) => {
            let _ = events.send(Event::FavoriteGifs(Err(why.into())));
            return None;
        }
        (
            DiscordCommand::GifSuggestions(_)
            | DiscordCommand::GifPicked { .. }
            | DiscordCommand::SetFavoriteGifs(_)
            | DiscordCommand::SetFavoriteEmojis(_)
            | DiscordCommand::GifPicture { .. }
            | DiscordCommand::PrefetchFavorites(_),
            Err(_),
        ) => return None,
        _ => return Some(Command::Discord(command)),
    };
    let events = events.clone();
    match command {
        DiscordCommand::GifCategories => {
            tokio::spawn(async move {
                let kept = tokio::task::spawn_blocking(selixyyap_discord::cache::gif_home_answer)
                    .await
                    .ok()
                    .flatten();
                if let Some(home) = &kept {
                    let (categories, preview) = kept_home(home);
                    let _ = events.send(Event::GifCategories(Ok((categories, preview))));
                    if selixyyap_discord::cache::gif_home_is_fresh(home.fetched) {
                        let urls = home.terms.iter().map(|term| term.src.clone()).collect();
                        keep_home_pictures(&discord, urls).await;
                        return;
                    }
                }
                match discord.gifs_trending().await {
                    Ok(trending) => {
                        let categories = trending
                            .categories
                            .iter()
                            .map(|category| GifCategory {
                                name: category.name.clone(),
                                src: category.src.clone(),
                            })
                            .collect();
                        let home = selixyyap_discord::cache::KeptHome {
                            fetched: now_ms(),
                            terms: trending
                                .categories
                                .iter()
                                .map(|category| selixyyap_discord::cache::KeptTerm {
                                    name: category.name.clone(),
                                    src: category.src.clone(),
                                })
                                .collect(),
                            preview: trending.preview.as_ref().map(kept_gif),
                        };
                        let _ = tokio::task::spawn_blocking(move || {
                            selixyyap_discord::cache::keep_gif_home_answer(&home);
                        })
                        .await;
                        let preview = trending.preview.map(gif);
                        let _ = events.send(Event::GifCategories(Ok((categories, preview))));
                        let urls = trending
                            .categories
                            .into_iter()
                            .map(|category| category.src)
                            .collect();
                        keep_home_pictures(&discord, urls).await;
                    }
                    Err(error) if kept.is_some() => {
                        tracing::debug!(%error, "could not refresh the GIF picker's home");
                    }
                    Err(error) => {
                        let _ = events.send(Event::GifCategories(Err(format!(
                            "Couldn't load GIFs: {error}"
                        ))));
                    }
                }
            });
        }
        DiscordCommand::Gifs(query) => {
            tokio::spawn(async move {
                let found = match &query {
                    Some(query) => discord.gifs_search(query).await,
                    None => discord.gifs_trending_gifs().await,
                };
                let result = found
                    .map(|gifs| gifs.into_iter().map(gif).collect())
                    .map_err(|error| format!("Couldn't load GIFs: {error}"));
                let _ = events.send(Event::Gifs { query, result });
            });
        }
        DiscordCommand::GifSuggestions(query) => {
            tokio::spawn(async move {
                match discord.gifs_suggest(&query, 5).await {
                    Ok(terms) => {
                        let _ = events.send(Event::GifSuggestions { query, terms });
                    }
                    Err(error) => tracing::debug!(%error, "could not suggest GIF searches"),
                }
            });
        }
        DiscordCommand::GifPicked { id, query } => {
            tokio::spawn(async move {
                if let Err(error) = discord.gif_select(&id, &query).await {
                    tracing::debug!(%error, "could not report the GIF picked");
                }
            });
        }
        DiscordCommand::FavoriteGifs => {
            tokio::spawn(async move {
                if let Some(kept) = discord.kept_favorite_gifs().await {
                    let kept = kept.into_iter().map(favorite).collect();
                    let _ = events.send(Event::KeptFavoriteGifs(kept));
                }
                let result = match discord.favorite_gifs_and_emojis().await {
                    Ok((favorites, emojis)) => {
                        let _ = events.send(Event::DiscordEmojis(super::account::emojis(emojis)));
                        Ok(favorites.into_iter().map(favorite).collect())
                    }
                    Err(error) => Err(format!("Couldn't load your favourite GIFs: {error}")),
                };
                let _ = events.send(Event::FavoriteGifs(result));
            });
        }
        DiscordCommand::SetFavoriteGifs(favorites) => {
            tokio::spawn(async move {
                let kept: Vec<selixyyap_discord::gifs::Favorite> = favorites
                    .into_iter()
                    .map(|favorite| selixyyap_discord::gifs::Favorite {
                        url: favorite.url,
                        src: favorite.src,
                        video: favorite.video,
                        width: favorite.width,
                        height: favorite.height,
                        order: favorite.order,
                    })
                    .collect();
                if let Err(error) = discord.set_favorite_gifs(&kept).await {
                    let _ = events.send(Event::Error(format!(
                        "Couldn't save your favourite GIFs: {error}"
                    )));
                }
            });
        }
        DiscordCommand::SetFavoriteEmojis(favorites) => {
            tokio::spawn(async move {
                if let Err(error) = discord.set_favorite_emojis(&favorites).await {
                    let _ = events.send(Event::Error(format!(
                        "Couldn't save your favourite emoji: {error}"
                    )));
                }
            });
        }
        DiscordCommand::PrefetchFavorites(urls) => {
            tokio::spawn(async move {
                let Ok((urls, room)) = tokio::task::spawn_blocking(move || {
                    selixyyap_discord::cache::retain_gif_thumbnails(&urls);
                    (urls, selixyyap_discord::cache::gif_room())
                })
                .await
                else {
                    return;
                };
                let favorites = urls.len();
                let tenor = urls
                    .iter()
                    .filter(|url| selixyyap_discord::gifs::small_video(url).is_some())
                    .count();
                let ahead = Arc::new(std::sync::Mutex::new(FetchedAhead::default()));
                let turns = Arc::new(tokio::sync::Semaphore::new(FETCHES_AHEAD));
                for url in urls {
                    let Ok(turn) = turns.clone().acquire_owned().await else {
                        return;
                    };
                    let (bytes, limited) = {
                        let ahead = ahead
                            .lock()
                            .unwrap_or_else(|poisoned| poisoned.into_inner());
                        (ahead.bytes, ahead.rate_limited > 0)
                    };
                    if bytes >= room || limited {
                        break;
                    }
                    let discord = discord.clone();
                    let ahead = ahead.clone();
                    tokio::spawn(async move {
                        let _turn = turn;
                        let fetched = fetch_favorite_ahead(&discord, &url).await;
                        ahead
                            .lock()
                            .unwrap_or_else(|poisoned| poisoned.into_inner())
                            .count(fetched);
                    });
                }
                let _ = turns.acquire_many(FETCHES_AHEAD as u32).await;
                let ahead = ahead
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                tracing::info!(
                    favorites,
                    tenor,
                    already_kept = ahead.already_kept,
                    skipped = ahead.skipped,
                    fetched = ahead.fetched,
                    megabytes = ahead.bytes / 1_000_000,
                    left_for_tiles = ahead.left_for_tiles,
                    gone = ahead.gone,
                    failed = ahead.failed,
                    rate_limited = ahead.rate_limited,
                    "fetched favourite GIFs ahead"
                );
            });
        }
        DiscordCommand::GifPicture {
            url,
            width,
            height,
            favorite,
        } => {
            tokio::spawn(async move {
                let picture = if favorite {
                    favorite_picture(&discord, &url, width, height).await
                } else {
                    picture(&discord, &url, width, height).await
                };
                let _ = events.send(Event::GifPicture {
                    url,
                    picture: picture.map(Arc::new),
                });
            });
        }
        _ => {}
    }
    None
}

async fn picture(discord: &Discord, url: &str, width: u32, height: u32) -> Option<Picture> {
    let lookup = url.to_owned();
    let kept = tokio::task::spawn_blocking(move || selixyyap_discord::cache::kept_gif_home(&lookup))
        .await
        .ok()
        .flatten();
    if let Some(kept) = kept {
        return tokio::task::spawn_blocking(move || {
            selixyyap_model::chat::decode_picture_at(&kept, width, height)
        })
        .await
        .ok()
        .flatten();
    }
    match discord.download(url, MAX_GIF_BYTES).await {
        Ok(data) => {
            tokio::task::spawn_blocking(move || selixyyap_model::chat::decode_picture(&data, width, height))
                .await
                .ok()
                .flatten()
        }
        Err(error) => {
            tracing::debug!(%error, %url, "could not download a GIF");
            None
        }
    }
}

async fn favorite_picture(
    discord: &Discord,
    url: &str,
    width: u32,
    height: u32,
) -> Option<Picture> {
    let lookup = url.to_owned();
    let kept = tokio::task::spawn_blocking(move || {
        selixyyap_discord::cache::kept_gif(&lookup)
            .map(|kept| selixyyap_model::chat::decode_picture_at(&kept, width, height))
    })
    .await
    .ok()?;
    if let Some(picture) = kept {
        return picture;
    }
    let made = make_thumbnail(discord, url, width).await?;
    tokio::task::spawn_blocking(move || selixyyap_model::chat::decode_picture_at(&made, width, height))
        .await
        .ok()?
}

const MAX_FAVORITE_BYTES: u64 = 40 * 1024 * 1024;
const KEPT_AS_IS: u64 = 256 * 1024;
const KEPT_UNMADE: u64 = 8 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NoDownload {
    TooLarge,
    RateLimited,
    Gone,
    Failed,
}

impl NoDownload {
    fn of(error: &anyhow::Error) -> Self {
        use selixyyap_discord::api::{Refused, TooLarge};
        let refused = error.downcast_ref::<Refused>();
        if error.is::<TooLarge>() {
            Self::TooLarge
        } else if refused.is_some_and(Refused::rate_limited) {
            Self::RateLimited
        } else if refused.is_some_and(Refused::gone) {
            Self::Gone
        } else {
            Self::Failed
        }
    }
}

async fn download_gif(
    discord: &Discord,
    url: &str,
    video_limit: u64,
    limit: u64,
) -> Result<PathBuf, NoDownload> {
    use std::io::Seek;
    let target = url.to_owned();
    let (download, mut file) =
        tokio::task::spawn_blocking(move || selixyyap_discord::cache::gif_download(&target))
            .await
            .ok()
            .flatten()
            .ok_or(NoDownload::Failed)?;
    let video = selixyyap_discord::gifs::small_video(url).map(|video| (video, video_limit));
    let mut end = NoDownload::Failed;
    for (source, limit) in video.into_iter().chain([(url.to_owned(), limit)]) {
        if file.set_len(0).and_then(|()| file.rewind()).is_err() {
            break;
        }
        match discord.download_into(&source, &mut file, limit).await {
            Ok(_) => return Ok(download),
            Err(error) => {
                tracing::debug!(%error, %source, "could not download a GIF");
                end = NoDownload::of(&error);
                if end == NoDownload::RateLimited {
                    break;
                }
            }
        }
    }
    drop(file);
    let _ = std::fs::remove_file(&download);
    Err(end)
}

async fn make_thumbnail(discord: &Discord, url: &str, width: u32) -> Option<PathBuf> {
    let download = download_gif(discord, url, MAX_FAVORITE_BYTES, MAX_FAVORITE_BYTES)
        .await
        .ok()?;
    let url = url.to_owned();
    tokio::task::spawn_blocking(move || {
        let made = thumbnail(&url, &download, width);
        let _ = std::fs::remove_file(&download);
        made
    })
    .await
    .ok()?
}

const FETCHES_AHEAD: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ahead {
    AlreadyKept,
    Skipped,
    Fetched(u64),
    LeftForTile,
    Gone,
    RateLimited,
    Failed,
}

#[derive(Default)]
struct FetchedAhead {
    already_kept: usize,
    skipped: usize,
    fetched: usize,
    bytes: u64,
    left_for_tiles: usize,
    gone: usize,
    rate_limited: usize,
    failed: usize,
}

impl FetchedAhead {
    fn count(&mut self, ahead: Ahead) {
        match ahead {
            Ahead::AlreadyKept => self.already_kept += 1,
            Ahead::Skipped => self.skipped += 1,
            Ahead::Fetched(size) => {
                self.fetched += 1;
                self.bytes += size;
            }
            Ahead::LeftForTile => self.left_for_tiles += 1,
            Ahead::Gone => self.gone += 1,
            Ahead::RateLimited => self.rate_limited += 1,
            Ahead::Failed => self.failed += 1,
        }
    }
}

fn names_video(url: &str) -> bool {
    let path = url.split(['?', '#']).next().unwrap_or_default();
    path.ends_with(".mp4") || path.ends_with(".webm")
}

async fn fetch_favorite_ahead(discord: &Discord, url: &str) -> Ahead {
    use selixyyap_discord::cache::{gif_ahead_skipped, has_gif, skip_gif_ahead};
    let known = url.to_owned();
    let found = tokio::task::spawn_blocking(move || {
        if has_gif(&known) {
            Some(Ahead::AlreadyKept)
        } else {
            gif_ahead_skipped(&known).then_some(Ahead::Skipped)
        }
    })
    .await;
    if let Ok(Some(found)) = found {
        return found;
    }
    let limit = if names_video(url) {
        KEPT_UNMADE
    } else {
        KEPT_AS_IS
    };
    let download = match download_gif(discord, url, KEPT_UNMADE, limit).await {
        Ok(download) => download,
        Err(NoDownload::TooLarge) => {
            skip_gif_ahead(url);
            return Ahead::LeftForTile;
        }
        Err(NoDownload::Gone) => {
            skip_gif_ahead(url);
            return Ahead::Gone;
        }
        Err(NoDownload::RateLimited) => return Ahead::RateLimited,
        Err(NoDownload::Failed) => return Ahead::Failed,
    };
    let url = url.to_owned();
    tokio::task::spawn_blocking(move || {
        let ahead = match std::fs::metadata(&download).map(|file| file.len()) {
            Ok(size) if !is_own_thumbnail(&download, size) => {
                skip_gif_ahead(&url);
                Ahead::LeftForTile
            }
            Ok(size) => selixyyap_discord::cache::keep_gif(
                &url,
                selixyyap_discord::cache::KeptGif::File(&download),
            )
            .map_or(Ahead::Failed, |_| Ahead::Fetched(size)),
            Err(_) => Ahead::Failed,
        };
        let _ = std::fs::remove_file(&download);
        ahead
    })
    .await
    .unwrap_or(Ahead::Failed)
}

fn is_own_thumbnail(file: &std::path::Path, size: u64) -> bool {
    let mut start = [0; 8];
    size <= KEPT_AS_IS
        || std::fs::File::open(file)
            .and_then(|mut opened| std::io::Read::read_exact(&mut opened, &mut start))
            .is_ok_and(|()| selixyyap_playback::video::is_video(&start))
}

async fn keep_home_pictures(discord: &Discord, mut urls: Vec<String>) {
    urls.retain(|url| !url.is_empty());
    urls.sort_unstable();
    urls.dedup();
    let Ok(urls) = tokio::task::spawn_blocking(move || {
        selixyyap_discord::cache::retain_gif_home(&urls);
        urls
    })
    .await
    else {
        return;
    };
    let turns = Arc::new(tokio::sync::Semaphore::new(4));
    for url in urls {
        let Ok(turn) = turns.clone().acquire_owned().await else {
            return;
        };
        let discord = discord.clone();
        tokio::spawn(async move {
            let _turn = turn;
            keep_home_picture(&discord, &url).await;
        });
    }
}

fn kept_home(home: &selixyyap_discord::cache::KeptHome) -> (Vec<GifCategory>, Option<Gif>) {
    let categories = home
        .terms
        .iter()
        .map(|term| GifCategory {
            name: term.name.clone(),
            src: term.src.clone(),
        })
        .collect();
    let preview = home.preview.as_ref().map(|kept| Gif {
        id: kept.id.clone(),
        url: kept.url.clone(),
        src: kept.src.clone(),
        gif_src: kept.gif_src.clone(),
        width: kept.width,
        height: kept.height,
    });
    (categories, preview)
}

fn kept_gif(gif: &selixyyap_discord::gifs::Gif) -> selixyyap_discord::cache::KeptHomeGif {
    selixyyap_discord::cache::KeptHomeGif {
        id: gif.id.clone(),
        url: gif.url.clone(),
        src: gif.src.clone(),
        gif_src: gif.gif_src.clone(),
        width: gif.width,
        height: gif.height,
    }
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|since| since.as_millis() as u64)
        .unwrap_or_default()
}

async fn keep_home_picture(discord: &Discord, url: &str) -> Option<()> {
    let known = url.to_owned();
    let kept = tokio::task::spawn_blocking(move || selixyyap_discord::cache::kept_gif_home(&known))
        .await
        .ok()?;
    if kept.is_some() {
        return None;
    }
    let limit = MAX_GIF_BYTES as u64;
    let download = download_gif(discord, url, limit, limit).await.ok()?;
    let url = url.to_owned();
    tokio::task::spawn_blocking(move || {
        let kept = selixyyap_discord::cache::keep_gif_home(&url, &download);
        let _ = std::fs::remove_file(&download);
        kept.map(|_| ())
    })
    .await
    .ok()?
}

fn thumbnail(url: &str, download: &std::path::Path, width: u32) -> Option<PathBuf> {
    use selixyyap_discord::cache::{KeptGif, keep_gif};
    let size = std::fs::metadata(download).ok()?.len();
    if is_own_thumbnail(download, size) {
        return keep_gif(url, KeptGif::File(download));
    }
    let made = selixyyap_model::chat::decode_picture_at(download, width, width.saturating_mul(4))
        .and_then(|picture| selixyyap_playback::clip::thumbnail(&picture));
    match made {
        Some(webm) => keep_gif(url, KeptGif::Bytes(&webm)),
        None if size <= KEPT_UNMADE => keep_gif(url, KeptGif::File(download)),
        None => None,
    }
}

pub fn favorite_gif(attachment: &selixyyap_discord::message::Attachment) -> Option<Gif> {
    let moves = attachment.animated
        || attachment.link_url.is_some()
        || attachment.name.to_lowercase().ends_with(".gif");
    if !attachment.image || !moves {
        return None;
    }
    let (width, height) = attachment.dimensions.unwrap_or_default();
    let url = attachment.link_url.as_deref().unwrap_or(&attachment.url);
    Some(Gif {
        id: None,
        url: favorite_key(url),
        src: favorite_key(&attachment.url),
        gif_src: String::new(),
        width,
        height,
    })
}

fn favorite_key(url: &str) -> String {
    let attached = url
        .split_once("://")
        .and_then(|(_, rest)| rest.split_once('/'))
        .is_some_and(|(host, path)| {
            ["cdn.discordapp.com", "media.discordapp.net"]
                .iter()
                .any(|known| discord_host(host, known))
                && ["attachments/", "ephemeral-attachments/"]
                    .iter()
                    .any(|kept| path.starts_with(kept))
        });
    let Some((path, query)) = url.split_once('?').filter(|_| attached) else {
        return url.to_owned();
    };
    let kept: Vec<&str> = query
        .split('&')
        .filter(|pair| !matches!(pair.split('=').next(), Some("" | "ex" | "is" | "hm")))
        .collect();
    if kept.is_empty() {
        path.to_owned()
    } else {
        format!("{path}?{}", kept.join("&"))
    }
}

fn discord_host(host: &str, known: &str) -> bool {
    if host == known
        || host
            .strip_suffix(known)
            .is_some_and(|start| start.ends_with('.'))
    {
        return true;
    }
    let (Some((label, domain)), Some((known_label, known_domain))) =
        (host.split_once('.'), known.split_once('.'))
    else {
        return false;
    };
    domain == known_domain
        && label
            .strip_prefix(known_label)
            .and_then(|rest| rest.strip_prefix('-'))
            .is_some_and(|rest| !rest.is_empty())
}

pub(super) fn favorites(favorites: &[selixyyap_discord::gifs::Favorite]) -> Vec<FavoriteGif> {
    favorites.iter().cloned().map(favorite).collect()
}

fn gif(gif: selixyyap_discord::gifs::Gif) -> Gif {
    Gif {
        id: gif.id,
        url: gif.url,
        src: gif.src,
        gif_src: gif.gif_src,
        width: gif.width,
        height: gif.height,
    }
}

fn favorite(favorite: selixyyap_discord::gifs::Favorite) -> FavoriteGif {
    FavoriteGif {
        url: favorite.url,
        src: favorite.src,
        video: favorite.video,
        width: favorite.width,
        height: favorite.height,
        order: favorite.order,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn noisy_gif(frames: u32) -> Vec<u8> {
        let mut seed = 7u32;
        let mut data = Vec::new();
        {
            let mut encoder = image::codecs::gif::GifEncoder::new(&mut data);
            for _ in 0..frames {
                let picture = image::RgbaImage::from_fn(64, 48, |_, _| {
                    seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    let [r, g, b, _] = seed.to_le_bytes();
                    image::Rgba([r, g, b, 255])
                });
                encoder
                    .encode_frame(image::Frame::from_parts(
                        picture,
                        0,
                        0,
                        image::Delay::from_numer_denom_ms(80, 1),
                    ))
                    .unwrap();
            }
        }
        data
    }

    #[test]
    fn stars_moving_pictures_by_the_address_discords_client_keeps_them_by() {
        let link = "https://static.klipy.com/ii/wave.webp";
        let message = selixyyap_discord::message::parse(&serde_json::json!({
            "id": "1", "channel_id": "2", "content": link,
            "author": {"id": "3", "username": "alice"},
            "timestamp": "2026-10-15T10:00:00+00:00",
            "attachments": [
                {"id": "4", "filename": "spin.webp", "size": 1000, "width": 220, "height": 220,
                 "url": "https://cdn.discordapp.com/attachments/2/4/spin.webp?ex=1&is=2&hm=3&",
                 "proxy_url": "https://media.discordapp.net/attachments/2/4/spin.webp?ex=1&is=2&hm=3&",
                 "content_type": "image/webp", "flags": 32},
                {"id": "5", "filename": "still.png", "size": 1000, "width": 64, "height": 64,
                 "url": "https://cdn.discordapp.com/attachments/2/5/still.png",
                 "proxy_url": "https://media.discordapp.net/attachments/2/5/still.png",
                 "content_type": "image/png"},
            ],
            "embeds": [{
                "type": "image", "url": link,
                "thumbnail": {
                    "url": link,
                    "proxy_url": "https://images-ext-1.discordapp.net/external/x/https/static.klipy.com/ii/wave.webp",
                    "width": 220, "height": 165, "content_type": "image/webp",
                    "placeholder": "", "placeholder_version": 1, "flags": 32,
                },
            }],
        }))
        .unwrap();
        let stars: Vec<_> = message
            .attachments
            .iter()
            .map(|attachment| favorite_gif(attachment).map(|gif| gif.url))
            .collect();
        assert_eq!(
            stars,
            [
                Some("https://cdn.discordapp.com/attachments/2/4/spin.webp".to_owned()),
                None,
                Some(link.to_owned()),
            ]
        );
        let linked = favorite_gif(&message.attachments[2]).unwrap();
        assert!(
            linked
                .src
                .starts_with("https://images-ext-1.discordapp.net/external/")
        );
        assert_eq!((linked.width, linked.height), (220, 165));

        assert_eq!(
            favorite_key(
                "https://media.discordapp.net/ephemeral-attachments/1/2/a.gif?ex=1&width=40"
            ),
            "https://media.discordapp.net/ephemeral-attachments/1/2/a.gif?width=40"
        );
        assert_eq!(
            favorite_key("https://cdn-2.discordapp.com/attachments/1/2/a.gif?hm=3"),
            "https://cdn-2.discordapp.com/attachments/1/2/a.gif"
        );
        for kept in [
            "https://example.com/attachments/a.gif?ex=1",
            "https://cdn.discordapp.com/emojis/1.gif?ex=1",
            "https://notcdn.discordapp.com/attachments/1/2/a.gif?ex=1",
        ] {
            assert_eq!(favorite_key(kept), kept);
        }
    }

    #[test]
    fn keeps_a_favourites_thumbnail_as_vp9_unless_small() {
        selixyyap_playback::moving::register_moving_pictures();
        let directory = tempfile::tempdir().unwrap();
        selixyyap_discord::cache::keep_in(directory.path().join("discord-account.json"));
        let download = |url: &str, data: &[u8]| {
            let (path, mut file) = selixyyap_discord::cache::gif_download(url).unwrap();
            std::io::Write::write_all(&mut file, data).unwrap();
            path
        };

        let large = noisy_gif(100);
        assert!(large.len() as u64 > KEPT_AS_IS);
        let url = "https://media.tenor.com/abc/large.gif";
        let kept = thumbnail(url, &download(url, &large), 32).unwrap();
        assert_eq!(selixyyap_discord::cache::kept_gif(url), Some(kept.clone()));
        let webm = std::fs::read(&kept).unwrap();
        assert!(selixyyap_playback::video::is_video(&webm) && webm.len() < large.len() / 4);
        let picture = selixyyap_model::chat::decode_picture_at(&kept, 32, 128).unwrap();
        assert_eq!((picture.width, picture.height), (32, 24));
        assert_eq!(picture.animation.as_ref().unwrap().delays, [80; 100]);
        assert_eq!(picture.frames().count(), 100);

        let small = noisy_gif(2);
        assert!(small.len() as u64 <= KEPT_AS_IS);
        let url = "https://media.tenor.com/abc/small.gif";
        let kept = thumbnail(url, &download(url, &small), 32).unwrap();
        assert_eq!(std::fs::read(kept).unwrap(), small);

        let (mp4, mut file) = selixyyap_discord::cache::gif_download("video").unwrap();
        let start = [0, 0, 0, 24, b'f', b't', b'y', b'p'];
        std::io::Write::write_all(&mut file, &start).unwrap();
        assert!(is_own_thumbnail(&mp4, KEPT_AS_IS + 1));
        let large_file = download("large", &large);
        assert!(!is_own_thumbnail(&large_file, large.len() as u64));
        assert!(is_own_thumbnail(&large_file, KEPT_AS_IS));
    }

    #[test]
    fn tells_why_a_download_gave_up() {
        use selixyyap_discord::api::TooLarge;
        assert_eq!(NoDownload::of(&TooLarge.into()), NoDownload::TooLarge);
        assert_eq!(NoDownload::of(&anyhow::anyhow!("gone")), NoDownload::Failed);
    }

    #[test]
    fn knows_a_video_by_its_address() {
        assert!(names_video(
            "https://images-ext-1.discordapp.net/external/a/https/media.tenor.com/b/c.mp4"
        ));
        assert!(names_video(
            "https://media.discordapp.net/a/b.webm?ex=1&is=2"
        ));
        assert!(!names_video(
            "https://media.discordapp.net/a/b.gif?name=c.mp4"
        ));
        assert!(!names_video("https://static.klipy.com/a.webp"));
    }

    #[test]
    fn counts_what_a_start_fetched_ahead() {
        let mut ahead = FetchedAhead::default();
        ahead.count(Ahead::Fetched(10));
        ahead.count(Ahead::Fetched(5));
        ahead.count(Ahead::LeftForTile);
        ahead.count(Ahead::AlreadyKept);
        ahead.count(Ahead::Skipped);
        ahead.count(Ahead::Gone);
        ahead.count(Ahead::RateLimited);
        ahead.count(Ahead::Failed);
        assert_eq!((ahead.fetched, ahead.bytes), (2, 15));
        assert_eq!((ahead.skipped, ahead.gone), (1, 1));
        assert_eq!(
            (
                ahead.already_kept,
                ahead.left_for_tiles,
                ahead.rate_limited,
                ahead.failed
            ),
            (1, 1, 1, 1)
        );
    }
}
