use std::{
    collections::{HashMap, VecDeque},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc as channel,
    },
    time::Duration,
};

use anyhow::{Context, Result, bail};
use serde_json::json;
use tokio::sync::{mpsc, oneshot};

use crate::{
    call_connection::{self, Order, Sending},
    call_stats::CallStats,
    call_video::{self, CameraSender, VideoFrame},
    ready::PRIVATE,
    rtp,
    service::VoiceServer,
    voice_connection::{Identity, lock},
};

pub const MOVE_GRACE: Duration = Duration::from_secs(5);

pub const SAMPLE_RATE: u32 = 48_000;
pub const CHANNELS: u16 = 2;
pub const FRAME: usize = SAMPLE_RATE as usize / 50;

pub trait Listener: Send + Sync + 'static {
    fn tick(&self, voices: &[(u64, &[i16])]);
    fn disconnected(&self, reason: &str);
    fn on_call_thread(&self) {}
}

pub struct Surplus {
    fewest: Option<usize>,
    counted: u8,
    spare: usize,
    cushion: usize,
}

const SURPLUS_WINDOW: u8 = 50;
const SURPLUS: usize = 1;
const SURPLUS_MOST: usize = 4;

impl Default for Surplus {
    fn default() -> Self {
        Self::with_cushion(1)
    }
}

impl Surplus {
    pub fn with_cushion(cushion: usize) -> Self {
        Self {
            fewest: None,
            counted: 0,
            spare: 0,
            cushion,
        }
    }

    pub fn note(&mut self, waiting: usize) {
        self.fewest = Some(self.fewest.map_or(waiting, |fewest| fewest.min(waiting)));
        self.counted += 1;
        if self.counted == SURPLUS_WINDOW {
            self.spare = self.fewest.take().unwrap_or(0);
            self.counted = 0;
        }
    }

    pub fn skips(&mut self, quiet: impl FnOnce() -> bool) -> bool {
        let surplus = self.spare.saturating_sub(self.cushion);
        let skips = surplus >= SURPLUS_MOST || (surplus >= SURPLUS && quiet());
        if skips {
            self.spare = 0;
        }
        skips
    }
}

pub struct Call {
    orders: mpsc::UnboundedSender<Order>,
    sending: Arc<Mutex<Option<Sending>>>,
    server_id: String,
    video: Option<channel::Receiver<VideoFrame>>,
    stats: Arc<CallStats>,
}

const VIDEO_BACKLOG: usize = 8;

impl Call {
    pub async fn connect(
        server: &VoiceServer,
        guild_id: &str,
        channel_id: &str,
        listener: Arc<dyn Listener>,
    ) -> Result<Self> {
        let server_id = if guild_id == PRIVATE {
            channel_id
        } else {
            guild_id
        };
        let sending = Arc::new(Mutex::new(None));
        let identity = identity(server, server_id, channel_id)?;
        let (frames, video) = channel::sync_channel(VIDEO_BACKLOG);
        let stats = Arc::new(CallStats::default());
        let (orders, connected) =
            call_connection::start(identity, listener, sending.clone(), frames, stats.clone())?;
        connected
            .await
            .context("the call stopped while connecting")??;
        Ok(Self {
            orders,
            sending,
            server_id: server_id.to_owned(),
            video: Some(video),
            stats,
        })
    }

    pub async fn move_to(&mut self, server: &VoiceServer, channel_id: &str) -> Result<()> {
        let identity = identity(server, &self.server_id, channel_id)?;
        let (reply, replied) = oneshot::channel();
        if self.orders.send(Order::Move(identity, reply)).is_err() {
            bail!("the call has ended");
        }
        replied
            .await
            .context("the call ended while moving")?
            .context("could not connect to Discord voice")
    }

    pub fn play(&mut self, input: Input) -> Track {
        let playing = Arc::new(AtomicBool::new(true));
        *lock(&self.sending) = Some(Sending {
            buffer: input.buffer,
            playing: playing.clone(),
            dropped: input.dropped,
        });
        Track(playing)
    }

    pub fn film(&mut self, width: u32, height: u32, fps: u32) -> CameraSender {
        let (sender, camera) = call_video::camera(width, height, fps);
        let _ = self.orders.send(Order::Film(Some(camera)));
        sender
    }

    pub fn stop_filming(&mut self) {
        let _ = self.orders.send(Order::Film(None));
    }

    pub fn want_video(&mut self, wants: HashMap<u64, (u8, u32)>) {
        let _ = self.orders.send(Order::Want(wants));
    }

    pub fn stats(&self) -> Arc<CallStats> {
        self.stats.clone()
    }

    pub fn video_frames(&mut self) -> Option<channel::Receiver<VideoFrame>> {
        self.video.take()
    }

    pub fn leave(&mut self) {
        let _ = self.orders.send(Order::Leave);
    }
}

impl Drop for Call {
    fn drop(&mut self) {
        self.leave();
    }
}

fn identity(server: &VoiceServer, server_id: &str, channel_id: &str) -> Result<Identity> {
    Ok(Identity {
        endpoint: server.endpoint.clone(),
        server_id: server_id.to_owned(),
        user_id: server.user_id.clone(),
        session_id: server.session_id.clone(),
        token: server.token.clone(),
        streams: json!([{"type": "video", "rid": rtp::STREAM_RID, "quality": 100}]),
        user: id(&server.user_id)?,
        group: id(channel_id)?,
    })
}

fn id(value: &str) -> Result<u64> {
    match value.parse::<u64>() {
        Ok(id) if id != 0 => Ok(id),
        _ => bail!("{value} isn't a Discord id"),
    }
}

#[derive(Clone)]
pub struct Track(Arc<AtomicBool>);

impl Track {
    pub fn play(&self) -> Result<()> {
        self.0.store(true, Ordering::Relaxed);
        Ok(())
    }

    pub fn pause(&self) -> Result<()> {
        self.0.store(false, Ordering::Relaxed);
        Ok(())
    }
}

pub struct Input {
    buffer: Arc<Mutex<VecDeque<f32>>>,
    dropped: Arc<AtomicU64>,
}

#[derive(Clone)]
pub struct Microphone {
    buffer: Arc<Mutex<VecDeque<f32>>>,
    dropped: Arc<AtomicU64>,
}

const MICROPHONE_BACKLOG: usize = SAMPLE_RATE as usize / 4;

impl Microphone {
    pub fn push(&self, samples: &[f32]) {
        let mut buffer = lock(&self.buffer);
        buffer.extend(samples);
        let excess = buffer.len().saturating_sub(MICROPHONE_BACKLOG);
        if excess > 0 {
            buffer.drain(..excess);
            self.dropped.fetch_add(excess as u64, Ordering::Relaxed);
        }
    }

    pub fn clear(&self) {
        lock(&self.buffer).clear();
    }
}

pub fn live_microphone() -> (Microphone, Input) {
    let buffer: Arc<Mutex<VecDeque<f32>>> =
        Arc::new(Mutex::new(VecDeque::with_capacity(MICROPHONE_BACKLOG)));
    let dropped = Arc::new(AtomicU64::new(0));
    (
        Microphone {
            buffer: buffer.clone(),
            dropped: dropped.clone(),
        },
        Input { buffer, dropped },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backlog_keeps_the_newest_audio() {
        let (microphone, input) = live_microphone();
        microphone.push(&vec![0.0; MICROPHONE_BACKLOG]);
        microphone.push(&[1.0]);
        let buffer = lock(&input.buffer);
        assert_eq!(buffer.len(), MICROPHONE_BACKLOG);
        assert_eq!(buffer.back(), Some(&1.0));
    }

    #[test]
    fn a_dm_call_identifies_with_its_channel_and_keys_dave_by_it() {
        let server = VoiceServer {
            user_id: "1".into(),
            session_id: "s".into(),
            token: "t".into(),
            endpoint: "voice.example".into(),
        };
        let call = identity(&server, "20", "30").unwrap();
        assert_eq!((call.user, call.group), (1, 30));
        assert_eq!(call.server_id, "20");
        assert!(identity(&server, "20", "x").is_err());
    }
}
