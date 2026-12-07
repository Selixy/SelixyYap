use gpui::{Bounds, Pixels, point, px, size};

use super::ScrollSource;
use crate::{Scrollbar, metrics};

pub(super) struct Thumb {
    pub(super) hit: Bounds<Pixels>,
    pub(super) shown: Bounds<Pixels>,
}

pub(super) fn track(kind: Scrollbar, area: Bounds<Pixels>) -> Bounds<Pixels> {
    let width = px(match kind {
        Scrollbar::Auto | Scrollbar::AutoThemed | Scrollbar::AutoFade => {
            metrics::SCROLLBAR_AUTO_WIDTH
        }
        _ => metrics::SCROLLBAR_WIDTH,
    });
    Bounds::new(
        point(area.right() - width, area.top()),
        size(width, area.size.height),
    )
}

pub(super) fn thumb(
    kind: Scrollbar,
    source: &ScrollSource,
    track: Bounds<Pixels>,
) -> Option<Thumb> {
    let hidden = source.hidden();
    let length = track.size.height;
    if hidden <= px(0.) || length <= px(0.) {
        return None;
    }
    let height = (length * (length / (length + hidden)))
        .max(px(metrics::SCROLLBAR_MIN_THUMB))
        .min(length);
    let travelled = (source.travelled() / hidden).clamp(0., 1.);
    let top = track.top() + (length - height) * travelled;
    let hit = Bounds::new(point(track.left(), top), size(track.size.width, height));
    let inset = px(match kind {
        Scrollbar::Auto | Scrollbar::AutoThemed | Scrollbar::AutoFade => {
            metrics::SCROLLBAR_AUTO_INSET
        }
        _ => metrics::SCROLLBAR_INSET,
    });
    let shown = hit.inset(inset);
    Some(Thumb { hit, shown })
}
