use std::collections::HashMap;

use zbus::{
    Connection,
    zvariant::{OwnedObjectPath, OwnedValue, Value},
};

use crate::linux::portal::{PATH, SHORTCUTS};

pub(super) fn request_path(
    header: &zbus::message::Header<'_>,
    options: &HashMap<String, OwnedValue>,
) -> OwnedObjectPath {
    let sender = header
        .sender()
        .unwrap()
        .trim_start_matches(':')
        .replace('.', "_");
    let Some(Value::Str(token)) = options.get("handle_token").map(|v| &**v) else {
        panic!("no handle token");
    };
    OwnedObjectPath::try_from(format!("{PATH}/request/{sender}/{token}")).unwrap()
}

pub(super) async fn respond(
    connection: &Connection,
    request: &OwnedObjectPath,
    results: HashMap<&str, Value<'_>>,
) {
    connection
        .emit_signal(
            None::<()>,
            request,
            "org.freedesktop.portal.Request",
            "Response",
            &(0u32, results),
        )
        .await
        .unwrap();
}

pub(super) async fn press(
    connection: &Connection,
    session: &OwnedObjectPath,
    id: &str,
    signal: &str,
) {
    let options = HashMap::<&str, Value<'_>>::new();
    connection
        .emit_signal(
            None::<()>,
            PATH,
            SHORTCUTS,
            signal,
            &(session, id, 0u64, options),
        )
        .await
        .unwrap();
}
