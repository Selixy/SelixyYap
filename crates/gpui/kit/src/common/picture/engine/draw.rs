use std::{
    sync::{
        Arc, OnceLock,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

use gpui::{
    App, Bounds, Corners, ElementId, Hitbox, MouseMoveEvent, ObjectFit, Pixels, RenderImage, Window,
};

use super::schedule::schedule;
use crate::common::picture::{
    cadence::played_at,
    rule::{Motion, Play, animations, play_of},
};

static EPOCH: OnceLock<Instant> = OnceLock::new();
static REPORTED: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Copy, Default)]
pub struct Playback {
    pub origin: Option<Instant>,
    pub plays: u32,
}

pub(super) struct Shape {
    pub(super) fit: ObjectFit,
    pub(super) corners: Corners<Pixels>,
    pub(super) playback: Playback,
    pub(super) motion: Option<Motion>,
}

impl Playback {
    fn elapsed(self) -> Duration {
        self.origin
            .unwrap_or_else(|| *EPOCH.get_or_init(Instant::now))
            .elapsed()
    }
}

fn runs(play: Play, hitbox: &Hitbox, window: &mut Window) -> bool {
    let hovered = hitbox.is_hovered(window);
    if play == Play::Hover {
        let hitbox = hitbox.clone();
        window.on_mouse_event(move |_: &MouseMoveEvent, phase, window, _| {
            if phase.bubble() && hitbox.is_hovered(window) != hovered {
                window.refresh();
            }
        });
    }
    match play {
        Play::Free => true,
        Play::Hover => hovered,
        Play::Held => false,
    }
}

pub(super) fn draw(
    id: ElementId,
    image: Arc<RenderImage>,
    shape: Shape,
    (bounds, hitbox): (Bounds<Pixels>, Hitbox),
    (window, cx): (&mut Window, &mut App),
) {
    if !window.content_mask().bounds.intersects(&bounds) {
        return;
    }
    let Shape {
        fit,
        corners,
        playback,
        motion,
    } = shape;
    let play = motion.map_or(Play::Free, |motion| play_of(motion, animations(cx)));
    let moving = image.frame_count() > 1 && runs(play, &hitbox, window);
    let (index, wait) = if moving {
        let elapsed = playback.elapsed();
        let delays = (0..image.frame_count()).map(|frame| Duration::from(image.delay(frame)));
        played_at(delays, elapsed, playback.plays)
    } else {
        (0, Duration::ZERO)
    };
    let target = fit.get_bounds(bounds, image.size(index));
    let radii = corners.clamp_radii_for_quad_size(target.size);
    if let Err(error) = window.paint_image(target, radii, Arc::clone(&image), index, false) {
        if !REPORTED.swap(true, Ordering::Relaxed) {
            tracing::warn!("moving picture frame {index} not painted: {error}");
        }
        if index != 0 {
            window.paint_image(target, radii, image, 0, false).ok();
        }
    }
    if moving && !wait.is_zero() && window.is_window_active() {
        schedule(id, wait, window, cx);
    }
}

pub fn paint_inline(
    id: ElementId,
    image: Arc<RenderImage>,
    placed: (Bounds<Pixels>, Hitbox),
    (window, cx): (&mut Window, &mut App),
) {
    let shape = Shape {
        fit: ObjectFit::Fill,
        corners: Corners::default(),
        playback: Playback::default(),
        motion: Some(Motion::Emoji),
    };
    draw(id, image, shape, placed, (window, cx));
}
