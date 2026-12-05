//! Wayland-like touchpad sequences: small deltas, axis_stop, reversals, wheel value120.

use super::{at, coast_total, drag, gesture};
use crate::window::glide::{spring::add_notch, state::Glide, touch::Touch};
use crate::{Point, point, px};
use std::time::Instant;

fn fractional_run(count: u64) -> Vec<(u64, f32)> {
    (0..count)
        .map(|ix| (ix * 7, 0.6 + (ix % 5) as f32 * 0.35))
        .collect()
}

#[test]
fn many_small_moves_are_never_emitted_by_the_glide() {
    let base = Instant::now();
    let mut glide = Glide::default();
    for (millis, dy) in fractional_run(200) {
        glide.touch.track(point(px(0.0), px(dy)), at(base, millis));
        let (lines, pixels) = glide.step(1.0 / 60.0);
        assert_eq!(lines, Point::default());
        assert_eq!(pixels, Point::default());
    }
    assert!(!glide.active());
}

#[test]
fn axis_stop_then_coast_only_adds_in_the_finger_direction() {
    let base = Instant::now();
    for sign in [1.0, -1.0] {
        let mut touch = Touch::default();
        let run: Vec<(u64, f32)> = fractional_run(60)
            .into_iter()
            .map(|(millis, dy)| (millis, dy * sign))
            .collect();
        let moved = drag(&mut touch, base, &run) * sign;
        let end = at(base, 59 * 7 + 4);
        touch.release(Point::default(), end);
        let mut last = 0.0;
        let mut frames = 0;
        while touch.active() && frames < 2000 {
            let step = f32::from(touch.advance(1.0 / 60.0).y) * sign;
            assert!(step >= 0.0, "coast stepped backwards: {step}");
            last += step;
            frames += 1;
        }
        assert!(moved > 0.0 && last > 0.0 && last < moved * 12.0);
    }
}

#[test]
fn coast_after_release_is_bounded_by_the_finger_displacement_rate() {
    let base = Instant::now();
    let mut touch = Touch::default();
    drag(&mut touch, base, &gesture(40, 8, 5.0));
    touch.release(Point::default(), at(base, 40 * 8));
    let total = coast_total(&mut touch);
    assert!(total > 0.0 && total < 6000.0 * 0.33);
}

#[test]
fn opposite_bounces_never_leave_a_coast_of_the_old_sign() {
    let base = Instant::now();
    let mut touch = Touch::default();
    drag(&mut touch, base, &gesture(30, 8, 8.0));
    let bounce = gesture(20, 8, -3.0)
        .into_iter()
        .map(|(millis, dy)| (240 + millis, dy))
        .collect::<Vec<_>>();
    drag(&mut touch, base, &bounce);
    touch.release(Point::default(), at(base, 240 + 20 * 8 + 4));
    assert!(coast_total(&mut touch) < 0.0);
}

#[test]
fn a_zero_ended_event_after_a_pause_is_inert() {
    let base = Instant::now();
    let mut touch = Touch::default();
    drag(&mut touch, base, &gesture(30, 8, 8.0));
    touch.release(Point::default(), at(base, 30 * 8 + 500));
    assert!(!touch.active());
    assert_eq!(f32::from(touch.advance(1.0 / 60.0).y), 0.0);
}

#[test]
fn value120_notches_emit_exactly_their_lines_without_going_back() {
    let mut glide = Glide::default();
    let mut total = 0.0;
    for frame in 0..600 {
        if frame % 7 == 0 && frame < 70 {
            add_notch(&mut glide.lines.y, &mut glide.speed.y, 0.5);
        }
        let (lines, _) = glide.step(1.0 / 60.0);
        assert!(lines.y >= 0.0, "wheel stepped back at frame {frame}");
        total += lines.y;
    }
    assert!((total - 5.0).abs() < 1e-3, "total {total}");
    assert!(!glide.active());
}
