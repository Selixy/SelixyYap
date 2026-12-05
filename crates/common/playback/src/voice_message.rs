use std::{
    future::Future,
    io::Cursor,
    sync::{
        Arc,
        atomic::{AtomicU32, Ordering::Relaxed},
        mpsc,
    },
    time::Duration,
};

use anyhow::{Context, Result};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

use crate::{audio_io::{Output, RATE}, video::Video, video_player::Resampler};

use selixyyap_model::chat::{VoicePlayback, VoiceTuning};

const REPORT_EVERY: Duration = Duration::from_millis(250);
const WINDOW: usize = RATE as usize * 3 / 100;
const HOP: usize = WINDOW / 2;
const SEEK: usize = RATE as usize / 200;
const PREROLL_MS: u64 = 80;

#[derive(Debug)]
enum Control {
    Play(bool),
    Move(u64),
}

#[derive(Debug, PartialEq)]
pub enum Report {
    Loaded,
    Position(u64),
    Moved(u64),
    Finished,
    Failed(&'static str),
}

struct Tuning {
    speed: AtomicU32,
    volume: AtomicU32,
}

impl Tuning {
    fn new(tuning: VoiceTuning) -> Self {
        Self {
            speed: AtomicU32::new(tuning.speed.to_bits()),
            volume: AtomicU32::new(Self::volume(tuning).to_bits()),
        }
    }

    fn set(&self, tuning: VoiceTuning) {
        self.speed.store(tuning.speed.to_bits(), Relaxed);
        self.volume.store(Self::volume(tuning).to_bits(), Relaxed);
    }

    fn volume(tuning: VoiceTuning) -> f32 {
        if tuning.muted { 0.0 } else { tuning.volume }
    }

    fn speed(&self) -> f32 {
        f32::from_bits(self.speed.load(Relaxed)).clamp(0.5, 2.0)
    }

    fn gain(&self) -> f32 {
        f32::from_bits(self.volume.load(Relaxed))
            .clamp(0.0, 1.0)
            .powi(2)
    }
}

pub struct Player {
    pub playback: VoicePlayback,
    control: mpsc::Sender<Control>,
    tuning: Arc<Tuning>,
    reports: UnboundedReceiver<Report>,
    moves: usize,
    download: tokio::task::JoinHandle<()>,
}

impl Drop for Player {
    fn drop(&mut self) {
        self.download.abort();
    }
}

impl Player {
    pub fn start<F>(
        playback: VoicePlayback,
        speakers: Option<String>,
        tuning: VoiceTuning,
        paused_at: Option<u64>,
        download: F,
    ) -> Self
    where
        F: Future<Output = Result<Vec<u8>>> + Send + 'static,
    {
        let (control, controls) = mpsc::channel();
        let tuning = Arc::new(Tuning::new(tuning));
        let tuned = tuning.clone();
        let (reported, reports) = tokio::sync::mpsc::unbounded_channel();
        let download = tokio::spawn(async move {
            let data = match download.await {
                Ok(data) => data,
                Err(error) => {
                    tracing::warn!(
                        error = format!("{error:#}"),
                        "could not download a voice message"
                    );
                    let _ = reported.send(Report::Failed(
                        "SelixyYap couldn't download this voice message.",
                    ));
                    return;
                }
            };
            let started = std::thread::Builder::new()
                .name("selixyyap-voice-message".into())
                .spawn(move || {
                    let speakers = speakers.as_deref();
                    play_on(&data, speakers, &controls, &tuned, &reported, paused_at);
                });
            if let Err(error) = started {
                tracing::warn!(%error, "could not start a voice message");
            }
        });
        Self {
            playback: VoicePlayback {
                loading: true,
                playing: paused_at.is_none(),
                position_ms: paused_at.unwrap_or(0),
                error: None,
                ..playback
            },
            control,
            tuning,
            reports,
            moves: 0,
            download,
        }
    }

    pub fn tune(&self, tuning: VoiceTuning) {
        self.tuning.set(tuning);
    }

    pub fn set_playing(&mut self, playing: bool) {
        self.playback.playing = playing;
        let _ = self.control.send(Control::Play(playing));
    }

    pub fn move_to(&mut self, at_ms: u64) {
        self.playback.position_ms = at_ms;
        self.moves += 1;
        let _ = self.control.send(Control::Move(at_ms));
    }

    pub async fn wait(&mut self) -> Option<Report> {
        self.reports.recv().await
    }

    pub fn handle(&mut self, report: Option<Report>) -> bool {
        match report {
            Some(Report::Loaded) => self.playback.loading = false,
            Some(Report::Position(position_ms)) if self.moves == 0 => {
                self.playback.position_ms = position_ms;
            }
            Some(Report::Position(_)) => {}
            Some(Report::Moved(position_ms)) => {
                self.moves = self.moves.saturating_sub(1);
                if self.moves == 0 {
                    self.playback.position_ms = position_ms;
                }
            }
            Some(Report::Finished) => {
                self.playback.playing = false;
                self.playback.position_ms = 0;
            }
            None => return false,
            Some(Report::Failed(why)) => {
                self.playback.loading = false;
                self.playback.playing = false;
                self.playback.error = Some(why.into());
                return false;
            }
        }
        true
    }
}

trait Speakers {
    fn write(&mut self, samples: &[i16]) -> Result<()>;
    fn latency(&self) -> Duration;
}

impl Speakers for Output<i16> {
    fn write(&mut self, samples: &[i16]) -> Result<()> {
        Output::write(self, samples)
    }

    fn latency(&self) -> Duration {
        Output::latency(self)
    }
}

fn play_on(
    data: &[u8],
    speakers: Option<&str>,
    controls: &mpsc::Receiver<Control>,
    tuning: &Tuning,
    reports: &UnboundedSender<Report>,
    mut paused_at: Option<u64>,
) {
    loop {
        let played = Output::<i16>::open_or_default(
            speakers,
            "Voice message",
            RATE,
            2,
            Some(Duration::from_millis(100)),
        )
        .context("could not open the speakers")
        .and_then(|mut output| {
            let ended = play(data, &mut output, controls, tuning, reports, paused_at)?;
            if ended {
                output.drain().context("could not finish playing")?;
            }
            Ok(ended)
        });
        match played {
            Ok(true) => {
                let _ = reports.send(Report::Finished);
            }
            Ok(false) => return,
            Err(error) => {
                tracing::warn!(
                    error = format!("{error:#}"),
                    "could not play a voice message"
                );
                let _ = reports.send(Report::Failed("SelixyYap couldn't play this voice message."));
                return;
            }
        }
        paused_at = loop {
            match controls.recv() {
                Ok(Control::Play(true)) => break None,
                Ok(Control::Play(false)) => {}
                Ok(Control::Move(at)) => {
                    let _ = reports.send(Report::Moved(at));
                    break Some(at);
                }
                Err(_) => return,
            }
        };
    }
}

fn play(
    data: &[u8],
    speakers: &mut impl Speakers,
    controls: &mpsc::Receiver<Control>,
    tuning: &Tuning,
    reports: &UnboundedSender<Report>,
    paused_at: Option<u64>,
) -> Result<bool> {
    let mut file = Video::open_sound(Cursor::new(data)).context("not a sound SelixyYap can play")?;
    let (rate, channels) = file.sound.context("the file has no sound")?;
    let mut resampler = Resampler::new(rate, channels);
    let mut tempo = Tempo::new();
    let _ = reports.send(Report::Loaded);
    let mut through = 0.0f64;
    let mut reported = 0;
    let mut frames = Vec::new();
    let mut samples = Vec::new();
    let millis = |frames: f64| (frames.max(0.0) * 1000.0 / f64::from(RATE)) as u64;
    let mut playing = paused_at.is_none();
    let mut moving = paused_at;
    let mut from = None;
    loop {
        if let Some(at) = moving.take() {
            file.seek(at.saturating_sub(PREROLL_MS))?;
            resampler.reset();
            tempo = Tempo::new();
            through = at as f64 * f64::from(RATE) / 1000.0;
            reported = at;
            from = Some(at);
        }
        let Some(time) = file.decode_sound()? else {
            break;
        };
        while moving.is_none() {
            let control = match controls.try_recv() {
                Ok(control) => control,
                Err(mpsc::TryRecvError::Empty) if playing => break,
                Err(mpsc::TryRecvError::Empty) => {
                    let _ = reports.send(Report::Position(millis(through)));
                    match controls.recv() {
                        Ok(control) => control,
                        Err(_) => return Ok(false),
                    }
                }
                Err(mpsc::TryRecvError::Disconnected) => return Ok(false),
            };
            match control {
                Control::Play(play) => playing = play,
                Control::Move(at) => {
                    let _ = reports.send(Report::Moved(at));
                    moving = Some(at);
                }
            }
        }
        if moving.is_some() {
            continue;
        }
        let sound = file.sound();
        resampler.follow(sound.rate, sound.channels);
        let mut sound = resampler.run(sound.samples);
        if let Some(at) = from {
            let early = time.map_or(0, |time| at.saturating_sub(time) * u64::from(RATE) / 1000);
            let early = (early as usize * 2).min(sound.len());
            if early == sound.len() {
                continue;
            }
            sound.drain(..early);
            from = None;
        }
        let speed = tuning.speed();
        frames.clear();
        through += tempo.run(&sound, speed, &mut frames);
        louder(&frames, tuning.gain(), &mut samples);
        if !samples.is_empty() {
            speakers.write(&samples).context("could not play")?;
        }
        let queued = speakers.latency().as_secs_f64() * f64::from(RATE) * f64::from(speed);
        let played = millis(through - queued);
        if played >= reported + REPORT_EVERY.as_millis() as u64 {
            reported = played;
            let _ = reports.send(Report::Position(played));
        }
    }
    frames.clear();
    tempo.finish(tuning.speed(), &mut frames);
    louder(&frames, tuning.gain(), &mut samples);
    if !samples.is_empty() {
        speakers.write(&samples).context("could not play")?;
    }
    Ok(true)
}

fn louder(frames: &[[f32; 2]], gain: f32, samples: &mut Vec<i16>) {
    samples.clear();
    samples.extend(
        frames
            .iter()
            .flatten()
            .map(|sample| ((sample * gain).clamp(-1.0, 1.0) * f32::from(i16::MAX)) as i16),
    );
}

struct Tempo {
    input: Vec<[f32; 2]>,
    next: f64,
    follows: Option<usize>,
    tail: Vec<[f32; 2]>,
    window: Vec<f32>,
}

impl Tempo {
    fn new() -> Self {
        Self {
            input: Vec::new(),
            next: 0.0,
            follows: None,
            tail: vec![[0.0; 2]; HOP],
            window: (0..WINDOW)
                .map(|at| 0.5 - 0.5 * (std::f32::consts::TAU * at as f32 / WINDOW as f32).cos())
                .collect(),
        }
    }

    fn run(&mut self, sound: &[f32], speed: f32, output: &mut Vec<[f32; 2]>) -> f64 {
        self.input
            .extend(sound.chunks_exact(2).map(|frame| [frame[0], frame[1]]));
        let mut through = 0.0;
        loop {
            let around = self.next.round() as usize;
            if self.input.len() < around + SEEK + WINDOW {
                return through;
            }
            let start = match self.follows {
                Some(follows) if follows != around => self.best(around, follows),
                _ => around,
            };
            let frames = self.input[start..start + WINDOW].iter().zip(&self.window);
            for (at, (frame, weight)) in frames.enumerate() {
                let frame = [frame[0] * weight, frame[1] * weight];
                if at < HOP {
                    let tail = self.tail[at];
                    output.push([tail[0] + frame[0], tail[1] + frame[1]]);
                } else {
                    self.tail[at - HOP] = frame;
                }
            }
            self.follows = Some(start + HOP);
            let hop = HOP as f64 * f64::from(speed);
            self.next += hop;
            through += hop;
            let gone = (self.next as usize).saturating_sub(SEEK).min(start + HOP);
            if gone > WINDOW * 4 {
                self.input.drain(..gone);
                self.next -= gone as f64;
                self.follows = Some(start + HOP - gone);
            }
        }
    }

    fn best(&self, around: usize, follows: usize) -> usize {
        let mono = |frame: &[f32; 2]| frame[0] + frame[1];
        let target: Vec<f32> = self.input[follows..follows + HOP]
            .iter()
            .step_by(4)
            .map(mono)
            .collect();
        let likeness = |start: usize| {
            let (mut together, mut energy) = (0.0f32, 1e-9f32);
            for (frame, wanted) in self.input[start..].iter().step_by(4).zip(&target) {
                let sample = mono(frame);
                together += sample * wanted;
                energy += sample * sample;
            }
            together / energy.sqrt()
        };
        (around.saturating_sub(SEEK)..=around + SEEK)
            .map(|start| (likeness(start), start))
            .max_by(|one, other| one.0.total_cmp(&other.0))
            .map_or(around, |(_, start)| start)
    }

    fn finish(&mut self, speed: f32, output: &mut Vec<[f32; 2]>) {
        if self.input.is_empty() {
            return;
        }
        let silence = [0.0; 2].repeat(2 * WINDOW + SEEK);
        self.run(&silence, speed, output);
        output.append(&mut self.tail);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Kept(Vec<i16>);

    impl Speakers for Kept {
        fn write(&mut self, samples: &[i16]) -> Result<()> {
            anyhow::ensure!(!samples.is_empty(), "Invalid argument");
            self.0.extend_from_slice(samples);
            Ok(())
        }

        fn latency(&self) -> Duration {
            Duration::ZERO
        }
    }

    fn normal() -> Tuning {
        Tuning::new(VoiceTuning::default())
    }

    fn crossings(samples: &[i16]) -> f32 {
        let left: Vec<i16> = samples.iter().step_by(2).copied().collect();
        let crossed = left
            .windows(2)
            .filter(|pair| (pair[0] < 0) != (pair[1] < 0))
            .count();
        crossed as f32 / (left.len() as f32 / RATE as f32)
    }

    fn recording() -> Vec<u8> {
        std::fs::read(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../../testing/fixtures/voice-tone.ogg"),
        )
        .unwrap()
    }

    #[test]
    fn plays_a_recording_to_its_end_telling_how_far_it_got() {
        let (_control, controls) = mpsc::channel();
        let (reported, mut reports) = tokio::sync::mpsc::unbounded_channel();
        let mut speakers = Kept::default();
        assert!(
            play(
                &recording(),
                &mut speakers,
                &controls,
                &normal(),
                &reported,
                None
            )
            .unwrap()
        );
        let seconds = speakers.0.len() as f32 / 2.0 / RATE as f32;
        assert!((seconds - 2.0).abs() < 0.1, "played {seconds} s");
        let reports: Vec<Report> = std::iter::from_fn(|| reports.try_recv().ok()).collect();
        assert_eq!(reports[0], Report::Loaded);
        let positions: Vec<u64> = reports[1..]
            .iter()
            .map(|report| match report {
                Report::Position(at) => *at,
                other => panic!("{other:?}"),
            })
            .collect();
        assert!(positions.len() >= 6, "{positions:?}");
        assert!(positions.is_sorted());
        assert!(*positions.last().unwrap() >= 1750, "{positions:?}");
    }

    #[test]
    fn pauses_until_told_to_play_and_stops_once_dropped() {
        let (control, controls) = mpsc::channel();
        let (reported, mut reports) = tokio::sync::mpsc::unbounded_channel();
        control.send(Control::Play(false)).unwrap();
        control.send(Control::Play(true)).unwrap();
        let mut speakers = Kept::default();
        assert!(
            play(
                &recording(),
                &mut speakers,
                &controls,
                &normal(),
                &reported,
                None
            )
            .unwrap()
        );
        assert!(speakers.0.len() > RATE as usize * 3);
        let not_sound = play(
            b"not a sound",
            &mut Kept::default(),
            &controls,
            &normal(),
            &reported,
            None,
        );
        assert!(not_sound.is_err());
        while reports.try_recv().is_ok() {}

        control.send(Control::Play(false)).unwrap();
        let playing = std::thread::spawn(move || {
            let mut speakers = Kept::default();
            let ended = play(
                &recording(),
                &mut speakers,
                &controls,
                &normal(),
                &reported,
                None,
            )
            .unwrap();
            (ended, speakers.0.len())
        });
        assert_eq!(reports.blocking_recv(), Some(Report::Loaded));
        assert_eq!(reports.blocking_recv(), Some(Report::Position(0)));
        drop(control);
        assert_eq!(playing.join().unwrap(), (false, 0));
    }

    #[test]
    fn moves_through_it_playing_or_paused() {
        let (control, controls) = mpsc::channel();
        let (reported, mut reports) = tokio::sync::mpsc::unbounded_channel();
        let mut whole = Kept::default();
        play(
            &recording(),
            &mut whole,
            &controls,
            &normal(),
            &reported,
            None,
        )
        .unwrap();
        while reports.try_recv().is_ok() {}
        let whole = whole.0.len() as f32 / 2.0 / RATE as f32;
        control.send(Control::Move(1500)).unwrap();
        let mut speakers = Kept::default();
        assert!(
            play(
                &recording(),
                &mut speakers,
                &controls,
                &normal(),
                &reported,
                None
            )
            .unwrap()
        );
        let seconds = speakers.0.len() as f32 / 2.0 / RATE as f32;
        assert!(
            (seconds - (whole - 1.5)).abs() < 0.01,
            "played {seconds} of {whole} s"
        );
        let told: Vec<Report> = std::iter::from_fn(|| reports.try_recv().ok()).collect();
        assert_eq!(told[..2], [Report::Loaded, Report::Moved(1500)]);
        assert!(
            told[2..]
                .iter()
                .all(|report| matches!(report, Report::Position(at) if *at >= 1500)),
            "{told:?}"
        );

        let playing = std::thread::spawn(move || {
            let mut speakers = Kept::default();
            let ended = play(
                &recording(),
                &mut speakers,
                &controls,
                &normal(),
                &reported,
                Some(1000),
            );
            (ended.unwrap(), speakers.0.len())
        });
        assert_eq!(reports.blocking_recv(), Some(Report::Loaded));
        assert_eq!(reports.blocking_recv(), Some(Report::Position(1000)));
        control.send(Control::Play(true)).unwrap();
        let (ended, samples) = playing.join().unwrap();
        let seconds = samples as f32 / 2.0 / RATE as f32;
        assert!(
            ended && (seconds - (whole - 1.0)).abs() < 0.01,
            "played {seconds} of {whole} s"
        );
    }

    #[test]
    fn keeps_the_recordings_end() {
        let frames = WINDOW * 23 / 10;
        let sound: Vec<f32> = [0.5; 2].repeat(frames);
        let mut tempo = Tempo::new();
        let mut output = Vec::new();
        tempo.run(&sound, 1.0, &mut output);
        tempo.finish(1.0, &mut output);
        assert!(
            output.len() >= frames,
            "{} of {frames} frames",
            output.len()
        );
        for frame in &output[HOP..frames] {
            assert!((frame[0] - 0.5).abs() < 1e-3, "{frame:?}");
        }
    }

    #[test]
    fn plays_twice_as_fast_at_the_same_pitch_and_silent_muted() {
        let (_control, controls) = mpsc::channel();
        let (reported, mut reports) = tokio::sync::mpsc::unbounded_channel();
        let mut normal_speed = Kept::default();
        play(
            &recording(),
            &mut normal_speed,
            &controls,
            &normal(),
            &reported,
            None,
        )
        .unwrap();
        while reports.try_recv().is_ok() {}
        let tuning = Tuning::new(VoiceTuning {
            speed: 2.0,
            ..VoiceTuning::default()
        });
        let mut fast = Kept::default();
        assert!(play(&recording(), &mut fast, &controls, &tuning, &reported, None).unwrap());
        let seconds = fast.0.len() as f32 / 2.0 / RATE as f32;
        assert!((seconds - 1.0).abs() < 0.1, "played {seconds} s");
        let (pitch, was) = (crossings(&fast.0), crossings(&normal_speed.0));
        assert!(
            (pitch / was - 1.0).abs() < 0.1,
            "{pitch} crossings a second, not {was}"
        );
        let last = std::iter::from_fn(|| reports.try_recv().ok())
            .filter_map(|report| match report {
                Report::Position(at) => Some(at),
                _ => None,
            })
            .last();
        assert!(last.is_some_and(|at| at >= 1750), "{last:?}");

        tuning.set(VoiceTuning {
            speed: 1.5,
            volume: 0.5,
            muted: true,
        });
        let mut silent = Kept::default();
        assert!(
            play(
                &recording(),
                &mut silent,
                &controls,
                &tuning,
                &reported,
                None
            )
            .unwrap()
        );
        assert!(!silent.0.is_empty());
        assert!(silent.0.iter().all(|sample| *sample == 0));
    }
}
