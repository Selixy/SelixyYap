use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::Duration,
};

use zbus::{
    Connection,
    zvariant::{OwnedObjectPath, OwnedValue, Value},
};

use super::signals::{press, request_path, respond};
use crate::linux::portal::PATH;

pub(super) struct FakePortal {
    pub(super) bound: Arc<Mutex<Vec<(String, String)>>>,
}

#[zbus::interface(name = "org.freedesktop.portal.GlobalShortcuts")]
impl FakePortal {
    async fn create_session(
        &self,
        options: HashMap<String, OwnedValue>,
        #[zbus(header)] header: zbus::message::Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> OwnedObjectPath {
        let request = request_path(&header, &options);
        let session = format!("{PATH}/session/test/1");
        let results = HashMap::from([("session_handle", Value::from(session))]);
        respond(connection, &request, results).await;
        request
    }

    async fn bind_shortcuts(
        &self,
        session: OwnedObjectPath,
        shortcuts: Vec<(String, HashMap<String, OwnedValue>)>,
        _parent_window: String,
        options: HashMap<String, OwnedValue>,
        #[zbus(header)] header: zbus::message::Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> OwnedObjectPath {
        let request = request_path(&header, &options);
        let mut bound = Vec::new();
        for (id, details) in &shortcuts {
            let Some(Value::Str(trigger)) = details.get("preferred_trigger").map(|v| &**v) else {
                panic!("no preferred trigger for {id}");
            };
            self.bound
                .lock()
                .unwrap()
                .push((id.clone(), trigger.to_string()));
            bound.push((
                id.clone(),
                HashMap::from([(
                    "trigger_description".to_owned(),
                    Value::from(trigger.to_uppercase()),
                )]),
            ));
        }
        respond(
            connection,
            &request,
            HashMap::from([("shortcuts", Value::from(bound))]),
        )
        .await;
        let connection = connection.clone();
        let (session, id) = (session.clone(), shortcuts[0].0.clone());
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(100));
            zbus::block_on(press(&connection, &session, &id, "Activated"));
        });
        request
    }
}
