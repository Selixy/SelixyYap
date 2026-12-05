use std::time::Duration;

use super::{frame_at, played_at};

const MS: fn(u64) -> Duration = Duration::from_millis;

#[test]
fn holds_the_last_frame_after_the_last_play() {
    let delays = [MS(100), MS(50), MS(200)];
    let at = |ms, plays| played_at(delays.iter().copied(), MS(ms), plays);
    assert_eq!(at(349, 1), (2, MS(1)));
    assert_eq!(at(350, 1), (2, Duration::ZERO));
    assert_eq!(at(5000, 1), (2, Duration::ZERO));
    assert_eq!(at(350, 2), (0, MS(100)));
    assert_eq!(at(700, 2), (2, Duration::ZERO));
}

#[test]
fn no_plays_means_for_ever() {
    let delays = [MS(100), MS(50), MS(200)];
    let at = |ms| played_at(delays.iter().copied(), MS(ms), 0);
    assert_eq!(at(350 * 9 + 120), frame_at(delays.iter().copied(), MS(120)));
}
