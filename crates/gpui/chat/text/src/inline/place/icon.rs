use gpui::{App, Bounds, Hsla, Pixels, TransformationMatrix, Window, point, px, size};
use selixyyap_gpui_constants::Icon;
use selixyyap_gpui_kit::metrics;
use selixyyap_markdown::PlaceIcon;

#[derive(Clone, Copy)]
struct Room {
    side: f32,
    before: f32,
    after: f32,
}

fn room(icon: PlaceIcon, text_size: f32) -> Room {
    match icon {
        PlaceIcon::Chevron => Room {
            side: text_size * metrics::MENTION_CHEVRON_SCALE,
            before: metrics::MENTION_CHEVRON_BEFORE,
            after: metrics::MENTION_CHEVRON_AFTER,
        },
        PlaceIcon::Channel | PlaceIcon::Message => Room {
            side: text_size,
            before: 0.0,
            after: metrics::MENTION_ICON_GAP,
        },
    }
}

pub(crate) fn place_width(icon: PlaceIcon, text_size: f32) -> f32 {
    let room = room(icon, text_size);
    room.before + room.side + room.after
}

pub(crate) fn paint_place(
    icon: PlaceIcon,
    text_size: f32,
    ink: Hsla,
    (left, middle, baseline): (Pixels, Pixels, Pixels),
    window: &mut Window,
    cx: &App,
) {
    let room = room(icon, text_size);
    let side = px(room.side);
    let top = match icon {
        PlaceIcon::Chevron => baseline - px(metrics::MENTION_CHEVRON_LIFT) - side,
        PlaceIcon::Channel | PlaceIcon::Message => middle - side / 2.0,
    };
    let glyph = match icon {
        PlaceIcon::Channel => Icon::Hash,
        PlaceIcon::Chevron => Icon::ChevronRight,
        PlaceIcon::Message => Icon::MessageCircle,
    };
    let bounds = Bounds {
        origin: point(left + px(room.before), top),
        size: size(side, side),
    };
    window
        .paint_svg(
            bounds,
            glyph.path().into(),
            TransformationMatrix::unit(),
            ink,
            cx,
        )
        .ok();
}
