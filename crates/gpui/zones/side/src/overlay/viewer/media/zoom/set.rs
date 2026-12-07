use std::time::{Duration, Instant};

use gpui::Window;
use selixyyap_gpui_kit::metrics;
use selixyyap_side::{ZOOMED_SCALE, panned};

use super::Zoom;

impl Zoom {
    pub fn set_zoomed(&mut self, zoomed: bool) {
        let now = Instant::now();
        self.zoomed = zoomed;
        self.press = None;
        let scale = if zoomed { ZOOMED_SCALE } else { 1.0 };
        if self.still {
            self.scale.jump(scale);
        } else {
            self.scale.aim(scale, now);
        }
        if !zoomed {
            self.move_to((0.0, 0.0), self.still);
        }
        let shown = if zoomed { 0.0 } else { 1.0 };
        self.chrome.aim(shown, now, Duration::ZERO);
    }

    pub(super) fn move_to(&mut self, offset: (f32, f32), immediate: bool) {
        if immediate {
            self.x.jump(offset.0);
            self.y.jump(offset.1);
        } else {
            let now = Instant::now();
            self.x.aim(offset.0, now);
            self.y.aim(offset.1, now);
        }
    }

    pub fn pan(&mut self, delta: (f32, f32), fitted: (f32, f32), window: &Window) -> bool {
        if !self.zoomed {
            return false;
        }
        let view = window.viewport_size();
        let view = (f32::from(view.width), f32::from(view.height));
        let size = (fitted.0 * self.scale.target, fitted.1 * self.scale.target);
        let offset = panned(size, view, (self.x.target, self.y.target), delta);
        self.move_to(offset, true);
        true
    }

    pub fn close(&mut self) {
        let now = Instant::now();
        self.closing = true;
        self.press = None;
        if self.still {
            self.opacity.jump(0.0);
        } else {
            self.opacity.aim(0.0, now);
            self.scale.aim(metrics::VIEWER_OPENING_SCALE, now);
            self.move_to((0.0, 0.0), false);
        }
    }
}
