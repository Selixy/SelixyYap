use std::time::Duration;

use gpui::{Context, Task, Window};

const STEP: Duration = Duration::from_millis(300);

pub(super) struct Pulse {
    pub step: usize,
    _beat: Task<()>,
}

impl Pulse {
    pub fn new(steps: usize, window: &Window, cx: &Context<'_, Self>) -> Self {
        let beat = cx.spawn_in(window, async move |pulse, cx| {
            loop {
                cx.background_executor().timer(STEP).await;
                let beaten = pulse.update_in(cx, |pulse, window, cx| {
                    if window.is_window_active() {
                        pulse.step = (pulse.step + 1) % steps;
                        cx.notify();
                    }
                });
                if beaten.is_err() {
                    break;
                }
            }
        });
        Self {
            step: 0,
            _beat: beat,
        }
    }
}
