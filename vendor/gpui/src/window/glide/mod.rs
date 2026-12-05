//! Smooth scrolling: wheel notches glide, touchpad flicks coast.
//! Events are re-dispatched as small deltas, one per frame, so every scrollable benefits.
//! See README.selixyyap.md.

mod spring;
mod state;
mod touch;
#[cfg(test)]
mod tests;

use crate::{
    App, Global, PlatformInput, Point, ScrollDelta, ScrollWheelEvent, TouchPhase, Window,
};
use spring::add_notch;
pub(crate) use state::Glide;
use std::time::Instant;

const MAX_STEP: f32 = 0.05;

/// Global switch: `false` delivers wheel events untouched.
pub struct SmoothScrolling(pub bool);

impl Global for SmoothScrolling {}

impl Window {
    pub(crate) fn glide_input(
        &mut self,
        event: ScrollWheelEvent,
        cx: &mut App,
    ) -> Option<ScrollWheelEvent> {
        if self.glide.replay {
            return Some(event);
        }
        let enabled = cx.try_global::<SmoothScrolling>().is_none_or(|on| on.0);
        if !enabled {
            self.glide.stop();
            return Some(event);
        }
        self.glide.modifiers = event.modifiers;
        let now = Instant::now();
        match event.delta {
            ScrollDelta::Lines(lines) => {
                let glide = &mut self.glide;
                glide.touch.cancel();
                add_notch(&mut glide.lines.x, &mut glide.speed.x, lines.x);
                add_notch(&mut glide.lines.y, &mut glide.speed.y, lines.y);
                self.glide_start(now);
                None
            }
            ScrollDelta::Pixels(delta) => {
                self.glide.lines = Point::default();
                self.glide.speed = Point::default();
                if matches!(event.touch_phase, TouchPhase::Ended) {
                    self.glide.touch.release(delta, now);
                    self.glide_start(now);
                    if delta == Point::default() {
                        return None;
                    }
                } else {
                    self.glide.touch.track(delta, now);
                }
                Some(event)
            }
        }
    }

    fn glide_start(&mut self, now: Instant) {
        if self.glide.running || !self.glide.active() {
            return;
        }
        self.glide.running = true;
        self.glide.last_tick = now;
        self.on_next_frame(Self::glide_tick);
    }

    fn glide_tick(&mut self, cx: &mut App) {
        let now = Instant::now();
        let dt = now
            .duration_since(self.glide.last_tick)
            .as_secs_f32()
            .min(MAX_STEP);
        self.glide.last_tick = now;
        let (lines, pixels) = self.glide.step(dt);
        let modifiers = self.glide.modifiers;
        let position = self.mouse_position();
        self.glide.replay = true;
        for delta in [
            (lines != Point::default()).then_some(ScrollDelta::Lines(lines)),
            (pixels != Point::default()).then_some(ScrollDelta::Pixels(pixels)),
        ]
        .into_iter()
        .flatten()
        {
            let event = ScrollWheelEvent {
                position,
                delta,
                modifiers,
                touch_phase: TouchPhase::Moved,
            };
            self.dispatch_event(PlatformInput::ScrollWheel(event), cx);
        }
        self.glide.replay = false;
        if self.glide.active() {
            self.on_next_frame(Self::glide_tick);
        } else {
            self.glide.running = false;
        }
    }
}
