use gpui::{
    AnyElement, App, Div, ElementId, InteractiveElement, ParentElement, SharedString, Stateful,
    Styled, div, prelude::FluentBuilder, px,
};
use selixyyap_gpui_kit::{Badge, SideTip, color, metrics, side_tip, theme};
use selixyyap_nav::Marks;

use selixyyap_look::count_badge;

const POINTED_PILL: f32 = 20.0;
const BADGE_OVERHANG: f32 = -4.0;
const TIP_LEFT: f32 = 68.0;

pub(super) struct Cell {
    pub(super) id: SharedString,
    pub(super) tip: SharedString,
    pub(super) side: f32,
    pub(super) inset: f32,
    pub(super) marks: Marks,
    pub(super) face: AnyElement,
    pub(super) hovered: bool,
}

fn pill(group: SharedString, marks: &Marks, (side, inset): (f32, f32), cx: &App) -> Div {
    let height = if marks.selected {
        metrics::RAIL_ICON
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
        .when(!marks.selected, |pill| {
            pill.group_hover(group, move |style| {
                style
                    .h(px(POINTED_PILL))
                    .top(px(inset + (side - POINTED_PILL) / 2.0))
            })
        })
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
        .group(cell.id.clone())
        .relative()
        .flex()
        .justify_center()
        .items_start()
        .w_full()
        .h(px(row))
        .cursor_pointer()
        .child(pill(
            cell.id.clone(),
            &cell.marks,
            (cell.side, cell.inset),
            cx,
        ))
        .when(cell.hovered, |row| {
            row.child(side_tip(
                SideTip {
                    label: cell.tip,
                    left: TIP_LEFT,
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
