use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering};

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Suppressor {
    #[default]
    DeepFilterNet,
    RNNoise,
    Off,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Strength {
    Full,
    #[default]
    Medium,
    Light,
}

impl Strength {
    const fn limit(self) -> f32 {
        match self {
            Strength::Full => FULL,
            Strength::Medium => 30.0,
            Strength::Light => 20.0,
        }
    }
}

const FULL: f32 = 100.0;

pub const DEFAULT_SENSITIVITY: f32 = -60.0;
pub const LOWEST_SENSITIVITY: f32 = -100.0;

static SUPPRESSOR: AtomicU8 = AtomicU8::new(0);
static LIMIT: AtomicU32 = AtomicU32::new(Strength::Medium.limit().to_bits());
static SENSITIVITY: AtomicU32 = AtomicU32::new(DEFAULT_SENSITIVITY.to_bits());
static DEREVERB: AtomicBool = AtomicBool::new(false);
static DECLICK: AtomicBool = AtomicBool::new(true);

pub fn set(suppressor: Suppressor) {
    SUPPRESSOR.store(suppressor as u8, Ordering::Relaxed);
}

pub fn chosen() -> Suppressor {
    match SUPPRESSOR.load(Ordering::Relaxed) {
        1 => Suppressor::RNNoise,
        2 => Suppressor::Off,
        _ => Suppressor::DeepFilterNet,
    }
}

pub fn set_strength(strength: Strength) {
    set_limit(strength.limit());
}

pub(crate) fn set_limit(decibels: f32) {
    LIMIT.store(decibels.to_bits(), Ordering::Relaxed);
}

#[cfg(feature = "discord")]
pub(crate) fn limit() -> f32 {
    f32::from_bits(LIMIT.load(Ordering::Relaxed))
}

pub fn set_sensitivity(decibels: f32) {
    SENSITIVITY.store(decibels.to_bits(), Ordering::Relaxed);
}

#[cfg(feature = "discord")]
pub(crate) fn sensitivity() -> f32 {
    f32::from_bits(SENSITIVITY.load(Ordering::Relaxed))
}

pub fn set_dereverb(on: bool) {
    DEREVERB.store(on, Ordering::Relaxed);
}

#[cfg(feature = "discord")]
pub(crate) fn dereverb() -> bool {
    DEREVERB.load(Ordering::Relaxed)
}

pub fn set_declick(on: bool) {
    DECLICK.store(on, Ordering::Relaxed);
}

#[cfg(feature = "discord")]
pub(crate) fn declick() -> bool {
    DECLICK.load(Ordering::Relaxed)
}

#[cfg(feature = "discord")]
pub(crate) use denoise::{BLOCK, Denoiser, PAIR, Sent};

#[cfg(feature = "discord")]
mod denoise {
    use df::tract::{DfParams, DfTract, RuntimeParams};
    use ndarray::{ArrayView2, ArrayViewMut2};

    use super::Suppressor;

    pub(crate) const BLOCK: usize = 480;
    const _: () = assert!(BLOCK == nnnoiseless::DenoiseState::FRAME_SIZE);
    pub(crate) const PAIR: usize = 2;

    const FULL_SCALE: f32 = 32768.0;

    const SPEECH_SNR: f32 = 5.0;
    const NOISE_ONLY: f32 = -10.0;
    const PAUSE: u32 = 50;
    const GAINS_UP_TO: f32 = 35.0;
    const SPEECH_PROBABILITY: f32 = 0.6;

    pub(crate) struct Denoiser {
        suppressor: Suppressor,
        network: Network,
        limit: f32,
        mix: f32,
        noisy: Vec<f32>,
        clean: Vec<f32>,
        previous: Vec<f32>,
        declicker: Option<crate::declick::Declicker>,
        noise: u32,
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(crate) enum Sent {
        Gated,
        Always,
        Never,
    }

    const DEEP_FILTER_NET_LAG: usize = 3 * BLOCK;

    enum Network {
        DeepFilterNet(Box<DfTract>),
        RNNoise(Box<nnnoiseless::DenoiseState<'static>>),
        Off(Box<nnnoiseless::DenoiseState<'static>>),
    }

    impl Denoiser {
        pub(crate) fn new(suppressor: Suppressor, limit: f32) -> Self {
            let network = match suppressor {
                Suppressor::DeepFilterNet => match deep_filter_net() {
                    Ok(network) => Network::DeepFilterNet(Box::new(network)),
                    Err(error) => {
                        tracing::warn!(?error, "DeepFilterNet didn't load; RNNoise stands in");
                        Network::RNNoise(nnnoiseless::DenoiseState::new())
                    }
                },
                Suppressor::RNNoise => Network::RNNoise(nnnoiseless::DenoiseState::new()),
                Suppressor::Off => Network::Off(nnnoiseless::DenoiseState::new()),
            };
            let mut denoiser = Self {
                suppressor,
                network,
                limit: f32::NAN,
                mix: 0.0,
                noisy: vec![0.0; PAIR * BLOCK],
                clean: vec![0.0; PAIR * BLOCK],
                previous: vec![0.0; BLOCK],
                declicker: None,
                noise: 0,
            };
            denoiser.limit(limit);
            denoiser
        }

        pub(crate) fn limit(&mut self, decibels: f32) {
            if decibels == self.limit {
                return;
            }
            self.limit = decibels;
            self.mix = if decibels >= super::FULL {
                0.0
            } else {
                10f32.powf(-decibels.max(1.0) / 20.0)
            };
            if let Network::DeepFilterNet(network) = &mut self.network {
                network.set_atten_lim(decibels.max(1.0));
            }
        }

        pub(crate) fn suppressor(&self) -> Suppressor {
            self.suppressor
        }

        pub(crate) fn pair(
            &mut self,
            pair: &mut [[f32; BLOCK]; PAIR],
            sent: Sent,
            lightly: bool,
        ) -> [bool; PAIR] {
            match &mut self.network {
                Network::DeepFilterNet(network) => {
                    if super::declick() {
                        let declicker = self.declicker.get_or_insert_with(|| {
                            crate::declick::Declicker::new(DEEP_FILTER_NET_LAG)
                        });
                        for block in pair.iter() {
                            declicker.input(block);
                        }
                    } else {
                        self.declicker = None;
                    }
                    for (value, sample) in self.noisy.iter_mut().zip(pair.as_flattened()) {
                        *value = sample / FULL_SCALE;
                    }
                    let noisy = ArrayView2::from_shape((1, PAIR * BLOCK), &self.noisy).unwrap();
                    let clean =
                        ArrayViewMut2::from_shape((1, PAIR * BLOCK), &mut self.clean).unwrap();
                    network.min_db_thresh = match sent {
                        Sent::Never => f32::INFINITY,
                        Sent::Gated if self.noise >= PAUSE => NOISE_ONLY,
                        Sent::Gated | Sent::Always => f32::NEG_INFINITY,
                    };
                    network.max_db_erb_thresh = if lightly {
                        f32::NEG_INFINITY
                    } else {
                        GAINS_UP_TO
                    };
                    let mut snr = [0.0; PAIR];
                    if let Err(error) = network.process_frames(noisy, clean, &mut snr) {
                        tracing::warn!(%error, "DeepFilterNet failed on a pair of blocks");
                        self.clean.copy_from_slice(&self.noisy);
                        snr = [f32::MIN; PAIR];
                    }
                    for (sample, value) in pair.as_flattened_mut().iter_mut().zip(&self.clean) {
                        *sample = value * FULL_SCALE;
                    }
                    if let Some(declicker) = &mut self.declicker {
                        for block in pair.iter_mut() {
                            declicker.output(block);
                        }
                    }
                    snr.map(|snr| {
                        self.noise = if snr < NOISE_ONLY {
                            self.noise.saturating_add(1)
                        } else {
                            0
                        };
                        snr >= SPEECH_SNR
                    })
                }
                Network::RNNoise(network) => pair.each_mut().map(|block| {
                    let noisy = &mut self.noisy[..BLOCK];
                    noisy.copy_from_slice(block);
                    let probability = network.process_frame(block, noisy);
                    if self.mix > 0.0 {
                        for (sample, noisy) in block.iter_mut().zip(&self.previous) {
                            *sample += (noisy - *sample) * self.mix;
                        }
                    }
                    self.previous.copy_from_slice(noisy);
                    probability >= SPEECH_PROBABILITY
                }),
                Network::Off(network) => pair.each_ref().map(|block| {
                    network.process_frame(&mut self.clean[..BLOCK], block) >= SPEECH_PROBABILITY
                }),
            }
        }
    }

    fn deep_filter_net() -> anyhow::Result<DfTract> {
        let settings = RuntimeParams::default()
            .with_thresholds(-15.0, GAINS_UP_TO, GAINS_UP_TO)
            .with_frames(PAIR);
        DfTract::new(DfParams::default(), &settings)
    }
}

#[cfg(all(test, feature = "discord"))]
mod tests {
    use std::fmt::Write as _;
    use std::time::Instant;

    use super::*;

    fn turned_down(suppressor: Suppressor, strength: Strength) -> f32 {
        let mut denoiser = Denoiser::new(suppressor, strength.limit());
        let (mut seed, mut before, mut after) = (1u32, 0.0, 0.0);
        for index in 0..100 {
            let mut pair = [[0.0; BLOCK]; PAIR];
            for sample in pair.as_flattened_mut() {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                *sample = (seed >> 16) as f32 / 65536.0 * 2000.0 - 1000.0;
            }
            let energy = |pair: &[[f32; BLOCK]; PAIR]| {
                pair.as_flattened()
                    .iter()
                    .map(|sample| sample * sample)
                    .sum::<f32>()
            };
            if index >= 50 {
                before += energy(&pair);
            }
            denoiser.pair(&mut pair, Sent::Gated, false);
            if index >= 50 {
                after += energy(&pair);
            }
        }
        10.0 * (before / after).log10()
    }

    #[test]
    fn a_lighter_strength_leaves_more_noise_and_off_leaves_it_all() {
        for suppressor in [Suppressor::DeepFilterNet, Suppressor::RNNoise] {
            let [full, medium, light] =
                [Strength::Full, Strength::Medium, Strength::Light].map(|strength| {
                    let down = turned_down(suppressor, strength);
                    if suppressor == Suppressor::DeepFilterNet && strength != Strength::Full {
                        assert!(
                            (down - strength.limit()).abs() < 1.0,
                            "{strength:?}: {down} dB"
                        );
                    }
                    down
                });
            assert!(
                full > medium && medium > light && light > 0.0,
                "{suppressor:?}"
            );
        }
        assert_eq!(turned_down(Suppressor::Off, Strength::Full), 0.0);
    }

    #[test]
    fn deep_filter_net_run_lightly_passes_the_block_at_its_delay() {
        let mut denoiser = Denoiser::new(Suppressor::DeepFilterNet, Strength::Medium.limit());
        let mut seed = 7u32;
        let input: Vec<f32> = (0..160 * BLOCK)
            .map(|index| {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let noise = (seed >> 16) as f32 / 65536.0 * 600.0 - 300.0;
                noise + 3000.0 * (index as f32 * 0.037).sin()
            })
            .collect();
        let mut output = Vec::with_capacity(input.len());
        for (index, noisy) in input.chunks_exact(PAIR * BLOCK).enumerate() {
            let mut pair = [[0.0; BLOCK]; PAIR];
            pair.as_flattened_mut().copy_from_slice(noisy);
            denoiser.pair(&mut pair, Sent::Always, index >= 50);
            output.extend_from_slice(pair.as_flattened());
        }
        let lag = 3 * BLOCK + if declick() { crate::declick::DELAY } else { 0 };
        let (mut signal, mut error) = (0.0, 0.0);
        for at in 102 * BLOCK..output.len() {
            let came = input[at - lag];
            signal += came * came;
            error += (output[at] - came).powi(2);
        }
        let below = 10.0 * (signal / error).log10();
        assert!(below > 40.0, "passed {below} dB above the error");
    }

    #[test]
    fn deep_filter_net_takes_a_pair_as_it_takes_one_block_at_a_time() {
        let mut seed = 3u32;
        let input: Vec<f32> = (0..200 * BLOCK)
            .map(|index| {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let noise = (seed >> 16) as f32 / 65536.0 * 0.02 - 0.01;
                let on = (index / 24_000) % 2 == 0;
                noise
                    + if on {
                        0.2 * (index as f32 * 0.021).sin()
                    } else {
                        0.0
                    }
            })
            .collect();
        let run = |frames: usize| {
            let settings = df::tract::RuntimeParams::default()
                .with_thresholds(-15.0, 35.0, 35.0)
                .with_atten_lim(30.0)
                .with_frames(frames);
            let mut network =
                df::tract::DfTract::new(df::tract::DfParams::default(), &settings).unwrap();
            network.min_db_thresh = f32::NEG_INFINITY;
            let (mut output, mut clean) = (Vec::new(), vec![0.0; frames * BLOCK]);
            let mut snr = vec![0.0; frames];
            for noisy in input.chunks_exact(frames * BLOCK) {
                network
                    .process_frames(
                        ndarray::ArrayView2::from_shape((1, frames * BLOCK), noisy).unwrap(),
                        ndarray::ArrayViewMut2::from_shape((1, frames * BLOCK), &mut clean)
                            .unwrap(),
                        &mut snr,
                    )
                    .unwrap();
                output.extend_from_slice(&clean);
            }
            output
        };
        let (one, pairs) = (run(1), run(PAIR));
        let signal: f32 = one.iter().map(|sample| sample * sample).sum();
        let error: f32 = one.iter().zip(&pairs).map(|(a, b)| (a - b).powi(2)).sum();
        let below = 10.0 * (signal / error).log10();
        assert!(below > 100.0, "pairs differ {below} dB below the signal");
    }

    #[test]
    #[ignore = "needs SELIXYYAP_NOISE_IN and SELIXYYAP_NOISE_OUT"]
    fn compares_suppressors() {
        let input: Vec<f32> = std::fs::read(std::env::var("SELIXYYAP_NOISE_IN").unwrap())
            .unwrap()
            .chunks_exact(4)
            .map(|bytes| f32::from_le_bytes(bytes.try_into().unwrap()) * 32768.0)
            .collect();
        let out = std::env::var("SELIXYYAP_NOISE_OUT").unwrap();
        let resident = || {
            let status = std::fs::read_to_string("/proc/self/status").unwrap();
            let line = status
                .lines()
                .find(|line| line.starts_with("VmRSS:"))
                .unwrap();
            line.split_whitespace()
                .nth(1)
                .unwrap()
                .parse::<f64>()
                .unwrap()
                / 1024.0
        };
        let (before, started) = (resident(), Instant::now());
        let limit =
            std::env::var("SELIXYYAP_NOISE_LIMIT").map_or(FULL, |limit| limit.parse().unwrap());
        if std::env::var("SELIXYYAP_DECLICK").is_ok_and(|value| value == "off") {
            set_declick(false);
        }
        let mut denoisers = vec![Denoiser::new(Suppressor::DeepFilterNet, limit)];
        println!(
            "DeepFilterNet loaded in {:?}, taking {:.1} MiB",
            started.elapsed(),
            resident() - before
        );
        denoisers.push(Denoiser::new(Suppressor::RNNoise, limit));
        let mut snr = df::tract::DfTract::new(
            df::tract::DfParams::default(),
            &df::tract::RuntimeParams::default(),
        )
        .unwrap();
        let mut vad = nnnoiseless::DenoiseState::new();
        let mut scratch = vec![0.0; BLOCK];
        for mut denoiser in denoisers {
            let suppressor = denoiser.suppressor();
            let (mut samples, mut rows) = (Vec::new(), String::from("us,snr,vad\n"));
            let mut times = Vec::new();
            for noisy in input.chunks_exact(PAIR * BLOCK) {
                let mut pair = [[0.0; BLOCK]; PAIR];
                pair.as_flattened_mut().copy_from_slice(noisy);
                let started = Instant::now();
                denoiser.pair(&mut pair, Sent::Gated, false);
                let took = started.elapsed().as_secs_f64() * 1e6 / PAIR as f64;
                for (noisy, block) in noisy.chunks_exact(BLOCK).zip(&pair) {
                    times.push(took);
                    let scaled: Vec<f32> = noisy.iter().map(|sample| sample / 32768.0).collect();
                    let estimate = snr
                        .process(
                            ndarray::ArrayView2::from_shape((1, BLOCK), &scaled).unwrap(),
                            ndarray::ArrayViewMut2::from_shape((1, BLOCK), &mut scratch).unwrap(),
                        )
                        .unwrap();
                    let probability = vad.process_frame(&mut scratch, noisy);
                    let _ = writeln!(rows, "{took:.1},{estimate:.2},{probability:.3}");
                    samples.extend(
                        block
                            .iter()
                            .flat_map(|sample| (sample / 32768.0).to_le_bytes()),
                    );
                }
            }
            let name = format!("{suppressor:?}").to_lowercase();
            std::fs::write(format!("{out}{name}.f32"), samples).unwrap();
            std::fs::write(format!("{out}{name}.csv"), rows).unwrap();
            times.sort_by(f64::total_cmp);
            let mean = times.iter().sum::<f64>() / times.len() as f64;
            println!(
                "{name}: {} blocks, mean {mean:.0} us, median {:.0} us, p99 {:.0} us, max {:.0} us",
                times.len(),
                times[times.len() / 2],
                times[times.len() * 99 / 100],
                times[times.len() - 1],
            );
        }
    }
}
