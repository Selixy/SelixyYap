use std::time::{Duration, Instant};

use gpui::{Pixels, Point};
use selixyyap_gpui_kit::metrics;
use selixyyap_side::{Fade, Spring};

const SCALE_PRECISION: f32 = 0.001;
const OFFSET_PRECISION: f32 = 0.5;
const CHROME_DELAY: Duration = Duration::from_millis(50);

pub struct Frame {
    pub scale: f32,
    pub offset: (f32, f32),
    pub opacity: f32,
    pub chrome: f32,
    pub pinned: f32,
    pub moving: bool,
}

pub struct Zoom {
    pub zoomed: bool,
    pub closing: bool,
    pub still: bool,
    pub(super) scale: Spring,
    pub(super) x: Spring,
    pub(super) y: Spring,
    pub(super) opacity: Spring,
    pub(super) chrome: Fade,
    pub(super) pinned: Fade,
    pub(super) press: Option<(Point<Pixels>, Point<Pixels>)>,
}

impl Zoom {
    pub fn closed(still: bool) -> Self {
        let now = Instant::now();
        let scale = if still {
            1.0
        } else {
            metrics::VIEWER_OPENING_SCALE
        };
        Self {
            zoomed: false,
            closing: false,
            still,
            scale: Spring::new(scale, SCALE_PRECISION, now),
            x: Spring::new(0.0, OFFSET_PRECISION, now),
            y: Spring::new(0.0, OFFSET_PRECISION, now),
            opacity: Spring::new(0.0, SCALE_PRECISION, now),
            chrome: Fade::new(0.0, now),
            pinned: Fade::new(0.0, now),
            press: None,
        }
    }

    pub fn open(still: bool) -> Self {
        let mut zoom = Self::closed(still);
        let now = Instant::now();
        zoom.scale.aim(1.0, now);
        if still {
            zoom.opacity.jump(1.0);
        } else {
            zoom.opacity.aim(1.0, now);
        }
        zoom.chrome.aim(1.0, now, CHROME_DELAY);
        zoom.pinned.aim(1.0, now, CHROME_DELAY);
        zoom
    }

    pub fn frame(&self) -> Frame {
        let now = Instant::now();
        let settled = [self.scale, self.x, self.y, self.opacity]
            .iter()
            .all(|spring| spring.settled(now));
        Frame {
            scale: self.scale.at(now).0,
            offset: (self.x.at(now).0, self.y.at(now).0),
            opacity: self.opacity.at(now).0.clamp(0.0, 1.0),
            chrome: self.chrome.value(now),
            pinned: self.pinned.value(now),
            moving: !settled || !self.chrome.settled(now) || !self.pinned.settled(now),
        }
    }
}
