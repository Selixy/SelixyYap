use serde_json::Value;

use crate::{event::Event, ready::PRIVATE};

pub fn key(guild: &str, channel: &str, user: &str) -> String {
    if guild == PRIVATE {
        format!("call:{channel}:{user}")
    } else {
        format!("guild:{guild}:{channel}:{user}")
    }
}

pub fn parse(key: &str) -> Option<(&str, &str, &str)> {
    let parts: Vec<_> = key.split(':').collect();
    match parts.as_slice() {
        ["guild", guild, channel, user] => Some((guild, channel, user)),
        ["call", channel, user] => Some((PRIVATE, channel, user)),
        _ => None,
    }
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct StreamServer {
    pub stream_key: String,
    pub user_id: String,
    pub session_id: String,
    pub rtc_server_id: String,
    pub token: String,
    pub endpoint: String,
}

#[derive(Debug, Default)]
pub(crate) struct Opening {
    rtc_server_id: Option<String>,
    server: Option<(String, String)>,
}

impl Opening {
    pub(crate) fn apply(&mut self, key: &str, event: &Event, data: &Value) {
        if data["stream_key"] != key {
            return;
        }
        match event {
            Event::StreamCreate => {
                self.rtc_server_id = data["rtc_server_id"].as_str().map(str::to_owned);
            }
            Event::StreamServerUpdate => {
                if let (Some(token), Some(endpoint)) =
                    (data["token"].as_str(), data["endpoint"].as_str())
                {
                    self.server = Some((token.into(), endpoint.into()));
                }
            }
            _ => {}
        }
    }

    pub(crate) fn server(
        &self,
        key: &str,
        user_id: &str,
        session_id: &str,
    ) -> Option<StreamServer> {
        let (token, endpoint) = self.server.clone()?;
        Some(StreamServer {
            stream_key: key.to_owned(),
            user_id: user_id.to_owned(),
            session_id: session_id.to_owned(),
            rtc_server_id: self.rtc_server_id.clone()?,
            token,
            endpoint,
        })
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn keys_name_the_streamer() {
        let key = key("1", "2", "3");
        assert_eq!(key, "guild:1:2:3");
        assert_eq!(parse(&key), Some(("1", "2", "3")));
        assert_eq!(super::key(PRIVATE, "2", "3"), "call:2:3");
        assert_eq!(parse("call:2:3"), Some((PRIVATE, "2", "3")));
        assert_eq!(parse("guild:1:2"), None);
    }

    #[test]
    fn opens_once_both_answers_are_in() {
        let key = key("1", "2", "3");
        let mut opening = Opening::default();
        opening.apply(
            &key,
            &Event::StreamServerUpdate,
            &json!({"stream_key": key, "token": "t", "endpoint": null}),
        );
        opening.apply(
            &key,
            &Event::StreamCreate,
            &json!({"stream_key": "guild:1:2:9", "rtc_server_id": "other"}),
        );
        opening.apply(
            &key,
            &Event::StreamCreate,
            &json!({"stream_key": key, "rtc_server_id": "rtc"}),
        );
        assert_eq!(opening.server(&key, "3", "s"), None, "no endpoint yet");
        opening.apply(
            &key,
            &Event::StreamServerUpdate,
            &json!({"stream_key": key, "token": "t", "endpoint": "e:443"}),
        );
        assert_eq!(
            opening.server(&key, "3", "s"),
            Some(StreamServer {
                stream_key: key.clone(),
                user_id: "3".into(),
                session_id: "s".into(),
                rtc_server_id: "rtc".into(),
                token: "t".into(),
                endpoint: "e:443".into(),
            })
        );
    }
}
