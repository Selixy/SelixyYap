use serde_json::Value;

use crate::message::{Attachment, Shown, VIEW_HEIGHT, VIEW_WIDTH, date, iso_ms, scaled_url};

const THUMBNAIL_SIZE: u64 = 160;

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Embed {
    pub color: Option<u32>,
    pub provider: Option<String>,
    pub author: Option<String>,
    pub title: Option<String>,
    pub url: Option<String>,
    pub description: Option<String>,
    pub fields: Vec<Field>,
    pub footer: Option<String>,
    pub video: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Field {
    pub name: String,
    pub value: String,
    pub inline: bool,
}

fn text(value: &Value) -> Option<String> {
    value
        .as_str()
        .filter(|text| !text.trim().is_empty())
        .map(str::to_owned)
}

const EMBED_WIDTH: u64 = 360;
const EMBED_HEIGHT: u64 = 270;

fn picture(value: &Value, shown: Shown, thumbnail: bool) -> Option<Attachment> {
    let proxy = value["proxy_url"].as_str()?;
    let side = |name: &str| u32::try_from(value[name].as_u64()?).ok();
    let dimensions = side("width").zip(side("height"));
    let (width, height) = if thumbnail {
        (THUMBNAIL_SIZE, THUMBNAIL_SIZE)
    } else {
        (EMBED_WIDTH, EMBED_HEIGHT)
    };
    let animated = !matches!(shown, Shown::Poster(_));
    let preview_url = scaled_url(value, width, height, animated)?;
    let name = file_name(value["url"].as_str().unwrap_or(proxy)).unwrap_or("image");
    Some(Attachment {
        id: None,
        name: name.to_owned(),
        size: None,
        url: proxy.into(),
        image: !matches!(shown, Shown::Poster(_)),
        dimensions,
        preview_url: Some(preview_url),
        view_url: scaled_url(value, VIEW_WIDTH, VIEW_HEIGHT, animated),
        still_url: None,
        video_url: None,
        link_url: None,
        animated: crate::message::animated(value),
        shown,
        spoiler: false,
        description: None,
    })
}

fn gif(picture: &mut Attachment, embed: &Value) {
    picture.link_url = embed["url"].as_str().map(Into::into);
    picture.animated = true;
    let video = &embed["video"];
    if let Some(proxy) = video["proxy_url"].as_str() {
        picture.still_url = picture.preview_url.replace(proxy.to_owned());
        picture.view_url = Some(proxy.to_owned());
        picture.url = proxy.into();
        if let Some(name) = file_name(video["url"].as_str().unwrap_or(proxy)) {
            name.clone_into(&mut picture.name);
        }
    }
}

pub(crate) fn file_name(url: &str) -> Option<&str> {
    url.split(['?', '#'])
        .next()
        .and_then(|path| path.rsplit('/').next())
        .filter(|name| !name.is_empty())
}

pub struct Parsed {
    pub embeds: Vec<Embed>,
    pub pictures: Vec<Attachment>,
    pub hides: Vec<String>,
}

pub fn parse(embeds: &Value) -> Parsed {
    let mut parsed = Parsed {
        embeds: Vec::new(),
        pictures: Vec::new(),
        hides: Vec::new(),
    };
    for embed in embeds.as_array().into_iter().flatten() {
        let kind = embed["type"].as_str().unwrap_or("rich");
        let url = text(&embed["url"]);
        match kind {
            "image" | "gifv" => {
                let source = if embed["thumbnail"].is_object() {
                    &embed["thumbnail"]
                } else {
                    &embed["image"]
                };
                if let Some(mut picture) = picture(source, Shown::Message, false) {
                    if kind == "gifv" {
                        gif(&mut picture, embed);
                    } else if picture.animated {
                        picture.link_url = source["url"]
                            .as_str()
                            .or(embed["url"].as_str())
                            .map(Into::into);
                    }
                    parsed.pictures.push(picture);
                    parsed.hides.extend(url);
                }
                continue;
            }
            "rich" | "article" | "link" | "video" => {}
            _ => continue,
        }
        let joins = parsed.embeds.last().filter(|last| {
            url.is_some()
                && last.url == url
                && text(&embed["title"]).is_none()
                && text(&embed["description"]).is_none()
        });
        if joins.is_some() {
            let index = parsed.embeds.len() - 1;
            parsed
                .pictures
                .extend(picture(&embed["image"], Shown::Embed(index), false));
            continue;
        }
        let index = parsed.embeds.len();
        let playable = embed["video"]["proxy_url"].as_str();
        let video = embed["video"].is_object() && (kind == "video" || playable.is_some());
        let large_thumbnail = video || kind == "article";
        let image = embed["image"].is_object();
        if video {
            let source = if embed["thumbnail"].is_object() || !image {
                &embed["thumbnail"]
            } else {
                &embed["image"]
            };
            let mut poster = picture(source, Shown::Poster(index), false);
            if let Some(poster) = poster.as_mut() {
                poster.video_url = playable.map(str::to_owned);
                let side = |name: &str| u32::try_from(embed["video"][name].as_u64()?).ok();
                let known = poster.dimensions.filter(|side| side.0 > 0 && side.1 > 0);
                poster.dimensions = known.or(side("width").zip(side("height")));
            }
            parsed.pictures.extend(poster);
        } else if image {
            parsed
                .pictures
                .extend(picture(&embed["image"], Shown::Embed(index), false));
        } else if large_thumbnail {
            parsed
                .pictures
                .extend(picture(&embed["thumbnail"], Shown::Embed(index), false));
        }
        if !large_thumbnail || (image && !video) {
            parsed
                .pictures
                .extend(picture(&embed["thumbnail"], Shown::Thumbnail(index), true));
        }
        let footer = text(&embed["footer"]["text"]);
        let when = embed["timestamp"].as_str().and_then(iso_ms).map(date);
        parsed.embeds.push(Embed {
            color: embed["color"]
                .as_u64()
                .and_then(|color| u32::try_from(color).ok()),
            provider: text(&embed["provider"]["name"]),
            author: text(&embed["author"]["name"]),
            title: text(&embed["title"]),
            url,
            description: text(&embed["description"]),
            fields: embed["fields"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|field| {
                    Some(Field {
                        name: field["name"].as_str()?.to_owned(),
                        value: field["value"].as_str()?.to_owned(),
                        inline: field["inline"].as_bool().unwrap_or(false),
                    })
                })
                .collect(),
            footer: match (footer, when) {
                (Some(footer), Some(when)) => Some(format!("{footer} • {when}")),
                (footer, when) => footer.or(when),
            },
            video,
        });
    }
    parsed
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn proxied(name: &str, width: u64, height: u64) -> Value {
        json!({
            "url": format!("https://example.com/{name}"),
            "proxy_url": format!("https://images-ext-1.discordapp.net/external/x/https/example.com/{name}"),
            "width": width,
            "height": height,
        })
    }

    #[test]
    fn link_previews_become_cards_with_their_pictures() {
        let parsed = parse(&json!([
            {"type": "article", "url": "https://example.com/news", "title": "News",
             "description": "What happened", "color": 0x123456,
             "provider": {"name": "Example"}, "thumbnail": proxied("news.jpg", 1200, 630)},
            {"type": "link", "url": "https://example.com/about", "title": "About",
             "thumbnail": proxied("logo.png", 64, 64)},
            {"type": "video", "url": "https://youtube.com/watch?v=1", "title": "A video",
             "provider": {"name": "YouTube"}, "author": {"name": "A channel"},
             "thumbnail": proxied("poster.jpg", 1280, 720),
             "video": {"url": "https://youtube.com/embed/1", "width": 1280, "height": 720}},
            {"type": "gifv", "url": "https://tenor.com/view/cat", "thumbnail": proxied("cat.png", 498, 280),
             "video": proxied("cat.mp4", 498, 280)},
            {"type": "poll_result", "fields": []},
        ]));
        assert_eq!(parsed.embeds.len(), 3);
        assert_eq!(parsed.embeds[0].provider.as_deref(), Some("Example"));
        assert_eq!(parsed.embeds[0].color, Some(0x123456));
        assert!(parsed.embeds[2].video);
        let shown: Vec<_> = parsed
            .pictures
            .iter()
            .map(|picture| (picture.name.as_str(), picture.shown, picture.image))
            .collect();
        assert_eq!(
            shown,
            [
                ("news.jpg", Shown::Embed(0), true),
                ("logo.png", Shown::Thumbnail(1), true),
                ("poster.jpg", Shown::Poster(2), false),
                ("cat.mp4", Shown::Message, true),
            ]
        );
        assert!(
            parsed.pictures[0]
                .preview_url
                .as_deref()
                .unwrap()
                .starts_with("https://images-ext-1.discordapp.net/")
        );
        assert_eq!(
            parsed.pictures[2].video_url, None,
            "YouTube's opens in the browser"
        );
        let gif = &parsed.pictures[3];
        let mp4 = "https://images-ext-1.discordapp.net/external/x/https/example.com/cat.mp4";
        assert_eq!(gif.preview_url.as_deref(), Some(mp4));
        assert_eq!(gif.view_url.as_deref(), Some(mp4));
        assert!(gif.still_url.as_deref().unwrap().contains("cat.png?"));
        assert_eq!((gif.name.as_str(), &*gif.url), ("cat.mp4", mp4));
        assert_eq!(gif.link_url.as_deref(), Some("https://tenor.com/view/cat"));
        assert!(gif.animated);
        assert_eq!(parsed.hides, ["https://tenor.com/view/cat"]);
    }

    #[test]
    fn linked_pictures_keep_their_link_when_they_move() {
        let animated = |name: &str, flags: u64| {
            let mut picture = proxied(name, 220, 165);
            picture["flags"] = json!(flags);
            json!({"type": "image", "url": format!("https://example.com/{name}"), "thumbnail": picture})
        };
        let parsed = parse(&json!([
            animated("wave.webp", 32),
            animated("still.png", 0)
        ]));
        let shown: Vec<_> = parsed
            .pictures
            .iter()
            .map(|picture| (picture.animated, picture.link_url.as_deref()))
            .collect();
        assert_eq!(
            shown,
            [(true, Some("https://example.com/wave.webp")), (false, None)]
        );
        assert_eq!(
            parsed.hides,
            [
                "https://example.com/wave.webp",
                "https://example.com/still.png"
            ]
        );
    }

    #[test]
    fn rich_cards_with_a_proxied_video_play_it() {
        let parsed = parse(&json!([
            {"type": "rich", "url": "https://vxtwitter.com/a/status/1", "color": 1942002,
             "author": {"name": "A (@a)"}, "description": "?",
             "footer": {"text": "vxTwitter / fixvx"},
             "thumbnail": proxied("thumb.jpg", 1200, 675),
             "video": proxied("tvid/1280x720/clip", 1280, 720)},
            {"type": "rich", "url": "https://example.com/b", "title": "Elsewhere",
             "thumbnail": proxied("logo.png", 64, 64),
             "video": {"url": "https://example.com/player", "width": 640, "height": 360}},
        ]));
        assert!(parsed.embeds[0].video && !parsed.embeds[1].video);
        let poster = &parsed.pictures[0];
        assert_eq!(
            (poster.name.as_str(), poster.shown, poster.image),
            ("thumb.jpg", Shown::Poster(0), false)
        );
        assert_eq!(
            poster.video_url.as_deref(),
            Some(
                "https://images-ext-1.discordapp.net/external/x/https/example.com/tvid/1280x720/clip"
            )
        );
        assert_eq!(parsed.pictures[1].shown, Shown::Thumbnail(1));
    }

    #[test]
    fn moving_pictures_come_animated() {
        let proxy = "https://images-ext-1.discordapp.net/external/x/https/gifconvert.vxtwitter.com/convert.avif";
        let parsed = parse(&json!([
            {"type": "image", "url": "https://gifconvert.vxtwitter.com/convert.avif?url=1",
             "thumbnail": {"url": "https://gifconvert.vxtwitter.com/convert.avif?url=1",
                           "proxy_url": proxy, "width": 400, "height": 346}},
        ]));
        let picture = &parsed.pictures[0];
        assert_eq!(
            picture.preview_url.as_deref(),
            Some(format!("{proxy}?animated=true&format=webp&width=312&height=270").as_str())
        );
        assert!(
            picture
                .view_url
                .as_deref()
                .unwrap()
                .contains("animated=true")
        );
        let parsed = parse(&json!([
            {"type": "video", "url": "https://example.com/v",
             "thumbnail": {"url": "https://example.com/p.jpg", "proxy_url": proxy, "width": 400, "height": 346},
             "video": {"url": "https://example.com/v.mp4"}},
        ]));
        assert!(
            !parsed.pictures[0]
                .preview_url
                .as_deref()
                .unwrap()
                .contains("animated")
        );
    }

    #[test]
    fn bot_cards_keep_their_fields_footer_and_shared_pictures() {
        let parsed = parse(&json!([
            {"type": "rich", "url": "https://example.com/post", "title": "Post",
             "fields": [{"name": "Score", "value": "**3**", "inline": true},
                        {"name": "Notes", "value": "none"}],
             "footer": {"text": "Bot"}, "timestamp": "2026-10-06T12:00:00+00:00",
             "image": proxied("one.png", 800, 600)},
            {"type": "rich", "url": "https://example.com/post", "image": proxied("two.png", 800, 600)},
        ]));
        assert_eq!(
            parsed.embeds.len(),
            1,
            "the second picture joins the first card"
        );
        let card = &parsed.embeds[0];
        assert_eq!(card.fields.len(), 2);
        assert!(card.fields[0].inline && !card.fields[1].inline);
        assert_eq!(card.footer.as_deref(), Some("Bot • 6 Oct 2026"));
        assert!(
            parsed
                .pictures
                .iter()
                .all(|picture| picture.shown == Shown::Embed(0))
        );
        assert_eq!(parsed.pictures.len(), 2);
    }
}
