use std::collections::HashMap;

use anyhow::{Context, Result, anyhow, bail};
use futures_util::StreamExt;
use selixyyap_core::keybinds::{Reach, Status};
use selixyyap_instance::APP_ID;
use zbus::{
    Connection, MessageStream,
    zvariant::{ObjectPath, OwnedObjectPath, OwnedValue, Value},
};

use super::{
    PATH, PORTAL, SHORTCUTS,
    replies::{described, given, response},
};
use crate::{
    linux::Wanted,
    matcher::Matcher,
    watcher::{Report, Sink},
};

pub(crate) async fn portal(
    wanted: Vec<Wanted>,
    matcher: &mut Matcher,
    sink: &Sink,
    report: &Report,
) -> Result<()> {
    let connection = Connection::session().await?;
    let _ = connection
        .call_method(
            Some(PORTAL),
            PATH,
            Some("org.freedesktop.host.portal.Registry"),
            "Register",
            &(APP_ID, HashMap::<&str, Value<'_>>::new()),
        )
        .await;
    let rule = zbus::MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .sender(PORTAL)?
        .build();
    let mut signals = MessageStream::for_match_rule(rule, &connection, Some(16)).await?;
    let sender = connection
        .unique_name()
        .context("no name on the session bus")?
        .trim_start_matches(':')
        .replace('.', "_");
    let token = format!("selixyyap_{}", std::process::id());
    let request = |step: &str| format!("{PATH}/request/{sender}/{token}_{step}");

    let options = HashMap::from([
        ("handle_token", Value::from(format!("{token}_session"))),
        ("session_handle_token", Value::from(token.clone())),
    ]);
    connection
        .call_method(
            Some(PORTAL),
            PATH,
            Some(SHORTCUTS),
            "CreateSession",
            &(options,),
        )
        .await?;
    let results = response(&mut signals, &request("session")).await?;
    let session = match results.get("session_handle").map(|value| &**value) {
        Some(Value::Str(handle)) => OwnedObjectPath::try_from(handle.as_str())?,
        Some(Value::ObjectPath(handle)) => handle.clone().into(),
        _ => bail!("the portal gave no session"),
    };

    let shortcuts: Vec<(&str, HashMap<&str, Value<'_>>)> = wanted
        .iter()
        .map(|wanted| {
            let mut details = HashMap::from([("description", Value::from(wanted.description))]);
            if let Some(trigger) = &wanted.trigger {
                details.insert("preferred_trigger", Value::from(trigger.as_str()));
            }
            (wanted.id.as_str(), details)
        })
        .collect();
    let options = HashMap::from([("handle_token", Value::from(format!("{token}_bind")))]);
    connection
        .call_method(
            Some(PORTAL),
            PATH,
            Some(SHORTCUTS),
            "BindShortcuts",
            &(&session, shortcuts, "", options),
        )
        .await?;
    let results = response(&mut signals, &request("bind")).await?;
    report(Status {
        reach: Reach::Desktop,
        given: described(&results),
    });

    while let Some(message) = signals.next().await {
        let message = message?;
        let header = message.header();
        let held = match header.member().map(|member| member.as_str()) {
            Some("Activated") => true,
            Some("Deactivated") => false,
            Some("ShortcutsChanged") => {
                if let Ok((path, shortcuts)) = message
                    .body()
                    .deserialize::<(ObjectPath<'_>, Vec<(String, HashMap<String, OwnedValue>)>)>()
                    && path == *session
                {
                    report(Status {
                        reach: Reach::Desktop,
                        given: given(&shortcuts),
                    });
                }
                continue;
            }
            Some("Closed") if header.path().is_some_and(|path| *path == *session) => {
                bail!("the desktop closed the shortcuts' session");
            }
            _ => continue,
        };
        if let Ok((path, id, ..)) =
            message
                .body()
                .deserialize::<(ObjectPath<'_>, &str, u64, HashMap<String, OwnedValue>)>()
            && path == *session
            && let Some(binding) = wanted.iter().position(|wanted| wanted.id == id)
        {
            matcher.set(binding, held, &mut |action, down| sink.act(action, down));
        }
    }
    Err(anyhow!("the session bus closed"))
}
