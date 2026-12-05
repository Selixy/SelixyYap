//! Touchpad and wheel sequences: the emitted total follows the finger, never resets or repeats.

mod wayland;

use super::{spring::add_notch, state::Glide, touch::Touch};
use crate::{Pixels, Point, point, px};
use std::time::{Duration, Instant};

pub(super) fn at(base: Instant, millis: u64) -> Instant {
    base + Duration::from_millis(millis)
}

pub(super) fn drag(touch: &mut Touch, base: Instant, deltas: &[(u64, f32)]) -> f32 {
    let mut total = 0.0;
    for (millis, dy) in deltas {
        touch.track(point(px(0.0), px(*dy)), at(base, *millis));
        total += dy;
    }
    total
}

pub(super) fn coast_total(touch: &mut Touch) -> f32 {
    let mut total = 0.0;
    let mut frames = 0;
    while touch.active() && frames < 2000 {
        total += f32::from(touch.advance(1.0 / 60.0).y);
        frames += 1;
    }
    total
}

pub(super) fn gesture(count: u64, step_ms: u64, dy: f32) -> Vec<(u64, f32)> {
    (0..count).map(|ix| (ix * step_ms, dy)).collect()
}

#[test]
fn moved_deltas_never_start_a_coast() {
    let base = Instant::now();
    let mut touch = Touch::default();
    drag(&mut touch, base, &gesture(30, 8, 6.0));
    assert!(!touch.active());
}

#[test]
fn release_coasts_in_the_direction_of_the_finger() {
    let base = Instant::now();
    for sign in [1.0, -1.0] {
        let mut touch = Touch::default();
        drag(&mut touch, base, &gesture(30, 8, 6.0 * sign));
        touch.release(Point::default(), at(base, 30 * 8 + 5));
        let total = coast_total(&mut touch);
        assert!(total * sign > 0.0, "coast reversed: {total}");
    }
}

#[test]
fn burst_of_queued_events_does_not_inflate_the_coast() {
    let base = Instant::now();
    let mut touch = Touch::default();
    let burst = [(0, 10.0), (0, 10.0), (0, 10.0), (0, 10.0), (0, 10.0)];
    let fingered = drag(&mut touch, base, &burst);
    touch.release(Point::default(), at(base, 1));
    let total = coast_total(&mut touch);
    assert!(total <= fingered * 4.0, "coast {total} for {fingered} dragged");
}

#[test]
fn coast_is_bounded_by_the_speed_cap() {
    let base = Instant::now();
    let mut touch = Touch::default();
    drag(&mut touch, base, &[(0, 500.0), (1, 500.0), (2, 500.0)]);
    touch.release(Point::default(), at(base, 3));
    assert!(coast_total(&mut touch) <= 6000.0 * 0.33);
}

#[test]
fn slow_release_does_not_coast() {
    let base = Instant::now();
    let mut touch = Touch::default();
    drag(&mut touch, base, &gesture(30, 8, 6.0));
    touch.release(Point::default(), at(base, 30 * 8 + 400));
    assert!(!touch.active());
}

#[test]
fn a_new_touch_cancels_the_coast() {
    let base = Instant::now();
    let mut touch = Touch::default();
    drag(&mut touch, base, &gesture(30, 8, 6.0));
    touch.release(Point::default(), at(base, 250));
    assert!(touch.active());
    touch.track(point(px(0.0), px(-3.0)), at(base, 300));
    assert!(!touch.active());
}

#[test]
fn a_reversal_after_the_pause_forgets_the_old_speed() {
    let base = Instant::now();
    let mut touch = Touch::default();
    drag(&mut touch, base, &gesture(30, 8, 12.0));
    drag(&mut touch, base, &[(1000, -2.0), (1008, -2.0), (1016, -2.0)]);
    touch.release(Point::default(), at(base, 1020));
    assert!(coast_total(&mut touch) < 0.0);
}

#[test]
fn glide_step_emits_only_the_coast_for_pixels() {
    let base = Instant::now();
    let mut glide = Glide::default();
    for (millis, dy) in gesture(30, 8, 6.0) {
        glide.touch.track(point(px(0.0), px(dy)), at(base, millis));
    }
    let (lines, pixels): (Point<f32>, Point<Pixels>) = glide.step(1.0 / 60.0);
    assert_eq!(lines, Point::default());
    assert_eq!(pixels, Point::default());
    glide.touch.release(Point::default(), at(base, 30 * 8 + 5));
    assert!(glide.active());
    let (_, pixels) = glide.step(1.0 / 60.0);
    assert!(f32::from(pixels.y) > 0.0);
}

#[test]
fn wheel_notches_sum_exactly_and_never_restart() {
    let mut glide = Glide::default();
    add_notch(&mut glide.lines.y, &mut glide.speed.y, 3.0);
    let mut total = 0.0;
    let mut last = 0.0;
    for frame in 0..400 {
        if frame == 4 {
            add_notch(&mut glide.lines.y, &mut glide.speed.y, 3.0);
        }
        let (lines, _) = glide.step(1.0 / 60.0);
        assert!(lines.y >= 0.0, "wheel reversed at frame {frame}");
        total += lines.y;
        last = lines.y;
    }
    assert!((total - 6.0).abs() < 1e-3, "total {total}");
    assert_eq!(last, 0.0);
    assert!(!glide.active());
}

#[test]
fn opposite_notch_restarts_from_zero_without_replaying_the_total() {
    let mut glide = Glide::default();
    add_notch(&mut glide.lines.y, &mut glide.speed.y, 4.0);
    let mut before = 0.0;
    for _ in 0..3 {
        before += glide.step(1.0 / 60.0).0.y;
    }
    add_notch(&mut glide.lines.y, &mut glide.speed.y, -1.0);
    let mut after = 0.0;
    for _ in 0..400 {
        after += glide.step(1.0 / 60.0).0.y;
    }
    assert!((after - -1.0).abs() < 1e-3, "after {after}");
    assert!(before > 0.0 && before < 4.0);
}
