use std::collections::HashMap;

use anyhow::Result;
use tokio::sync::oneshot;

use super::tracker::Tracker;
use crate::{
    event::Event,
    gateway::{Dispatch, Gateway},
};

const FOUND: u64 = 10;

#[derive(Default)]
pub(super) struct MemberSearches {
    waiting: HashMap<String, oneshot::Sender<Vec<String>>>,
    nonce: u64,
}

impl MemberSearches {
    pub(super) async fn start(
        &mut self,
        gateway: &mut Gateway,
        guild: &str,
        query: &str,
        reply: oneshot::Sender<Vec<String>>,
    ) -> Result<()> {
        if gateway.members_held(guild) {
            let _ = reply.send(Vec::new());
            return Ok(());
        }
        let nonce = self.wait(reply);
        gateway.search_members(guild, query, FOUND, &nonce).await
    }

    pub(super) async fn members(
        &mut self,
        gateway: &mut Gateway,
        guild: &str,
        users: &[String],
        reply: oneshot::Sender<Vec<String>>,
    ) -> Result<()> {
        if gateway.members_held(guild) {
            let _ = reply.send(Vec::new());
            return Ok(());
        }
        let nonce = self.wait(reply);
        gateway.request_members(guild, users, Some(&nonce)).await
    }

    fn wait(&mut self, reply: oneshot::Sender<Vec<String>>) -> String {
        self.nonce += 1;
        let nonce = format!("selixyyap-search-{}", self.nonce);
        self.waiting.retain(|_, reply| !reply.is_closed());
        self.waiting.insert(nonce.clone(), reply);
        nonce
    }

    pub(super) fn answer(&mut self, tracker: &mut Tracker, event: &Dispatch) -> Option<bool> {
        if event.event == Event::RateLimited {
            let reply = event.data["meta"]["nonce"]
                .as_str()
                .and_then(|nonce| self.waiting.remove(nonce))?;
            let _ = reply.send(Vec::new());
            return Some(false);
        }
        let reply = event.data["nonce"]
            .as_str()
            .and_then(|nonce| self.waiting.remove(nonce))?;
        let changed = tracker.apply(&event.event, &event.data);
        let found = event.data["members"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|member| member["user"]["id"].as_str())
            .map(str::to_owned)
            .collect();
        let _ = reply.send(found);
        Some(changed)
    }
}
