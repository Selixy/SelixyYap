use selixyyap_discord::{
    api::{Refused, Span, Stalled},
    marked::MarkedServer,
    ready::Deletes,
};

use std::sync::Mutex;

use selixyyap_discord::upload_progress::UploadProgress;
use selixyyap_model::chat::{SendOptions, Uploading};

use super::clyde::{self, Clyde, SendError};
use super::source::kept_source;
use super::{
    channels::SharedPreviews,
    embed::chat_embed,
    local_media::{self, Handover, Media},
    render::{
        chat_card, chat_notice, chat_poll, chat_voice, custom_emoji, rendered, sent_id,
        system_body, used_command,
    },
    *,
};

const NEW_MEMBER_MS: u64 = 7 * 24 * 60 * 60 * 1000;

#[derive(Default)]
pub(super) struct Pending {
    pub(super) nonce: String,
    pub(super) body: String,
    pub(super) reply: Option<String>,
    pub(super) options: SendOptions,
    pub(super) files: Vec<PendingFile>,
    pub(super) failed: bool,
    pub(super) sent: u64,
    pub(super) sending: Option<tokio::task::AbortHandle>,
}

pub(super) struct PendingFile {
    pub(super) path: PathBuf,
    pub(super) name: String,
    pub(super) size: u64,
    pub(super) spoiler: bool,
    pub(super) media: Option<Media>,
    pub(super) dimensions: Option<(u32, u32)>,
    pub(super) picture: Option<Arc<Picture>>,
}

impl Pending {
    fn total(&self) -> u64 {
        self.files.iter().map(|file| file.size).sum()
    }

    fn cancellable(&self) -> bool {
        self.failed || (!self.files.is_empty() && self.sent < self.total())
    }

    pub(super) fn upload(&self) -> Option<Uploading> {
        (!self.failed && !self.files.is_empty()).then(|| Uploading {
            sent: self.sent,
            total: self.total(),
        })
    }
}

#[derive(Default)]
pub(super) struct Run {
    pub(super) messages: BTreeMap<u64, Message>,
    pub(super) complete: bool,
    hidden: Option<u64>,
}

impl Run {
    fn earliest(&self) -> Option<u64> {
        let oldest = self.messages.keys().next().copied();
        self.hidden.into_iter().chain(oldest).min()
    }

    fn started(&mut self, page: &Page) {
        if !page.full {
            self.complete = true;
        }
        if let Some(oldest) = page.oldest
            && self
                .messages
                .keys()
                .next()
                .is_none_or(|&first| oldest < first)
        {
            self.hidden = Some(oldest);
        }
    }

    fn fit(&mut self, page: &Page) {
        let since = page.oldest.filter(|_| page.full).unwrap_or(0);
        if page.full
            && self
                .messages
                .keys()
                .next_back()
                .is_some_and(|&newest| newest < since)
        {
            *self = Self::default();
            return;
        }
        let Some(last) = page.messages.last() else {
            if !page.full {
                self.messages.clear();
                self.hidden = None;
            }
            return;
        };
        let until = last.order();
        let listed: HashSet<u64> = page.messages.iter().map(Message::order).collect();
        self.messages.retain(|order, message| {
            *order < since || *order > until || listed.contains(order) || message.ephemeral
        });
    }

    fn keep_newest(&mut self, count: usize) {
        while self.messages.len() > count {
            self.messages.pop_first();
            self.hidden = None;
            self.complete = false;
        }
    }
}

const KEPT_ABOVE_VIEW: usize = 50;
const LET_GO_AFTER: usize = 100;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Load {
    Latest,
    Earlier,
    Later,
    Around(u64),
}

pub struct OpenChannel {
    pub room: String,
    pub(super) guild: String,
    pub(super) channel: String,
    pub(super) members_of: String,
    pub(super) shown: Run,
    pub(super) latest: Option<Run>,
    pub(super) pending: Vec<Pending>,
    pub(super) clydes: Vec<Clyde>,
    pub(super) sent: HashSet<String>,
    deleted: HashSet<u64>,
    reacting: Arc<Mutex<HashSet<(String, String)>>>,
    pub(super) loading_earlier: bool,
    pub(super) loading_later: bool,
    pub(super) focusing: bool,
    pub(super) generation: u64,
    pub(super) loaded: bool,
    pub(super) synced: bool,
    pub(super) dirty: bool,
    pub(super) pictures: HashMap<String, Option<Arc<Picture>>>,
    pub(super) requested: HashSet<String>,
    pub(super) texts: super::text_previews::Texts,
    pub(super) visible: HashSet<u64>,
    originals: HashMap<String, bool>,
    pub(super) previews: SharedPreviews,
    pub(super) handover: Handover,
    pub(super) rendered: HashMap<u64, Arc<ChatMessage>>,
    rendered_with: Rendering,
    pub(super) topic_sent: Option<(Option<Arc<str>>, u64)>,
    pub(super) tasks: JoinSet<()>,
}

impl OpenChannel {
    pub(super) fn open(
        discord: &Discord,
        room: &str,
        beside: bool,
        done: &UnboundedSender<Done>,
        previews: SharedPreviews,
    ) -> Option<Self> {
        let mut open = Self::new(room)?;
        open.previews = previews;
        if let Some(parent) = discord
            .snapshots()
            .borrow()
            .servers
            .iter()
            .find(|server| server.id == open.guild)
            .and_then(|server| server.channel(&open.channel))
            .filter(|channel| channel.thread.is_some())
            .and_then(|thread| thread.parent.clone())
        {
            open.members_of = parent;
        }
        for message in selixyyap_discord::cache::messages(&open.channel) {
            open.shown.messages.insert(message.order(), message);
            open.loaded = true;
        }
        if beside {
            discord.beside(&open.guild, Some(&open.channel));
        } else {
            discord.view(&open.guild, Some(&open.channel));
        }
        open.load(discord, done, Load::Latest);
        Some(open)
    }

    pub(super) fn new(room: &str) -> Option<Self> {
        let (guild, channel) = discord::parse_room(room)?;
        Some(Self {
            room: room.to_owned(),
            guild: guild.to_owned(),
            channel: channel.to_owned(),
            members_of: channel.to_owned(),
            shown: Run::default(),
            latest: None,
            pending: Vec::new(),
            clydes: Vec::new(),
            sent: HashSet::new(),
            deleted: HashSet::new(),
            reacting: Arc::default(),
            loading_earlier: false,
            loading_later: false,
            focusing: false,
            generation: 0,
            loaded: false,
            synced: false,
            dirty: false,
            pictures: HashMap::new(),
            requested: HashSet::new(),
            texts: Default::default(),
            visible: HashSet::new(),
            originals: HashMap::new(),
            previews: SharedPreviews::default(),
            handover: Handover::new(),
            rendered: HashMap::new(),
            rendered_with: Rendering::default(),
            topic_sent: None,
            tasks: JoinSet::new(),
        })
    }

    pub fn detached(&self) -> bool {
        self.latest.is_some()
    }

    pub(super) fn history(&self) -> History {
        History::Loaded {
            start: self.shown.complete,
            present: !self.detached(),
        }
    }

    pub fn refresh(&mut self, discord: &Discord, done: &UnboundedSender<Done>) {
        self.load(discord, done, Load::Latest);
    }

    pub(super) fn latest_due(&self, discord: &Discord) -> bool {
        !self.synced
            && !matches!(
                discord.snapshots().borrow().status,
                Status::Offline(_) | Status::SignedOut | Status::Reconnecting
            )
    }

    pub(super) fn missed(&mut self) {
        self.synced = false;
    }

    pub fn earlier(&mut self, discord: &Discord, done: &UnboundedSender<Done>) -> bool {
        if self.shown.complete {
            return false;
        }
        if !std::mem::replace(&mut self.loading_earlier, true) {
            self.load(discord, done, Load::Earlier);
        }
        true
    }

    pub fn later(&mut self, discord: &Discord, done: &UnboundedSender<Done>) -> bool {
        self.join();
        if !self.detached() {
            return false;
        }
        if !std::mem::replace(&mut self.loading_later, true) {
            self.load(discord, done, Load::Later);
        }
        true
    }

    pub fn around(&mut self, discord: &Discord, done: &UnboundedSender<Done>, order: u64) -> bool {
        if self.reaches(order) {
            return false;
        }
        self.replaced();
        self.focusing = true;
        self.load(discord, done, Load::Around(order));
        true
    }

    pub(super) fn reaches(&self, order: u64) -> bool {
        self.loaded
            && !self.detached()
            && !self.focusing
            && (self.shown.complete || self.earliest().is_some_and(|earliest| earliest <= order))
    }

    pub fn present(&mut self) {
        if let Some(latest) = self.latest.take() {
            self.shown = latest;
            self.replaced();
        } else if self.focusing {
            self.replaced();
        }
    }

    fn replaced(&mut self) {
        self.generation += 1;
        self.loading_earlier = false;
        self.loading_later = false;
        self.focusing = false;
    }

    pub(super) fn earliest(&self) -> Option<u64> {
        self.shown.earliest()
    }

    fn load(&mut self, discord: &Discord, done: &UnboundedSender<Done>, load: Load) {
        if load == Load::Latest && discord.snapshots().borrow().status != Status::Online {
            return;
        }
        let anchor = match load {
            Load::Latest => None,
            Load::Earlier => self.earliest(),
            Load::Later => self.shown.messages.keys().next_back().copied(),
            Load::Around(order) => Some(order),
        }
        .map(|order| order.to_string());
        let (discord, done) = (discord.clone(), done.clone());
        let (room, guild, channel) = (self.room.clone(), self.guild.clone(), self.channel.clone());
        let generation = self.generation;
        self.tasks.spawn(async move {
            let started = std::time::Instant::now();
            let span = match (load, anchor.as_deref()) {
                (Load::Earlier, Some(id)) => Span::Before(id),
                (Load::Later, Some(id)) => Span::After(id),
                (Load::Around(_), Some(id)) => Span::Around(id),
                _ => Span::Latest,
            };
            let result = discord
                .history(&guild, &channel, span)
                .await
                .map_err(|error| error.to_string());
            tracing::debug!(
                elapsed_ms = started.elapsed().as_millis() as u64,
                ok = result.is_ok(),
                "a channel's history page was fetched"
            );
            let _ = done.send(Done::History {
                room,
                load,
                generation,
                result,
            });
        });
    }

    pub fn loaded(&mut self, load: Load, page: Page) {
        self.loaded = true;
        self.dirty = true;
        match load {
            Load::Latest => {
                self.synced = true;
                let run = self.latest.as_mut().unwrap_or(&mut self.shown);
                run.fit(&page);
                if !page.full {
                    run.complete = true;
                }
                let detached = self.latest.is_some();
                for message in page.messages {
                    if detached {
                        self.insert_latest(message);
                    } else {
                        self.insert(message);
                    }
                }
                let run = self.latest.as_mut().unwrap_or(&mut self.shown);
                if let Some(oldest) = page.oldest
                    && run
                        .messages
                        .keys()
                        .next()
                        .is_none_or(|&first| oldest < first)
                {
                    run.hidden = Some(oldest);
                }
            }
            Load::Earlier => {
                self.loading_earlier = false;
                self.shown.started(&page);
                for message in page.messages {
                    self.insert(message);
                }
                if self.detached() {
                    while self.shown.messages.len() > KEPT_MESSAGES {
                        self.shown.messages.pop_last();
                    }
                }
            }
            Load::Later => {
                self.loading_later = false;
                for message in page.messages {
                    self.insert(message);
                }
                if !page.full {
                    self.attach();
                }
            }
            Load::Around(_) => {
                self.focusing = false;
                let shown = std::mem::take(&mut self.shown);
                if self.latest.is_none() {
                    self.latest = Some(shown);
                }
                self.shown.started(&Page {
                    messages: vec![],
                    ..page
                });
                for message in page.messages {
                    self.insert(message);
                }
                if page.newest {
                    self.attach();
                }
            }
        }
        self.join();
    }

    fn join(&mut self) {
        let reached = self.latest.as_ref().is_some_and(|latest| {
            match (
                self.shown.messages.keys().next_back(),
                latest.messages.keys().next(),
            ) {
                (Some(newest), Some(oldest)) => newest >= oldest,
                _ => false,
            }
        });
        if reached {
            self.attach();
        }
    }

    fn attach(&mut self) {
        if let Some(latest) = self.latest.take() {
            for (order, message) in latest.messages {
                self.rendered.remove(&order);
                self.shown.messages.insert(order, message);
            }
        }
    }

    pub(super) fn shelve(&mut self) {
        self.present();
        self.trim();
        self.pictures.clear();
        self.requested.clear();
        self.texts.clear();
        self.handover.clear();
        self.visible.clear();
        self.originals.clear();
        self.rendered = HashMap::new();
    }

    pub(super) fn trim(&mut self) {
        self.latest
            .as_mut()
            .unwrap_or(&mut self.shown)
            .keep_newest(KEPT_MESSAGES);
    }

    pub(super) fn take_changes(&mut self) -> Option<(String, Vec<Message>)> {
        if !std::mem::take(&mut self.dirty) {
            return None;
        }
        let newest = &self.latest.as_ref().unwrap_or(&self.shown).messages;
        let kept = || newest.values().filter(|message| !message.ephemeral);
        let skip = kept()
            .count()
            .saturating_sub(selixyyap_discord::cache::CHANNEL_MESSAGES);
        Some((self.channel.clone(), kept().skip(skip).cloned().collect()))
    }

    pub fn dismiss(&mut self, item: &str) -> bool {
        if let Some(nonce) = item.strip_prefix("c:") {
            let before = self.clydes.len();
            self.clydes.retain(|clyde| clyde.after != nonce);
            return self.clydes.len() != before;
        }
        let Some(order) = item
            .strip_prefix("d:")
            .and_then(|id| id.parse::<u64>().ok())
        else {
            return false;
        };
        if !self.message(order).is_some_and(|message| message.ephemeral) {
            return false;
        }
        self.shown.messages.remove(&order);
        if let Some(latest) = &mut self.latest {
            latest.messages.remove(&order);
        }
        self.rendered.remove(&order);
        self.deleted.insert(order);
        true
    }

    fn insert(&mut self, message: Message) {
        if self.deleted.contains(&message.order()) {
            return;
        }
        self.dirty = true;
        if let Some(nonce) = &message.nonce {
            self.confirm(nonce);
        }
        self.rendered.remove(&message.order());
        self.shown.messages.insert(message.order(), message);
    }

    fn insert_latest(&mut self, message: Message) {
        if self.deleted.contains(&message.order()) {
            return;
        }
        if let Some(nonce) = &message.nonce {
            self.confirm(nonce);
        }
        if let Some(latest) = &mut self.latest {
            self.dirty = true;
            latest.messages.insert(message.order(), message);
        }
    }

    pub(super) fn message(&self, order: u64) -> Option<&Message> {
        self.shown
            .messages
            .get(&order)
            .or_else(|| self.latest.as_ref()?.messages.get(&order))
    }

    pub fn live(&mut self, event: &Live) -> bool {
        if let Live::Deleted { channel, id } = event
            && *channel == self.channel
        {
            self.deleted.insert(id.parse().unwrap_or_default());
        }
        if self.latest.is_some() {
            if let Live::Created(message) = event
                && message.channel_id == self.channel
            {
                self.insert_latest(message.clone());
            } else if let Some(latest) = &mut self.latest {
                self.dirty |= change(&mut latest.messages, &self.channel, event).is_some();
            }
            if let Some(latest) = &mut self.latest {
                latest.keep_newest(KEPT_MESSAGES);
            }
        }
        let changed = self.apply_live(event);
        self.dirty |= changed;
        changed
    }

    pub(super) fn names_changed(&mut self, discord: &Discord) -> bool {
        let changed = discord.names_version() != self.rendered_with.names;
        self.dirty |= changed;
        changed
    }

    fn apply_live(&mut self, event: &Live) -> bool {
        match event {
            Live::Created(message) if message.channel_id == self.channel => {
                if self.detached() {
                    return false;
                }
                self.insert(message.clone());
                true
            }
            Live::Names => true,
            _ => match change(&mut self.shown.messages, &self.channel, event) {
                Some(order) => {
                    self.rendered.remove(&order);
                    true
                }
                None => false,
            },
        }
    }

    pub(super) fn let_go_above_view(&mut self) -> bool {
        let messages = &self.shown.messages;
        if self.detached() || messages.len() <= KEPT_MESSAGES + LET_GO_AFTER {
            return false;
        }
        let Some(oldest) = self.visible.iter().min() else {
            return false;
        };
        let in_view = messages.range(oldest..).count();
        let keep = (in_view + KEPT_ABOVE_VIEW).max(KEPT_MESSAGES);
        if messages.len() <= keep + LET_GO_AFTER {
            return false;
        }
        self.shown.keep_newest(keep);
        true
    }

    pub fn send(
        &mut self,
        discord: &Discord,
        done: &UnboundedSender<Done>,
        body: String,
        reply: Option<String>,
        options: SendOptions,
        files: Vec<OutgoingFile>,
    ) -> Result<(), &'static str> {
        if (body.trim().is_empty() && files.is_empty()) || body.chars().count() > MAX_CHARS {
            return Err("Discord messages must contain text and be at most 2,000 characters.");
        }
        if files.len() > selixyyap_discord::api::MAX_FILES {
            return Err("A Discord message carries up to 10 files.");
        }
        let files = files
            .into_iter()
            .map(|OutgoingFile { path, spoiler }| {
                let metadata =
                    std::fs::metadata(&path).map_err(|_| "SelixyYap could not read a file.")?;
                let name = path
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .filter(|_| metadata.is_file())
                    .ok_or("Choose a file to send.")?;
                let media = local_media::media(&name);
                Ok(PendingFile {
                    dimensions: local_media::dimensions(&path, media),
                    path,
                    name,
                    size: metadata.len(),
                    spoiler,
                    media,
                    picture: None,
                })
            })
            .collect::<Result<Vec<_>, &'static str>>()?;
        let reply = match reply {
            Some(item) => Some(
                sent_id(&item)
                    .ok_or("You can reply once that message has been sent.")?
                    .to_owned(),
            ),
            None => None,
        };
        self.queue(discord, done, body, reply, options, files);
        Ok(())
    }

    fn queue(
        &mut self,
        discord: &Discord,
        done: &UnboundedSender<Done>,
        body: String,
        reply: Option<String>,
        options: SendOptions,
        files: Vec<PendingFile>,
    ) {
        let nonce = selixyyap_discord::message::nonce();
        self.sent.insert(nonce.clone());
        self.read_local(done, &nonce, &files);
        self.pending.push(Pending {
            nonce: nonce.clone(),
            body,
            reply,
            options,
            files,
            ..Default::default()
        });
        self.start_send(discord, done, &nonce);
    }

    fn start_send(&mut self, discord: &Discord, done: &UnboundedSender<Done>, nonce: &str) {
        let Some(pending) = self
            .pending
            .iter_mut()
            .find(|pending| pending.nonce == nonce)
        else {
            return;
        };
        pending.failed = false;
        pending.sent = 0;
        let (discord, done) = (discord.clone(), done.clone());
        let (room, guild, channel) = (self.room.clone(), self.guild.clone(), self.channel.clone());
        let (nonce, body, reply, options) = (
            nonce.to_owned(),
            pending.body.clone(),
            pending.reply.clone(),
            pending.options,
        );
        let files: Vec<_> = pending
            .files
            .iter()
            .map(|file| (file.path.clone(), file.name.clone(), file.spoiler))
            .collect();
        let task = tokio::spawn(async move {
            let result = async {
                let mut read = Vec::with_capacity(files.len());
                for (path, name, spoiler) in files {
                    let data = tokio::fs::read(&path)
                        .await
                        .map_err(|_| SendError::from(format!("SelixyYap could not read {name}.")))?;
                    read.push((upload_name(&name, spoiler), data));
                }
                let progress = (!read.is_empty()).then(|| {
                    let total = read.iter().map(|(_, data)| data.len() as u64).sum();
                    let (done, room, nonce) = (done.clone(), room.clone(), nonce.clone());
                    Arc::new(UploadProgress::new(total, move |sent| {
                        let _ = done.send(Done::Uploading {
                            room: room.clone(),
                            nonce: nonce.clone(),
                            sent,
                        });
                    }))
                });
                let sending = selixyyap_discord::api::Sending {
                    nonce: &nonce,
                    reply: reply.as_deref(),
                    ping_reply: !options.quiet_reply,
                    silent: options.silent,
                };
                discord
                    .send(&guild, &channel, &body, sending, read, progress)
                    .await
                    .map_err(|error| SendError::of(&error))
            }
            .await;
            let _ = done.send(Done::Sent {
                room,
                nonce,
                result,
            });
        });
        pending.sending = Some(task.abort_handle());
    }

    pub fn sent(&mut self, nonce: &str, result: Result<Message, SendError>) -> Option<String> {
        match result {
            Ok(message) => {
                self.confirm(nonce);
                self.insert(message);
                None
            }
            Err(error) => {
                for pending in &mut self.pending {
                    if pending.nonce == nonce {
                        pending.failed = true;
                        pending.sending = None;
                    }
                }
                self.clydes.retain(|clyde| clyde.after != nonce);
                match error.clyde(nonce, &self.guild) {
                    Some(clyde) => {
                        self.clydes.push(clyde);
                        None
                    }
                    None => Some(error.text),
                }
            }
        }
    }

    pub fn retry(&mut self, discord: &Discord, done: &UnboundedSender<Done>, item: &str) {
        if let Some(nonce) = item.strip_prefix("n:")
            && self
                .pending
                .iter()
                .any(|pending| pending.nonce == nonce && pending.failed)
        {
            self.start_send(discord, done, nonce);
        }
    }

    pub fn cancel(&mut self, item: &str) -> bool {
        let Some(index) = self.pending.iter().position(|pending| {
            Some(pending.nonce.as_str()) == item.strip_prefix("n:") && pending.cancellable()
        }) else {
            return false;
        };
        let pending = self.pending.remove(index);
        if let Some(sending) = pending.sending {
            sending.abort();
        }
        true
    }

    pub(super) fn uploading(&mut self, nonce: &str, sent: u64) -> bool {
        let Some(pending) = self
            .pending
            .iter_mut()
            .find(|pending| pending.nonce == nonce && !pending.failed)
        else {
            return false;
        };
        pending.sent = sent;
        true
    }

    fn read_local(&mut self, done: &UnboundedSender<Done>, nonce: &str, files: &[PendingFile]) {
        for (index, file) in files.iter().enumerate() {
            let Some(media) = file.media else {
                continue;
            };
            let (done, room, nonce, path) =
                (done.clone(), self.room.clone(), nonce.to_owned(), file.path.clone());
            self.tasks.spawn(async move {
                let shown = tokio::task::spawn_blocking(move || local_media::preview(&path, media))
                    .await
                    .ok()
                    .flatten();
                let _ = done.send(Done::LocalPicture {
                    room,
                    nonce,
                    index,
                    shown,
                });
            });
        }
    }

    pub(super) fn local_picture(
        &mut self,
        nonce: &str,
        index: usize,
        shown: local_media::Shown,
    ) -> bool {
        let Some(file) = self
            .pending
            .iter_mut()
            .find(|pending| pending.nonce == nonce)
            .and_then(|pending| pending.files.get_mut(index))
        else {
            return false;
        };
        let Some((side, picture)) = shown else {
            return false;
        };
        file.dimensions = Some(side);
        file.picture = Some(Arc::new(picture));
        true
    }

    fn confirm(&mut self, nonce: &str) {
        let Some(at) = self.pending.iter().position(|pending| pending.nonce == nonce) else {
            return;
        };
        let pending = self.pending.remove(at);
        if pending.files.iter().any(|file| file.picture.is_some()) {
            let pictures = pending.files.into_iter().map(|file| file.picture).collect();
            self.handover.insert(nonce.to_owned(), pictures);
        }
    }

    fn handed(&self, message: &Message, index: usize) -> Option<Arc<Picture>> {
        let pictures = self.handover.get(message.nonce.as_ref()?)?;
        pictures.get(index)?.clone()
    }

    fn release_handover(&mut self) {
        let pictures = &self.pictures;
        let loaded = |message: &Message| {
            message.attachments.iter().all(|attachment| {
                attachment
                    .preview_url
                    .iter()
                    .chain(&attachment.still_url)
                    .any(|url| pictures.get(url).is_some_and(Option::is_some))
                    || attachment.preview_url.is_none()
            })
        };
        let confirmed: HashSet<&String> = self
            .shown
            .messages
            .values()
            .filter(|message| loaded(message))
            .filter_map(|message| message.nonce.as_ref())
            .collect();
        self.handover.retain(|nonce, _| !confirmed.contains(nonce));
    }

    pub fn edit(
        &mut self,
        discord: &Discord,
        done: &UnboundedSender<Done>,
        item: String,
        body: String,
    ) -> Result<(), &'static str> {
        if body.trim().is_empty() || body.chars().count() > MAX_CHARS {
            return Err("Discord messages must contain text and be at most 2,000 characters.");
        }
        let id = sent_id(&item)
            .ok_or("Only sent messages can be edited.")?
            .to_owned();
        let (discord, done) = (discord.clone(), done.clone());
        let (room, channel) = (self.room.clone(), self.channel.clone());
        tokio::spawn(async move {
            let result = discord
                .edit(&channel, &id, &body)
                .await
                .map_err(|error| error.to_string());
            let _ = done.send(Done::Edited { room, item, result });
        });
        Ok(())
    }

    pub fn edited(&mut self, message: Message) {
        self.live(&Live::Updated(message));
    }

    pub fn delete(&mut self, discord: &Discord, done: &UnboundedSender<Done>, item: &str) {
        let Some(id) = sent_id(item).map(str::to_owned) else {
            return;
        };
        let (discord, done) = (discord.clone(), done.clone());
        let (room, channel) = (self.room.clone(), self.channel.clone());
        tokio::spawn(async move {
            let result = discord
                .delete(&channel, &id)
                .await
                .map_err(|error| format!("Could not delete the message: {error}"));
            let _ = done.send(Done::Deleted { room, id, result });
        });
    }

    pub fn pin(
        &mut self,
        discord: &Discord,
        done: &UnboundedSender<Done>,
        item: &str,
        pinned: bool,
    ) {
        let Some(id) = sent_id(item).map(str::to_owned) else {
            return;
        };
        let (discord, done) = (discord.clone(), done.clone());
        let (room, channel) = (self.room.clone(), self.channel.clone());
        tokio::spawn(async move {
            let result = discord.pin(&channel, &id, pinned).await.map_err(|error| {
                format!(
                    "Could not {} the message: {error}",
                    if pinned { "pin" } else { "unpin" }
                )
            });
            let _ = done.send(Done::Pinned {
                room,
                id,
                pinned,
                result,
            });
        });
    }

    pub fn pinned(&mut self, id: &str, pinned: bool) {
        let order = id.parse().unwrap_or_default();
        for run in std::iter::once(&mut self.shown).chain(self.latest.as_mut()) {
            if let Some(message) = run.messages.get_mut(&order)
                && message.pinned != pinned
            {
                message.pinned = pinned;
                self.dirty = true;
            }
        }
        self.rendered.remove(&order);
    }

    pub fn deleted(&mut self, id: &str) {
        let order = id.parse().unwrap_or_default();
        self.deleted.insert(order);
        let latest = self
            .latest
            .as_mut()
            .is_some_and(|latest| latest.messages.remove(&order).is_some());
        self.dirty |= self.shown.messages.remove(&order).is_some() || latest;
    }

    pub fn react(
        &mut self,
        discord: &Discord,
        done: &UnboundedSender<Done>,
        item: &str,
        key: &str,
    ) {
        let Some(message) =
            sent_id(item).and_then(|id| self.message(id.parse().unwrap_or_default()))
        else {
            return;
        };
        let (shown_key, emoji, add) = message.reaction_forms(key);
        let id = message.id.clone();
        let pending = (id.clone(), emoji.clone());
        if !self.reacting.lock().unwrap().insert(pending.clone()) {
            return;
        }
        self.react_shown(&id, &shown_key, &emoji, add);
        let (discord, done, reacting) = (discord.clone(), done.clone(), self.reacting.clone());
        let (room, channel) = (self.room.clone(), self.channel.clone());
        tokio::spawn(async move {
            let result = discord.react(&channel, &id, &emoji, add).await;
            reacting.lock().unwrap().remove(&pending);
            if let Err(error) = result {
                let _ = done.send(Done::ReactionRefused {
                    room,
                    id,
                    key: shown_key,
                    emoji,
                    added: add,
                    message: error.to_string(),
                });
            }
        });
    }

    pub(super) fn react_shown(&mut self, id: &str, key: &str, emoji: &str, added: bool) {
        let order = id.parse().unwrap_or_default();
        if let Some(message) = self.shown.messages.get_mut(&order) {
            message.react(key, emoji, true, added);
            self.dirty = true;
        }
        if let Some(message) = self
            .latest
            .as_mut()
            .and_then(|latest| latest.messages.get_mut(&order))
        {
            message.react(key, emoji, true, added);
            self.dirty = true;
        }
    }

    pub fn remove_reactor(
        &self,
        discord: &Discord,
        done: &UnboundedSender<Done>,
        item: &str,
        key: &str,
        user: String,
    ) {
        let Some(message) =
            sent_id(item).and_then(|id| self.message(id.parse().unwrap_or_default()))
        else {
            return;
        };
        let Some(emoji) = message
            .reactions
            .iter()
            .find(|reaction| reaction.key == key)
            .map(|reaction| reaction.emoji.clone())
        else {
            return;
        };
        let (discord, done) = (discord.clone(), done.clone());
        let (room, channel, id) = (self.room.clone(), self.channel.clone(), message.id.clone());
        tokio::spawn(async move {
            if let Err(error) = discord.remove_reaction(&channel, &id, &emoji, &user).await {
                let _ = done.send(Done::Failed {
                    room,
                    message: format!("Couldn't remove the reaction: {error}"),
                });
            }
        });
    }

    pub fn reactors(
        &self,
        discord: &Discord,
        events: &UnboundedSender<Event>,
        item: String,
        key: String,
        after: Option<String>,
        limit: u32,
    ) {
        let emoji = sent_id(&item)
            .and_then(|id| self.message(id.parse().unwrap_or_default()))
            .and_then(|message| {
                let reaction = message
                    .reactions
                    .iter()
                    .find(|reaction| reaction.key == key)?;
                Some((message.id.clone(), reaction.emoji.clone()))
            });
        let room = self.room.clone();
        let Some((id, emoji)) = emoji else {
            let _ = events.send(Event::Reactors {
                room,
                item,
                key,
                after,
                limit,
                result: Err("That reaction is gone.".into()),
            });
            return;
        };
        let (discord, events) = (discord.clone(), events.clone());
        let (guild, channel) = (self.guild.clone(), self.channel.clone());
        tokio::spawn(async move {
            let result = discord
                .reactors(&guild, &channel, &id, &emoji, after.as_deref(), limit)
                .await
                .map(|people| {
                    people
                        .into_iter()
                        .map(|person| selixyyap_model::chat::Reactor {
                            id: person.id,
                            name: person.name,
                            username: person.username,
                            avatar: person.avatar,
                            me: person.me,
                        })
                        .collect()
                })
                .map_err(|error| {
                    tracing::warn!(error = format!("{error:#}"), "could not list reactions");
                    format!("Couldn't load who reacted: {error}")
                });
            let _ = events.send(Event::Reactors {
                room,
                item,
                key,
                after,
                limit,
                result,
            });
        });
    }

    pub fn end_poll(&self, discord: &Discord, done: &UnboundedSender<Done>, item: &str) {
        let Some(message) = self.poll_message(item) else {
            return;
        };
        let (discord, done) = (discord.clone(), done.clone());
        let (room, channel, id) = (self.room.clone(), self.channel.clone(), message.id.clone());
        tokio::spawn(async move {
            if let Err(error) = discord.end_poll(&channel, &id).await {
                let _ = done.send(Done::Failed {
                    room,
                    message: format!("Couldn't end the poll: {error}"),
                });
            }
        });
    }

    pub fn voters(
        &self,
        discord: &Discord,
        events: &UnboundedSender<Event>,
        item: String,
        answer: u64,
        after: Option<String>,
        limit: u32,
    ) {
        let room = self.room.clone();
        let key = answer.to_string();
        let Some(id) = self.poll_message(&item).map(|message| message.id.clone()) else {
            let _ = events.send(Event::Reactors {
                room,
                item,
                key,
                after,
                limit,
                result: Err("That poll is gone.".into()),
            });
            return;
        };
        let (discord, events) = (discord.clone(), events.clone());
        let (guild, channel) = (self.guild.clone(), self.channel.clone());
        tokio::spawn(async move {
            let result = discord
                .voters(&guild, &channel, &id, answer, after.as_deref(), limit)
                .await
                .map(|people| {
                    people
                        .into_iter()
                        .map(|person| selixyyap_model::chat::Reactor {
                            id: person.id,
                            name: person.name,
                            username: person.username,
                            avatar: person.avatar,
                            me: person.me,
                        })
                        .collect()
                })
                .map_err(|error| {
                    tracing::warn!(error = format!("{error:#}"), "could not list voters");
                    format!("Couldn't load who voted: {error}")
                });
            let _ = events.send(Event::Reactors {
                room,
                item,
                key,
                after,
                limit,
                result,
            });
        });
    }

    pub(super) fn poll_message(&self, item: &str) -> Option<&Message> {
        sent_id(item)
            .and_then(|id| self.message(id.parse().unwrap_or_default()))
            .filter(|message| message.poll.is_some())
    }

    pub fn picture(&mut self, url: String, picture: Option<Arc<Picture>>) {
        if !self.requested.contains(&url) {
            return;
        }
        if let Some(picture) = &picture {
            self.previews
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .insert(url.clone(), picture.clone());
        }
        for (order, message) in &self.shown.messages {
            if message.attachments.iter().any(|attachment| {
                attachment.preview_url.as_ref() == Some(&url)
                    || attachment.still_url.as_ref() == Some(&url)
            }) {
                self.rendered.remove(order);
            }
        }
        self.pictures.insert(url, picture);
        self.release_handover();
    }

    pub(super) fn visible(&mut self, items: Vec<String>) -> bool {
        let visible: HashSet<_> = items
            .iter()
            .filter_map(|item| discord::item_order(item))
            .collect();
        if self.visible == visible {
            return false;
        }
        self.visible = visible;
        let urls: HashSet<_> = self
            .shown
            .messages
            .iter()
            .filter(|(order, _)| self.visible.contains(order))
            .flat_map(|(_, message)| &message.attachments)
            .flat_map(|attachment| attachment.preview_url.iter().chain(&attachment.still_url))
            .collect();
        self.pictures.retain(|url, _| urls.contains(url));
        self.requested.retain(|url| urls.contains(url));
        self.keep_visible_texts();
        let shown = &self.shown.messages;
        self.rendered.retain(|order, _| {
            !shown.get(order).is_some_and(|message| {
                message.attachments.iter().any(|attachment| {
                    attachment.preview_url.is_some()
                        || attachment.still_url.is_some()
                        || super::text_previews::has_text(attachment)
                })
            })
        });
        true
    }

    pub(super) fn originals_wanted(&mut self) -> Vec<String> {
        let wanted: HashSet<String> = self
            .visible
            .iter()
            .filter_map(|order| match &self.shown.messages.get(order)?.reply {
                Some(DiscordReply::Unknown { id })
                    if !id.is_empty() && !self.originals.contains_key(id) =>
                {
                    Some(id.clone())
                }
                _ => None,
            })
            .collect();
        wanted
            .into_iter()
            .filter(|id| {
                let order = id.parse().unwrap_or_default();
                let known = if self.deleted.contains(&order) {
                    Some(DiscordReply::Deleted)
                } else {
                    self.message(order).map(DiscordReply::quoting)
                };
                self.originals.insert(id.clone(), false);
                match known {
                    Some(known) => {
                        self.original(id, Ok(Some(known)));
                        false
                    }
                    None => true,
                }
            })
            .collect()
    }

    fn load_originals(&mut self, discord: &Discord, done: &UnboundedSender<Done>) {
        if discord.snapshots().borrow().status != Status::Online {
            return;
        }
        let wanted = self.originals_wanted();
        if wanted.is_empty() {
            return;
        }
        let (discord, done) = (discord.clone(), done.clone());
        let (room, guild, channel) = (self.room.clone(), self.guild.clone(), self.channel.clone());
        self.tasks.spawn(async move {
            for id in wanted {
                let result = discord
                    .original(&guild, &channel, &id)
                    .await
                    .map_err(|error| error.to_string());
                let _ = done.send(Done::Original {
                    room: room.clone(),
                    id,
                    result,
                });
            }
        });
    }

    pub(super) fn original(&mut self, id: &str, result: Result<Option<DiscordReply>, String>) {
        let quote = match result {
            Ok(original) => {
                self.originals.remove(id);
                Some(original.unwrap_or(DiscordReply::Deleted))
            }
            Err(error) => {
                tracing::debug!(%error, "a reply's original didn't load");
                self.originals.insert(id.to_owned(), true);
                None
            }
        };
        let quotes = |message: &Message| matches!(&message.reply, Some(DiscordReply::Unknown { id: original }) if original == id);
        for run in std::iter::once(&mut self.shown).chain(self.latest.as_mut()) {
            for (order, message) in run
                .messages
                .iter_mut()
                .filter(|(_, message)| quotes(message))
            {
                self.rendered.remove(order);
                if let Some(quote) = &quote {
                    message.reply = Some(quote.clone());
                    self.dirty = true;
                }
            }
        }
    }

    pub(super) fn attachment(
        &self,
        item: &str,
        index: usize,
    ) -> Option<&selixyyap_discord::message::Attachment> {
        sent_id(item)
            .and_then(|id| self.message(id.parse().unwrap_or_default()))
            .and_then(|message| message.attachments.get(index))
    }

    pub fn save(
        &mut self,
        discord: &Discord,
        done: &UnboundedSender<Done>,
        item: &str,
        index: usize,
        path: PathBuf,
    ) {
        let attachment = self.attachment(item, index);
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let room = self.room.clone();
        let Some(url) = attachment.map(|attachment| attachment.url.clone()) else {
            let _ = done.send(Done::Saved {
                room,
                name,
                result: Err("That message has no file to save."),
            });
            return;
        };
        let (discord, done) = (discord.clone(), done.clone());
        tokio::spawn(async move {
            let result = match discord.download_now(&url, MAX_SAVE_BYTES).await {
                Ok(data) => tokio::fs::write(&path, data)
                    .await
                    .map_err(|_| "Could not write the file. Choose another folder."),
                Err(_) => Err("Could not download the file from Discord. Try again."),
            };
            let _ = done.send(Done::Saved { room, name, result });
        });
    }

    pub fn copy(
        &mut self,
        discord: &Discord,
        done: &UnboundedSender<Done>,
        item: &str,
        index: usize,
    ) {
        let room = self.room.clone();
        let Some(url) = self.attachment(item, index).map(|attachment| {
            attachment
                .still_url
                .as_deref()
                .unwrap_or(&attachment.url)
                .to_owned()
        }) else {
            let _ = done.send(Done::Copied {
                room,
                picture: Err("This picture is no longer available."),
            });
            return;
        };
        let (discord, done) = (discord.clone(), done.clone());
        self.tasks.spawn(async move {
            let picture = discord
                .download_now(&url, MAX_PREVIEW_DOWNLOAD_BYTES)
                .await
                .map_err(|_| "SelixyYap couldn't copy this picture. Save it instead.");
            let _ = done.send(Done::Copied { room, picture });
        });
    }

    pub fn view_image(
        &mut self,
        discord: &Discord,
        done: &UnboundedSender<Done>,
        item: String,
        index: usize,
    ) {
        let room = self.room.clone();
        let Some(url) = self
            .attachment(&item, index)
            .and_then(|attachment| attachment.view_url.clone())
        else {
            let _ = done.send(Done::Image {
                room,
                item,
                index,
                picture: Err("This image is no longer available."),
            });
            return;
        };
        let (discord, done) = (discord.clone(), done.clone());
        self.tasks.spawn(async move {
            let picture = match discord.download_now(&url, MAX_PREVIEW_DOWNLOAD_BYTES).await {
                Ok(data) => tokio::task::spawn_blocking({
                    let url = url.clone();
                    move || {
                        super::render::decode(
                            &url,
                            &data,
                            (selixyyap_model::chat::VIEW_WIDTH, selixyyap_model::chat::VIEW_HEIGHT),
                        )
                    }
                })
                .await
                .ok()
                .flatten()
                .map(Arc::new)
                .ok_or("SelixyYap can't show this image. Save it to open it elsewhere."),
                Err(error) => {
                    let status = error
                        .downcast_ref::<Refused>()
                        .map(|Refused(status)| status.as_u16());
                    let stalled = error.is::<Stalled>();
                    tracing::warn!(?status, stalled, "could not download an image to view");
                    Err(if stalled {
                        "Discord stopped sending this image. Try again."
                    } else {
                        "SelixyYap couldn't download this image from Discord. Try again."
                    })
                }
            };
            let _ = done.send(Done::Image {
                room,
                item,
                index,
                picture,
            });
        });
    }

    pub fn publish(
        &mut self,
        discord: &Discord,
        done: &UnboundedSender<Done>,
    ) -> Vec<Arc<ChatMessage>> {
        while self.tasks.try_join_next().is_some() {}
        self.load_originals(discord, done);
        let snapshot = discord.snapshots().borrow().clone();
        let me = snapshot.user_id.clone().unwrap_or_default();
        let server = snapshot
            .servers
            .iter()
            .find(|server| server.id == self.guild)
            .cloned();
        let may_pin = server.as_ref().is_none_or(|server| {
            server.server.channel(&self.channel).is_some_and(|channel| {
                server.channel_permissions(channel, &me, &server.marks.roles)
                    & selixyyap_discord::ready::permission::PIN_MESSAGES
                    != 0
            })
        });
        let may_forward = server.as_ref().is_none_or(|server| {
            server
                .server
                .channel(&self.channel)
                .is_some_and(|channel| server.forwards_from(channel, &me, &server.marks.roles))
        });
        let deletes = server.as_ref().map_or(Deletes::Own, |server| {
            server
                .server
                .channel(&self.channel)
                .map_or(Deletes::Own, |channel| {
                    server.deletes(channel, &me, &server.marks.roles)
                })
        });
        let rendering = Rendering {
            names: discord.names_version(),
            me: me.clone(),
            blocked: snapshot.blocked.clone(),
            server: server.clone(),
            may_pin,
            may_forward,
            deletes,
        };
        if !rendering.alike(&self.rendered_with) {
            self.rendered.clear();
        }
        self.rendered_with = rendering;
        let server = server.as_ref();
        let name = |user: &str, fallback: &str| {
            discord
                .name(&self.guild, user)
                .unwrap_or_else(|| fallback.to_owned())
        };
        let mut wanted = Vec::new();
        let pending = if self.detached() {
            &[][..]
        } else {
            &self.pending[..]
        };
        let mut rows = Vec::with_capacity(self.shown.messages.len() + pending.len());
        let mut kept = std::mem::take(&mut self.rendered);
        for (order, message) in &self.shown.messages {
            let (prefix, key) = match &message.nonce {
                Some(nonce) if self.sent.contains(nonce) => ("n:", nonce),
                _ => ("d:", &message.id),
            };
            let row = match kept.remove(order) {
                Some(row)
                    if row.id.strip_prefix(prefix) == Some(key.as_str())
                        && row.thread
                            == self.thread_link(server.map(|server| &**server), message) =>
                {
                    row
                }
                _ => {
                    let id = format!("{prefix}{key}");
                    Arc::new(self.render(discord, &snapshot, server, message, id, &mut wanted))
                }
            };
            self.rendered.insert(*order, Arc::clone(&row));
            rows.push(row);
        }
        let me_name = name(&me, "You");
        let me_avatar = discord.avatar(Some(&self.guild), &me);
        let me_color = server.and_then(|server| discord.color(server, &me));
        let alone = |clyde: &&Clyde| !pending.iter().any(|sent| sent.nonce == clyde.after);
        let unsent = self.clydes.iter().filter(alone).filter(|_| !self.detached());
        clyde::push_rows(&mut rows, unsent, discord);
        for pending in pending {
            let (body, mentions) = rendered(discord, server.map(|server| &**server), &pending.body);
            rows.push(Arc::new(ChatMessage {
                id: format!("n:{}", pending.nonce),
                item: format!("n:{}", pending.nonce),
                author: me_name.clone(),
                sender: discord::sender_id(&me),
                spoilers: true,
                avatar: Some(me_avatar.clone()),
                color: me_color,
                body,
                mentions,
                formatted: true,
                own: true,
                delivery: if pending.failed {
                    Delivery::Failed
                } else {
                    Delivery::Sending
                },
                reply: pending.reply.as_ref().and_then(|id| {
                    let original = self.message(id.parse().unwrap_or_default())?;
                    Some(Reply {
                        author: name(&original.author_id, &original.author),
                        avatar: Some(discord.avatar(Some(&self.guild), &original.author_id)),
                        body: plain_snippet(&selixyyap_model::spoiler::hide(
                            &discord.render(server.map(|server| &**server), &original.content),
                        )),
                        item: Some(format!("d:{id}")),
                        color: server.and_then(|server| discord.color(server, &original.author_id)),
                        tag: discord::server_tag(discord.server_tag(&original.author_id)),
                    })
                }),
                attachments: pending
                    .files
                    .iter()
                    .map(|file| Attachment {
                        id: None,
                        name: file.name.clone(),
                        size: Some(file.size),
                        image: file.media == Some(Media::Image),
                        dimensions: file.dimensions,
                        preview: file.picture.clone(),
                        preview_failed: false,
                        text: Default::default(),
                        fetch: Default::default(),
                        placement: Placement::Message,
                        gif: None,
                        url: None,
                        spoiler: file.spoiler,
                        video: file.media == Some(Media::Video),
                        description: None,
                    })
                    .collect(),
                upload: pending.upload(),
                ..Default::default()
            }));
            let after = self.clydes.iter().filter(|clyde| clyde.after == pending.nonce);
            clyde::push_rows(&mut rows, after, discord);
        }
        for url in wanted {
            self.fetch_picture(discord, done, url);
        }
        self.fetch_texts(discord, done);
        rows
    }

    fn render(
        &self,
        discord: &Discord,
        snapshot: &Snapshot,
        server: Option<&MarkedServer>,
        message: &Message,
        id: String,
        wanted: &mut Vec<String>,
    ) -> ChatMessage {
        let me = snapshot.user_id.as_deref().unwrap_or_default();
        let name = |user: &str, fallback: &str| {
            discord
                .name(&self.guild, user)
                .unwrap_or_else(|| fallback.to_owned())
        };
        let own = message.author_id == me;
        let author = name(&message.author_id, &message.author);
        let marks = server.map(|server| &*server.marks);
        let server = server.map(|server| &*server.server);
        let (body, mentions) = rendered(discord, server, &message.content);
        let body = match &message.system {
            Some(system) => system_body(&author, system),
            None => body,
        };
        let attachments = message
            .attachments
            .iter()
            .enumerate()
            .map(|(index, attachment)| {
                let mut preview_of = |url: &String| match self.pictures.get(url) {
                    Some(picture) => Some(picture.clone()),
                    None => {
                        if !self.visible.contains(&message.order()) {
                            return None;
                        }
                        if let Some(picture) = self
                            .previews
                            .lock()
                            .unwrap_or_else(|poisoned| poisoned.into_inner())
                            .get(url)
                        {
                            return Some(Some(picture));
                        }
                        wanted.push(url.clone());
                        None
                    }
                };
                let mut preview = attachment.preview_url.as_ref().and_then(&mut preview_of);
                if matches!(preview, Some(None))
                    && let Some(still) = &attachment.still_url
                {
                    preview = preview_of(still);
                }
                Attachment {
                    id: attachment.id.clone(),
                    name: attachment.name.clone(),
                    size: attachment.size,
                    image: attachment.image && attachment.preview_url.is_some(),
                    dimensions: attachment.dimensions,
                    preview_failed: matches!(preview, Some(None)),
                    text: self.text_of(message, attachment),
                    fetch: Default::default(),
                    preview: preview.flatten().or_else(|| self.handed(message, index)),
                    placement: match attachment.shown {
                        Shown::Message => Placement::Message,
                        Shown::Embed(index) | Shown::Poster(index) => Placement::Embed(index),
                        Shown::Thumbnail(index) => Placement::Thumbnail(index),
                        Shown::Sticker => Placement::Sticker,
                        Shown::Component(slot) => Placement::Component(slot),
                    },
                    spoiler: attachment.spoiler,
                    video: attachment.video_url.is_some(),
                    gif: super::gifs::favorite_gif(attachment),
                    url: Some(
                        attachment
                            .link_url
                            .clone()
                            .unwrap_or_else(|| attachment.url.clone()),
                    ),
                    description: attachment.description.clone(),
                }
            })
            .collect();
        let embeds = message
            .embeds
            .iter()
            .map(|embed| chat_embed(embed, |text| rendered(discord, server, text)))
            .collect();
        let cards = message
            .components
            .iter()
            .map(|card| chat_card(discord, server, card))
            .collect();
        let reply = message.reply.as_ref().map(|reply| match reply {
            DiscordReply::Message {
                id,
                author_id,
                author,
                content,
            } => Reply {
                author: name(author_id, author),
                avatar: Some(discord.avatar(Some(&self.guild), author_id)),
                body: plain_snippet(&selixyyap_model::spoiler::hide(&discord.render(server, content))),
                item: Some(format!("d:{id}")),
                color: server.and_then(|server| discord.color(server, author_id)),
                tag: discord::server_tag(discord.server_tag(author_id)),
            },
            DiscordReply::Deleted => Reply {
                author: String::new(),
                avatar: None,
                body: "The original message was deleted.".into(),
                item: None,
                color: None,
                tag: None,
            },
            DiscordReply::Unknown { id } => Reply {
                author: String::new(),
                avatar: None,
                body: if id.is_empty() || self.originals.get(id) == Some(&true) {
                    "The original message couldn't be loaded."
                } else {
                    "Loading the original message..."
                }
                .into(),
                item: (!id.is_empty()).then(|| format!("d:{id}")),
                color: None,
                tag: None,
            },
        });
        let timestamp = message.timestamp();
        let ordinary = message.system.is_none();
        let shared = !message.ephemeral;
        ChatMessage {
            id,
            item: format!("d:{}", message.id),
            application_id: message.application_id.clone(),
            interaction: message
                .interaction
                .as_ref()
                .map(|interaction| interaction.id.clone()),
            used: used_command(discord, Some(&self.guild), server, message),
            flags: message.flags,
            author,
            sender: discord::sender_id(&message.author_id),
            spoilers: true,
            avatar: Some(discord.avatar(Some(&self.guild), &message.author_id)),
            decoration: discord.decoration(Some(&self.guild), &message.author_id),
            style: discord
                .style(Some(&self.guild), &message.author_id)
                .map(|style| Arc::new(style.into())),
            color: server.and_then(|server| discord.color(server, &message.author_id)),
            bot: message.bot,
            verified_app: message.verified_app,
            tag: discord::server_tag(discord.server_tag(&message.author_id)),
            new_member: server.is_some() && !message.bot && {
                let now = selixyyap_i18n::clock::now_ms();
                now.saturating_sub(selixyyap_discord::message::snowflake_ms(&self.guild))
                    >= NEW_MEMBER_MS
                    && discord
                        .joined_at(&self.guild, &message.author_id)
                        .is_some_and(|joined| now.saturating_sub(joined) < NEW_MEMBER_MS)
            },
            forwarded: message.forwarded,
            source: kept_source(&message.content, &body),
            body,
            formatted: ordinary,
            time: selixyyap_i18n::clock::time(timestamp),
            timestamp,
            own,
            edited: message.edited,
            deleted: false,
            blocked: snapshot.blocked.contains(&message.author_id),
            mentions_me: message.names_me(me, marks),
            replies_to_me: message.replies_to(me),
            delivery: Delivery::Sent,
            receipt: Default::default(),
            reply,
            reactions: message
                .reactions
                .iter()
                .map(|reaction| Reaction {
                    key: reaction.key.clone(),
                    count: reaction.count,
                    mine: reaction.me,
                })
                .collect(),
            attachments,
            embeds,
            cards,
            mentions,
            emoji: custom_emoji(message),
            can_reply: ordinary && shared,
            can_edit: own && message.editable,
            can_delete: shared && self.rendered_with.deletes.allow(message, me),
            can_react: ordinary && shared,
            can_forward: message.forwardable && self.rendered_with.may_forward,
            pinned: message.pinned,
            can_pin: ordinary && shared && self.rendered_with.may_pin,
            thread: self.thread_link(server, message),
            poll: message.poll.as_ref().map(|poll| chat_poll(poll, own)),
            voice: chat_voice(message),
            notice: chat_notice(message),
            upload: None,
        }
    }

    pub(super) fn links_changed(&self, snapshot: &selixyyap_discord::service::Snapshot) -> bool {
        let server = snapshot
            .servers
            .iter()
            .find(|server| server.id == self.guild)
            .map(|server| &*server.server);
        self.rendered.iter().any(|(order, row)| {
            row.thread.is_some()
                && self
                    .shown
                    .messages
                    .get(order)
                    .is_some_and(|message| row.thread != self.thread_link(server, message))
        })
    }

    fn thread_link(
        &self,
        server: Option<&selixyyap_discord::ready::Server>,
        message: &Message,
    ) -> Option<ThreadLink> {
        let link = message.thread.as_ref()?;
        let known =
            server.and_then(|server| server.threads.iter().find(|known| known.id == link.id));
        let details = known.and_then(|known| known.thread.as_deref());
        Some(ThreadLink {
            room: discord::room_id(&self.guild, &link.id),
            name: known.map_or_else(|| link.name.clone(), |known| known.name.clone()),
            messages: details
                .map(|details| details.messages)
                .or((message.system.is_none()).then_some(link.messages)),
            archived: details.map_or(link.archived, |details| details.archived),
        })
    }

    fn fetch_picture(&mut self, discord: &Discord, done: &UnboundedSender<Done>, url: String) {
        if !self.requested.insert(url.clone()) {
            return;
        }
        let (discord, done) = (discord.clone(), done.clone());
        let room = self.room.clone();
        self.tasks.spawn(async move {
            let picture = super::render::preview(&discord, &url).await;
            let _ = done.send(Done::Picture { room, url, picture });
        });
    }
}

#[derive(Default)]
pub(super) struct Rendering {
    pub(super) names: u64,
    pub(super) me: String,
    pub(super) blocked: Arc<[String]>,
    pub(super) server: Option<MarkedServer>,
    pub(super) may_pin: bool,
    pub(super) may_forward: bool,
    pub(super) deletes: Deletes,
}

impl Rendering {
    pub(super) fn alike(&self, other: &Self) -> bool {
        fn channels(
            server: &selixyyap_discord::ready::Server,
        ) -> impl Iterator<Item = (&String, &String)> {
            server
                .text_channels
                .iter()
                .chain(&server.voice_channels)
                .map(|channel| (&channel.id, &channel.name))
        }
        let server = match (&self.server, &other.server) {
            (Some(one), Some(other)) => {
                let (marks, others) = (&one.marks, &other.marks);
                (Arc::ptr_eq(&one.server, &other.server)
                    || (one.role_names == other.role_names
                        && one.role_colors == other.role_colors
                        && channels(one).eq(channels(other))))
                    && (Arc::ptr_eq(marks, others)
                        || (marks.roles == others.roles
                            && marks.suppress_everyone == others.suppress_everyone
                            && marks.suppress_roles == others.suppress_roles))
            }
            (one, other) => one.is_none() && other.is_none(),
        };
        self.names == other.names
            && self.me == other.me
            && self.blocked == other.blocked
            && self.may_pin == other.may_pin
            && self.may_forward == other.may_forward
            && self.deletes == other.deletes
            && server
    }
}

pub(super) fn upload_name(name: &str, spoiler: bool) -> String {
    if spoiler && !name.starts_with(SPOILER) {
        format!("{SPOILER}{name}")
    } else {
        name.to_owned()
    }
}

const SPOILER: &str = "SPOILER_";

fn change(messages: &mut BTreeMap<u64, Message>, channel: &str, event: &Live) -> Option<u64> {
    match event {
        Live::Updated(message) if message.channel_id == channel => {
            let known = messages.get_mut(&message.order())?;
            let reactions = std::mem::take(&mut known.reactions);
            let reply = match &message.reply {
                Some(DiscordReply::Unknown { .. }) => known.reply.take(),
                reply => reply.clone(),
            };
            let poll = match &message.poll {
                Some(poll) if !poll.counted => known.poll.take(),
                poll => poll.clone(),
            };
            *known = Message {
                reactions,
                poll,
                reply,
                ..message.clone()
            };
            Some(message.order())
        }
        Live::Vote {
            channel: id,
            message,
            answer,
            me,
            added,
        } if id == channel => {
            let order = message.parse().unwrap_or_default();
            messages.get_mut(&order)?.vote(*answer, *me, *added);
            Some(order)
        }
        Live::Deleted {
            channel: id,
            id: message,
        } if id == channel => {
            let order = message.parse().unwrap_or_default();
            messages.remove(&order).map(|_| order)
        }
        Live::Reaction {
            channel: id,
            message,
            key,
            emoji,
            me,
            added,
        } if id == channel => {
            let order = message.parse().unwrap_or_default();
            messages.get_mut(&order)?.react(key, emoji, *me, *added);
            Some(order)
        }
        Live::ReactionsCleared {
            channel: id,
            message,
            key,
        } if id == channel => {
            let order = message.parse().unwrap_or_default();
            messages
                .get_mut(&order)?
                .reactions
                .retain(|reaction| key.as_ref().is_some_and(|key| &reaction.key != key));
            Some(order)
        }
        _ => None,
    }
}
