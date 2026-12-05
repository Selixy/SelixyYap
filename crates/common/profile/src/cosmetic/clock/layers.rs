use std::time::{Duration, Instant};

use selixyyap_core::chat::{EffectLayer, ProfileEffect};

pub const INTRO: i64 = 500;
pub const EFFECT_FADED: f32 = 0.35;

pub fn layer_shown(layer: &EffectLayer, time: i64) -> bool {
    let since = time - i64::from(layer.start);
    let duration = i64::from(layer.duration);
    if since < 0 || (!layer.looped && since > duration) {
        return false;
    }
    let cycle = duration + i64::from(layer.loop_delay);
    !layer.looped || layer.loop_delay == 0 || since % cycle.max(1) <= duration
}

pub fn next_change(effect: &ProfileEffect, time: i64) -> Option<i64> {
    let mut times = Vec::new();
    for layer in &effect.layers {
        let start = i64::from(layer.start);
        let duration = i64::from(layer.duration);
        times.push(start);
        if !layer.looped {
            times.push(start + duration + 1);
        } else if layer.loop_delay > 0 && time >= start {
            let cycle = duration + i64::from(layer.loop_delay);
            let into = start + (time - start) / cycle * cycle;
            times.extend([into + duration + 1, into + cycle]);
        }
    }
    times.into_iter().filter(|&at| at > time).min()
}

pub fn time_of(began: Instant) -> i64 {
    began.elapsed().as_millis() as i64 - INTRO
}

pub fn wait_for_change(effect: &ProfileEffect, began: Instant) -> Option<Duration> {
    let time = time_of(began);
    next_change(effect, time).map(|at| Duration::from_millis((at - time).max(1) as u64))
}

pub fn layer_origin(layer: &EffectLayer, began: Instant, time: i64) -> Instant {
    let start = i64::from(layer.start);
    let cycle = i64::from(layer.duration) + i64::from(layer.loop_delay);
    let into = if layer.looped && layer.loop_delay > 0 && time > start {
        (time - start) / cycle.max(1) * cycle
    } else {
        0
    };
    began + Duration::from_millis((INTRO + start + into).max(0) as u64)
}
