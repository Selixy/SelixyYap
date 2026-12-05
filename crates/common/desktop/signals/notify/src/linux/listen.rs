use std::{collections::HashMap, sync::Mutex};

use zbus::blocking::{Connection, MessageIterator};

use super::{PATH, SERVICE};
use crate::Opened;

pub(super) fn listen(connection: &Connection, shown: &Mutex<HashMap<u32, String>>, opened: Opened) {
    let rule = zbus::MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .interface(SERVICE)
        .and_then(|rule| rule.path(PATH))
        .map(|rule| rule.build());
    let messages =
        rule.and_then(|rule| MessageIterator::for_match_rule(rule, connection, Some(64)));
    let messages = match messages {
        Ok(messages) => messages,
        Err(error) => {
            tracing::warn!(%error, "notifications can't open their conversations");
            return;
        }
    };
    for message in messages.flatten() {
        let header = message.header();
        let shown = || {
            shown
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
        };
        match header.member().map(|member| member.as_str()) {
            Some("ActionInvoked") => {
                let Ok((id, action)) = message.body().deserialize::<(u32, String)>() else {
                    continue;
                };
                let room = shown().get(&id).cloned();
                if let (Some(room), "default") = (room, action.as_str()) {
                    opened(room);
                }
            }
            Some("NotificationClosed") => {
                if let Ok((id, _reason)) = message.body().deserialize::<(u32, u32)>() {
                    shown().remove(&id);
                }
            }
            _ => {}
        }
    }
}
