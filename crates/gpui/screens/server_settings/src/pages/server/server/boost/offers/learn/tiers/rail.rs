use gpui::{Div, ParentElement, Styled, div, img, px};
use selixyyap_gpui_kit::{BOOST_PAGE_RAIL, fetched_file, metrics, rgb_color};

use super::{Rail, Tier};
use crate::common::Ui;

fn track(shape: Rail) -> Div {
    let track = div()
        .absolute()
        .top(px(metrics::BOOST_TIER_RAIL_TOP))
        .left_0()
        .right_0()
        .h(px(metrics::SPACE_XS))
        .bg(rgb_color(BOOST_PAGE_RAIL));
    match shape {
        Rail::Start => track
            .left(px(metrics::BOOST_TIER_RAIL_START))
            .rounded_l_full(),
        Rail::Middle => track,
        Rail::End => track.right(px(metrics::SPACE_LG)).rounded_r_full(),
    }
}

pub(super) fn rail(ui: Ui<'_>, tier: &Tier) -> Div {
    let gem = fetched_file(ui.cx, "illustrations", tier.art)
        .map(|file| img(file).size(px(metrics::ICON)));
    div()
        .relative()
        .h(px(metrics::BOOST_TIER_HEAD))
        .child(track(tier.rail))
        .child(
            div()
                .absolute()
                .top(px(metrics::SPACE_LG))
                .left(px(metrics::SPACE_LG))
                .flex()
                .items_center()
                .justify_center()
                .size(px(metrics::BOOST_TIER_GEM))
                .rounded_full()
                .border(px(metrics::BOOST_TIER_RING))
                .border_color(rgb_color(tier.ring))
                .bg(rgb_color(BOOST_PAGE_RAIL))
                .children(gem),
        )
}
