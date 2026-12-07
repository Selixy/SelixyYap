use serde_json::Value;

use crate::ready;

const UNKNOWN_GAME: &str = "Unknown game";
const WHOLE_PICTURE: &str = "&keep_aspect_ratio=true";
pub const GAMES_AT_ONCE: usize = 20;

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Widget {
    pub title: String,
    pub application: Option<String>,
    pub games: Vec<WidgetGame>,
    pub lists_games: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct WidgetGame {
    pub id: String,
    pub comment: Option<String>,
    pub name: String,
    pub icon: Option<String>,
    #[serde(default)]
    pub cover: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Game {
    pub id: String,
    pub name: String,
    pub icon: Option<String>,
    pub cover: Option<String>,
}

pub fn parse(value: &Value) -> Vec<Widget> {
    value["widgets"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(widget)
        .collect()
}

fn widget(value: &Value) -> Option<Widget> {
    let data = &value["data"];
    let (title, lists_games) = match data["type"].as_str()? {
        "favorite_games" => ("Favorite Game", true),
        "current_games" => ("Games in Rotation", true),
        "want_to_play_games" => ("Want to Play", true),
        "played_games" => ("Games I Like", true),
        "application" => ("Application", false),
        "personal" => ("Personal", false),
        "clips_gallery" => ("Clips Gallery", false),
        _ => return None,
    };
    let mut seen = std::collections::HashSet::new();
    let games = data["games"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|game| {
            let id = game["game_id"].as_str()?;
            seen.insert(id).then(|| WidgetGame {
                id: id.to_owned(),
                comment: game["comment"]
                    .as_str()
                    .filter(|comment| !comment.trim().is_empty())
                    .map(str::to_owned),
                name: UNKNOWN_GAME.to_owned(),
                icon: None,
                cover: None,
                tags: game["tags"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|tag| tag.as_str().map(str::to_owned))
                    .collect(),
            })
        })
        .collect();
    Some(Widget {
        title: title.to_owned(),
        application: data["application_id"].as_str().map(str::to_owned),
        games,
        lists_games,
    })
}

pub fn parse_games(value: &Value) -> Vec<Game> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|game| {
            let id = game["id"]
                .as_str()
                .or_else(|| game["application_id"].as_str())?;
            let media = &game["media"];
            Some(Game {
                id: id.to_owned(),
                name: game["name"].as_str().unwrap_or(UNKNOWN_GAME).to_owned(),
                icon: game_picture(id, &media["icon"])
                    .or_else(|| game_picture(id, &media["cover"]))
                    .or_else(|| hashed(id, &game["icon_hash"]))
                    .or_else(|| hashed(id, &game["cover_image_hash"]))
                    .or_else(|| hashed(id, &game["icon"])),
                cover: game_picture(id, &media["cover"])
                    .or_else(|| hashed(id, &game["cover_image_hash"]))
                    .map(|url| match url.contains("/app-icons/") && url.contains('?') {
                        true => url + WHOLE_PICTURE,
                        false => url,
                    }),
            })
        })
        .collect()
}

fn hashed(id: &str, hash: &Value) -> Option<String> {
    let hash = hash.as_str().filter(|hash| !hash.is_empty())?;
    Some(ready::application_icon(id, hash))
}

fn game_picture(id: &str, media: &Value) -> Option<String> {
    let value = media["value"].as_str().filter(|value| !value.is_empty())?;
    match media["type"].as_str()? {
        "hash" => Some(ready::application_icon(id, value)),
        "url" => Some(value.to_owned()),
        _ => None,
    }
}

pub fn name_games(widgets: &mut [Widget], games: &[Game]) {
    for game in widgets.iter_mut().flat_map(|widget| &mut widget.games) {
        if let Some(known) = games.iter().find(|known| known.id == game.id) {
            game.name.clone_from(&known.name);
            game.icon.clone_from(&known.icon);
            game.cover.clone_from(&known.cover);
        }
    }
}

pub fn icon_games(widgets: &mut [Widget], applications: &Value) {
    for game in widgets
        .iter_mut()
        .flat_map(|widget| &mut widget.games)
        .filter(|game| game.icon.is_none())
    {
        game.icon = applications
            .as_array()
            .into_iter()
            .flatten()
            .find(|application| application["id"].as_str() == Some(game.id.as_str()))
            .and_then(|application| hashed(&game.id, &application["icon"]));
    }
}

pub fn name_applications(widgets: &mut [Widget], applications: &Value) {
    for widget in widgets {
        let Some(id) = widget.application.as_deref() else {
            continue;
        };
        let name = applications
            .as_array()
            .into_iter()
            .flatten()
            .find(|application| application["id"].as_str() == Some(id))
            .and_then(|application| application["name"].as_str());
        if let Some(name) = name {
            widget.title = name.to_owned();
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn game_lists_are_read_as_the_client_reads_them() {
        let profile = json!({"widgets": [
            {"id": "w1", "data": {"type": "favorite_games", "games": [
                {"game_id": "10", "comment": "The best", "tags": ["rpg"]},
            ]}},
            {"id": "w2", "data": {"type": "current_games", "games": [
                {"game_id": "11", "comment": ""},
                {"game_id": "12"},
                {"game_id": "11"},
            ]}},
            {"id": "w3", "data": {"type": "want_to_play_games", "games": []}},
            {"id": "w4", "data": {"type": "played_games", "games": [{"game_id": "13"}]}},
        ]});
        let widgets = parse(&profile);
        let titles: Vec<_> = widgets.iter().map(|widget| widget.title.as_str()).collect();
        assert_eq!(
            titles,
            [
                "Favorite Game",
                "Games in Rotation",
                "Want to Play",
                "Games I Like"
            ]
        );
        assert!(widgets.iter().all(|widget| widget.lists_games));
        assert_eq!(widgets[0].games[0].id, "10");
        assert_eq!(widgets[0].games[0].comment.as_deref(), Some("The best"));
        assert_eq!(widgets[0].games[0].tags, ["rpg"]);
        let rotation: Vec<_> = widgets[1].games.iter().map(|game| &game.id).collect();
        assert_eq!(rotation, ["11", "12"], "a game listed twice shows once");
        assert_eq!(widgets[1].games[0].comment, None);
        assert_eq!(widgets[0].games[0].name, "Unknown game");
    }

    #[test]
    fn other_widgets_keep_their_heading_and_unknown_ones_go() {
        let profile = json!({"widgets": [
            {"id": "a", "data": {"type": "application", "application_id": "20"}},
            {"id": "b", "data": {"type": "personal", "header": "Hi", "sections": []}},
            {"id": "c", "data": {"type": "clips_gallery", "clips": []}},
            {"id": "d", "data": {"type": "something_new"}},
            {"id": "e"},
        ]});
        let mut widgets = parse(&profile);
        let titles: Vec<_> = widgets.iter().map(|widget| widget.title.as_str()).collect();
        assert_eq!(titles, ["Application", "Personal", "Clips Gallery"]);
        assert!(widgets.iter().all(|widget| !widget.lists_games));
        name_applications(
            &mut widgets,
            &json!([{"id": "20", "name": "A Bot", "icon": "h"}]),
        );
        assert_eq!(widgets[0].title, "A Bot");
        assert_eq!(widgets[0].application.as_deref(), Some("20"));
        assert_eq!(parse(&json!({})), []);
        assert_eq!(parse(&json!({"widgets": null})), []);
    }

    #[test]
    fn games_get_their_names_and_pictures() {
        let games = parse_games(&json!([
            {"id": "10", "name": "Icon Game", "media": {
                "icon": {"type": "hash", "value": "ic"},
                "cover": {"type": "hash", "value": "co"},
            }},
            {"id": "11", "name": "Cover Game", "media": {
                "icon": {"type": "hash", "value": ""},
                "cover": {"type": "url", "value": "https://cdn.discordapp.com/x.png"},
            }},
            {"id": "12", "name": "Bare Game"},
            {"name": "No id"},
        ]));
        assert_eq!(games.len(), 3);
        assert!(
            games[0]
                .icon
                .as_deref()
                .unwrap()
                .contains("/app-icons/10/ic.png")
        );
        assert_eq!(
            games[1].icon.as_deref(),
            Some("https://cdn.discordapp.com/x.png")
        );
        assert_eq!(games[2].icon, None);
        let cover = games[0].cover.as_deref().unwrap();
        assert!(cover.ends_with("co.png?size=128&keep_aspect_ratio=true"));
        assert_eq!(games[1].cover, games[1].icon);
        let documented = parse_games(&json!([
            {"id": "14", "name": "Hashed", "icon_hash": "ih"},
            {"application_id": "15", "name": "Cover", "cover_image_hash": "ch"},
        ]));
        assert!(documented[0].icon.as_deref().unwrap().contains("/app-icons/14/ih.png"));
        assert!(documented[1].icon.as_deref().unwrap().contains("/app-icons/15/ch.png"));

        let mut widgets = parse(&json!({"widgets": [
            {"data": {"type": "played_games", "games": [{"game_id": "12"}, {"game_id": "99"}]}},
        ]}));
        name_games(&mut widgets, &games);
        assert_eq!(widgets[0].games[0].name, "Bare Game");
        assert_eq!(widgets[0].games[1].name, "Unknown game");
    }
}
