use std::{
    collections::{HashMap, VecDeque},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc as channel,
    },
    time::Duration,
};

use anyhow::Result;
use serde_json::{Value, json};
use tokio::{
    sync::{mpsc, oneshot},
    time::{Instant, MissedTickBehavior},
};

use crate::{
    call_stats::{CallStats, PING_EVERY, Reported},
    call_video::{self, Camera, Receiving, VideoFrame},
    dave::Dave,
    opus, rtp,
    voice::{FRAME, Listener, MOVE_GRACE, Surplus},
    voice_connection::{Closed, Connection, Identity, lock, receive, send_json},
};

const BITRATE: i32 = 128_000;
const SILENCE: [u8; 3] = [0xf8, 0xff, 0xfe];
const SILENT_FRAMES: u8 = 5;
const MICROPHONE: u8 = 1;
const KEEPALIVE: Duration = Duration::from_secs(5);
const START: usize = 3;
const MOST: usize = 20;
const GONE: u8 = 5;
const QUIET: f32 = 1e-5;
const SPLICE: usize = FRAME / 4;
const CATCH_UP: usize = 64;
const CATCH_UP_TIME: Duration = Duration::from_millis(2);
const FORGET: Duration = Duration::from_secs(10);
const STALLED: Duration = Duration::from_millis(100);
const STILL_DROPPING: u32 = 500;
const MAX_DROPPED: usize = 64;
const RETRIES: u32 = 3;
const STEADY: Duration = Duration::from_secs(60);
const RESUME_WAIT: Duration = Duration::from_secs(1);
const DIAGNOSE_EVERY: Duration = Duration::from_secs(5);
const LATE_STEP: u64 = 250;
const LATE_STEPS: usize = 128;
const SHORT_LOGGED: u32 = 250;

pub(crate) struct Sending {
    pub buffer: Arc<Mutex<VecDeque<f32>>>,
    pub playing: Arc<AtomicBool>,
    pub dropped: Arc<AtomicU64>,
}

pub(crate) enum Order {
    Move(Identity, oneshot::Sender<Result<()>>),
    Film(Option<Camera>),
    Want(HashMap<u64, (u8, u32)>),
    Leave,
}

pub(crate) fn start(
    identity: Identity,
    listener: Arc<dyn Listener>,
    sending: Arc<Mutex<Option<Sending>>>,
    video: channel::SyncSender<VideoFrame>,
    stats: Arc<CallStats>,
) -> Result<(mpsc::UnboundedSender<Order>, oneshot::Receiver<Result<()>>)> {
    let (orders, ordered) = mpsc::unbounded_channel();
    let (ready, connected) = oneshot::channel();
    std::thread::Builder::new()
        .name("selixyyap-discord-call".into())
        .spawn(move || {
            listener.on_call_thread();
            let runtime = match tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            {
                Ok(runtime) => runtime,
                Err(error) => {
                    let _ = ready.send(Err(error.into()));
                    return;
                }
            };
            runtime.block_on(run(
                identity, listener, sending, video, stats, ordered, ready,
            ));
        })?;
    Ok((orders, connected))
}

enum Ended {
    Left,
    Moved(Identity, oneshot::Sender<Result<()>>),
    Dropped(anyhow::Error),
}

async fn run(
    mut identity: Identity,
    listener: Arc<dyn Listener>,
    sending: Arc<Mutex<Option<Sending>>>,
    video: channel::SyncSender<VideoFrame>,
    stats: Arc<CallStats>,
    mut orders: mpsc::UnboundedReceiver<Order>,
    ready: oneshot::Sender<Result<()>>,
) {
    let mut connection = match Connection::open(&identity, codecs(), &[]).await {
        Ok(connection) => {
            let _ = ready.send(Ok(()));
            connection
        }
        Err(error) => {
            let _ = ready.send(Err(error));
            return;
        }
    };
    let mut media = match Media::new(video, stats) {
        Ok(media) => media,
        Err(error) => {
            listener.disconnected(&format!("{error:#}"));
            return;
        }
    };
    let mut drops = 0;
    loop {
        let up = std::time::Instant::now();
        let mut ended = media
            .run(&mut connection, &listener, &sending, &mut orders)
            .await;
        if let Ended::Dropped(error) = &ended
            && closed(error) == Some(4014)
        {
            listener.disconnected(&format!("{error:#}"));
            ended = media.wait_for_move(&connection, &mut orders).await;
        }
        match ended {
            Ended::Left => {
                let _ = connection.ws.close(None).await;
                return;
            }
            Ended::Moved(to, reply) => {
                let _ = connection.ws.close(None).await;
                match Connection::open(&to, codecs(), &[]).await {
                    Ok(moved) => {
                        connection = moved;
                        identity = to;
                        media.reset();
                        drops = 0;
                        let _ = reply.send(Ok(()));
                    }
                    Err(error) => {
                        let reason = format!("{error:#}");
                        let _ = reply.send(Err(error));
                        listener.disconnected(&reason);
                        return;
                    }
                }
            }
            Ended::Dropped(error) => {
                if up.elapsed() >= STEADY {
                    drops = 0;
                }
                drops += 1;
                if closed(&error) == Some(4006) || drops > RETRIES {
                    listener.disconnected(&format!("{error:#}"));
                    return;
                }
                tracing::info!(
                    error = format!("{error:#}"),
                    "the call's voice connection dropped"
                );
                tokio::time::sleep(RESUME_WAIT * (drops - 1)).await;
                if let Err(resume) = connection.resume(&identity).await {
                    tracing::info!(
                        error = format!("{resume:#}"),
                        "couldn't resume the call; connecting again"
                    );
                    match Connection::open(&identity, codecs(), &[]).await {
                        Ok(again) => {
                            connection = again;
                            media.reset();
                        }
                        Err(again) => {
                            listener.disconnected(&format!("{error:#}; then {again:#}"));
                            return;
                        }
                    }
                }
            }
        }
    }
}

fn catches_up(read: usize, taken: Duration) -> bool {
    read < CATCH_UP && taken < CATCH_UP_TIME
}

fn take_frame(buffer: &mut VecDeque<f32>, pcm: &mut [f32]) -> bool {
    if buffer.len() < FRAME {
        return false;
    }
    for (out, sample) in pcm.chunks_exact_mut(2).zip(buffer.drain(..FRAME)) {
        out.fill(sample);
    }
    true
}

fn closed(error: &anyhow::Error) -> Option<u16> {
    error
        .downcast_ref::<Closed>()
        .and_then(|closed| closed.code)
}

fn codecs() -> Value {
    json!([
        {"name": "opus", "type": "audio", "priority": 1000, "payload_type": rtp::OPUS},
        {"name": "H264", "type": "video", "priority": 1000, "payload_type": rtp::H264,
         "rtx_payload_type": rtp::H264_RTX, "encode": true, "decode": true},
        {"name": "VP8", "type": "video", "priority": 2000, "payload_type": rtp::VP8,
         "rtx_payload_type": rtp::VP8_RTX, "encode": false, "decode": true},
    ])
}

struct Media {
    encoder: opus::Encoder,
    pcm: Vec<f32>,
    packet: Vec<u8>,
    sequence: u16,
    timestamp: u32,
    speaking: bool,
    silent: u8,
    short: u32,
    speakers: HashMap<u32, Speaker>,
    users: HashMap<u32, u64>,
    dropped: HashMap<u32, (String, u32)>,
    encrypting: Option<bool>,
    filming: Option<call_video::Sending>,
    watching: Receiving,
    stats: Arc<CallStats>,
    reported: Reported,
    diagnostics: Diagnostics,
}

struct Diagnostics {
    since: std::time::Instant,
    mic_frames: u32,
    mic_underfilled: u32,
    mic_empty: u32,
    mic_fewest: Option<usize>,
    mic_dropped: u64,
    late: [u32; LATE_STEPS],
    latest: Duration,
    batch_most: usize,
    batch_longest: Duration,
    dave_dropped: u32,
}

impl Diagnostics {
    fn new() -> Self {
        Self {
            since: std::time::Instant::now(),
            mic_frames: 0,
            mic_underfilled: 0,
            mic_empty: 0,
            mic_fewest: None,
            mic_dropped: 0,
            late: [0; LATE_STEPS],
            latest: Duration::ZERO,
            batch_most: 0,
            batch_longest: Duration::ZERO,
            dave_dropped: 0,
        }
    }

    fn microphone(&mut self, waiting: usize, dropped: u64) {
        self.mic_frames += 1;
        self.mic_underfilled += u32::from(waiting > 0 && waiting < FRAME);
        self.mic_empty += u32::from(waiting == 0);
        self.mic_fewest = Some(
            self.mic_fewest
                .map_or(waiting, |fewest| fewest.min(waiting)),
        );
        self.mic_dropped += dropped;
    }

    fn tick(&mut self, late: Duration) {
        let step = (late.as_micros() as u64 / LATE_STEP).min(LATE_STEPS as u64 - 1);
        self.late[step as usize] += 1;
        self.latest = self.latest.max(late);
    }

    fn read(&mut self, datagrams: usize, took: Duration) {
        self.batch_most = self.batch_most.max(datagrams);
        self.batch_longest = self.batch_longest.max(took);
    }

    fn late_p99(&self) -> Duration {
        let ticks: u32 = self.late.iter().sum();
        let mut counted = 0;
        for (step, count) in self.late.iter().enumerate() {
            counted += count;
            if counted * 100 >= ticks * 99 {
                return Duration::from_micros((step as u64 + 1) * LATE_STEP);
            }
        }
        Duration::ZERO
    }

    fn log(&mut self, speakers: &mut HashMap<u32, Speaker>) {
        let (mut skipped, mut concealed) = (0, 0);
        for speaker in speakers.values_mut() {
            skipped += std::mem::take(&mut speaker.skipped);
            concealed += std::mem::take(&mut speaker.concealed);
        }
        tracing::debug!(
            ticks = self.late.iter().sum::<u32>(),
            mic_frames = self.mic_frames,
            mic_underfilled = self.mic_underfilled,
            mic_empty = self.mic_empty,
            mic_fewest = self.mic_fewest,
            mic_dropped = self.mic_dropped,
            late_p99_us = self.late_p99().as_micros() as u64,
            late_most_us = self.latest.as_micros() as u64,
            batch_most = self.batch_most,
            batch_longest_us = self.batch_longest.as_micros() as u64,
            speakers = speakers.len(),
            skipped,
            concealed,
            dave_dropped = self.dave_dropped,
            "the call's audio over the last 5 s"
        );
        *self = Self::new();
    }
}

impl Media {
    fn new(video: channel::SyncSender<VideoFrame>, stats: Arc<CallStats>) -> Result<Self> {
        Ok(Self {
            encoder: opus::Encoder::new(2, opus::Application::Audio, BITRATE)?,
            pcm: vec![0.0; FRAME * 2],
            packet: vec![0; 1500],
            sequence: rand::random(),
            timestamp: rand::random(),
            speaking: false,
            silent: 0,
            short: 0,
            speakers: HashMap::new(),
            users: HashMap::new(),
            dropped: HashMap::new(),
            encrypting: None,
            filming: None,
            watching: Receiving::new(video),
            stats,
            reported: Reported::default(),
            diagnostics: Diagnostics::new(),
        })
    }

    fn reset(&mut self) {
        self.speakers.clear();
        self.users.clear();
        self.dropped.clear();
        self.encrypting = None;
        self.speaking = false;
        self.silent = 0;
        self.watching.reset();
        self.reported.reset();
    }

    async fn run(
        &mut self,
        connection: &mut Connection,
        listener: &Arc<dyn Listener>,
        sending: &Mutex<Option<Sending>>,
        orders: &mut mpsc::UnboundedReceiver<Order>,
    ) -> Ended {
        for (op, data) in std::mem::take(&mut connection.early) {
            self.learn(op, &data);
            self.watching.learn(op, &data);
        }
        let interval = connection.interval.min(PING_EVERY);
        let mut heartbeat = tokio::time::interval_at(Instant::now() + interval, interval);
        let mut ticks = tokio::time::interval(Duration::from_millis(20));
        ticks.set_missed_tick_behavior(MissedTickBehavior::Burst);
        let mut keepalive = tokio::time::interval(KEEPALIVE);
        let mut datagram = vec![0u8; 2048];
        let result: Result<Ended> = async {
            if let Some(filming) = self.filming.as_mut() {
                filming.announce(connection).await?;
            }
            self.watching.ask(connection).await?;
            loop {
                tokio::select! {
                    order = orders.recv() => match order {
                        None | Some(Order::Leave) => return Ok(Ended::Left),
                        Some(Order::Move(to, reply)) => return Ok(Ended::Moved(to, reply)),
                        Some(Order::Film(Some(camera))) => {
                            let mut filming = call_video::Sending::new(camera, connection);
                            filming.announce(connection).await?;
                            self.filming = Some(filming);
                        }
                        Some(Order::Film(None)) => {
                            if self.filming.take().is_some() {
                                call_video::Sending::clear(connection).await?;
                            }
                        }
                        Some(Order::Want(wants)) => {
                            self.watching.want(wants);
                            self.watching.ask(connection).await?;
                        }
                    },
                    frame = async {
                        match self.filming.as_mut() {
                            Some(filming) => filming.next().await,
                            None => std::future::pending().await,
                        }
                    } => match (frame, self.filming.as_mut()) {
                        (Some(frame), Some(filming)) => filming.send(connection, frame).await?,
                        _ => {
                            self.filming = None;
                            call_video::Sending::clear(connection).await?;
                        }
                    },
                    due = ticks.tick() => {
                        self.diagnostics.tick(due.elapsed());
                        if due.elapsed() > STALLED {
                            let skipped = due.elapsed().as_millis() / 20;
                            self.timestamp = self
                                .timestamp
                                .wrapping_add(skipped as u32 * FRAME as u32);
                            ticks.reset();
                        }
                        self.send(connection, sending).await?;
                        let started = std::time::Instant::now();
                        let mut read = 0;
                        while catches_up(read, started.elapsed()) {
                            match connection.udp.try_recv(&mut datagram) {
                                Ok(length) => self.receive(connection, &datagram[..length]).await?,
                                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => break,
                                Err(error) => return Err(error.into()),
                            }
                            read += 1;
                        }
                        self.diagnostics.read(read, started.elapsed());
                        self.hear(listener);
                        self.watching.repair(connection).await?;
                        if self.diagnostics.since.elapsed() >= DIAGNOSE_EVERY {
                            self.diagnostics.log(&mut self.speakers);
                        }
                    }
                    _ = heartbeat.tick() => {
                        connection.heartbeat().await?;
                        self.secure(connection);
                    }
                    _ = keepalive.tick() => {
                        let mut packet = [0u8; 8];
                        packet[..4].copy_from_slice(&connection.ssrc.to_be_bytes());
                        connection.udp.send(&packet).await?;
                    }
                    message = receive(&mut connection.ws, &mut connection.seq) => {
                        let handled = connection.handle(message?).await?;
                        self.secure(connection);
                        if let Some((op, data)) = handled {
                            if op == 6 && let Some(round_trip) = Connection::acked(&data) {
                                self.stats.ping(round_trip);
                            }
                            self.learn(op, &data);
                            if self.watching.learn(op, &data) {
                                self.watching.ask(connection).await?;
                            }
                        }
                    }
                    length = connection.udp.recv(&mut datagram) => {
                        self.receive(connection, &datagram[..length?]).await?;
                    }
                }
            }
        }
        .await;
        result.unwrap_or_else(Ended::Dropped)
    }

    async fn wait_for_move(
        &mut self,
        connection: &Connection,
        orders: &mut mpsc::UnboundedReceiver<Order>,
    ) -> Ended {
        let given_up = tokio::time::sleep(MOVE_GRACE);
        tokio::pin!(given_up);
        loop {
            tokio::select! {
                order = orders.recv() => match order {
                    None | Some(Order::Leave) => return Ended::Left,
                    Some(Order::Move(to, reply)) => return Ended::Moved(to, reply),
                    Some(Order::Film(camera)) => {
                        self.filming = camera.map(|camera| call_video::Sending::new(camera, connection));
                    }
                    Some(Order::Want(wants)) => self.watching.want(wants),
                },
                () = &mut given_up => return Ended::Left,
            }
        }
    }

    fn secure(&self, connection: &Connection) {
        self.stats
            .encryption(connection.dave.encrypting(), connection.dave.privacy_code());
    }

    fn learn(&mut self, op: u64, data: &Value) {
        let ssrc = match op {
            5 => &data["ssrc"],
            12 => &data["audio_ssrc"],
            _ => return,
        };
        if let (Some(user), Some(ssrc)) = (
            data["user_id"].as_str().and_then(|id| id.parse().ok()),
            ssrc.as_u64().filter(|&ssrc| ssrc != 0),
        ) {
            self.users.insert(ssrc as u32, user);
        }
    }

    fn report_drop(&mut self, ssrc: u32, reason: &str, dave: &Dave, frame: &[u8]) {
        let full = self.dropped.len() >= MAX_DROPPED;
        match self.dropped.get_mut(&ssrc) {
            Some((last, count)) if last == reason => {
                *count += 1;
                if *count % STILL_DROPPING == 0 {
                    tracing::info!(
                        ssrc,
                        reason,
                        dropped = *count,
                        dave = dave.status(),
                        "still dropping a speaker's audio in a call"
                    );
                }
            }
            None if full => {}
            _ => {
                tracing::info!(
                    ssrc,
                    reason,
                    size = frame.len(),
                    toc = frame.first().copied(),
                    dave = dave.status(),
                    "dropping a speaker's audio in a call"
                );
                self.dropped.insert(ssrc, (reason.to_owned(), 1));
            }
        }
    }

    async fn send(
        &mut self,
        connection: &mut Connection,
        sending: &Mutex<Option<Sending>>,
    ) -> Result<()> {
        let taken = {
            let sending = lock(sending);
            match sending.as_ref() {
                Some(sending) if sending.playing.load(Ordering::Relaxed) => {
                    let mut buffer = lock(&sending.buffer);
                    let dropped = sending.dropped.swap(0, Ordering::Relaxed);
                    self.diagnostics.microphone(buffer.len(), dropped);
                    Some(take_frame(&mut buffer, &mut self.pcm))
                }
                _ => None,
            }
        };
        if taken == Some(false) {
            self.short += 1;
            if self.short % SHORT_LOGGED == 1 {
                tracing::debug!(
                    ticks = self.short,
                    "the call's microphone had no whole frame to send"
                );
            }
            self.timestamp = self.timestamp.wrapping_add(FRAME as u32);
            return Ok(());
        }
        let playing = taken == Some(true);
        let marker = playing && !self.speaking;
        if marker {
            send_json(
                &mut connection.ws,
                5,
                json!({"speaking": MICROPHONE, "delay": 0, "ssrc": connection.ssrc}),
            )
            .await?;
            self.speaking = true;
        }
        if playing && self.encrypting != Some(connection.dave.encrypting()) {
            self.encrypting = Some(connection.dave.encrypting());
            tracing::info!(
                encrypting = connection.dave.encrypting(),
                dave = connection.dave.status(),
                "the call's microphone is sending"
            );
        }
        if playing {
            let length = self.encoder.encode_float(&self.pcm, &mut self.packet)?;
            let opus = &self.packet[..length];
            if let Some(payload) = connection.dave.encrypt_opus(opus) {
                self.transmit(connection, &payload, marker).await?;
            }
            self.silent = SILENT_FRAMES;
        } else if self.silent > 0 {
            if let Some(payload) = connection.dave.encrypt_opus(&SILENCE) {
                self.transmit(connection, &payload, false).await?;
            }
            self.silent -= 1;
            if self.silent == 0 {
                self.speaking = false;
                send_json(
                    &mut connection.ws,
                    5,
                    json!({"speaking": 0, "delay": 0, "ssrc": connection.ssrc}),
                )
                .await?;
            }
        }
        self.timestamp = self.timestamp.wrapping_add(FRAME as u32);
        Ok(())
    }

    async fn transmit(
        &mut self,
        connection: &mut Connection,
        payload: &[u8],
        marker: bool,
    ) -> Result<()> {
        let mut packet = rtp::opus_packet(
            connection.ssrc,
            self.sequence,
            self.timestamp,
            marker,
            payload,
        );
        self.sequence = self.sequence.wrapping_add(1);
        let clear = rtp::rtp_clear_len(&packet).unwrap_or(packet.len());
        connection.transport.seal(&mut packet, clear)?;
        connection.udp.send(&packet).await?;
        Ok(())
    }

    async fn receive(&mut self, connection: &mut Connection, datagram: &[u8]) -> Result<()> {
        if rtp::is_rtcp(datagram) {
            if let Some(rtcp) = connection.transport.open(datagram, rtp::RTCP_CLEAR) {
                let ours = [connection.ssrc, connection.video];
                self.reported.learn(&self.stats, &rtcp, &ours);
                if let Some(filming) = self.filming.as_mut() {
                    filming.feedback(connection, &rtcp).await?;
                }
            }
            return Ok(());
        }
        let Some(clear) = rtp::rtp_clear_len(datagram) else {
            return Ok(());
        };
        let Some(plain) = connection.transport.open(datagram, clear) else {
            return Ok(());
        };
        let Some(packet) = rtp::parse(&plain) else {
            return Ok(());
        };
        if packet.payload_type != rtp::OPUS {
            self.watching.receive(connection, &packet).await?;
            return Ok(());
        }
        let Some(&user) = self.users.get(&packet.ssrc) else {
            self.report_drop(
                packet.ssrc,
                "whose SSRC it is is unknown",
                &connection.dave,
                packet.payload,
            );
            return Ok(());
        };
        let sealed = packet.payload.ends_with(&[0xfa, 0xfa]);
        let Some(opus) = connection.dave.decrypt_opus(user, packet.payload.to_vec()) else {
            self.diagnostics.dave_dropped += 1;
            let reason = connection.dave.unreadable.take().unwrap_or_default();
            self.report_drop(packet.ssrc, &reason, &connection.dave, packet.payload);
            if let Some(speaker) = self.speakers.get_mut(&packet.ssrc) {
                speaker.skip(packet.sequence, packet.timestamp);
            }
            return Ok(());
        };
        if sealed && let Some((reason, dropped)) = self.dropped.remove(&packet.ssrc) {
            tracing::info!(
                ssrc = packet.ssrc,
                user,
                reason,
                dropped,
                "hearing a speaker again in a call"
            );
        }
        let speaker = match self.speakers.entry(packet.ssrc) {
            std::collections::hash_map::Entry::Occupied(entry) => entry.into_mut(),
            std::collections::hash_map::Entry::Vacant(entry) => match Speaker::new(user) {
                Ok(speaker) => entry.insert(speaker),
                Err(error) => {
                    tracing::warn!(%error, "couldn't decode a speaker");
                    return Ok(());
                }
            },
        };
        speaker.user = user;
        speaker.push(packet.sequence, packet.timestamp, opus);
        Ok(())
    }

    fn hear(&mut self, listener: &Arc<dyn Listener>) {
        let now = std::time::Instant::now();
        self.speakers
            .retain(|_, speaker| now.duration_since(speaker.heard) < FORGET);
        let voices: Vec<(u64, &[i16])> = self
            .speakers
            .values_mut()
            .filter_map(|speaker| Some((speaker.user, speaker.next()?)))
            .collect();
        listener.tick(&voices);
    }
}

struct Speaker {
    user: u64,
    decoder: opus::Decoder,
    waiting: VecDeque<(u16, u32, Vec<u8>)>,
    next: Option<u16>,
    follows: Option<u32>,
    missing: u8,
    skipped: u32,
    concealed: u32,
    surplus: Surplus,
    pcm: Vec<i16>,
    left: std::ops::Range<usize>,
    heard: std::time::Instant,
}

const LONGEST: usize = FRAME * 6;

const CHANNELS: usize = crate::voice::CHANNELS as usize;

fn splice(skipped: &[i16], into: &mut [i16]) {
    for (at, (sample, old)) in into.iter_mut().zip(skipped).enumerate() {
        let weight = (at / CHANNELS) as f32 / SPLICE as f32;
        *sample = (f32::from(*old) * (1.0 - weight) + f32::from(*sample) * weight).round() as i16;
    }
}

fn before(a: u16, b: u16) -> bool {
    a != b && b.wrapping_sub(a) < 0x8000
}

impl Speaker {
    fn new(user: u64) -> Result<Self> {
        Ok(Self {
            user,
            decoder: opus::Decoder::new(crate::voice::CHANNELS)?,
            waiting: VecDeque::with_capacity(MOST + 1),
            next: None,
            follows: None,
            missing: 0,
            skipped: 0,
            concealed: 0,
            surplus: Surplus::with_cushion(START - 1),
            pcm: vec![0; LONGEST * usize::from(crate::voice::CHANNELS)],
            left: 0..0,
            heard: std::time::Instant::now(),
        })
    }

    fn push(&mut self, sequence: u16, timestamp: u32, opus: Vec<u8>) {
        self.heard = std::time::Instant::now();
        self.insert(sequence, timestamp, opus);
    }

    fn skip(&mut self, sequence: u16, timestamp: u32) {
        self.insert(sequence, timestamp, Vec::new());
    }

    fn insert(&mut self, sequence: u16, timestamp: u32, opus: Vec<u8>) {
        if self.next.is_some_and(|next| before(sequence, next)) {
            return;
        }
        let at = self
            .waiting
            .iter()
            .rposition(|(waiting, _, _)| !before(sequence, *waiting))
            .map_or(0, |at| at + 1);
        if at > 0 && self.waiting[at - 1].0 == sequence {
            if self.waiting[at - 1].2.is_empty() {
                self.waiting[at - 1] = (sequence, timestamp, opus);
            }
            return;
        }
        self.waiting.insert(at, (sequence, timestamp, opus));
        while self.queued() > MOST || self.waiting.len() > MOST * 4 {
            self.waiting.pop_front();
            if self.next.is_some() {
                self.next = self.waiting.front().map(|(sequence, _, _)| *sequence);
            }
        }
    }

    fn queued(&self) -> usize {
        self.waiting
            .iter()
            .filter(|(_, _, opus)| !opus.is_empty())
            .count()
    }

    fn held_time(&self, timestamp: u32) -> bool {
        self.follows == Some(timestamp)
            && self
                .waiting
                .iter()
                .find(|(_, _, opus)| !opus.is_empty())
                .is_some_and(|(_, later, _)| (later.wrapping_sub(timestamp) as i32) > 0)
    }

    fn next(&mut self) -> Option<&[i16]> {
        if self.left.is_empty() {
            let samples = self.decode_next()?;
            self.left = 0..samples * usize::from(crate::voice::CHANNELS);
        }
        let start = self.left.start;
        let end = self
            .left
            .end
            .min(start + FRAME * usize::from(crate::voice::CHANNELS));
        self.left.start = end;
        Some(&self.pcm[start..end])
    }

    fn decode_next(&mut self) -> Option<usize> {
        let frame = FRAME * usize::from(crate::voice::CHANNELS);
        let next = match self.next {
            Some(next) => next,
            None if self.queued() >= START => self.waiting.front()?.0,
            None => return None,
        };
        let mut next = next;
        loop {
            match self.waiting.front() {
                Some((sequence, _, _)) if before(*sequence, next) => {}
                Some((sequence, timestamp, opus))
                    if *sequence == next && opus.is_empty() && self.held_time(*timestamp) =>
                {
                    self.waiting.pop_front();
                    break;
                }
                Some((sequence, _, opus)) if *sequence == next && opus.is_empty() => {
                    next = next.wrapping_add(1);
                }
                _ => break,
            }
            self.waiting.pop_front();
        }
        self.next = Some(next);
        let decoded = match self.waiting.front() {
            Some((sequence, _, _)) if *sequence == next => {
                self.missing = 0;
                let mut decoded = self.decode(next);
                if let Ok(samples) = decoded
                    && self.skips(samples)
                {
                    let mut skipped = [0i16; SPLICE * CHANNELS];
                    skipped.copy_from_slice(&self.pcm[..SPLICE * CHANNELS]);
                    decoded = self.decode(next.wrapping_add(1));
                    if decoded.is_ok() {
                        splice(&skipped, &mut self.pcm);
                        self.skipped += 1;
                    }
                }
                decoded
            }
            waiting => {
                self.missing = self.missing.saturating_add(1);
                if self.missing >= GONE && waiting.is_none() {
                    self.next = None;
                    self.follows = None;
                    self.missing = 0;
                    self.surplus = Surplus::with_cushion(START - 1);
                    return None;
                }
                let concealed = match waiting {
                    None => self.decoder.conceal(&mut self.pcm[..frame]),
                    Some((sequence, _, opus))
                        if *sequence == next.wrapping_add(1) && !opus.is_empty() =>
                    {
                        self.next = Some(next.wrapping_add(1));
                        self.decoder.decode(opus, &mut self.pcm[..frame], true)
                    }
                    Some(_) => {
                        self.next = Some(next.wrapping_add(1));
                        self.decoder.conceal(&mut self.pcm[..frame])
                    }
                };
                if let Ok(samples) = concealed {
                    self.concealed += 1;
                    self.follows = self
                        .follows
                        .map(|follows| follows.wrapping_add(samples as u32));
                }
                concealed
            }
        };
        match decoded {
            Ok(samples) => Some(samples),
            Err(error) => {
                tracing::debug!(%error, "a call's audio packet didn't decode");
                None
            }
        }
    }

    fn decode(&mut self, sequence: u16) -> Result<usize> {
        let (_, timestamp, opus) = self.waiting.pop_front().expect("a waiting packet");
        self.next = Some(sequence.wrapping_add(1));
        let decoded = self.decoder.decode(&opus, &mut self.pcm, false);
        if let Ok(samples) = decoded {
            self.follows = Some(timestamp.wrapping_add(samples as u32));
        }
        if decoded.is_err() {
            tracing::debug!(
                sequence,
                length = opus.len(),
                head = ?&opus[..opus.len().min(12)],
                tail = ?&opus[opus.len().saturating_sub(4)..],
                "an undecodable call audio packet"
            );
        }
        decoded
    }

    fn skips(&mut self, samples: usize) -> bool {
        self.surplus.note(self.queued());
        let following = self.next.is_some_and(|next| {
            self.waiting
                .front()
                .is_some_and(|(sequence, _, opus)| *sequence == next && !opus.is_empty())
        });
        if !following || samples != FRAME {
            return false;
        }
        let played = &self.pcm[..samples * usize::from(crate::voice::CHANNELS)];
        self.surplus.skips(|| {
            let power = played
                .iter()
                .map(|sample| (f32::from(*sample) / 32768.0).powi(2))
                .sum::<f32>()
                / played.len() as f32;
            power < QUIET
        })
    }
}

#[cfg(test)]
mod tests {
    fn at(sequence: u16) -> u32 {
        u32::from(sequence) * FRAME as u32
    }

    use super::*;

    #[test]
    fn a_tick_takes_only_a_whole_frame_of_the_microphone() {
        let mut pcm = vec![1.0; FRAME * 2];
        let mut buffer: VecDeque<f32> = (0..FRAME / 2).map(|at| at as f32).collect();
        assert!(!take_frame(&mut buffer, &mut pcm));
        assert_eq!(
            buffer.len(),
            FRAME / 2,
            "what waited stays for the next tick"
        );
        buffer.extend((FRAME / 2..FRAME * 3 / 2).map(|at| at as f32));
        assert!(take_frame(&mut buffer, &mut pcm));
        assert_eq!(&pcm[..4], &[0.0, 0.0, 1.0, 1.0]);
        assert_eq!(pcm[FRAME * 2 - 1], (FRAME - 1) as f32);
        assert_eq!(buffer.front(), Some(&(FRAME as f32)));
    }

    fn tone(encoder: &mut opus::Encoder, frame: usize) -> Vec<u8> {
        let pcm: Vec<f32> = (0..FRAME)
            .map(|at| {
                ((frame * FRAME + at) as f32 * 330.0 * std::f32::consts::TAU / 48_000.0).sin() * 0.5
            })
            .collect();
        let mut packet = vec![0; 1500];
        let length = encoder.encode_float(&pcm, &mut packet).unwrap();
        packet.truncate(length);
        packet
    }

    #[test]
    fn a_speaker_waits_reorders_conceals_and_stops() {
        let mut encoder = opus::Encoder::new(1, opus::Application::Voice, BITRATE).unwrap();
        let mut speaker = Speaker::new(7).unwrap();
        let packets: Vec<Vec<u8>> = (0..8).map(|frame| tone(&mut encoder, frame)).collect();
        speaker.push(65_534, at(65_534), packets[0].clone());
        speaker.push(65_535, at(65_535), packets[1].clone());
        assert!(speaker.next().is_none(), "waits for 60 ms");
        speaker.push(1, at(1), packets[3].clone());
        speaker.push(0, at(0), packets[2].clone());
        for _ in 0..4 {
            assert_eq!(speaker.next().map(<[i16]>::len), Some(FRAME * 2));
        }
        assert!(speaker.waiting.is_empty());
        speaker.push(65_535, at(65_535), packets[1].clone());
        assert!(speaker.waiting.is_empty());
        speaker.push(3, at(3), packets[5].clone());
        assert!(speaker.next().is_some(), "packet 2, rebuilt");
        assert!(speaker.next().is_some(), "packet 3");
        let played = std::iter::from_fn(|| speaker.next().map(|_| ())).count();
        assert_eq!(played, usize::from(GONE) - 1);
        assert!(speaker.next.is_none());
    }

    #[test]
    fn the_end_of_speech_plays_to_the_last_frame() {
        let mut encoder = opus::Encoder::new(1, opus::Application::Voice, BITRATE).unwrap();
        let mut speaker = Speaker::new(7).unwrap();
        let mut packets: Vec<Vec<u8>> = (0..75).map(|frame| tone(&mut encoder, frame)).collect();
        for frame in 75..78 {
            let pcm: Vec<f32> = (0..FRAME)
                .map(|at| ((frame * FRAME + at) as f32 * 0.04).sin() * 0.008)
                .collect();
            let mut packet = vec![0; 1500];
            let length = encoder.encode_float(&pcm, &mut packet).unwrap();
            packet.truncate(length);
            packets.push(packet);
        }
        packets.extend(std::iter::repeat_n(
            SILENCE.to_vec(),
            usize::from(SILENT_FRAMES),
        ));
        let mut played = 0;
        for tick in 0..packets.len() + 20 {
            if let Some(packet) = packets.get(tick) {
                speaker.push(tick as u16, at(tick as u16), packet.clone());
            }
            played += usize::from(speaker.next().is_some());
        }
        assert_eq!(played, packets.len() + usize::from(GONE) - 1);
    }

    #[test]
    fn a_late_packet_is_concealed_then_played() {
        let mut encoder = opus::Encoder::new(1, opus::Application::Voice, BITRATE).unwrap();
        let mut speaker = Speaker::new(7).unwrap();
        let packets: Vec<Vec<u8>> = (0..5).map(|frame| tone(&mut encoder, frame)).collect();
        for sequence in 0..3 {
            speaker.push(
                sequence,
                at(sequence),
                packets[usize::from(sequence)].clone(),
            );
        }
        for _ in 0..3 {
            assert!(speaker.next().is_some());
        }
        let concealed = speaker.next().expect("a concealed frame");
        assert!(concealed.iter().any(|sample| *sample != 0));
        speaker.push(3, at(3), packets[3].clone());
        speaker.push(4, at(4), packets[4].clone());
        assert!(speaker.next().is_some());
        assert_eq!(speaker.next, Some(4));
        assert_eq!(speaker.waiting.len(), 1);
    }

    #[test]
    fn a_skipped_frame_fades_into_the_next() {
        let skipped = [1000i16; SPLICE * CHANNELS];
        let mut next = vec![-1000i16; FRAME * CHANNELS];
        splice(&skipped, &mut next);
        assert_eq!(&next[..2], &[1000, 1000]);
        assert!(next.windows(2).all(|pair| pair[1] <= pair[0]), "no jump");
        assert!(
            next[SPLICE * CHANNELS..]
                .iter()
                .all(|sample| *sample == -1000)
        );
    }

    #[test]
    fn a_splice_carries_on_from_what_played() {
        let mut encoder = opus::Encoder::new(1, opus::Application::Voice, BITRATE).unwrap();
        let mut speaker = Speaker::new(7).unwrap();
        for sequence in 0..6u16 {
            let sign = if sequence >= 4 { -1.0 } else { 1.0 };
            let pcm: Vec<f32> = (0..FRAME)
                .map(|at| {
                    let at = usize::from(sequence) * FRAME + at;
                    sign * (at as f32 * 330.0 * std::f32::consts::TAU / 48_000.0).sin() * 0.5
                })
                .collect();
            let mut packet = vec![0; 1500];
            let length = encoder.encode_float(&pcm, &mut packet).unwrap();
            packet.truncate(length);
            speaker.push(sequence, at(sequence), packet);
        }
        let mut played: Vec<i16> = Vec::new();
        for _ in 0..3 {
            played.extend_from_slice(speaker.next().unwrap());
        }
        speaker.surplus = Surplus::with_cushion(START - 1);
        for _ in 0..50 {
            speaker.surplus.note(10);
        }
        played.extend_from_slice(speaker.next().unwrap());
        assert_eq!(speaker.next, Some(5), "frame 3 was skipped");
        let steps = |samples: &[i16]| {
            samples
                .iter()
                .zip(&samples[CHANNELS..])
                .map(|(a, b)| (i32::from(*b) - i32::from(*a)).abs())
                .max()
                .unwrap()
        };
        let joined = 3 * FRAME * CHANNELS;
        let tone = steps(&played[FRAME * CHANNELS..joined]);
        let splice = steps(&played[joined - CHANNELS..joined + SPLICE * CHANNELS + CHANNELS]);
        assert!(
            splice <= tone * 5 / 4,
            "the splice steps {splice}, the tone {tone}"
        );
    }

    #[test]
    fn a_long_packet_plays_over_as_many_ticks() {
        let mut encoder = opus::Encoder::new(2, opus::Application::Audio, BITRATE).unwrap();
        let mut speaker = Speaker::new(7).unwrap();
        let music: Vec<f32> = (0..FRAME * 3 * 2)
            .map(|at| (at as f32 * 0.01).sin() * 0.25)
            .collect();
        for sequence in 0..START as u16 {
            let mut packet = vec![0; 4000];
            let length = encoder.encode_float(&music, &mut packet).unwrap();
            packet.truncate(length);
            speaker.push(sequence, at(sequence), packet);
        }
        for tick in 0..START * 3 {
            assert_eq!(
                speaker.next().map(<[i16]>::len),
                Some(FRAME * 2),
                "tick {tick}"
            );
            assert_eq!(speaker.waiting.len(), START - 1 - tick / 3);
        }
    }

    #[test]
    fn learns_whose_audio_from_speaking_and_video_messages() {
        let (frames, _) = channel::sync_channel(1);
        let mut media = Media::new(frames, Arc::default()).unwrap();
        media.learn(5, &json!({"user_id": "7", "ssrc": 100, "speaking": 1}));
        media.learn(
            12,
            &json!({"user_id": "8", "audio_ssrc": 200, "video_ssrc": 0, "streams": []}),
        );
        media.learn(
            12,
            &json!({"user_id": "9", "audio_ssrc": 0, "video_ssrc": 0}),
        );
        assert_eq!(media.users, HashMap::from([(100, 7), (200, 8)]));
    }

    fn talk_without_a_pause(ppm: f64, jitter: u64, seconds: u64) -> (usize, usize) {
        let mut encoder = opus::Encoder::new(1, opus::Application::Voice, BITRATE).unwrap();
        let mut speaker = Speaker::new(7).unwrap();
        let packets: Vec<Vec<u8>> = (0..50)
            .map(|frame| {
                if frame % 10 >= 7 {
                    let mut packet = vec![0; 1500];
                    let length = encoder.encode_float(&[0.0; FRAME], &mut packet).unwrap();
                    packet.truncate(length);
                    packet
                } else {
                    tone(&mut encoder, frame)
                }
            })
            .collect();
        let mut random = 12_345u64;
        let mut arrivals: Vec<(u64, u16)> = (0..seconds * 50)
            .map(|index| {
                random = random
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1);
                let late = (random >> 33) % (jitter * 1000 + 1);
                let sent = (index as f64 * 20_000.0 * (1.0 + ppm * 1e-6)) as u64;
                (sent + late, index as u16)
            })
            .collect();
        arrivals.sort();
        let (mut late, mut most) = (0, 0);
        let mut arrivals = arrivals.into_iter().peekable();
        for tick in 0..seconds * 50 {
            while let Some((_, sequence)) = arrivals.next_if(|(at, _)| *at <= tick * 20_000) {
                if speaker.next.is_some_and(|next| before(sequence, next)) {
                    late += 1;
                }
                speaker.push(
                    sequence,
                    at(sequence),
                    packets[usize::from(sequence) % 50].clone(),
                );
            }
            most = most.max(speaker.waiting.len());
            speaker.next();
        }
        (late, most)
    }

    #[test]
    fn a_slow_senders_clock_doesnt_make_them_choppy() {
        let (late, _) = talk_without_a_pause(2000.0, 15, 120);
        assert!(late < 10, "{late} packets came too late to play");
    }

    #[test]
    fn a_fast_senders_clock_doesnt_build_up_delay() {
        let (_, most) = talk_without_a_pause(-2000.0, 15, 120);
        assert!(most <= START + 2, "{most} packets waited");
    }

    #[test]
    fn dropped_packets_play_as_nothing_rather_than_lost() {
        let mut encoder = opus::Encoder::new(1, opus::Application::Voice, BITRATE).unwrap();
        let mut speaker = Speaker::new(7).unwrap();
        for frame in 0..10u16 {
            speaker.push(frame * 2, at(frame), tone(&mut encoder, usize::from(frame)));
            speaker.skip(frame * 2 + 1, at(frame + 1));
        }
        for tick in 0..10 {
            assert!(speaker.next().is_some(), "tick {tick}");
        }
        assert_eq!(speaker.queued(), 0, "{:?}", speaker.waiting);
        assert_eq!(speaker.next, Some(19));
    }

    #[test]
    fn a_burst_of_dropped_packets_keeps_the_frames_around_it() {
        let mut encoder = opus::Encoder::new(1, opus::Application::Voice, BITRATE).unwrap();
        let mut speaker = Speaker::new(7).unwrap();
        speaker.push(0, at(0), tone(&mut encoder, 0));
        for sequence in 1..=30 {
            speaker.skip(sequence, at(1));
        }
        for (frame, sequence) in (31..34).enumerate() {
            speaker.push(
                sequence,
                at(frame as u16 + 1),
                tone(&mut encoder, frame + 1),
            );
        }
        assert_eq!(speaker.queued(), 4);
        for _ in 0..4 {
            assert!(speaker.next().is_some());
        }
        assert!(speaker.waiting.is_empty(), "{:?}", speaker.waiting);
        speaker.skip(34, at(4));
        speaker.push(34, at(4), tone(&mut encoder, 5));
        assert_eq!(speaker.queued(), 1);
        let mut quiet = Speaker::new(8).unwrap();
        for sequence in 0..10 {
            quiet.skip(sequence, at(sequence));
        }
        assert!(quiet.next().is_none());
    }

    #[test]
    fn dropped_packets_alone_dont_start_a_stopped_speaker() {
        let mut encoder = opus::Encoder::new(1, opus::Application::Voice, BITRATE).unwrap();
        let mut speaker = Speaker::new(7).unwrap();
        for sequence in 0..10u16 {
            speaker.push(
                sequence,
                at(sequence),
                tone(&mut encoder, usize::from(sequence)),
            );
        }
        let mut sounding = 0;
        for tick in 0..400u16 {
            if tick >= 10 {
                speaker.skip(tick, at(tick));
            }
            sounding += usize::from(speaker.next().is_some());
        }
        assert_eq!(sounding, 10 + usize::from(GONE) - 1);
        assert!(speaker.next.is_none());
        for sequence in 400..403u16 {
            speaker.push(
                sequence,
                at(sequence),
                tone(&mut encoder, usize::from(sequence)),
            );
        }
        assert!(speaker.next().is_some());
        assert_eq!(speaker.next, Some(401));
    }

    fn through_a_stall(catch_up: impl Fn(usize, Duration) -> bool) -> (Duration, usize, usize) {
        #[derive(Clone, Copy)]
        enum Kind {
            Audio(u16),
            Video,
            Rtcp,
        }
        let mut encoder = opus::Encoder::new(1, opus::Application::Voice, BITRATE).unwrap();
        let packet = tone(&mut encoder, 0);
        let mut speaker = Speaker::new(7).unwrap();
        let micros = |micros: u64| Duration::from_micros(micros);
        let (stall, stalled_for, end) = (micros(1_000_000), micros(300_000), micros(3_000_000));
        let mut arrivals: Vec<(Duration, Kind)> = Vec::new();
        for frame in 0..(end.as_micros() / 20_000) as u16 {
            arrivals.push((
                micros(3_000 + u64::from(frame) * 20_000),
                Kind::Audio(frame),
            ));
        }
        for at in (0..end.as_micros() as u64).step_by(3_333) {
            arrivals.push((micros(at + 500), Kind::Video));
        }
        for at in (0..end.as_micros() as u64).step_by(100_000) {
            arrivals.push((micros(at + 7_000), Kind::Rtcp));
        }
        arrivals.sort_by_key(|(at, _)| *at);
        let cost = |kind: Kind| match kind {
            Kind::Audio(_) => micros(100),
            Kind::Video => micros(300),
            Kind::Rtcp => micros(150),
        };
        let mut socket = arrivals.into_iter().peekable();
        let mut read = |now: &mut Duration, speaker: &mut Speaker, late: &mut usize| {
            let (_, kind) = socket.next_if(|(at, _)| *at <= *now)?;
            if let Kind::Audio(sequence) = kind {
                if speaker.next.is_some_and(|next| before(sequence, next)) {
                    *late += 1;
                }
                speaker.push(sequence, at(sequence), packet.clone());
            }
            *now += cost(kind);
            Some(())
        };
        let (mut now, mut due, mut sent) = (Duration::ZERO, Duration::ZERO, Duration::ZERO);
        let (mut held, mut late, mut silent) = (Duration::ZERO, 0, 0);
        while due < end {
            if now >= stall && now < stall + stalled_for {
                now = stall + stalled_for;
                sent = now;
            }
            if now < due {
                if read(&mut now, &mut speaker, &mut late).is_none() {
                    now = due.min(now + micros(100));
                }
                continue;
            }
            held = held.max(now - due.max(sent));
            sent = now;
            let started = now;
            let mut count = 0;
            while catch_up(count, now - started)
                && read(&mut now, &mut speaker, &mut late).is_some()
            {
                count += 1;
            }
            let played = speaker.next().is_some();
            if due >= stall && !played {
                silent += 1;
            }
            due += micros(20_000);
        }
        (held, late, silent)
    }

    #[test]
    fn reading_after_a_stall_doesnt_hold_up_the_microphone() {
        let (held, late, silent) = through_a_stall(catches_up);
        assert!(
            held <= CATCH_UP_TIME + Duration::from_micros(300),
            "{held:?}"
        );
        assert_eq!((late, silent), (0, 0));
        let (held, _, _) = through_a_stall(|read, _| read < CATCH_UP);
        assert!(held > Duration::from_millis(10), "{held:?}");
    }

    fn two_dropped(own_time: bool) -> (usize, usize) {
        let mut encoder = opus::Encoder::new(1, opus::Application::Voice, BITRATE).unwrap();
        let mut speaker = Speaker::new(7).unwrap();
        let mut ticks: Vec<Vec<(u16, u32, bool)>> = Vec::new();
        for frame in 0..48u16 {
            let sequence = if frame < 20 { frame } else { frame + 2 };
            let timestamp = if own_time { at(sequence) } else { at(frame) };
            ticks.push(vec![(sequence, timestamp, false)]);
            if frame == 19 {
                let dropped = [(20, at(20), true), (21, at(21), true)];
                if own_time {
                    ticks.extend(dropped.map(|packet| vec![packet]));
                } else {
                    ticks
                        .last_mut()
                        .unwrap()
                        .extend(dropped.map(|(sequence, _, _)| (sequence, at(19), true)));
                }
            }
        }
        let (mut sounded, mut fewest) = (0, usize::MAX);
        for tick in 0..ticks.len() + 20 {
            for &(sequence, timestamp, dropped) in ticks.get(tick).into_iter().flatten() {
                if dropped {
                    speaker.skip(sequence, timestamp);
                } else {
                    speaker.push(sequence, timestamp, tone(&mut encoder, tick));
                }
            }
            sounded += usize::from(speaker.next().is_some());
            if (24..ticks.len()).contains(&tick) {
                fewest = fewest.min(speaker.queued());
            }
        }
        (sounded, fewest)
    }

    #[test]
    fn dropped_packets_that_held_time_are_concealed_in_place() {
        let (sounded, fewest) = two_dropped(true);
        assert_eq!(sounded, 50 + usize::from(GONE) - 1);
        assert_eq!(fewest, START - 1);
    }

    #[test]
    fn dropped_packets_sharing_a_timestamp_play_as_nothing() {
        let (sounded, fewest) = two_dropped(false);
        assert_eq!(sounded, 48 + usize::from(GONE) - 1);
        assert_eq!(fewest, START - 1);
    }

    #[test]
    fn diagnostics_count_the_microphone_and_late_ticks() {
        let mut diagnostics = Diagnostics::new();
        for waiting in [FRAME * 2, FRAME / 2, 0, FRAME] {
            diagnostics.microphone(waiting, 10);
        }
        assert_eq!(
            (
                diagnostics.mic_frames,
                diagnostics.mic_underfilled,
                diagnostics.mic_empty
            ),
            (4, 1, 1)
        );
        assert_eq!(
            (diagnostics.mic_fewest, diagnostics.mic_dropped),
            (Some(0), 40)
        );
        for _ in 0..99 {
            diagnostics.tick(Duration::from_micros(100));
        }
        diagnostics.tick(Duration::from_millis(40));
        assert_eq!(diagnostics.late_p99(), Duration::from_micros(LATE_STEP));
        assert_eq!(diagnostics.latest, Duration::from_millis(40));
        diagnostics.tick(Duration::from_millis(40));
        assert_eq!(
            diagnostics.late_p99(),
            Duration::from_micros(LATE_STEP * LATE_STEPS as u64)
        );
        let mut speakers = HashMap::from([(1, Speaker::new(7).unwrap())]);
        speakers.get_mut(&1).unwrap().concealed = 3;
        diagnostics.log(&mut speakers);
        assert_eq!(speakers[&1].concealed, 0);
        assert_eq!(diagnostics.mic_frames, 0);
    }

    #[test]
    fn a_long_stall_keeps_only_the_newest() {
        let mut encoder = opus::Encoder::new(1, opus::Application::Voice, BITRATE).unwrap();
        let mut speaker = Speaker::new(7).unwrap();
        let packet = tone(&mut encoder, 0);
        for sequence in 0..(MOST as u16 + 10) {
            speaker.push(sequence, at(sequence), packet.clone());
        }
        assert_eq!(speaker.waiting.len(), MOST);
        assert_eq!(
            speaker.waiting.front().map(|(sequence, _, _)| *sequence),
            Some(10)
        );
    }
}
