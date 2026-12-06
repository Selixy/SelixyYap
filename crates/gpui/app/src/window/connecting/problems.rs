use std::time::Duration;

use gpui::{
    Animation, AnimationExt, App, ElementId, FontWeight, InteractiveElement, IntoElement,
    ParentElement, SharedString, StatefulInteractiveElement, Styled, div, ease_out_quint, px,
};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{Glyph, Icon, color, metrics, strong_text, theme};

const SUPPORT: &str = "https://twitter.com/discord_support";
const STATUS: &str = "https://discordstatus.com";
const SLIDE: Duration = Duration::from_millis(200);

pub(super) fn problems(cx: &App) -> impl IntoElement {
    let colors = theme(cx);
    let words = div()
        .mb(px(metrics::SPACE_XS))
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .text_color(color(colors.text))
        .child(tr("connecting.connection_problems_let_us_know"));
    let links = div()
        .flex()
        .gap(px(metrics::CONNECTING_LINK_GAP))
        .child(link(
            "connecting-support",
            Icon::XNeutral,
            "connecting.tweet_us",
            SUPPORT,
            cx,
        ))
        .child(link(
            "connecting-status",
            Icon::ServerStatus,
            "connecting.server_status",
            STATUS,
            cx,
        ));
    div()
        .absolute()
        .left_0()
        .right_0()
        .flex()
        .flex_col()
        .items_center()
        .pb(px(metrics::CONNECTING_PROBLEMS_BOTTOM))
        .text_color(color(strong_text(cx)))
        .child(words)
        .child(links)
        .with_animation(
            "connecting-problems",
            Animation::new(SLIDE).with_easing(ease_out_quint()),
            |bar, done| bar.bottom(px((done - 1.0) * metrics::CONNECTING_PROBLEMS_HEIGHT)),
        )
}

fn link(
    id: &'static str,
    icon: Icon,
    key: &'static str,
    page: &'static str,
    cx: &App,
) -> impl IntoElement {
    let ink = color(theme(cx).link);
    div()
        .id(ElementId::Name(SharedString::new_static(id)))
        .flex()
        .items_center()
        .cursor_pointer()
        .text_size(px(metrics::TEXT_SIZE))
        .line_height(px(metrics::TINY_LINE_HEIGHT))
        .font_weight(FontWeight::MEDIUM)
        .text_color(ink)
        .hover(|link| link.opacity(0.8))
        .on_click(move |_, _, cx| cx.open_url(page))
        .child(
            div()
                .mr(px(metrics::SPACE_XXS))
                .child(Glyph::new(icon).size(metrics::ICON_SMALL).color(ink)),
        )
        .child(tr(key))
}
