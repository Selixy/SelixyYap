#[cfg(test)]
mod frame_tests;
#[cfg(test)]
mod play_tests;

use std::time::Duration;

const FLOOR: Duration = Duration::from_millis(10);
const DEFAULT: Duration = Duration::from_millis(100);

fn step(delay: Duration) -> Duration {
    if delay <= FLOOR { DEFAULT } else { delay }
}

pub(super) fn frame_at(
    delays: impl Iterator<Item = Duration> + Clone,
    elapsed: Duration,
) -> (usize, Duration) {
    let total: Duration = delays.clone().map(step).sum();
    if total.is_zero() {
        return (0, Duration::ZERO);
    }
    let offset = Duration::from_nanos((elapsed.as_nanos() % total.as_nanos()) as u64);
    let mut end = Duration::ZERO;
    for (index, delay) in delays.map(step).enumerate() {
        end += delay;
        if offset < end {
            return (index, end - offset);
        }
    }
    (0, total - offset)
}

pub(super) fn played_at(
    delays: impl Iterator<Item = Duration> + Clone,
    elapsed: Duration,
    plays: u32,
) -> (usize, Duration) {
    let total: Duration = delays.clone().map(step).sum();
    if plays > 0 && elapsed >= total * plays {
        return (delays.count().saturating_sub(1), Duration::ZERO);
    }
    frame_at(delays, elapsed)
}
