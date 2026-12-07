use super::*;
use std::{collections::VecDeque, sync::Mutex};

#[derive(Default)]
pub(super) struct PreviewCache {
    pictures: VecDeque<(String, Arc<Picture>)>,
    bytes: usize,
    pub(super) texts: super::text_previews::TextCache,
}

pub(super) const PREVIEW_CACHE_BYTES: usize = 8 * 1024 * 1024;
pub(super) type SharedPreviews = Arc<Mutex<PreviewCache>>;

impl PreviewCache {
    pub(super) fn get(&mut self, url: &str) -> Option<Arc<Picture>> {
        let index = self.pictures.iter().position(|(key, _)| key == url)?;
        let kept = self.pictures.remove(index).unwrap();
        let picture = kept.1.clone();
        self.pictures.push_back(kept);
        Some(picture)
    }

    pub(super) fn insert(&mut self, url: String, picture: Arc<Picture>) {
        if let Some(index) = self.pictures.iter().position(|(key, _)| key == &url) {
            self.bytes -= self.pictures.remove(index).unwrap().1.rgba.len();
        }
        let bytes = picture.rgba.len();
        if bytes > PREVIEW_CACHE_BYTES {
            return;
        }
        while self.bytes + bytes > PREVIEW_CACHE_BYTES {
            self.bytes -= self.pictures.pop_front().unwrap().1.rgba.len();
        }
        self.bytes += bytes;
        self.pictures.push_back((url, picture));
    }
}

#[derive(Default)]
pub struct Channels {
    pub(super) open: Option<OpenChannel>,
    pub(super) aside: Option<OpenChannel>,
    pub(super) recent: Vec<OpenChannel>,
    pub(super) previews: SharedPreviews,
    pub(super) typing: HashMap<String, Vec<Typist>>,
    pub(super) typed: Option<(String, Instant)>,
    pub(super) searches: Arc<std::sync::atomic::AtomicU64>,
}

pub(super) struct Typist {
    pub(super) user: String,
    pub(super) name: String,
    pub(super) until: Instant,
}

pub(super) const SEARCH_PAUSE: Duration = Duration::from_millis(300);

impl Channels {
    pub(super) fn typing_changed(
        &mut self,
        room: &str,
        discord: Option<&Discord>,
        events: &UnboundedSender<Event>,
    ) {
        let people = discord.map(|discord| discord.snapshots().borrow().clone());
        let names = self.typing_names(room, people.as_deref());
        let _ = events.send(Event::Typing {
            room: room.to_owned(),
            names,
        });
    }

    fn typing_names(&mut self, room: &str, people: Option<&Snapshot>) -> Vec<String> {
        let now = Instant::now();
        let Some(typing) = self.typing.get_mut(room) else {
            return Vec::new();
        };
        typing.retain(|typist| {
            typist.until > now
                && people.is_none_or(|people| {
                    let user = &typist.user;
                    !people.blocked.contains(user) && !people.ignored.contains(user)
                })
        });
        let names = typing.iter().map(|typist| typist.name.clone()).collect();
        if typing.is_empty() {
            self.typing.remove(room);
        }
        names
    }

    pub(super) fn typed_by(&mut self, room: &str, user: &str, name: String) {
        let until = Instant::now() + TYPING;
        let typing = self.typing.entry(room.to_owned()).or_default();
        match typing.iter_mut().find(|typist| typist.user == user) {
            Some(typist) => {
                typist.name = name;
                typist.until = until;
            }
            None => typing.push(Typist {
                user: user.to_owned(),
                name,
                until,
            }),
        }
    }

    pub(super) fn close(&mut self) {
        let channel = self.open.take();
        self.keep(channel);
    }

    pub(super) fn close_aside(&mut self) {
        let channel = self.aside.take();
        self.keep(channel);
    }

    fn keep(&mut self, channel: Option<OpenChannel>) {
        if let Some(mut channel) = channel {
            channel.shelve();
            self.recent.push(channel);
            if self.recent.len() > KEPT_CHANNELS {
                let mut gone = self.recent.remove(0);
                save(gone.take_changes());
            }
        }
    }

    pub(super) fn follow(&mut self, event: &Live) {
        for kept in &mut self.recent {
            if kept.live(event) {
                kept.trim();
            }
        }
    }

    pub(super) fn missed(&mut self) {
        for channel in self
            .open
            .iter_mut()
            .chain(&mut self.aside)
            .chain(&mut self.recent)
        {
            channel.missed();
        }
    }

    pub(super) fn save(&mut self) {
        for channel in self
            .open
            .iter_mut()
            .chain(&mut self.aside)
            .chain(&mut self.recent)
        {
            save(channel.take_changes());
        }
    }

    pub(super) fn reopen(&mut self, room: &str) -> Option<OpenChannel> {
        let index = self
            .recent
            .iter()
            .position(|channel| channel.room == room)?;
        Some(self.recent.remove(index))
    }

    pub(super) fn get_mut(&mut self, room: &str) -> Option<&mut OpenChannel> {
        self.open
            .iter_mut()
            .chain(&mut self.aside)
            .chain(&mut self.recent)
            .find(|channel| channel.room == room)
    }

    pub(super) fn shown_mut(&mut self, room: &str) -> Option<&mut OpenChannel> {
        self.open
            .iter_mut()
            .chain(&mut self.aside)
            .find(|channel| channel.room == room)
    }

    pub(super) fn is_open(&self, room: &str) -> bool {
        self.open
            .iter()
            .chain(&self.aside)
            .any(|channel| channel.room == room)
    }
}

pub(super) fn save(saved: Option<(String, Vec<Message>)>) {
    if let Some((channel, messages)) = saved {
        tokio::task::spawn_blocking(move || {
            selixyyap_discord::cache::save_messages(&channel, messages);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(bytes: usize) -> Arc<Picture> {
        Arc::new(Picture {
            rgba: selixyyap_model::chat::Pixels::new(0, 0, vec![0; bytes]),
            ..Default::default()
        })
    }

    fn typing(channels: &mut Channels, user: &str) {
        channels.typed_by("room", user, format!("name-{user}"));
    }

    #[test]
    fn typists_keep_their_order_of_arrival() {
        let mut channels = Channels::default();
        for user in ["b", "a", "c", "a"] {
            typing(&mut channels, user);
        }
        assert_eq!(
            channels.typing_names("room", None),
            ["name-b", "name-a", "name-c"]
        );
    }

    #[test]
    fn blocked_and_ignored_typists_leave_the_line() {
        let mut channels = Channels::default();
        for user in ["a", "b", "c"] {
            typing(&mut channels, user);
        }
        let people = Snapshot {
            blocked: Arc::from(["a".to_owned()]),
            ignored: Arc::from(["c".to_owned()]),
            ..Default::default()
        };
        assert_eq!(channels.typing_names("room", Some(&people)), ["name-b"]);
        assert_eq!(channels.typing_names("room", None), ["name-b"]);
    }

    #[test]
    fn previews_evict_by_bytes_and_recent_use_without_invalidating_visible_handles() {
        let mut cache = PreviewCache::default();
        let first = picture(PREVIEW_CACHE_BYTES / 2);
        let weak = Arc::downgrade(&first);
        cache.insert("first".into(), first.clone());
        cache.insert("second".into(), picture(PREVIEW_CACHE_BYTES / 2));
        assert!(Arc::ptr_eq(&first, &cache.get("first").unwrap()));
        cache.insert("third".into(), picture(PREVIEW_CACHE_BYTES / 2));
        assert!(
            cache.get("second").is_none(),
            "least recently used leaves first"
        );
        cache.insert("fourth".into(), picture(PREVIEW_CACHE_BYTES / 2));
        assert!(cache.get("first").is_none());
        assert!(
            weak.upgrade().is_some(),
            "a visible row still owns its handle"
        );
        drop(first);
        assert!(
            weak.upgrade().is_none(),
            "eviction releases the cache's ownership"
        );
        assert_eq!(cache.bytes, PREVIEW_CACHE_BYTES);
        cache.insert("third".into(), picture(64));
        assert_eq!(cache.bytes, PREVIEW_CACHE_BYTES / 2 + 64);
        cache.insert("oversized".into(), picture(PREVIEW_CACHE_BYTES + 1));
        assert!(cache.get("oversized").is_none());
        assert_eq!(cache.bytes, PREVIEW_CACHE_BYTES / 2 + 64);
    }
}
