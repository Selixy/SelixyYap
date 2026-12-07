use std::{
    collections::{BTreeMap, HashMap, HashSet},
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};

use tokio::{
    sync::{
        broadcast::{self, error::RecvError},
        mpsc::{UnboundedReceiver, UnboundedSender},
        watch,
    },
    task::JoinSet,
};
use selixyyap_discord::{
    member_list::ListedMember,
    message::{Message, Page, Reply as DiscordReply, Shown},
    service::{Discord, Live, Snapshot, Status},
};

use crate::{discord::{self, KEPT_CHANNELS, KEPT_MESSAGES}};

use selixyyap_model::chat::{
        Attachment, Beside, ButtonStyle, Card, CardButton, CardRow, ChatMember, ChatMessage,
        Command, Contact, CustomEmoji, Delivery, Direction, DiscordCommand,
        Event, History, MAX_PREVIEW_DOWNLOAD_BYTES, MentionGroup, Notification, OutgoingFile,
        Picture, Placement, Poll, PollAnswer, Profile, ProfileBadge, ProfileBadgeLevel,
        ProfileConnection, ProfileFriend, ProfileRole, Reaction, Reply, Role,
        SearchHit, ThreadLink, Topic, Video, VideoCommand, VoicePlayback, plain_snippet,
    };

use selixyyap_model::mention::{Mentioned, Target};

use selixyyap_model::network::Network;

mod account;
mod app_commands;
mod audit_log;
mod boost;
mod template;
mod channels;
mod clyde;
mod commands;
mod embed;
mod expressions;
mod history_prefetch;
mod gifs;
mod mentions;
mod mutual_servers;
mod nickname;
mod interactions;
mod local_media;
mod open_channel;
mod overwrites;
mod own_profile;
mod ownership;
mod people;
mod poll_votes;
mod emails;
mod privacy;
mod render;
mod roles;
mod source;
mod server_create;
mod server_settings;
mod text_previews;
mod stickers;

pub use channels::Channels;
pub use commands::{command, finished, live};
pub use open_channel::{Load, OpenChannel};

pub const MAX_CHARS: usize = 2000;
const TYPING: Duration = Duration::from_secs(10);
const TYPING_AGAIN: Duration = Duration::from_secs(8);
const MEMBERS_WAIT: Duration = Duration::from_secs(8);
const SAVE_EVERY: Duration = Duration::from_secs(20);
const MAX_SAVE_BYTES: usize = 100 * 1024 * 1024;
const MAX_VIDEO_BYTES: u64 = 1024 * 1024 * 1024;
const MAX_VOICE_MESSAGE_BYTES: usize = 16 * 1024 * 1024;

pub enum Done {
    History {
        room: String,
        load: Load,
        generation: u64,
        result: Result<Page, String>,
    },
    Original {
        room: String,
        id: String,
        result: Result<Option<DiscordReply>, String>,
    },
    Sent {
        room: String,
        nonce: String,
        result: Result<Message, clyde::SendError>,
    },
    Edited {
        room: String,
        item: String,
        result: Result<Message, String>,
    },
    Deleted {
        room: String,
        id: String,
        result: Result<(), String>,
    },
    Pinned {
        room: String,
        id: String,
        pinned: bool,
        result: Result<(), String>,
    },
    Text {
        room: String,
        url: String,
        preview: Option<Arc<selixyyap_model::text_preview::TextPreview>>,
    },
    Picture {
        room: String,
        url: String,
        picture: Option<Arc<Picture>>,
    },
    Uploading {
        room: String,
        nonce: String,
        sent: u64,
    },
    LocalPicture {
        room: String,
        nonce: String,
        index: usize,
        shown: Option<((u32, u32), Picture)>,
    },
    Image {
        room: String,
        item: String,
        index: usize,
        picture: Result<Arc<Picture>, &'static str>,
    },
    Saved {
        room: String,
        name: String,
        result: Result<(), &'static str>,
    },
    Copied {
        room: String,
        picture: Result<Vec<u8>, &'static str>,
    },
    Failed { room: String, message: String },
    VoteRefused {
        room: String,
        id: String,
        before: Vec<u64>,
        reason: Option<String>,
    },
    ReactionRefused {
        room: String,
        id: String,
        key: String,
        emoji: String,
        added: bool,
        message: String,
    },
    Typing { room: String },
    MembersLate { room: String },
}

pub enum Wake {
    Snapshot(Option<Arc<Snapshot>>),
    Live(Option<Result<Live, RecvError>>),
    Finished(Done),
    Save,
    Video(selixyyap_playback::playback::Wake),
    VoiceMessage(Option<selixyyap_playback::voice_message::Report>),
}

pub struct Chat {
    discord: Discord,
    states: Option<watch::Receiver<Arc<Snapshot>>>,
    live: Option<broadcast::Receiver<Live>>,
    online: bool,
    channels: Channels,
    done: UnboundedSender<Done>,
    finished: UnboundedReceiver<Done>,
    pictures: discord::Pictures,
    history_prefetch: history_prefetch::HistoryPrefetch,
    saving: tokio::time::Interval,
    video: Option<selixyyap_playback::playback::Playback>,
    video_sound: (f32, bool),
    voice_message: Option<selixyyap_playback::voice_message::Player>,
}

impl Drop for Chat {
    fn drop(&mut self) {
        for channel in self
            .channels
            .open
            .iter_mut()
            .chain(&mut self.channels.recent)
        {
            if let Some((id, messages)) = channel.take_changes() {
                selixyyap_discord::cache::save_messages(&id, messages);
            }
        }
    }
}

impl Chat {
    pub fn start() -> anyhow::Result<Option<Self>> {
        let token = match selixyyap_discord::token::load() {
            Ok(token) => token,
            Err(error) if error.is::<selixyyap_discord::token::NotLinked>() => return Ok(None),
            Err(error) => return Err(error),
        };
        let discord = Discord::start(token)?;
        let (done, finished) = tokio::sync::mpsc::unbounded_channel();
        Ok(Some(Self {
            states: Some(discord.snapshots()),
            live: Some(discord.live()),
            discord,
            online: false,
            channels: Channels::default(),
            done,
            finished,
            pictures: discord::Pictures::new(),
            history_prefetch: history_prefetch::HistoryPrefetch::default(),
            saving: {
                let mut saving =
                    tokio::time::interval_at(tokio::time::Instant::now() + SAVE_EVERY, SAVE_EVERY);
                saving.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
                saving
            },
            video: None,
            video_sound: (1.0, false),
            voice_message: None,
        }))
    }

    pub fn service(&self) -> Discord {
        self.discord.clone()
    }

    pub fn command(&mut self, command: Command, events: &UnboundedSender<Event>) {
        match command {
            Command::Discord(DiscordCommand::Pictures(urls)) => {
                self.pictures.fetch(&self.discord, urls, events);
                return;
            }
            Command::Discord(DiscordCommand::CancelPictures(urls)) => {
                self.pictures.cancel(&urls);
                return;
            }
            Command::Discord(DiscordCommand::PrefetchPictures(urls)) => {
                self.pictures.prefetch(&self.discord, urls);
                return;
            }
            Command::Discord(DiscordCommand::PrefetchHistory(room)) => {
                if !self.channels.is_open(&room) {
                    self.history_prefetch.start(&self.discord, room);
                }
                return;
            }
            Command::PlayVideo {
                room,
                item,
                index,
                width,
                height,
                speakers,
            } => {
                self.play_video(room, item, index, (width, height), speakers, events);
                return;
            }
            Command::Video(VideoCommand::Stop) => {
                self.stop_video(events);
                return;
            }
            Command::Video(command) => {
                if let Some(playback) = &mut self.video {
                    playback.command(command);
                    self.video_sound = (playback.video.volume, playback.video.muted);
                    let _ = events.send(Event::Video(Some(playback.video.clone())));
                }
                return;
            }
            Command::PlayVoiceMessage {
                room,
                item,
                speakers,
                tuning,
            } => {
                self.play_voice_message(room, item, speakers, tuning, None, events);
                return;
            }
            Command::MoveVoiceMessage {
                room,
                item,
                at_ms,
                speakers,
                tuning,
            } => {
                self.play_voice_message(room, item, speakers, tuning, Some(at_ms), events);
                return;
            }
            Command::TuneVoiceMessage(tuning) => {
                if let Some(player) = &self.voice_message {
                    player.tune(tuning);
                }
                return;
            }
            Command::PauseVoiceMessage => {
                if let Some(player) = &mut self.voice_message {
                    player.set_playing(false);
                    let _ = events.send(Event::VoiceMessage(Some(player.playback.clone())));
                }
                return;
            }
            Command::Open(_) | Command::CloseRoom => {
                self.stop_video(events);
                self.stop_voice_message(events);
            }
            Command::Aside(ref beside) => {
                let shown = self.channels.aside.as_ref().map(|aside| &aside.room);
                let closes = |room: &String| shown == Some(room) && beside.as_ref() != Some(room);
                let video = self
                    .video
                    .as_ref()
                    .is_some_and(|playback| closes(&playback.video.room));
                let voice_message = self
                    .voice_message
                    .as_ref()
                    .is_some_and(|player| closes(&player.playback.room));
                if video {
                    self.stop_video(events);
                }
                if voice_message {
                    self.stop_voice_message(events);
                }
            }
            _ => {}
        }
        self::command(
            command,
            Ok(&self.discord),
            &mut self.channels,
            &self.done,
            events,
        );
    }

    fn stop_video(&mut self, events: &UnboundedSender<Event>) {
        if self.video.take().is_some() {
            let _ = events.send(Event::Video(None));
        }
    }

    fn stop_voice_message(&mut self, events: &UnboundedSender<Event>) {
        if self.voice_message.take().is_some() {
            let _ = events.send(Event::VoiceMessage(None));
        }
    }

    fn play_voice_message(
        &mut self,
        room: String,
        item: String,
        speakers: Option<String>,
        tuning: selixyyap_model::chat::VoiceTuning,
        moved_to: Option<u64>,
        events: &UnboundedSender<Event>,
    ) {
        if let Some(player) = self
            .voice_message
            .as_mut()
            .filter(|player| player.playback.room == room && player.playback.item == item)
        {
            player.tune(tuning);
            match moved_to {
                Some(at) => player.move_to(at),
                None => player.set_playing(true),
            }
            let _ = events.send(Event::VoiceMessage(Some(player.playback.clone())));
            return;
        }
        self.voice_message = None;
        let url = self
            .channels
            .shown_mut(&room)
            .and_then(|channel| channel.attachment(&item, 0))
            .map(|recording| recording.url.clone());
        let playback = VoicePlayback {
            room,
            item,
            ..Default::default()
        };
        let Some(url) = url else {
            let _ = events.send(Event::VoiceMessage(Some(VoicePlayback {
                error: Some("This voice message is no longer available.".into()),
                ..playback
            })));
            return;
        };
        let discord = self.discord.clone();
        let player =
            selixyyap_playback::voice_message::Player::start(playback, speakers, tuning, moved_to, async move {
                discord.download_now(&url, MAX_VOICE_MESSAGE_BYTES).await
            });
        let _ = events.send(Event::VoiceMessage(Some(player.playback.clone())));
        self.voice_message = Some(player);
    }

    fn play_video(
        &mut self,
        room: String,
        item: String,
        index: usize,
        frame: (u32, u32),
        speakers: Option<String>,
        events: &UnboundedSender<Event>,
    ) {
        self.video = None;
        let mut video = Video {
            room,
            item,
            index,
            frames: None,
            duration_ms: None,
            size: None,
            loading: true,
            playing: true,
            ended: false,
            sound: false,
            muted: self.video_sound.1,
            volume: self.video_sound.0,
            error: None,
        };
        let found = self
            .channels
            .shown_mut(&video.room)
            .and_then(|channel| channel.attachment(&video.item, index))
            .and_then(|attachment| Some((attachment.video_url.clone()?, attachment.size)));
        let Some((url, size)) = found else {
            video.loading = false;
            video.error = Some("This video is no longer available.".into());
            let _ = events.send(Event::Video(Some(video)));
            return;
        };
        let directory = selixyyap_discord::cache::videos()
            .unwrap_or_else(|| std::env::temp_dir().join("selixyyap-videos"));
        let discord = self.discord.clone();
        let fetch = move |from, to| {
            let (discord, url) = (discord.clone(), url.clone());
            async move { discord.download_part(&url, from, to, MAX_VIDEO_BYTES).await }
        };
        match selixyyap_playback::playback::Playback::start(
            video.clone(),
            &directory,
            size,
            frame,
            speakers,
            fetch,
        ) {
            Ok(playback) => {
                let _ = events.send(Event::Video(Some(playback.video.clone())));
                self.video = Some(playback);
            }
            Err(error) => {
                tracing::warn!(error = format!("{error:#}"), "could not play a video");
                video.loading = false;
                video.error = Some("SelixyYap couldn't play this video.".into());
                let _ = events.send(Event::Video(Some(video)));
            }
        }
    }

    pub async fn wait(&mut self) -> Wake {
        tokio::select! {
            snapshot = changed(&mut self.states) => Wake::Snapshot(snapshot),
            event = next_live(&mut self.live) => Wake::Live(event),
            Some(finished) = self.finished.recv() => Wake::Finished(finished),
            _ = self.saving.tick() => Wake::Save,
            wake = next_video(&mut self.video) => Wake::Video(wake),
            report = next_voice_message(&mut self.voice_message) => Wake::VoiceMessage(report),
        }
    }

    pub fn handle(&mut self, wake: Wake, events: &UnboundedSender<Event>) {
        match wake {
            Wake::Snapshot(Some(snapshot)) => {
                let online = snapshot.status == Status::Online;
                if !online && self.online {
                    self.channels.missed();
                }
                if online
                    && !self.online
                    && let Some(channel) = &mut self.channels.open
                {
                    channel.refresh(&self.discord, &self.done);
                }
                self.online = online;
                for channel in self
                    .channels
                    .open
                    .iter_mut()
                    .chain(&mut self.channels.aside)
                {
                    if channel.loaded && channel.links_changed(&snapshot) {
                        render::publish(channel, &self.discord, &self.done, events);
                    }
                }
                let _ = events.send(Event::Discord(snapshot));
                if let Some(channel) = &mut self.channels.open {
                    render::send_topic(channel, &self.discord, events, false);
                }
            }
            Wake::Live(Some(event)) => {
                live(event, &self.discord, &mut self.channels, &self.done, events);
            }
            Wake::Finished(done) => {
                finished(
                    done,
                    Some(&self.discord),
                    &mut self.channels,
                    &self.done,
                    events,
                );
            }
            Wake::Save => self.channels.save(),
            Wake::Video(wake) => {
                if let Some(playback) = &mut self.video {
                    playback.handle(wake);
                    let _ = events.send(Event::Video(Some(playback.video.clone())));
                }
            }
            Wake::VoiceMessage(report) => {
                if let Some(player) = &mut self.voice_message {
                    let gone = report.is_none();
                    let playing = player.handle(report);
                    let _ = events.send(Event::VoiceMessage(
                        (!gone).then(|| player.playback.clone()),
                    ));
                    if !playing {
                        self.voice_message = None;
                    }
                }
            }
            Wake::Snapshot(None) | Wake::Live(None) => {}
        }
    }
}

async fn next_video(video: &mut Option<selixyyap_playback::playback::Playback>) -> selixyyap_playback::playback::Wake {
    match video {
        Some(playback) => playback.wait().await,
        None => std::future::pending().await,
    }
}

async fn next_voice_message(
    player: &mut Option<selixyyap_playback::voice_message::Player>,
) -> Option<selixyyap_playback::voice_message::Report> {
    match player {
        Some(player) => player.wait().await,
        None => std::future::pending().await,
    }
}

async fn changed(states: &mut Option<watch::Receiver<Arc<Snapshot>>>) -> Option<Arc<Snapshot>> {
    let Some(receiver) = states else {
        return std::future::pending().await;
    };
    if receiver.changed().await.is_err() {
        *states = None;
        return None;
    }
    Some(receiver.borrow_and_update().clone())
}

async fn next_live(
    live: &mut Option<broadcast::Receiver<Live>>,
) -> Option<Result<Live, RecvError>> {
    let Some(receiver) = live else {
        return std::future::pending().await;
    };
    match receiver.recv().await {
        Err(RecvError::Closed) => {
            *live = None;
            None
        }
        event => Some(event),
    }
}

pub const NOT_LINKED: &str = "Discord isn't linked on this device.";

pub fn without(command: Command, why: &str, events: &UnboundedSender<Event>) {
    let (done, _) = tokio::sync::mpsc::unbounded_channel();
    self::command(command, Err(why), &mut Channels::default(), &done, events);
}

#[cfg(test)]
mod local_media_tests;
#[cfg(test)]
mod tests;
