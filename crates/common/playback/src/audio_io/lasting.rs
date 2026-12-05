use std::time::{Duration, Instant};

use anyhow::Result;

use super::{Input, Output, Sample, windows_effects};

const LOOK: Duration = Duration::from_secs(2);
const RETRY: Duration = Duration::from_millis(500);

type Open<T> = Box<dyn Fn(Option<&str>) -> Result<T> + Send>;
type Endpoint = fn(Option<&str>, bool) -> String;

struct Lasting<T> {
    device: Option<String>,
    output: bool,
    name: &'static str,
    open: Open<T>,
    endpoint: Endpoint,
    stream: Option<T>,
    on: String,
    effects: bool,
    look: Instant,
}

impl<T> Lasting<T> {
    fn open(
        device: Option<&str>,
        output: bool,
        name: &'static str,
        open: Open<T>,
        endpoint: Endpoint,
    ) -> Result<Self> {
        let mut lasting = Self {
            device: device.map(str::to_owned),
            output,
            name,
            open,
            endpoint,
            stream: None,
            on: String::new(),
            effects: false,
            look: Instant::now() + LOOK,
        };
        let should = endpoint(device, output);
        lasting.reopen(should)?;
        Ok(lasting)
    }

    fn reopen(&mut self, should: String) -> Result<()> {
        self.stream = None;
        let (stream, on) = match (self.open)(self.device.as_deref()) {
            Ok(stream) => (stream, should),
            Err(error) if self.device.is_some() => {
                tracing::warn!(
                    error = format!("{error:#}"),
                    stream = self.name,
                    "using the default device"
                );
                ((self.open)(None)?, (self.endpoint)(None, self.output))
            }
            Err(error) => return Err(error),
        };
        self.stream = Some(stream);
        self.on = on;
        self.effects = self.effects_wanted();
        Ok(())
    }

    fn stream(&mut self) -> Option<&mut T> {
        let now = Instant::now();
        if now >= self.look {
            let should = (self.endpoint)(self.device.as_deref(), self.output);
            if self.stream.is_none() || should != self.on || self.effects != self.effects_wanted() {
                match self.reopen(should) {
                    Ok(()) => tracing::info!(stream = self.name, "device opened again"),
                    Err(error) => tracing::debug!(
                        error = format!("{error:#}"),
                        stream = self.name,
                        "no device opens yet"
                    ),
                }
            }
            self.look = Instant::now() + if self.stream.is_some() { LOOK } else { RETRY };
        }
        self.stream.as_mut()
    }

    fn effects_wanted(&self) -> bool {
        !self.output && windows_effects()
    }

    fn lost(&mut self, error: &anyhow::Error) {
        tracing::warn!(
            error = format!("{error:#}"),
            stream = self.name,
            "device stopped; opening it again"
        );
        self.stream = None;
        self.look = Instant::now();
    }
}

fn length(samples: usize, channels: u16, rate: u32) -> Duration {
    Duration::from_secs_f64(samples as f64 / f64::from(channels) / f64::from(rate))
}

pub struct LastingOutput<S: Sample> {
    lasting: Lasting<Output<S>>,
    channels: u16,
    rate: u32,
}

impl<S: Sample> LastingOutput<S> {
    pub fn open(
        speaker: Option<&str>,
        name: &'static str,
        rate: u32,
        channels: u16,
        queue: Option<Duration>,
    ) -> Result<Self> {
        let open = move |speaker: Option<&str>| Output::open(speaker, name, rate, channels, queue);
        Ok(Self {
            lasting: Lasting::open(speaker, true, name, Box::new(open), super::endpoint)?,
            channels,
            rate,
        })
    }

    pub fn write(&mut self, samples: &[S]) {
        match self.lasting.stream() {
            Some(stream) => {
                if let Err(error) = stream.write(samples) {
                    self.lasting.lost(&error);
                }
            }
            None => std::thread::sleep(length(samples.len(), self.channels, self.rate)),
        }
    }

    pub fn drain(&mut self) {
        if let Some(stream) = self.lasting.stream.as_mut() {
            let _ = stream.drain();
        }
    }
}

pub struct LastingInput<S: Sample> {
    lasting: Lasting<Input<S>>,
    channels: u16,
    rate: u32,
}

impl<S: Sample> LastingInput<S> {
    pub fn open(
        microphone: Option<&str>,
        name: &'static str,
        rate: u32,
        channels: u16,
        fragment: Duration,
    ) -> Result<Self> {
        let open =
            move |microphone: Option<&str>| Input::open(microphone, name, rate, channels, fragment);
        Ok(Self {
            lasting: Lasting::open(microphone, false, name, Box::new(open), super::endpoint)?,
            channels,
            rate,
        })
    }

    pub fn read(&mut self, samples: &mut [S]) {
        if let Some(stream) = self.lasting.stream() {
            match stream.read(samples) {
                Ok(()) => return,
                Err(error) => self.lasting.lost(&error),
            }
        }
        samples.fill(S::default());
        std::thread::sleep(length(samples.len(), self.channels, self.rate));
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use anyhow::bail;

    use super::*;

    static CONNECTED: Mutex<Vec<&str>> = Mutex::new(Vec::new());

    fn connected(device: &str) -> bool {
        CONNECTED.lock().unwrap().contains(&device)
    }

    fn endpoint(device: Option<&str>, _: bool) -> String {
        match device {
            Some(device) if connected(device) => {
                format!("{device}#{}", CONNECTED.lock().unwrap().len())
            }
            _ => "speakers".into(),
        }
    }

    fn open(device: Option<&str>) -> Result<&'static str> {
        match device {
            Some("headphones") if connected("headphones") => Ok("headphones"),
            Some(device) => bail!("{device} aren't connected"),
            None if connected("speakers") => Ok("speakers"),
            None => bail!("no speakers"),
        }
    }

    fn look_now(lasting: &mut Lasting<&'static str>) -> Option<&'static str> {
        lasting.look = Instant::now();
        lasting.stream().copied()
    }

    #[test]
    fn follows_headphones_away_and_back() {
        *CONNECTED.lock().unwrap() = vec!["speakers", "headphones"];
        let mut lasting =
            Lasting::open(Some("headphones"), true, "Test", Box::new(open), endpoint).unwrap();
        assert_eq!(lasting.stream().copied(), Some("headphones"));
        CONNECTED
            .lock()
            .unwrap()
            .retain(|device| *device != "headphones");
        lasting.lost(&anyhow::anyhow!("gone"));
        assert_eq!(lasting.stream().copied(), Some("speakers"));
        CONNECTED.lock().unwrap().push("headphones");
        assert_eq!(look_now(&mut lasting), Some("headphones"));
        CONNECTED.lock().unwrap().push("other");
        assert_eq!(look_now(&mut lasting), Some("headphones"), "opened again");
        assert_eq!(lasting.on, "headphones#3");
        CONNECTED.lock().unwrap().clear();
        lasting.lost(&anyhow::anyhow!("gone"));
        assert_eq!(lasting.stream().copied(), None);
        assert!(lasting.look > Instant::now(), "waits before trying again");
    }

    #[test]
    fn a_microphone_opens_again_as_windows_effects_change() {
        static OPENED: Mutex<u32> = Mutex::new(0);
        let open = |_: Option<&str>| {
            *OPENED.lock().unwrap() += 1;
            Ok("microphone")
        };
        let endpoint = |_: Option<&str>, _: bool| String::from("microphone");
        let mut microphone = Lasting::open(None, false, "Test", Box::new(open), endpoint).unwrap();
        let mut speakers = Lasting::open(None, true, "Test", Box::new(open), endpoint).unwrap();
        look_now(&mut microphone);
        look_now(&mut speakers);
        assert_eq!(*OPENED.lock().unwrap(), 2, "nothing changed");
        super::super::set_windows_effects(true);
        look_now(&mut microphone);
        look_now(&mut speakers);
        super::super::set_windows_effects(false);
        assert_eq!(*OPENED.lock().unwrap(), 3, "only the microphone");
        assert!(microphone.effects);
    }

    #[test]
    fn silence_takes_as_long_as_the_samples_would() {
        assert_eq!(length(4_800, 2, 48_000), Duration::from_millis(50));
        assert_eq!(length(480, 1, 48_000), Duration::from_millis(10));
    }
}
