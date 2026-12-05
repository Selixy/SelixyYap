use std::{
    collections::{HashMap, VecDeque},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU32, Ordering},
        mpsc::{self, Receiver, RecvTimeoutError, SyncSender, TrySendError},
    },
    thread,
    time::{Duration, Instant},
};

use anyhow::{Context, Result, anyhow};
use livekit::webrtc::native::apm::AudioProcessingModule;
use tokio::sync::mpsc::UnboundedSender;
use selixyyap_discord::voice::{CHANNELS, FRAME, Listener, Microphone, SAMPLE_RATE, Surplus, Track};

use crate::{
    audio_io::{LastingInput, LastingOutput},
    noise::{Denoiser, PAIR, Sent},
};

pub const AVAILABLE: bool = crate::audio_io::AVAILABLE;

const SPEAKING_HOLD: Duration = Duration::from_millis(300);
const SPEAKING_FLOOR: f32 = -50.0;

pub struct Hearing {
    output: Mutex<Option<SyncSender<Vec<i16>>>>,
    deafened: AtomicBool,
    heard: Mutex<HashMap<u64, Instant>>,
    sounds: Mutex<Vec<Playing>>,
    ended: UnboundedSender<String>,
}

struct Playing {
    samples: Vec<i16>,
    at: usize,
    volume: f32,
}

const SOUNDS_AT_ONCE: usize = 8;

impl Hearing {
    pub fn new(ended: UnboundedSender<String>) -> Self {
        Self {
            output: Mutex::default(),
            deafened: AtomicBool::new(false),
            heard: Mutex::default(),
            sounds: Mutex::default(),
            ended,
        }
    }

    pub fn set_output(&self, output: Option<SyncSender<Vec<i16>>>) {
        *self.output.lock().unwrap() = output;
    }

    pub fn set_deafened(&self, deafened: bool) {
        self.deafened.store(deafened, Ordering::Relaxed);
        if deafened {
            self.sounds.lock().unwrap().clear();
        }
    }

    pub fn play(&self, samples: Vec<i16>, volume: f32) {
        if self.deafened.load(Ordering::Relaxed) {
            return;
        }
        let mut sounds = self.sounds.lock().unwrap();
        if sounds.len() == SOUNDS_AT_ONCE {
            sounds.remove(0);
        }
        sounds.push(Playing {
            samples,
            at: 0,
            volume,
        });
    }

    pub fn speaking(&self) -> Vec<u64> {
        let now = Instant::now();
        let mut heard = self.heard.lock().unwrap();
        heard.retain(|_, at| now.duration_since(*at) < SPEAKING_HOLD);
        heard.keys().copied().collect()
    }
}

impl Listener for Hearing {
    fn tick(&self, voices: &[(u64, &[i16])]) {
        let now = Instant::now();
        {
            let mut heard = self.heard.lock().unwrap();
            for (user, samples) in voices {
                if decibels(samples) > SPEAKING_FLOOR {
                    heard.insert(*user, now);
                }
            }
        }
        if self.deafened.load(Ordering::Relaxed) {
            return;
        }
        let output = self.output.lock().unwrap();
        let Some(output) = output.as_ref() else {
            return;
        };
        let volume =
            |user: u64| crate::volume::heard(crate::volume::Kind::Voice, &user.to_string());
        let mut frame = spare_frame();
        let mut sounds = self.sounds.lock().unwrap();
        mix(
            voices,
            volume,
            &mut sounds,
            crate::volume::speakers(),
            &mut frame,
        );
        drop(sounds);
        match output.try_send(frame) {
            Ok(()) => {}
            Err(TrySendError::Full(frame)) => recycle(frame),
            Err(TrySendError::Disconnected(frame)) => {
                tracing::warn!("Discord speakers stopped");
                recycle(frame);
            }
        }
    }

    fn disconnected(&self, reason: &str) {
        let _ = self.ended.send(reason.to_owned());
    }

    fn on_call_thread(&self) {
        crate::audio_io::raise_thread_priority("call");
    }
}

const FRAME_SAMPLES: usize = FRAME * CHANNELS as usize;

static SPARE: Mutex<Vec<Vec<i16>>> = Mutex::new(Vec::new());
const SPARE_MOST: usize = 16;

fn spare_frame() -> Vec<i16> {
    let spare = SPARE.lock().unwrap().pop();
    spare.unwrap_or_else(|| vec![0; FRAME_SAMPLES])
}

fn recycle(frame: Vec<i16>) {
    let mut spare = SPARE.lock().unwrap();
    if spare.len() < SPARE_MOST {
        spare.push(frame);
    }
}

fn mix(
    voices: &[(u64, &[i16])],
    volume: impl Fn(u64) -> f32,
    sounds: &mut Vec<Playing>,
    speakers: f32,
    out: &mut [i16],
) {
    let mut sum = [0f32; FRAME_SAMPLES];
    for (user, samples) in voices {
        let gain = volume(*user);
        if gain == 0.0 {
            continue;
        }
        for (total, sample) in sum.iter_mut().zip(samples.iter()) {
            *total += f32::from(*sample) * gain;
        }
    }
    for sound in sounds.iter_mut() {
        let gain = sound.volume * speakers;
        let next = &sound.samples[sound.at.min(sound.samples.len())..];
        for (total, sample) in sum.iter_mut().zip(next) {
            *total += f32::from(*sample) * gain;
        }
        sound.at += FRAME_SAMPLES;
    }
    sounds.retain(|sound| sound.at < sound.samples.len());
    for (sample, total) in out.iter_mut().zip(sum) {
        *sample = total
            .round()
            .clamp(f32::from(i16::MIN), f32::from(i16::MAX)) as i16;
    }
}

fn decibels(samples: &[i16]) -> f32 {
    if samples.is_empty() {
        return -100.0;
    }
    let power = samples
        .iter()
        .map(|sample| (f32::from(*sample) / 32768.0).powi(2))
        .sum::<f32>()
        / samples.len() as f32;
    10.0 * power.max(1e-10).log10()
}

const NOT_SPEECH: f32 = 18.0;
const OPEN_AFTER: u32 = 3;
const GATE_HOLD: u32 = 40;
const BEFORE_OPENING: usize = 10;
const WARM_UP: u32 = 20;

struct Gate {
    sensitivity: f32,
    hold: u32,
    heard: u32,
    opening: u32,
    before: VecDeque<[f32; BLOCK]>,
    sent: Vec<[f32; BLOCK]>,
}

impl Default for Gate {
    fn default() -> Self {
        Self {
            sensitivity: crate::noise::DEFAULT_SENSITIVITY,
            hold: 0,
            heard: 0,
            opening: 0,
            before: VecDeque::with_capacity(BEFORE_OPENING),
            sent: Vec::with_capacity(BEFORE_OPENING + 1),
        }
    }
}

impl Gate {
    fn is_open(&self) -> bool {
        self.hold > 0
    }

    fn block(&mut self, samples: &[f32; BLOCK], level: f32, speech: bool) -> &[[f32; BLOCK]] {
        let was_open = self.is_open();
        self.heard = self.heard.saturating_add(1);
        let warm = self.heard > WARM_UP;
        let floor = if speech {
            self.sensitivity
        } else {
            self.sensitivity + NOT_SPEECH
        };
        self.opening = if warm && level > floor {
            self.opening.saturating_add(1)
        } else {
            0
        };
        if self.opening >= OPEN_AFTER || (self.opening > 0 && was_open) {
            self.hold = GATE_HOLD;
        } else {
            self.hold = self.hold.saturating_sub(1);
        }
        self.sent.clear();
        if !self.is_open() {
            if self.before.len() == BEFORE_OPENING {
                self.before.pop_front();
            }
            self.before.push_back(*samples);
            return &self.sent;
        }
        if !was_open {
            self.sent.extend(self.before.drain(..));
        }
        self.sent.push(*samples);
        &self.sent
    }

    fn pass(&mut self, samples: &[f32; BLOCK], open: bool) -> &[[f32; BLOCK]] {
        self.heard = self.heard.saturating_add(1);
        self.opening = 0;
        self.hold = u32::from(open);
        self.before.clear();
        self.sent.clear();
        if open {
            self.sent.push(*samples);
        }
        &self.sent
    }
}

pub type Reverse = Arc<Mutex<Receiver<Vec<i16>>>>;

pub struct Speakers {
    stop: Arc<AtomicBool>,
}

impl Drop for Speakers {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

#[derive(Default)]
pub struct MicrophoneThread(Mutex<Option<mpsc::Sender<CaptureRequest>>>);

struct CaptureRequest {
    microphone: Option<String>,
    reverse: Reverse,
    out: Microphone,
    track: Track,
    stop: Arc<AtomicBool>,
    talking: Arc<AtomicBool>,
    opened: mpsc::SyncSender<Result<()>>,
}

impl MicrophoneThread {
    fn start(&self, request: CaptureRequest) -> Result<()> {
        let mut running = self.0.lock().unwrap();
        let request = match &*running {
            Some(requests) => match requests.send(request) {
                Ok(()) => return Ok(()),
                Err(mpsc::SendError(request)) => request,
            },
            None => request,
        };
        let (requests, waiting) = mpsc::channel::<CaptureRequest>();
        thread::Builder::new()
            .name("selixyyap-discord-in".into())
            .spawn(move || {
                crate::audio_io::raise_capture_priority();
                let mut denoiser = None;
                for request in waiting {
                    denoiser = request.run(denoiser);
                }
            })
            .context("could not start the Discord microphone")?;
        let _ = requests.send(request);
        *running = Some(requests);
        Ok(())
    }
}

pub struct Capture {
    stop: Arc<AtomicBool>,
    talking: Arc<AtomicBool>,
    track: Track,
}

impl Capture {
    pub fn talking(&self) -> bool {
        self.talking.load(Ordering::Relaxed)
    }
}

impl Drop for Capture {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        let _ = self.track.pause();
    }
}

pub struct GateMeter {
    shared: Arc<MeterShared>,
}

struct MeterShared {
    level: AtomicU32,
    open: AtomicBool,
    stop: AtomicBool,
    failed: AtomicBool,
    playback_failed: AtomicBool,
    silent_blocks: AtomicU32,
}

impl GateMeter {
    pub fn start(microphone: Option<&str>, speaker: Option<&str>, listen: bool) -> Self {
        let shared = Arc::new(MeterShared {
            level: AtomicU32::new(f32::NEG_INFINITY.to_bits()),
            open: AtomicBool::new(false),
            stop: AtomicBool::new(false),
            failed: AtomicBool::new(!AVAILABLE),
            playback_failed: AtomicBool::new(false),
            silent_blocks: AtomicU32::new(0),
        });
        if cfg!(feature = "test-fixtures") {
            return Self { shared };
        }
        let microphone = microphone.map(str::to_owned);
        let playback = listen.then(|| {
            let (send, receive) = mpsc::sync_channel::<[i16; BLOCK]>(4);
            let speaker = speaker.map(str::to_owned);
            let worker = shared.clone();
            let spawned = thread::Builder::new()
                .name("selixyyap-mic-test-playback".into())
                .spawn(move || {
                    let result = (|| -> Result<()> {
                        crate::audio_io::raise_thread_priority("mic-test");
                        let mut output = crate::audio_io::Output::<i16>::open(
                            speaker.as_deref(),
                            "SelixyYap microphone test",
                            SAMPLE_RATE,
                            1,
                            Some(Duration::from_millis(30)),
                        )?;
                        while !worker.stop.load(Ordering::Relaxed) {
                            match receive.recv_timeout(Duration::from_millis(50)) {
                                Ok(mut block) => {
                                    if worker.stop.load(Ordering::Relaxed) {
                                        break;
                                    }
                                    let volume = crate::volume::speakers();
                                    for sample in &mut block {
                                        *sample = (f32::from(*sample) * volume)
                                            .clamp(-32768.0, 32767.0)
                                            as i16;
                                    }
                                    output.write(&block)?;
                                }
                                Err(RecvTimeoutError::Timeout) => continue,
                                Err(RecvTimeoutError::Disconnected) => break,
                            }
                        }
                        output.flush();
                        Ok(())
                    })();
                    if result.is_err() {
                        worker.playback_failed.store(true, Ordering::Relaxed);
                    }
                });
            if spawned.is_err() {
                shared.playback_failed.store(true, Ordering::Relaxed);
            }
            send
        });
        let worker = shared.clone();
        let spawned = std::thread::Builder::new()
            .name("selixyyap-gate-meter".into())
            .spawn(move || {
                if let Err(error) = measure(microphone.as_deref(), &worker, playback) {
                    tracing::warn!(%error, "could not measure the Discord microphone");
                    worker.failed.store(true, Ordering::Relaxed);
                }
            });
        if spawned.is_err() {
            shared.failed.store(true, Ordering::Relaxed);
        }
        Self { shared }
    }

    pub fn level(&self) -> f32 {
        f32::from_bits(self.shared.level.load(Ordering::Relaxed))
    }

    pub fn sending(&self) -> bool {
        self.shared.open.load(Ordering::Relaxed)
    }

    pub fn failed(&self) -> bool {
        self.shared.failed.load(Ordering::Relaxed)
    }

    pub fn playback_failed(&self) -> bool {
        self.shared.playback_failed.load(Ordering::Relaxed)
    }

}

impl Drop for GateMeter {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::Relaxed);
    }
}

const QUEUE: usize = 4;
const SPEAKER_QUEUE: Duration = Duration::from_millis(60);
const ECHO_DELAY_MS: i32 = 60;
const BLOCK: usize = SAMPLE_RATE as usize / 100;
const _: () = assert!(BLOCK == crate::noise::BLOCK);
const BLOCK_TIME: Duration = Duration::from_millis(10);
const BEHIND: Duration = Duration::from_millis(40);

#[derive(Default)]
struct Pace {
    waiting: Duration,
    behind: bool,
    times: u32,
    light: u32,
    most: Duration,
}

impl Pace {
    fn note(&mut self, read: Duration, took: Duration) -> bool {
        self.waiting = if read >= Duration::from_millis(1) {
            took
        } else {
            (self.waiting + read + took).saturating_sub(BLOCK_TIME)
        };
        if !self.behind && self.waiting >= BEHIND {
            self.behind = true;
            self.times += 1;
            self.most = self.waiting;
            tracing::debug!(
                times = self.times,
                waiting_ms = self.waiting.as_millis() as u64,
                "the Discord microphone fell behind; suppressing noise lightly until it catches up"
            );
        } else if self.behind && self.waiting < BLOCK_TIME {
            self.behind = false;
            tracing::debug!(
                times = self.times,
                light_blocks = self.light,
                most_ms = self.most.as_millis() as u64,
                "the Discord microphone caught up"
            );
        }
        if self.behind {
            self.most = self.most.max(self.waiting);
            self.light += 1;
        }
        self.behind
    }
}

pub fn speakers(
    speaker: Option<&str>,
    reverse: SyncSender<Vec<i16>>,
) -> Result<(Speakers, SyncSender<Vec<i16>>)> {
    let speaker = speaker.map(str::to_owned);
    let (frames, queue) = mpsc::sync_channel::<Vec<i16>>(QUEUE);
    let (opened, result) = mpsc::sync_channel(1);
    let stop = Arc::new(AtomicBool::new(false));
    let stopped = stop.clone();
    thread::Builder::new()
        .name("selixyyap-discord-out".into())
        .spawn(move || {
            crate::audio_io::raise_thread_priority("speakers");
            let stream = LastingOutput::<i16>::open(
                speaker.as_deref(),
                "Discord voice",
                SAMPLE_RATE,
                CHANNELS,
                Some(SPEAKER_QUEUE),
            );
            let mut stream = match stream {
                Ok(stream) => {
                    let _ = opened.send(Ok(()));
                    stream
                }
                Err(error) => {
                    let _ = opened.send(Err(error));
                    return;
                }
            };
            let mut waiting = VecDeque::with_capacity(QUEUE + 1);
            let mut surplus = Surplus::default();
            while !stopped.load(Ordering::Relaxed) {
                while let Ok(frame) = queue.try_recv() {
                    waiting.push_back(frame);
                    if waiting.len() > QUEUE
                        && let Some(oldest) = waiting.pop_front()
                    {
                        recycle(oldest);
                    }
                }
                let frame = match waiting.pop_front() {
                    Some(frame) => frame,
                    None => match queue.recv_timeout(Duration::from_millis(100)) {
                        Ok(frame) => frame,
                        Err(RecvTimeoutError::Timeout) => continue,
                        Err(RecvTimeoutError::Disconnected) => break,
                    },
                };
                surplus.note(waiting.len());
                if surplus.skips(|| decibels(&frame) < SPEAKING_FLOOR) {
                    recycle(frame);
                    continue;
                }
                stream.write(&frame);
                if let Err(TrySendError::Full(frame) | TrySendError::Disconnected(frame)) =
                    reverse.try_send(frame)
                {
                    recycle(frame);
                }
            }
            stream.drain();
        })
        .context("could not start Discord speakers")?;
    result
        .recv_timeout(Duration::from_secs(5))
        .map_err(|_| anyhow!("The speakers didn't open in time."))?
        .context("Could not open your speakers. Choose another device.")?;
    Ok((Speakers { stop }, frames))
}

struct Processing {
    echo: AudioProcessingModule,
    dereverb: Option<crate::dereverb::Dereverb>,
    denoiser: Denoiser,
    gain: AudioProcessingModule,
    leveler: crate::leveling::Leveler,
    gate: Gate,
    talk: crate::push_to_talk::Talk,
    preview: bool,
    level: f32,
    samples: [[f32; BLOCK]; PAIR],
    sent: Vec<[f32; BLOCK]>,
    sent_by: [usize; PAIR],
}

impl Processing {
    fn new(denoiser: Option<Denoiser>) -> Self {
        let mut echo = AudioProcessingModule::new(true, false, true, false);
        let _ = echo.set_stream_delay_ms(ECHO_DELAY_MS);
        let chosen = crate::noise::chosen();
        Self {
            echo,
            dereverb: None,
            denoiser: denoiser
                .filter(|denoiser| denoiser.suppressor() == chosen)
                .unwrap_or_else(|| Denoiser::new(chosen, crate::noise::limit())),
            gain: AudioProcessingModule::new(false, true, false, false),
            leveler: crate::leveling::Leveler::default(),
            gate: Gate::default(),
            talk: crate::push_to_talk::Talk::default(),
            preview: false,
            level: f32::NEG_INFINITY,
            samples: [[0.0; BLOCK]; PAIR],
            sent: Vec::with_capacity(BEFORE_OPENING + PAIR),
            sent_by: [0; PAIR],
        }
    }

    fn played(&mut self, frame: &mut [i16]) {
        let _ = self
            .echo
            .process_reverse_stream(frame, SAMPLE_RATE as i32, i32::from(CHANNELS));
    }

    fn hear(&mut self, block: &mut [i16]) {
        let _ = self.echo.process_stream(block, SAMPLE_RATE as i32, 1);
    }

    fn pair(&mut self, blocks: &mut [[i16; BLOCK]; PAIR], lightly: bool) -> &[[f32; BLOCK]] {
        let chosen = crate::noise::chosen();
        if self.denoiser.suppressor() != chosen {
            tracing::info!(?chosen, "Discord microphone switches noise suppression");
            self.denoiser = Denoiser::new(chosen, crate::noise::limit());
        }
        self.denoiser.limit(crate::noise::limit());
        let dereverb = crate::noise::dereverb();
        if !dereverb {
            self.dereverb = None;
        }
        for (samples, block) in self.samples.iter_mut().zip(blocks.iter()) {
            for (value, sample) in samples.iter_mut().zip(block) {
                *value = f32::from(*sample);
            }
            if dereverb {
                self.dereverb
                    .get_or_insert_with(crate::dereverb::Dereverb::new)
                    .block(samples);
            }
        }
        let muting = crate::push_to_talk::muting();
        let talking = if crate::push_to_talk::on() {
            let (held, delay) = (
                crate::push_to_talk::held(),
                crate::push_to_talk::release_delay_ms(),
            );
            let talking = [(); PAIR].map(|()| self.talk.block(held, delay));
            Some(talking.contains(&true) && !muting)
        } else {
            muting.then_some(false)
        };
        let sent = match talking {
            None => Sent::Gated,
            Some(true) => Sent::Always,
            Some(false) if self.preview => Sent::Always,
            Some(false) => Sent::Never,
        };
        let speech = self.denoiser.pair(&mut self.samples, sent, lightly);
        self.gate.sensitivity = crate::noise::sensitivity();
        self.sent.clear();
        for (((block, samples), speech), sent_by) in blocks
            .iter_mut()
            .zip(&mut self.samples)
            .zip(speech)
            .zip(&mut self.sent_by)
        {
            for (sample, value) in block.iter_mut().zip(samples.iter()) {
                *sample = value.clamp(-32768.0, 32767.0) as i16;
            }
            let _ = self.gain.process_stream(block, SAMPLE_RATE as i32, 1);
            let volume = crate::volume::microphone();
            let level = decibels(block) + 20.0 * volume.log10();
            self.level = level;
            for (value, sample) in samples.iter_mut().zip(block.iter()) {
                *value = f32::from(*sample);
            }
            self.leveler
                .process(samples, SAMPLE_RATE, crate::leveling::enabled(), volume);
            for (sample, value) in block.iter_mut().zip(samples.iter()) {
                *sample = value.clamp(-32768.0, 32767.0) as i16;
            }
            for value in samples.iter_mut() {
                *value /= 32768.0;
            }
            let sent = match talking {
                Some(sending) => self.gate.pass(samples, sending),
                None => self.gate.block(samples, level, speech),
            };
            *sent_by = sent.len();
            self.sent.extend_from_slice(sent);
        }
        &self.sent
    }
}

fn measure(
    microphone: Option<&str>,
    shared: &MeterShared,
    playback: Option<SyncSender<[i16; BLOCK]>>,
) -> Result<()> {
    if playback.is_some() {
        crate::audio_io::raise_capture_priority();
    }
    let mut stream = open_microphone(microphone)?;
    let mut processing = Processing::new(None);
    processing.preview = playback.is_some();
    let mut blocks = [[0i16; BLOCK]; PAIR];
    let mut shown = f32::NEG_INFINITY;
    let mut silent = 0u32;
    while !shared.stop.load(Ordering::Relaxed) {
        for block in &mut blocks {
            stream.read(block);
            silent = if block.iter().all(|sample| *sample == 0) {
                silent.saturating_add(1)
            } else {
                0
            };
            processing.hear(block);
        }
        processing.pair(&mut blocks, false);
        if let Some(playback) = &playback
            && !shared.stop.load(Ordering::Relaxed)
        {
            for block in &blocks {
                let _ = playback.try_send(*block);
            }
        }
        shared.silent_blocks.store(silent, Ordering::Relaxed);
        shown = processing.level.max(shown - 1.8);
        shared.level.store(shown.to_bits(), Ordering::Relaxed);
        shared
            .open
            .store(processing.gate.is_open(), Ordering::Relaxed);
    }
    Ok(())
}

pub fn capture(
    thread: &MicrophoneThread,
    microphone: Option<&str>,
    reverse: Reverse,
    out: Microphone,
    track: Track,
) -> Result<Capture> {
    let (opened, result) = mpsc::sync_channel(1);
    let stop = Arc::new(AtomicBool::new(false));
    let talking = Arc::new(AtomicBool::new(false));
    thread.start(CaptureRequest {
        microphone: microphone.map(str::to_owned),
        reverse,
        out,
        track: track.clone(),
        stop: stop.clone(),
        talking: talking.clone(),
        opened,
    })?;
    result
        .recv_timeout(Duration::from_secs(5))
        .map_err(|_| anyhow!("The microphone didn't open in time."))?
        .context("Could not open your microphone. Check permissions or choose another device.")?;
    Ok(Capture {
        stop,
        talking,
        track,
    })
}

impl CaptureRequest {
    fn run(self, denoiser: Option<Denoiser>) -> Option<Denoiser> {
        let mut stream = match open_microphone(self.microphone.as_deref()) {
            Ok(stream) => {
                let _ = self.opened.send(Ok(()));
                stream
            }
            Err(error) => {
                let _ = self.opened.send(Err(error));
                return denoiser;
            }
        };
        let mut processing = Processing::new(denoiser);
        let reverse = self.reverse.lock().unwrap();
        while let Ok(played) = reverse.try_recv() {
            recycle(played);
        }
        let mut blocks = [[0i16; BLOCK]; PAIR];
        let mut pace = Pace::default();
        let mut lightly = false;
        while !self.stop.load(Ordering::Relaxed) {
            let mut times = [(Duration::ZERO, Instant::now()); PAIR];
            for (block, time) in blocks.iter_mut().zip(&mut times) {
                let reading = Instant::now();
                stream.read(block);
                let read = Instant::now();
                while let Ok(mut played) = reverse.try_recv() {
                    processing.played(&mut played);
                    recycle(played);
                }
                processing.hear(block);
                *time = (read - reading, read);
            }
            let was_open = processing.gate.is_open();
            let sent = processing.pair(&mut blocks, lightly);
            let open = !sent.is_empty();
            if open != was_open {
                self.talking.store(open, Ordering::Relaxed);
                let _ = if open {
                    self.out.clear();
                    self.track.play()
                } else {
                    self.track.pause()
                };
            }
            for samples in sent {
                self.out.push(samples);
            }
            let [(first_read, first), (second_read, second)] = times;
            pace.note(first_read, second - first - second_read);
            lightly = pace.note(second_read, second.elapsed());
        }
        self.talking.store(false, Ordering::Relaxed);
        let _ = self.track.pause();
        Some(processing.denoiser)
    }
}

#[test]
#[ignore = "needs SELIXYYAP_AUDIO_IN and SELIXYYAP_AUDIO_OUT"]
fn processes_a_recording() {
    if let Ok(name) = std::env::var("SELIXYYAP_SUPPRESSOR") {
        crate::noise::set(serde_json::from_value(name.into()).unwrap());
    }
    if let Ok(limit) = std::env::var("SELIXYYAP_NOISE_LIMIT") {
        crate::noise::set_limit(limit.parse().unwrap());
    }
    if std::env::var("SELIXYYAP_DEREVERB").is_ok_and(|value| value == "on") {
        crate::noise::set_dereverb(true);
    }
    if std::env::var("SELIXYYAP_DECLICK").is_ok_and(|value| value == "off") {
        crate::noise::set_declick(false);
    }
    if std::env::var("SELIXYYAP_LEVELING").is_ok_and(|value| value == "off") {
        crate::leveling::set_enabled(false);
    }
    let input = std::fs::read(std::env::var("SELIXYYAP_AUDIO_IN").unwrap()).unwrap();
    let read = |name| -> Vec<i16> {
        std::fs::read(std::env::var(name).unwrap())
            .unwrap()
            .chunks_exact(2)
            .map(|pair| i16::from_le_bytes([pair[0], pair[1]]))
            .collect()
    };
    let far = std::env::var("SELIXYYAP_AUDIO_FAR")
        .is_ok()
        .then(|| read("SELIXYYAP_AUDIO_FAR"));
    let keys = std::env::var("SELIXYYAP_PUSH_TO_TALK")
        .ok()
        .map(|path| std::fs::read(path).unwrap());
    crate::push_to_talk::set_on(keys.is_some());
    let mut echo = AudioProcessingModule::new(true, false, true, false);
    let mut echoed = Vec::new();
    let mut processing = Processing::new(None);
    let (mut processed, mut sent) = (Vec::new(), Vec::new());
    let (mut opened, mut blocks, mut was_open) = (0, 0, false);
    let mut took = std::time::Duration::ZERO;
    for bytes in input.chunks_exact(PAIR * BLOCK * 2) {
        let mut pair = [[0i16; BLOCK]; PAIR];
        for (sample, bytes) in pair
            .as_flattened_mut()
            .iter_mut()
            .zip(bytes.chunks_exact(2))
        {
            *sample = i16::from_le_bytes([bytes[0], bytes[1]]);
        }
        for (index, block) in pair.iter_mut().enumerate() {
            let at = blocks as usize + index;
            if let Some(far) = &far
                && at.is_multiple_of(2)
            {
                let start = at * BLOCK;
                let mut frame: Vec<i16> = far[start.min(far.len())..(start + FRAME).min(far.len())]
                    .iter()
                    .flat_map(|sample| [*sample, *sample])
                    .collect();
                frame.resize(FRAME * 2, 0);
                processing.played(&mut frame.clone());
                let _ = echo.process_reverse_stream(&mut frame, SAMPLE_RATE as i32, 2);
                let mut alone = *block;
                let _ = echo.process_stream(&mut alone, SAMPLE_RATE as i32, 1);
                echoed.extend(alone);
            } else if far.is_some() {
                let mut alone = *block;
                let _ = echo.process_stream(&mut alone, SAMPLE_RATE as i32, 1);
                echoed.extend(alone);
            }
            processing.hear(block);
        }
        if let Some(keys) = &keys {
            let last = blocks as usize + PAIR - 1;
            crate::push_to_talk::hold(keys.get(last).is_some_and(|key| *key != 0));
        }
        let started = std::time::Instant::now();
        let out = processing.pair(&mut pair, false).to_vec();
        took += started.elapsed();
        for (index, &count) in processing.sent_by.iter().enumerate() {
            let at = (blocks as usize + index) as f32 / 100.0;
            if count > 0 && !was_open {
                opened += 1;
                println!("opened at {at:.2} s, sending {count} blocks");
            }
            if count == 0 && was_open {
                println!("closed at {at:.2} s");
            }
            was_open = count > 0;
        }
        blocks += PAIR as u32;
        processed.extend(
            pair.as_flattened()
                .iter()
                .flat_map(|sample| sample.to_le_bytes()),
        );
        let mut out = out.iter();
        for &count in &processing.sent_by {
            if count == 0 {
                sent.extend(std::iter::repeat_n(0u8, BLOCK * 2));
            }
            for samples in out.by_ref().take(count) {
                sent.extend(samples.iter().flat_map(|value| {
                    ((value * 32768.0).clamp(-32768.0, 32767.0) as i16).to_le_bytes()
                }));
            }
        }
    }
    println!(
        "{blocks} blocks, the gate opened {opened} times, {:?} a block",
        took / blocks
    );
    std::fs::write(std::env::var("SELIXYYAP_AUDIO_OUT").unwrap(), processed).unwrap();
    if let Ok(path) = std::env::var("SELIXYYAP_AUDIO_SENT") {
        std::fs::write(path, sent).unwrap();
    }
    if let Ok(path) = std::env::var("SELIXYYAP_AUDIO_ECHOED") {
        let bytes: Vec<u8> = echoed
            .iter()
            .flat_map(|sample| sample.to_le_bytes())
            .collect();
        std::fs::write(path, bytes).unwrap();
    }
}

fn open_microphone(microphone: Option<&str>) -> Result<LastingInput<i16>> {
    LastingInput::open(
        microphone,
        "Discord microphone",
        SAMPLE_RATE,
        1,
        Duration::from_millis(10),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixing_adds_voices_and_clips() {
        let loud = vec![30_000i16; FRAME * 2];
        let quiet = vec![100i16; FRAME * 2];
        let as_they_come = |_| 1.0;
        let mixed = |voices: &[(u64, &[i16])], volume: &dyn Fn(u64) -> f32| {
            let mut out = vec![1i16; FRAME * 2];
            mix(voices, volume, &mut Vec::new(), 1.0, &mut out);
            out
        };
        assert_eq!(
            mixed(&[(1, &loud), (2, &loud), (3, &quiet)], &as_they_come)[0],
            i16::MAX
        );
        assert_eq!(mixed(&[(3, &quiet)], &as_they_come)[0], 100);
        assert!(mixed(&[], &as_they_come).iter().all(|sample| *sample == 0));
        let chosen = |user| if user == 3 { 1.5 } else { 0.0 };
        assert_eq!(mixed(&[(1, &loud), (3, &quiet)], &chosen)[0], 150);
    }

    #[test]
    fn sounds_play_into_the_mix_until_they_end() {
        let mut sounds = vec![Playing {
            samples: vec![4000; FRAME_SAMPLES * 3 / 2],
            at: 0,
            volume: 0.5,
        }];
        let quiet = vec![100i16; FRAME_SAMPLES];
        let mut out = vec![0i16; FRAME_SAMPLES];
        mix(&[(3, &quiet)], |_| 1.0, &mut sounds, 0.5, &mut out);
        assert!(out.iter().all(|sample| *sample == 1100));
        mix(&[], |_| 1.0, &mut sounds, 0.5, &mut out);
        assert_eq!(out[FRAME_SAMPLES / 2 - 1], 1000);
        assert_eq!(out[FRAME_SAMPLES / 2], 0);
        assert!(sounds.is_empty(), "the sound ended");
    }

    #[test]
    fn the_gate_opens_on_speech_with_what_came_just_before() {
        let mut gate = Gate::default();
        let block = |value: f32| [value; BLOCK];
        for _ in 0..WARM_UP {
            assert!(
                gate.block(&block(0.0), -20.0, true).is_empty(),
                "warming up"
            );
        }
        for index in 0..15 {
            assert!(
                gate.block(&block(index as f32), -70.0, true).is_empty(),
                "too quiet to be speech"
            );
            assert!(!gate.is_open());
        }
        let opened = 15 + OPEN_AFTER - 1;
        for index in 15..opened {
            assert!(gate.block(&block(index as f32), -50.0, true).is_empty());
        }
        let firsts: Vec<f32> = gate
            .block(&block(opened as f32), -50.0, true)
            .iter()
            .map(|samples| samples[0])
            .collect();
        assert!(gate.is_open());
        assert_eq!(
            firsts,
            (opened - BEFORE_OPENING as u32..=opened)
                .map(|index| index as f32)
                .collect::<Vec<_>>()
        );
        for index in 0..GATE_HOLD - 1 {
            assert_eq!(gate.block(&block(0.0), -70.0, false).len(), 1, "{index}");
        }
        assert!(gate.block(&block(0.0), -70.0, false).is_empty());
        assert!(!gate.is_open());
        assert!(gate.block(&block(0.0), -55.0, false).is_empty());
        for _ in 1..OPEN_AFTER {
            assert!(gate.block(&block(1.0), -30.0, false).is_empty());
        }
        assert_eq!(
            gate.block(&block(1.0), -30.0, false).len(),
            OPEN_AFTER as usize + 2
        );
    }

    #[test]
    fn a_click_alone_doesnt_open_the_gate() {
        let mut gate = Gate::default();
        let block = [0.0; BLOCK];
        for _ in 0..WARM_UP {
            gate.block(&block, -100.0, false);
        }
        for (level, speech) in [(-40.0, true), (-20.0, false)] {
            for _ in 1..OPEN_AFTER {
                assert!(gate.block(&block, level, speech).is_empty());
            }
            assert!(gate.block(&block, -70.0, false).is_empty());
            assert!(!gate.is_open());
        }
    }

    #[test]
    fn the_sensitivity_sets_how_loud_sound_must_be_to_open_the_gate() {
        let mut gate = Gate {
            sensitivity: -30.0,
            ..Gate::default()
        };
        let block = [0.0; BLOCK];
        for _ in 0..WARM_UP {
            gate.block(&block, -100.0, false);
        }
        let opens = |gate: &mut Gate, level, speech| {
            for _ in 1..OPEN_AFTER {
                gate.block(&block, level, speech);
            }
            !gate.block(&block, level, speech).is_empty()
        };
        assert!(!opens(&mut gate, -35.0, true));
        assert!(!opens(&mut gate, -15.0, false));
        assert!(opens(&mut gate, -25.0, true));
        let mut gate = Gate {
            sensitivity: -30.0,
            ..Gate::default()
        };
        for _ in 0..WARM_UP {
            gate.block(&block, -100.0, false);
        }
        assert!(opens(&mut gate, -10.0, false));
    }

    #[test]
    fn hearing_tracks_who_spoke() {
        let (ended, _) = tokio::sync::mpsc::unbounded_channel();
        let hearing = Hearing::new(ended);
        let speech = vec![8_000i16; FRAME * 2];
        let hiss = vec![10i16; FRAME * 2];
        hearing.tick(&[(1, &speech), (2, &hiss)]);
        assert_eq!(hearing.speaking(), vec![1]);
    }

    const MS: Duration = Duration::from_millis(1);

    #[test]
    fn a_microphone_that_keeps_up_runs_in_full() {
        let mut pace = Pace::default();
        for took in [3, 4, 9, 3, 9, 9, 2] {
            assert!(!pace.note((10 - took) * MS, took * MS));
        }
        for _ in 0..20 {
            assert!(!pace.note(27 * MS, 3 * MS));
            assert!(!pace.note(Duration::ZERO, 3 * MS));
            assert!(!pace.note(Duration::ZERO, 3 * MS));
        }
        assert_eq!(pace.times, 0);
    }

    #[test]
    fn a_microphone_held_up_runs_lightly_until_it_catches_up() {
        let mut pace = Pace::default();
        assert!(!pace.note(7 * MS, 3 * MS));
        assert!(pace.note(5 * MS, 60 * MS));
        let caught_up = (0..10)
            .position(|_| !pace.note(Duration::ZERO, MS))
            .unwrap();
        assert_eq!(caught_up, 5);
        assert!(!pace.note(9 * MS, 3 * MS));
        assert_eq!((pace.times, pace.light), (1, 6));
    }

    #[test]
    fn a_microphone_slower_than_the_audio_runs_lightly_now_and_then() {
        let mut pace = Pace::default();
        let mut lightly = false;
        let mut light = 0;
        for _ in 0..1000 {
            lightly = pace.note(Duration::ZERO, if lightly { 4 } else { 12 } * MS);
            light += u32::from(lightly);
        }
        assert!((100..400).contains(&light), "{light} light blocks");
        assert!(pace.most < BEHIND + BLOCK_TIME);
        assert!(pace.times > 10);
    }
}
