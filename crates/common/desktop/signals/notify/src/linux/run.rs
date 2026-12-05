use std::{
    collections::HashMap,
    sync::{Arc, Mutex, mpsc::Receiver},
};

use selixyyap_core::{chat::Alert, i18n::tr};
use selixyyap_instance::APP_ID;
use zbus::{blocking::Connection, zvariant::Value};

use super::{
    PATH, SERVICE,
    image::{escape, image_data},
    listen::listen,
};
use crate::{Opened, Style, notifier::body as written};

pub(crate) fn run(alerts: Receiver<(Alert, Style)>, opened: Opened) {
    let connection = match Connection::session() {
        Ok(connection) => connection,
        Err(error) => {
            tracing::warn!(%error, "no session bus for desktop notifications");
            return;
        }
    };
    let capabilities: Vec<String> = connection
        .call_method(Some(SERVICE), PATH, Some(SERVICE), "GetCapabilities", &())
        .and_then(|reply| reply.body().deserialize())
        .unwrap_or_default();
    let markup = capabilities
        .iter()
        .any(|capability| capability == "body-markup");
    let shown = Arc::new(Mutex::new(HashMap::<u32, String>::new()));
    let clicks = connection.clone();
    let rooms = shown.clone();
    let listening = std::thread::Builder::new()
        .name("selixyyap-notify-clicks".into())
        .spawn(move || listen(&clicks, &rooms, opened));
    if let Err(error) = listening {
        tracing::warn!(%error, "notifications can't open their conversations");
    }
    for (alert, style) in alerts {
        let mut body = written(&alert, style);
        if markup {
            body = escape(&body);
        }
        let mut hints = HashMap::<&str, Value<'_>>::new();
        hints.insert("category", Value::from("im.received"));
        hints.insert("suppress-sound", Value::from(true));
        hints.insert("desktop-entry", Value::from(APP_ID));
        if let Some(picture) = &alert.picture
            && let Some(image) = image_data(picture)
        {
            hints.insert("image-data", image);
        }
        let actions = ["default", tr("Open")];
        let request = (
            "SelixyYap",
            0u32,
            "",
            alert.title.as_str(),
            body.as_str(),
            &actions[..],
            hints,
            -1i32,
        );
        let id = connection
            .call_method(Some(SERVICE), PATH, Some(SERVICE), "Notify", &request)
            .and_then(|reply| reply.body().deserialize::<u32>());
        match id {
            Ok(id) => {
                shown
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner())
                    .insert(id, alert.room);
            }
            Err(error) => tracing::warn!(%error, "could not show a notification"),
        }
    }
}
