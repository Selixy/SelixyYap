use std::{
    collections::HashMap,
    sync::{
        Arc, Mutex, MutexGuard,
        mpsc::{Receiver, RecvTimeoutError},
    },
    time::{Duration, Instant},
};

use anyhow::Result;
use tokio::sync::Notify;
use selixyyap_discord::{
    call_video::{CameraSender, VideoFrame},
    stream_connection::{Frame, SEND_CODEC},
    voice::Call,
};

use crate::{
    camera::{self, Camera},
    decode::Decoder,
    encode::{CLOCK, Effort, Encoder},
    picture::{Feed, I420, Turn},
};

const BITRATE: u32 = 1500;
const PRUNE: Duration = Duration::from_secs(1);
const LADDER: [(u8, u32); 9] = [
    (20, 256 * 144),
    (30, 320 * 180),
    (40, 384 * 216),
    (50, 416 * 234),
    (60, 512 * 288),
    (70, 640 * 360),
    (80, 672 * 378),
    (90, 896 * 504),
    (100, 1280 * 720),
];
const BUDGET: u32 = 1280 * 720;

pub(crate) struct Filming {
    pub feed: Feed,
    camera: Option<Camera>,
    sender: Arc<CameraSender>,
    started: Instant,
}

impl Filming {
    pub fn start(call: &mut Call) -> Self {
        Self {
            feed: Feed::new(),
            camera: None,
            sender: Arc::new(call.film(camera::WIDTH, camera::HEIGHT, camera::FPS)),
            started: Instant::now(),
        }
    }

    pub fn open(&mut self, id: Option<&str>) -> impl Future<Output = Result<Camera>> + use<> {
        Camera::start(self.camera.take(), id.map(str::to_owned), self.sink())
    }

    pub fn opened(&mut self, camera: Camera) {
        self.camera = Some(camera);
    }

    pub fn stop(mut self, call: &mut Call) {
        self.camera = None;
        self.feed.release();
        call.stop_filming();
    }

    fn sink(&self) -> camera::Sink {
        let mut view = self.feed.mirrored_sink();
        let (sender, started) = (self.sender.clone(), self.started);
        let mut encoder: Option<Encoder> = None;
        Box::new(move |picture: &I420<'_>| {
            view(picture);
            let size = (picture.width & !1, picture.height & !1);
            let fresh = encoder
                .as_ref()
                .is_none_or(|encoder| encoder.size() != size);
            if fresh {
                encoder = Encoder::new(
                    SEND_CODEC,
                    size.0,
                    size.1,
                    camera::FPS,
                    BITRATE,
                    Effort::Light,
                    false,
                )
                .inspect_err(|error| tracing::warn!(%error, "could not encode the camera"))
                .ok();
            }
            let Some(encoder) = encoder.as_mut() else {
                return;
            };
            let keyframe = sender.take_keyframe_request() || fresh;
            let pts = started.elapsed().as_micros() as u64 * CLOCK / 1_000_000;
            match encoder.encode_picture(picture, pts, keyframe) {
                Ok(Some(frame)) => sender.send(Frame {
                    data: frame.data.to_vec(),
                    codec: SEND_CODEC,
                    timestamp: pts as u32,
                    keyframe: frame.keyframe,
                }),
                Ok(None) => {}
                Err(error) => tracing::warn!(%error, "could not encode the camera"),
            }
        })
    }
}

pub(crate) struct Watching {
    feeds: Arc<Mutex<HashMap<u64, Feed>>>,
    pub shown: Arc<Notify>,
    asked: HashMap<u64, (u8, u32)>,
}

impl Watching {
    pub fn start(frames: Option<Receiver<VideoFrame>>) -> Self {
        let feeds = Arc::new(Mutex::new(HashMap::new()));
        if let Some(frames) = frames {
            let decoding = feeds.clone();
            if let Err(error) = std::thread::Builder::new()
                .name("selixyyap-discord-video".into())
                .spawn(move || decode(&frames, &decoding))
            {
                tracing::warn!(%error, "could not start decoding cameras");
            }
        }
        Self {
            feeds,
            shown: Arc::new(Notify::new()),
            asked: HashMap::new(),
        }
    }

    pub fn film(&self, filming: &[u64]) {
        let mut feeds = lock(&self.feeds);
        feeds.retain(|user, feed| {
            let kept = filming.contains(user);
            if !kept {
                feed.release();
            }
            kept
        });
        for &user in filming {
            feeds
                .entry(user)
                .or_insert_with(|| Feed::watched(self.shown.clone()));
        }
    }

    pub fn feed(&self, user: u64) -> Option<Feed> {
        lock(&self.feeds).get(&user).cloned()
    }

    pub fn ask(&mut self, call: &mut Call, others: usize) {
        let wants = wants(&lock(&self.feeds), others);
        if wants != self.asked {
            self.asked.clone_from(&wants);
            call.want_video(wants);
        }
    }
}

fn wants(feeds: &HashMap<u64, Feed>, others: usize) -> HashMap<u64, (u8, u32)> {
    feeds
        .iter()
        .filter_map(|(&user, feed)| {
            let (width, height) = feed.shown_at()?;
            let pixels = width * height;
            let quality = quality(feeds.len(), others, feed.shown_large(), pixels);
            Some((user, (quality, pixels)))
        })
        .collect()
}

fn quality(cameras: usize, others: usize, large: bool, pixels: u32) -> u8 {
    let level = step(cameras, 0);
    if large && level != 100 {
        100
    } else if others == 1 {
        step(cameras, pixels)
    } else {
        level
    }
}

fn step(cameras: usize, pixels: u32) -> u8 {
    let mut step = LADDER[0].0;
    for (value, rung) in LADDER {
        if pixels > 0 && pixels < rung {
            return value;
        }
        if u64::from(rung) * cameras as u64 > u64::from(BUDGET) {
            break;
        }
        step = value;
    }
    step
}

fn decode(frames: &Receiver<VideoFrame>, feeds: &Mutex<HashMap<u64, Feed>>) {
    type Sink = Box<dyn FnMut(&I420<'_>, Turn) + Send>;
    let mut decoders: HashMap<u64, (Decoder, Feed, Sink)> = HashMap::new();
    let mut pruned = Instant::now();
    loop {
        match frames.recv_timeout(PRUNE) {
            Ok(frame) => {
                let feed = lock(feeds)
                    .get(&frame.user)
                    .filter(|feed| feed.shown_at().is_some())
                    .cloned();
                let Some(feed) = feed else {
                    decoders.remove(&frame.user);
                    continue;
                };
                let current = decoders
                    .get(&frame.user)
                    .is_some_and(|(decoder, shown, _)| {
                        decoder.codec() == frame.codec && *shown == feed
                    });
                if !current {
                    decoders.remove(&frame.user);
                    if !frame.keyframe {
                        continue;
                    }
                    match Decoder::with_threads(frame.codec, 1) {
                        Ok(decoder) => {
                            let sink = Box::new(feed.turning_sink(false));
                            decoders.insert(frame.user, (decoder, feed, sink));
                        }
                        Err(error) => {
                            tracing::warn!(%error, "could not decode a camera");
                            continue;
                        }
                    }
                }
                let Some((decoder, _, sink)) = decoders.get_mut(&frame.user) else {
                    continue;
                };
                let turn = Turn {
                    turns: frame.orientation.turns,
                    flip: frame.orientation.flip,
                };
                match decoder.decode(&frame.data) {
                    Ok(Some(picture)) => sink(&picture.i420(), turn),
                    Ok(None) => {}
                    Err(error) => {
                        tracing::debug!(%error, "dropped a camera's decoder");
                        decoders.remove(&frame.user);
                    }
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        if pruned.elapsed() >= PRUNE {
            pruned = Instant::now();
            let feeds = lock(feeds);
            decoders.retain(|user, (_, shown, _)| {
                feeds
                    .get(user)
                    .is_some_and(|feed| feed == shown && feed.shown_at().is_some())
            });
        }
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cameras_are_asked_for_as_discords_desktop_app_asks() {
        for (cameras, want) in [(1, 100), (2, 90), (3, 80), (4, 70), (5, 60), (7, 50)] {
            assert_eq!(
                quality(cameras, 3, false, 420 * 236),
                want,
                "{cameras} cameras"
            );
        }
        assert_eq!(quality(3, 3, true, 420 * 236), 100);
        assert_eq!(quality(1, 1, false, 420 * 236), 60);
        assert_eq!(quality(1, 1, false, 1280 * 720), 100);
        assert_eq!(quality(2, 1, false, 1280 * 720), 90);
        assert_eq!(
            quality(2, 1, false, 500_000),
            100,
            "Discord looks at the tile first"
        );
        assert_eq!(
            quality(1, 1, true, 320 * 180),
            40,
            "one camera goes by its tile, in focus too"
        );
    }

    #[test]
    fn a_turned_camera_is_asked_for_by_its_tile() {
        let feed = Feed::new();
        feed.show_at(Some((600, 338)));
        let mut sink = feed.turning_sink(false);
        let (y, u, v) = ([128u8; 32], [128u8; 8], [128u8; 8]);
        let picture = I420 {
            width: 8,
            height: 4,
            y: &y,
            u: &u,
            v: &v,
            strides: [8, 4, 4],
        };
        sink(
            &picture,
            Turn {
                turns: 1,
                flip: false,
            },
        );
        assert_eq!(feed.take(|buffer| buffer.size()), Some((4, 8)), "upright");
        assert_eq!(
            feed.size_for(720, 1280),
            Some((190, 338)),
            "fits the tile's height"
        );
        let feeds = HashMap::from([(7, feed)]);
        assert_eq!(
            wants(&feeds, 1)[&7],
            (quality(1, 1, false, 600 * 338), 600 * 338),
            "the tile's pixels"
        );
    }
}
