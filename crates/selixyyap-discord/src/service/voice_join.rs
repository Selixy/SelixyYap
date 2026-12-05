use std::pin::Pin;

use anyhow::{Result, anyhow};
use serde_json::Value;
use tokio::{
    sync::oneshot,
    time::{Duration, Instant, Sleep},
};

use super::{VoiceServer, server, tracker::Tracker};
use crate::{event::Event, gateway::Dispatch};

const JOIN_TIMEOUT: Duration = Duration::from_secs(15);

pub(super) struct VoiceJoin {
    pending: Option<Pending>,
    deadline: Pin<Box<Sleep>>,
}

struct Pending {
    guild: String,
    channel: String,
    reply: oneshot::Sender<Result<VoiceServer>>,
    session_id: Option<String>,
    server: Option<(String, String)>,
}

impl Pending {
    fn answers(&self, data: &Value) -> bool {
        match server(&self.guild) {
            Some(guild) => data["guild_id"] == guild,
            None => data["guild_id"].is_null() && data["channel_id"] == self.channel.as_str(),
        }
    }
}

impl VoiceJoin {
    pub(super) fn new() -> Self {
        Self {
            pending: None,
            deadline: Box::pin(tokio::time::sleep(JOIN_TIMEOUT)),
        }
    }

    pub(super) fn start(
        &mut self,
        guild: String,
        channel: String,
        reply: oneshot::Sender<Result<VoiceServer>>,
    ) {
        self.deadline.as_mut().reset(Instant::now() + JOIN_TIMEOUT);
        let pending = Pending {
            guild,
            channel,
            reply,
            session_id: None,
            server: None,
        };
        if let Some(previous) = self.pending.replace(pending) {
            let _ = previous
                .reply
                .send(Err(anyhow!("Another voice join replaced this one.")));
        }
    }

    pub(super) fn leave(&mut self, guild: &str) -> bool {
        let joining = self
            .pending
            .as_ref()
            .is_some_and(|pending| pending.guild == guild);
        if joining {
            self.pending = None;
        }
        joining
    }

    pub(super) fn waiting(&self) -> bool {
        self.pending.is_some()
    }

    pub(super) fn awaits(&self, data: &Value) -> bool {
        self.pending
            .as_ref()
            .is_some_and(|pending| pending.answers(data))
    }

    pub(super) fn apply(&mut self, tracker: &Tracker, event: &Dispatch) {
        let Some(waiting) = self.pending.as_mut() else {
            return;
        };
        let (me, data) = (tracker.me.as_str(), &event.data);
        match event.event {
            Event::VoiceStateUpdate
                if data["user_id"] == me
                    && waiting.answers(data)
                    && tracker
                        .session
                        .as_deref()
                        .is_none_or(|session| data["session_id"] == session) =>
            {
                waiting.session_id = data["session_id"].as_str().map(str::to_owned);
            }
            Event::VoiceServerUpdate if waiting.answers(data) => {
                if let (Some(token), Some(endpoint)) =
                    (data["token"].as_str(), data["endpoint"].as_str())
                {
                    waiting.server = Some((token.into(), endpoint.into()));
                }
            }
            _ => {}
        }
        if let (Some(session_id), Some((token, endpoint))) = (&waiting.session_id, &waiting.server)
        {
            let server = VoiceServer {
                user_id: me.to_owned(),
                session_id: session_id.clone(),
                token: token.clone(),
                endpoint: endpoint.clone(),
            };
            if let Some(done) = self.pending.take() {
                let _ = done.reply.send(Ok(server));
            }
        }
    }

    pub(super) async fn timed_out(&mut self) {
        self.deadline.as_mut().await;
        self.fail("Discord didn't assign a voice server. Try again.");
    }

    pub(super) fn fail(&mut self, message: &str) {
        if let Some(pending) = self.pending.take() {
            let _ = pending.reply.send(Err(anyhow!("{message}")));
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::ready::PRIVATE;

    #[tokio::test]
    async fn takes_this_sessions_voice_session_not_another_clients() {
        let tracker = Tracker::from_ready(
            "1".into(),
            &json!({"session_id": "here", "user": {"id": "1"}}),
            Default::default(),
        );
        let (reply, mut answer) = oneshot::channel();
        let mut join = VoiceJoin::new();
        join.start("10".into(), "11".into(), reply);
        let dispatch = |event, data| Dispatch { event, data };
        let state = |session: &str| json!({"guild_id": "10", "user_id": "1", "channel_id": "11", "session_id": session});
        join.apply(&tracker, &dispatch(Event::VoiceStateUpdate, state("phone")));
        join.apply(
            &tracker,
            &dispatch(
                Event::VoiceServerUpdate,
                json!({"guild_id": "10", "token": "t", "endpoint": "e"}),
            ),
        );
        assert!(join.waiting(), "the phone's voice state doesn't answer it");
        join.apply(&tracker, &dispatch(Event::VoiceStateUpdate, state("here")));
        let server = answer.try_recv().unwrap().unwrap();
        assert_eq!(server.session_id, "here");
        assert!(!join.leave("10"), "nothing is under way once answered");
    }

    #[test]
    fn answers_a_dm_join_by_its_channel() {
        let (reply, _) = oneshot::channel();
        let waiting = Pending {
            guild: PRIVATE.into(),
            channel: "20".into(),
            reply,
            session_id: None,
            server: None,
        };
        assert!(waiting.answers(&json!({"guild_id": null, "channel_id": "20"})));
        assert!(!waiting.answers(&json!({"guild_id": null, "channel_id": "21"})));
        assert!(!waiting.answers(&json!({"guild_id": "10", "channel_id": "20"})));
    }
}
