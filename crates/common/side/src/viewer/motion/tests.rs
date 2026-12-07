use std::time::{Duration, Instant};

use super::{Fade, Spring, is_click, panned, zoomed_at};

const VIEW: (f32, f32) = (1280.0, 800.0);

#[test]
fn a_click_zooms_about_the_cursor_and_stays_inside() {
    let fitted = (831.0, 624.0);
    assert_eq!(zoomed_at((640.0, 400.0), fitted, VIEW), (0.0, 0.0));
    assert_eq!(zoomed_at((740.0, 400.0), fitted, VIEW), (-150.0, 0.0));
    assert_eq!(zoomed_at((1055.0, 400.0), fitted, VIEW), (-398.75, 0.0));
}

#[test]
fn an_axis_narrower_than_the_window_does_not_move() {
    let moved = panned((600.0, 1500.0), VIEW, (0.0, 0.0), (90.0, 900.0));
    assert_eq!(moved, (0.0, 350.0));
}

#[test]
fn a_press_that_moved_twenty_pixels_is_a_drag() {
    assert!(is_click((0.0, 0.0), (12.0, 12.0)));
    assert!(!is_click((0.0, 0.0), (20.0, 0.0)));
}

#[test]
fn the_spring_leaves_where_it_is_and_comes_to_rest() {
    let start = Instant::now();
    let mut spring = Spring::new(1.0, 0.001, start);
    spring.aim(2.5, start);
    assert_eq!(spring.at(start).0, 1.0);
    let early = spring.at(start + Duration::from_millis(100)).0;
    assert!(early > 1.6 && early < 2.1, "{early}");
    assert!(!spring.settled(start + Duration::from_millis(100)));
    assert!(spring.settled(start + Duration::from_millis(700)));
}

#[test]
fn the_fade_waits_its_delay_then_lasts_150_milliseconds() {
    let start = Instant::now();
    let mut fade = Fade::new(0.0, start);
    fade.aim(1.0, start, Duration::from_millis(50));
    assert_eq!(fade.value(start + Duration::from_millis(40)), 0.0);
    let middle = fade.value(start + Duration::from_millis(125));
    assert!(middle > 0.6 && middle < 0.75, "{middle}");
    assert_eq!(fade.value(start + Duration::from_millis(200)), 1.0);
}
