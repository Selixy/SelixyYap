use std::time::{Duration, Instant};

use super::{layer_origin, layer_shown, next_change};
use selixyyap_core::chat::{EffectLayer, ProfileEffect};

fn layer(start: u32, duration: u32, looped: bool, loop_delay: u32) -> EffectLayer {
    EffectLayer {
        src: String::new(),
        x: 0,
        y: 0,
        start,
        duration,
        looped,
        loop_delay,
    }
}

#[test]
fn layers_show_from_their_start_for_their_duration_and_again_when_they_loop() {
    let once = layer(100, 500, false, 0);
    assert!(!layer_shown(&once, 50));
    assert!(layer_shown(&once, 100) && layer_shown(&once, 600));
    assert!(!layer_shown(&once, 601));
    assert!(!layer_shown(&once, -200), "nothing during the intro");
    let again = layer(0, 400, true, 600);
    assert!(layer_shown(&again, 300));
    assert!(!layer_shown(&again, 700), "in its delay");
    assert!(layer_shown(&again, 1100), "the next round");
    let always = layer(0, 400, true, 0);
    assert!(layer_shown(&always, 5000));
}

#[test]
fn ticks_fall_only_when_a_layer_shows_or_goes() {
    let effect = ProfileEffect {
        layers: vec![layer(100, 500, false, 0), layer(200, 300, false, 0)],
        ..Default::default()
    };
    assert_eq!(next_change(&effect, -500), Some(100));
    assert_eq!(next_change(&effect, 100), Some(200));
    assert_eq!(next_change(&effect, 200), Some(501));
    assert_eq!(next_change(&effect, 501), Some(601));
    assert_eq!(next_change(&effect, 601), None, "played out: no more ticks");
    let looping = ProfileEffect {
        layers: vec![layer(0, 400, true, 0)],
        ..effect
    };
    assert_eq!(next_change(&looping, 10), None);
    let resting = ProfileEffect {
        layers: vec![layer(0, 400, true, 600)],
        ..Default::default()
    };
    assert_eq!(next_change(&resting, 10), Some(401), "it goes into its delay");
    assert_eq!(next_change(&resting, 401), Some(1000), "and comes back");
}

#[test]
fn a_layer_starts_over_where_its_round_began() {
    let began = Instant::now();
    let at = |layer: &EffectLayer, time| layer_origin(layer, began, time) - began;
    let once = layer(100, 500, false, 0);
    assert_eq!(at(&once, 300), Duration::from_millis(600));
    let again = layer(0, 400, true, 600);
    assert_eq!(at(&again, 300), Duration::from_millis(500));
    assert_eq!(at(&again, 1100), Duration::from_millis(1500));
    let always = layer(0, 400, true, 0);
    assert_eq!(at(&always, 5000), Duration::from_millis(500));
}
