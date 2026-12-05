//! Bench only: replays touchpad events written to the file named by GPUI_REPLAY_SCROLL.
//! Lines are "delay_ms dy phase" (phase: moved or ended); the file is removed once read.
//! See README.selixyyap.md.

use crate::{
    AnyWindowHandle, App, PlatformInput, ScrollDelta, ScrollWheelEvent, TouchPhase, point, px,
};
use std::time::Duration;

pub(super) fn replay_scroll(handle: AnyWindowHandle, cx: &mut App) {
    let Some(path) = std::env::var_os("GPUI_REPLAY_SCROLL") else {
        return;
    };
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor()
                .timer(Duration::from_millis(50))
                .await;
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            std::fs::remove_file(&path).ok();
            for line in text.lines() {
                let mut parts = line.split_whitespace();
                let (Some(delay), Some(dy), Some(phase)) =
                    (parts.next(), parts.next(), parts.next())
                else {
                    continue;
                };
                let delay: u64 = delay.parse().unwrap_or(0);
                let dy: f32 = dy.parse().unwrap_or(0.0);
                let touch_phase = match phase {
                    "ended" => TouchPhase::Ended,
                    _ => TouchPhase::Moved,
                };
                cx.background_executor()
                    .timer(Duration::from_millis(delay))
                    .await;
                handle
                    .update(cx, |_, window, cx| {
                        let event = ScrollWheelEvent {
                            position: window.mouse_position(),
                            delta: ScrollDelta::Pixels(point(px(0.0), px(dy))),
                            modifiers: window.modifiers(),
                            touch_phase,
                        };
                        window.dispatch_event(PlatformInput::ScrollWheel(event), cx);
                    })
                    .ok();
            }
        }
    })
    .detach();
}
