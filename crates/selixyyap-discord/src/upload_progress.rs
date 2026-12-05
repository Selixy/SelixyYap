use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use bytes::Bytes;
use futures_util::{Stream, stream};

const STEP: Duration = Duration::from_millis(250);
const CHUNK: usize = 64 * 1024;

pub struct UploadProgress {
    total: u64,
    tally: Mutex<Tally>,
    report: Box<dyn Fn(u64) + Send + Sync>,
}

#[derive(Default)]
struct Tally {
    sent: u64,
    shown: u64,
    at: Option<Instant>,
}

impl UploadProgress {
    pub fn new(total: u64, report: impl Fn(u64) + Send + Sync + 'static) -> Self {
        Self {
            total,
            tally: Mutex::new(Tally::default()),
            report: Box::new(report),
        }
    }

    pub fn advance(&self, bytes: u64) {
        let due = {
            let mut tally = self.tally.lock().unwrap_or_else(|poison| poison.into_inner());
            tally.add(bytes, self.total, Instant::now())
        };
        if let Some(sent) = due {
            (self.report)(sent);
        }
    }
}

impl Tally {
    fn add(&mut self, bytes: u64, total: u64, now: Instant) -> Option<u64> {
        self.sent = (self.sent + bytes).min(total);
        let percent = |sent: u64| sent * 100 / total.max(1);
        let finished = self.sent == total && self.shown != total;
        let waited = self.at.is_none_or(|at| now.duration_since(at) >= STEP);
        if !finished && (!waited || percent(self.sent) == percent(self.shown)) {
            return None;
        }
        self.shown = self.sent;
        self.at = Some(now);
        Some(self.sent)
    }
}

pub(crate) fn chunks(
    data: Vec<u8>,
    progress: Option<Arc<UploadProgress>>,
) -> impl Stream<Item = Result<Bytes, std::io::Error>> + Send + 'static {
    let data = Bytes::from(data);
    stream::unfold(0, move |start| {
        let (data, progress) = (data.clone(), progress.clone());
        async move {
            if start >= data.len() {
                return None;
            }
            let end = (start + CHUNK).min(data.len());
            if let Some(progress) = progress {
                progress.advance((end - start) as u64);
            }
            Some((Ok(data.slice(start..end)), end))
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_in_steps_of_a_percent_and_a_quarter_second() {
        let start = Instant::now();
        let mut tally = Tally::default();
        let at = |ms| start + Duration::from_millis(ms);
        assert_eq!(tally.add(10, 1000, at(0)), Some(10));
        assert_eq!(tally.add(100, 1000, at(100)), None);
        assert_eq!(tally.add(5, 1000, at(400)), Some(115));
        assert_eq!(tally.add(1, 1000, at(700)), None);
        assert_eq!(tally.add(2000, 1000, at(710)), Some(1000));
        assert_eq!(tally.add(1, 1000, at(2000)), None);
    }
}
