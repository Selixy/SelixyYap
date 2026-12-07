use std::rc::Rc;

use gpui::{Bounds, IntoElement, Pixels, Styled, Window, canvas, fill, point, px, size};

use super::Placed;
use crate::{flow::highlight, inline::Pill};
use selixyyap_gpui_kit::{found_color, metrics, selection_color};

pub(crate) fn pill_over(area: Bounds<Pixels>, pill: Pill, window: &mut Window) {
    let bounds = Bounds {
        origin: point(
            area.origin.x - px(pill.pad_x),
            area.origin.y - px(pill.pad_y),
        ),
        size: size(
            area.size.width + px(2.0 * pill.pad_x),
            area.size.height + px(2.0 * pill.pad_y),
        ),
    };
    let mut quad = fill(bounds, pill.color).corner_radii(px(pill.radius));
    if let Some(edge) = pill.edge {
        quad = quad.border_widths(px(metrics::BORDER)).border_color(edge);
    }
    window.paint_quad(quad);
}

pub(crate) fn under(placed: Rc<Placed>) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |_, (), window, cx| {
            for span in &placed.spans {
                let Some(pill) = span.pill.filter(|pill| !pill.cover) else {
                    continue;
                };
                for slot in placed.slots(span.range.clone()) {
                    pill_over(slot.content(), pill, window);
                }
            }
            for range in &placed.found {
                for slot in placed.slots(range.clone()) {
                    window.paint_quad(fill(slot.row, found_color()));
                }
            }
            highlight(&placed, selection_color(cx), window);
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}
