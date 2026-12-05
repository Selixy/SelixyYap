use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU32, Ordering},
    },
    time::Duration,
};

use crate::audio_io::Input;

pub struct InputMeter {
    shared: Arc<Shared>,
}

#[derive(Default)]
struct Shared {
    level: AtomicU32,
    stop: AtomicBool,
    failed: AtomicBool,
}

pub const AVAILABLE: bool = crate::audio_io::AVAILABLE;

impl InputMeter {
    pub fn start(microphone: Option<&str>) -> Self {
        let shared = Arc::new(Shared::default());
        if cfg!(feature = "test-fixtures") {
            return Self { shared };
        }
        let microphone = microphone.map(str::to_owned);
        let worker = shared.clone();
        let spawned = std::thread::Builder::new()
            .name("selixyyap-meter".into())
            .spawn(move || {
                if let Err(error) = measure(microphone.as_deref(), &worker) {
                    tracing::warn!(%error, "could not measure the microphone");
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

    pub fn failed(&self) -> bool {
        self.shared.failed.load(Ordering::Relaxed)
    }
}

impl Drop for InputMeter {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::Relaxed);
    }
}

const RATE: u32 = 16_000;
const CHUNK: usize = RATE as usize / 50;

fn measure(microphone: Option<&str>, shared: &Shared) -> anyhow::Result<()> {
    use anyhow::Context;
    let mut input = Input::<i16>::open(
        microphone,
        "Input level",
        RATE,
        1,
        Duration::from_millis(20),
    )
    .context("could not open the microphone")?;
    let mut chunk = [0i16; CHUNK];
    let mut shown = 0.0f32;
    while !shared.stop.load(Ordering::Relaxed) {
        input.read(&mut chunk).context("the microphone stopped")?;
        let power = chunk
            .iter()
            .map(|sample| f32::from(*sample) / 32768.0)
            .map(|sample| sample * sample)
            .sum::<f32>()
            / CHUNK as f32;
        shown = meter_level(power.sqrt()).max(shown - 0.03);
        shared.level.store(shown.to_bits(), Ordering::Relaxed);
    }
    Ok(())
}

fn meter_level(rms: f32) -> f32 {
    let decibels = 20.0 * rms.max(1e-6).log10();
    ((decibels + 60.0) / 60.0).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_span_sixty_decibels() {
        assert_eq!(meter_level(0.0), 0.0);
        assert_eq!(meter_level(0.001), 0.0);
        assert!((meter_level(0.0316) - 0.5).abs() < 0.01);
        assert_eq!(meter_level(1.0), 1.0);
    }
}
