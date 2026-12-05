// Makes a server from a template or from scratch, and opens its first text channel.
use std::path::PathBuf;

use selixyyap_model::chat::JoinedServer;
use serde_json::{Value, json};

use super::{
    own_profile::{picture, read_shaped},
    server_settings::{ICON, ICON_PREVIEW},
    *,
};

pub(super) fn create_server(
    name: String,
    template: Option<String>,
    icon: Option<PathBuf>,
    discord: Result<&Discord, &str>,
    events: &UnboundedSender<Event>,
) {
    let discord = match discord {
        Ok(discord) => discord.clone(),
        Err(why) => {
            let _ = events.send(Event::ServerCreated(Err(why.into())));
            return;
        }
    };
    let events = events.clone();
    tokio::spawn(async move {
        let result = make(&discord, name, template, icon).await;
        let _ = events.send(Event::ServerCreated(result));
    });
}

async fn make(
    discord: &Discord,
    name: String,
    template: Option<String>,
    icon: Option<PathBuf>,
) -> Result<JoinedServer, String> {
    let icon = match icon {
        Some(path) => Some(
            tokio::task::spawn_blocking(move || read_shaped(&path, ICON, ICON_PREVIEW, "a server icon"))
                .await
                .map_err(|error| error.to_string())??,
        ),
        None => None,
    };
    let body: Value = json!({"name": name, "icon": picture(&icon)});
    let (server, channel) = discord
        .create_server(template.as_deref(), &body)
        .await
        .map_err(|error| {
            tracing::warn!(error = format!("{error:#}"), "could not create a server");
            format!("Couldn't create the server: {error}")
        })?;
    Ok(JoinedServer {
        server: discord::server_id(&server),
        room: discord::room_id(&server, &channel),
        form: false,
    })
}
