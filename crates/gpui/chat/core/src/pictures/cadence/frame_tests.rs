use std::time::Duration;

use super::{frame_at};

const MS: fn(u64) -> Duration = Duration::from_millis;

#[test]
fn picks_the_frame_and_the_wait_for_the_next_one() {
    let delays = [MS(100), MS(50), MS(200)];
    let at = |ms| frame_at(delays.iter().copied(), MS(ms));
    assert_eq!(at(0), (0, MS(100)));
    assert_eq!(at(99), (0, MS(1)));
    assert_eq!(at(100), (1, MS(50)));
    assert_eq!(at(149), (1, MS(1)));
    assert_eq!(at(150), (2, MS(200)));
    assert_eq!(at(349), (2, MS(1)));
}

#[test]
fn loops_over_the_whole_cycle() {
    let delays = [MS(100), MS(50), MS(200)];
    let at = |ms| frame_at(delays.iter().copied(), MS(ms));
    assert_eq!(at(350), at(0));
    assert_eq!(at(350 * 7 + 120), at(120));
}

#[test]
fn short_delays_play_at_the_default_pace() {
    let delays = [MS(0), MS(10)];
    assert_eq!(frame_at(delays.iter().copied(), MS(0)), (0, MS(100)));
    assert_eq!(frame_at(delays.iter().copied(), MS(100)), (1, MS(100)));
}

#[test]
fn no_frame_means_no_wait() {
    assert_eq!(frame_at(std::iter::empty(), MS(500)), (0, Duration::ZERO));
}
