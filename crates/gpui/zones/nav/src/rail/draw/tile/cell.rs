use gpui::{
    AnyElement, App, Div, ElementId, InteractiveElement, ParentElement, SharedString, Stateful,
    Styled, div, prelude::FluentBuilder, px,
};
use selixyyap_gpui_kit::{Badge, SideTip, color, metrics, side_tip, theme};
use selixyyap_nav::Marks;

use selixyyap_look::count_badge;

const POINTED_PILL: f32 = 20.0;
const BADGE_OVERHANG: f32 = -4.0;

pub(super) struct Cell {
    pub(super) id: SharedString,
    pub(super) tip: SharedString,
    pub(super) rows: Vec<AnyElement>,
    pub(super) side: f32,
    pub(super) inset: f32,
    pub(super) marks: Marks,
    pub(super) face: AnyElement,
    pub(super) hovered: bool,
    pub(super) points: bool,
}

fn pill(marks: &Marks, pointed: bool, (side, inset): (f32, f32), cx: &App) -> Div {
    let height = if marks.selected {
        metrics::RAIL_ICON
    } else if pointed {
        POINTED_PILL
    } else if marks.unread {
        metrics::UNREAD_PILL_HEIGHT
    } else {
        0.0
    };
    div()
        .absolute()
        .left_0()
        .top(px(inset + (side - height) / 2.0))
        .w(px(metrics::UNREAD_PILL_WIDTH))
        .h(px(height))
        .rounded_r(px(metrics::UNREAD_PILL_WIDTH))
        .bg(color(theme(cx).text))
}

pub(super) fn cell(cell: Cell, cx: &App) -> Stateful<Div> {
    let gap = if cell.inset > 0.0 {
        2.0 * cell.inset
    } else {
        metrics::SPACE_XS
    };
    let row = cell.side + gap;
    let badge = div()
        .absolute()
        .right(px(BADGE_OVERHANG))
        .bottom(px(BADGE_OVERHANG))
        .child(Badge::new(count_badge(cell.marks.mentions)).ring(color(theme(cx).sidebar)));
    div()
        .id(ElementId::Name(cell.id.clone()))
        .relative()
        .flex()
        .justify_center()
        .items_start()
        .w_full()
        .h(px(row))
        .cursor_pointer()
        .child(pill(
            &cell.marks,
            cell.hovered && cell.points,
            (cell.side, cell.inset),
            cx,
        ))
        .when(cell.hovered, |row| {
            row.child(side_tip(
                SideTip {
                    label: cell.tip,
                    rows: cell.rows,
                    left: (metrics::RAIL_WIDTH + cell.side) / 2.0 + metrics::SIDE_TOOLTIP_GAP,
                    middle: cell.inset + cell.side / 2.0,
                },
                cx,
            ))
        })
        .child(
            div()
                .relative()
                .mt(px(cell.inset))
                .size(px(cell.side))
                .child(cell.face)
                .when(cell.marks.mentions > 0, |face| face.child(badge)),
        )
}
