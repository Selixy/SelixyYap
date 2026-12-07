use gpui::{
    AnyElement, InteractiveElement, IntoElement, ObjectFit, ParentElement,
    StatefulInteractiveElement, Styled, StyledImage, div, img, px,
};
use selixyyap_gpui_kit::{
    BOOST_INK, BOOST_PAGE_FILM, Glyph, Icon, fetched_file, metrics, rgb_color,
};

use crate::common::Ui;

const VIDEO: &str = "https://cdn.discordapp.com/assets/content/\
    aedb1f458fe4c95624bfe88e0486722d0b6ccc8dfcf0e9878f04d8431252be44.webm";

pub(crate) fn video(ui: Ui<'_>) -> AnyElement {
    let poster = fetched_file(ui.cx, "illustrations", "boost-video").map(|file| {
        img(file)
            .absolute()
            .size_full()
            .rounded(px(metrics::RADIUS_LG))
            .object_fit(ObjectFit::Cover)
    });
    let veil = div()
        .absolute()
        .size_full()
        .rounded(px(metrics::RADIUS_LG))
        .bg(rgb_color(BOOST_PAGE_FILM).opacity(metrics::BOOST_PAGE_VEIL));
    let play = div()
        .flex()
        .items_center()
        .justify_center()
        .size(px(metrics::BOOST_PAGE_PLAY))
        .rounded_full()
        .bg(rgb_color(BOOST_INK))
        .child(
            Glyph::new(Icon::Play)
                .size(metrics::BOOST_PAGE_PLAY / 2.0)
                .color(rgb_color(BOOST_PAGE_FILM)),
        );
    div()
        .pt(px(metrics::BOOST_PAGE_VIDEO_TOP))
        .child(
            div()
                .id("boost-learn-video")
                .relative()
                .flex()
                .items_center()
                .justify_center()
                .w(px(metrics::BOOST_PAGE_COLUMN))
                .h(px(metrics::BOOST_PAGE_VIDEO_HEIGHT))
                .rounded(px(metrics::RADIUS_LG))
                .bg(rgb_color(BOOST_PAGE_FILM))
                .cursor_pointer()
                .on_click(|_, _, cx| cx.open_url(VIDEO))
                .children(poster)
                .child(veil)
                .child(play.relative()),
        )
        .into_any_element()
}
