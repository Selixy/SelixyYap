use std::{
    collections::{HashMap, HashSet},
    pin::Pin,
    sync::{Arc, RwLock},
};

use anyhow::Result;
use serde_json::Value;
use tokio::{
    sync::{broadcast, watch},
    time::{Duration, Instant, Sleep},
};

use super::{Live, Snapshot, tracker::Tracker};
use crate::{
    cache,
    event::Event,
    gateway::{Dispatch, Gateway},
    member_list::{ListedMember, MemberList, Presence},
    message::Names,
    ready::PRIVATE,
};

const LISTS: usize = 40;
const LIST_FRESH: Duration = Duration::from_secs(10 * 60);

pub(super) struct MemberLists {
    live: broadcast::Sender<Live>,
    names: Arc<RwLock<Names>>,
    viewing: HashSet<String>,
    asked: HashSet<String>,
    on_screen: Option<String>,
    listing: Option<(String, String)>,
    group: Option<String>,
    kept: Vec<MemberList>,
    shown: Option<MemberList>,
    subscribed: HashMap<String, String>,
    stale: Pin<Box<Sleep>>,
    own: Presence,
}

impl MemberLists {
    pub(super) fn new(
        kept: Vec<MemberList>,
        live: broadcast::Sender<Live>,
        names: Arc<RwLock<Names>>,
        own: Presence,
    ) -> Self {
        Self {
            live,
            names,
            viewing: HashSet::new(),
            asked: HashSet::new(),
            on_screen: None,
            listing: None,
            group: None,
            kept,
            shown: None,
            subscribed: HashMap::new(),
            stale: Box::pin(tokio::time::sleep(LIST_FRESH)),
            own,
        }
    }

    pub(super) fn own_presence(&mut self, tracker: &Tracker, presence: Presence) {
        if self.own != presence {
            self.own = presence;
            self.publish(tracker);
            self.publish_group(tracker);
        }
    }

    pub(super) fn listed(&self) -> Option<(String, u64)> {
        self.shown
            .as_ref()
            .and_then(|list| Some((list.channel().to_owned(), list.count()?)))
    }

    pub(super) async fn connect(&mut self, tracker: &Tracker, gateway: &mut Gateway) -> Result<()> {
        self.shown = self.listing.clone().map(|(guild, channel)| {
            let readers = tracker.readers(&guild, &channel);
            self.take(&guild, &channel, &readers)
        });
        self.subscribed.clear();
        for guild in &self.viewing {
            let mut channel = None;
            if let Some(list) = self.shown.as_ref().filter(|list| list.guild() == guild) {
                self.subscribed
                    .insert(guild.clone(), list.readers().to_owned());
                channel = Some(list.channel().to_owned());
            }
            gateway.subscribe(guild, channel.as_deref()).await?;
        }
        if let Some(guild) = self.on_screen.clone() {
            self.ask(gateway, &guild).await?;
        }
        self.stale.as_mut().reset(Instant::now() + LIST_FRESH);
        Ok(())
    }

    pub(super) fn disconnected(&mut self) {
        if let Some(list) = self.shown.take() {
            self.keep(list);
        }
        self.subscribed.clear();
        self.asked.clear();
    }

    async fn ask(&mut self, gateway: &mut Gateway, guild: &str) -> Result<()> {
        if self.asked.insert(guild.to_owned()) {
            gateway.request_channel_info(guild).await?;
        }
        Ok(())
    }

    pub(super) async fn server_back(&mut self, gateway: &mut Gateway, guild: &str) -> Result<()> {
        if self.asked.contains(guild) || self.on_screen.as_deref() == Some(guild) {
            self.asked.remove(guild);
            self.ask(gateway, guild).await?;
        }
        Ok(())
    }

    pub(super) fn view_offline(
        &mut self,
        snapshots: &watch::Sender<Arc<Snapshot>>,
        guild: String,
        channel: Option<String>,
    ) {
        if guild == PRIVATE {
            self.group = channel;
            self.on_screen = None;
            return;
        }
        self.on_screen = Some(guild.clone());
        if let Some(channel) = channel {
            self.show_kept(snapshots, &guild, &channel);
            self.listing = Some((guild.clone(), channel));
        }
        self.group = None;
        self.viewing.insert(guild);
    }

    pub(super) async fn view(
        &mut self,
        tracker: &Tracker,
        gateway: &mut Gateway,
        guild: String,
        channel: Option<String>,
    ) -> Result<bool> {
        if guild == PRIVATE {
            self.group = channel;
            self.on_screen = None;
            self.publish_group(tracker);
            return Ok(false);
        }
        self.on_screen = Some(guild.clone());
        self.group = None;
        let new = self.viewing.insert(guild.clone());
        self.ask(gateway, &guild).await?;
        let Some(channel) = channel else {
            if new {
                gateway.subscribe(&guild, None).await?;
            }
            return Ok(false);
        };
        self.listing = Some((guild.clone(), channel.clone()));
        let readers = tracker.readers(&guild, &channel);
        match self.shown.as_mut() {
            Some(list) if list.guild() == guild && list.readers() == readers => {
                list.show_for(&channel);
            }
            _ => {
                let list = self.take(&guild, &channel, &readers);
                if let Some(previous) = self.shown.replace(list) {
                    self.keep(previous);
                }
            }
        }
        if self.shown.as_ref().is_some_and(MemberList::synced) {
            self.publish(tracker);
        }
        let sent = self.refresh(gateway).await;
        if new && !self.subscribed.contains_key(&guild) {
            gateway.subscribe(&guild, None).await?;
        }
        sent.map(|()| true)
    }

    pub(super) fn unsent(&self) -> bool {
        self.shown.as_ref().is_some_and(|list| {
            self.subscribed
                .get(list.guild())
                .is_none_or(|readers| readers != list.readers())
        })
    }

    pub(super) async fn went_stale(&mut self) {
        self.stale.as_mut().await;
    }

    pub(super) async fn refresh(&mut self, gateway: &mut Gateway) -> Result<()> {
        let Some(list) = self.shown.as_mut() else {
            return Ok(());
        };
        if self
            .subscribed
            .get(list.guild())
            .is_some_and(|readers| readers == list.readers())
        {
            return Ok(());
        }
        if list.heard_within(LIST_FRESH)
            && let Some(at) = list.stale_at(LIST_FRESH)
        {
            self.stale.as_mut().reset(at.into());
            return Ok(());
        }
        self.subscribed
            .insert(list.guild().to_owned(), list.readers().to_owned());
        gateway.subscribe(list.guild(), Some(list.channel())).await
    }

    pub(super) fn update(&mut self, tracker: &Tracker, data: &Value) -> bool {
        let mut names = self
            .names
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let (mut changed, mut counted) = (false, false);
        if let Some(list) = self.shown.as_mut() {
            let count = list.count();
            changed = list.apply(data, &mut names);
            counted = list.count() != count;
        }
        if !changed {
            for kept in &mut self.kept {
                if kept.apply(data, &mut names) {
                    break;
                }
            }
        }
        drop(names);
        let sent = data["ops"]
            .as_array()
            .is_some_and(|ops| ops.iter().any(|op| op["op"] == "SYNC"));
        if changed && sent {
            cache::keep_lists(
                self.kept
                    .iter()
                    .chain(self.shown.as_ref())
                    .cloned()
                    .collect(),
            );
        }
        if changed {
            self.publish(tracker);
        }
        counted
    }

    pub(super) fn presence(&mut self, tracker: &Tracker, data: &Value) {
        if self.shown.as_mut().is_some_and(|list| list.presence(data)) {
            self.publish(tracker);
        }
    }

    pub(super) fn member_changed(&self, tracker: &Tracker, data: &Value) {
        let user = data["user"]["id"].as_str();
        let listed = self.shown.as_ref().is_some_and(|list| {
            data["guild_id"] == list.guild() && user.is_some_and(|user| list.lists(user))
        });
        if listed {
            self.publish(tracker);
        }
    }

    pub(super) fn user_changed(&self, tracker: &Tracker, data: &Value) {
        let user = data["id"].as_str();
        if self
            .shown
            .as_ref()
            .is_some_and(|list| user.is_some_and(|user| list.lists(user)))
        {
            self.publish(tracker);
        }
    }

    pub(super) fn group_event(&self, tracker: &Tracker, event: &Dispatch) {
        if self.group.is_some()
            && event.data["guild_id"].is_null()
            && matches!(
                event.event,
                Event::ReadySupplemental
                    | Event::PresenceUpdate
                    | Event::UserUpdate
                    | Event::ChannelUpdate
                    | Event::ChannelRecipientAdd
                    | Event::ChannelRecipientRemove
            )
        {
            self.publish_group(tracker);
        }
    }

    pub(super) fn publish_group(&self, tracker: &Tracker) {
        let Some(channel) = &self.group else {
            return;
        };
        if let Some(mut members) = tracker.group_members(channel) {
            self.show_own(&mut members, &tracker.me);
            let _ = self.live.send(Live::Members {
                channel: channel.clone(),
                members,
            });
        }
    }

    fn publish(&self, tracker: &Tracker) {
        let Some(list) = &self.shown else {
            return;
        };
        let server = tracker
            .servers
            .iter()
            .find(|server| server.id == list.guild())
            .map(Arc::as_ref);
        let names = self
            .names
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let mut members = list.members(server, &names);
        self.show_own(&mut members, &tracker.me);
        let _ = self.live.send(Live::Members {
            channel: list.channel().to_owned(),
            members,
        });
    }

    fn show_own(&self, members: &mut [ListedMember], me: &str) {
        if let Some(member) = members.iter_mut().find(|member| member.user_id == me) {
            member.presence = self.own;
        }
    }

    fn show_kept(&self, snapshots: &watch::Sender<Arc<Snapshot>>, guild: &str, channel: &str) {
        let snapshot = snapshots.borrow().clone();
        let Some(server) = snapshot.servers.iter().find(|server| server.id == guild) else {
            return;
        };
        let readers = server.readers(channel);
        let Some(list) = self
            .kept
            .iter()
            .find(|list| list.guild() == guild && list.readers() == readers && list.synced())
        else {
            return;
        };
        let mut members = {
            let names = self
                .names
                .read()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            list.members(Some(server), &names)
        };
        if let Some(me) = &snapshot.user_id {
            self.show_own(&mut members, me);
        }
        let _ = self.live.send(Live::Members {
            channel: channel.to_owned(),
            members,
        });
        if let Some(count) = list.count() {
            snapshots.send_modify(|snapshot| {
                Arc::make_mut(snapshot).listed = Some((channel.to_owned(), count));
            });
        }
    }

    fn keep(&mut self, list: MemberList) {
        if !list.synced() {
            return;
        }
        self.kept
            .retain(|kept| kept.guild() != list.guild() || kept.readers() != list.readers());
        self.kept.push(list);
        if self.kept.len() > LISTS {
            self.kept.remove(0);
        }
        cache::keep_lists(self.kept.clone());
    }

    fn take(&mut self, guild: &str, channel: &str, readers: &str) -> MemberList {
        match self
            .kept
            .iter()
            .position(|list| list.guild() == guild && list.readers() == readers)
        {
            Some(index) => {
                let mut list = self.kept.remove(index);
                list.show_for(channel);
                list
            }
            None => MemberList::new(guild.to_owned(), channel.to_owned(), readers.to_owned()),
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn sync(id: &str) -> Value {
        json!({
            "guild_id": "10", "id": id, "member_count": 1,
            "groups": [{"id": "online", "count": 1}],
            "ops": [{"op": "SYNC", "range": [0, 99], "items": [
                {"group": {"id": "online", "count": 1}},
                {"member": {"user": {"id": "2", "username": "bob"}, "roles": [], "nick": null}},
            ]}],
        })
    }

    #[tokio::test]
    async fn the_list_on_screen_is_kept_through_a_disconnect() {
        let (live, _) = broadcast::channel(8);
        let mut lists = MemberLists::new(Vec::new(), live, Arc::default(), Presence::Online);
        let mut list = MemberList::new("10".into(), "11".into(), "everyone".into());
        list.apply(&sync("everyone"), &mut Names::default());
        assert!(list.synced());
        lists.listing = Some(("10".into(), "11".into()));
        lists.shown = Some(list);
        lists.disconnected();
        assert!(lists.shown.is_none());
        let taken = lists.take("10", "11", "everyone");
        assert!(taken.synced());
        assert_eq!(taken.count(), Some(1));
    }

    #[tokio::test]
    async fn a_channel_shown_before_keeps_its_list() {
        let (live, _) = broadcast::channel(8);
        let names = Arc::<RwLock<Names>>::default();
        let tracker = Tracker::from_ready("1".into(), &json!({}), names.clone());
        let mut lists = MemberLists::new(Vec::new(), live, names, Presence::Online);
        lists.shown = Some(MemberList::new("10".into(), "11".into(), "everyone".into()));
        lists.update(&tracker, &sync("everyone"));
        let second = MemberList::new("10".into(), "12".into(), "3007946959".into());
        let first = lists.shown.replace(second).unwrap();
        lists.keep(first);
        lists.update(
            &tracker,
            &json!({"guild_id": "10", "id": "everyone", "ops": [{"op": "INVALIDATE", "range": [0, 99]}]}),
        );
        lists.update(&tracker, &sync("everyone"));
        assert!(
            !lists.shown.as_ref().unwrap().synced(),
            "the first channel's list isn't the second's"
        );
        let names = lists.names.clone();
        let taken = lists.take("10", "11", "everyone");
        let members = taken.members(None, &names.read().unwrap());
        assert_eq!(members.len(), 1);
    }

    #[tokio::test]
    async fn this_account_shows_the_presence_it_set() {
        let (live, mut shown) = broadcast::channel(8);
        let names = Arc::<RwLock<Names>>::default();
        let tracker = Tracker::from_ready("2".into(), &json!({}), names.clone());
        let mut lists = MemberLists::new(Vec::new(), live, names, Presence::Offline);
        lists.shown = Some(MemberList::new("10".into(), "11".into(), "everyone".into()));
        let mut sync = sync("everyone");
        sync["ops"][0]["items"][1]["member"]["presence"] = json!({"status": "online"});
        lists.update(&tracker, &sync);
        let mut presence = || match shown.try_recv() {
            Ok(Live::Members { members, .. }) => members[0].presence,
            _ => panic!("no member list"),
        };
        assert_eq!(presence(), Presence::Offline);
        lists.own_presence(&tracker, Presence::Idle);
        assert_eq!(presence(), Presence::Idle);
    }
}
