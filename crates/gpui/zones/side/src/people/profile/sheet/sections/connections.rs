use gpui::{
    AnyElement, App, Div, ElementId, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, img, px, white,
};
use selixyyap_core::{chat::ProfileConnection, i18n::tr};
use selixyyap_gpui_kit::{
    Glyph, Icon, border_subtle, color, fetched_file, hover_rule, metrics, theme,
};

use super::titled;

const LINK: &str = "profile-connection-link";

fn badge(kind: &str, cx: &App) -> Div {
    let picture = fetched_file(cx, "connections", kind);
    let tile = div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(metrics::PROFILE_CONNECTION_TILE))
        .rounded(px(metrics::RADIUS_SM))
        .border_1()
        .border_color(color(border_subtle(cx)));
    match picture {
        Some(path) => tile
            .bg(white())
            .child(img(path).size(px(metrics::PROFILE_CONNECTION_ICON))),
        None => tile.child(Glyph::new(Icon::Link).size(metrics::PROFILE_CONNECTION_ICON)),
    }
}

fn row(index: usize, connection: &ProfileConnection, cx: &App) -> AnyElement {
    let name = div()
        .flex()
        .items_center()
        .min_w_0()
        .gap(px(metrics::PROFILE_CONNECTION_LINK_GAP))
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .line_height(px(metrics::SMALL_LINE_HEIGHT));
    let label = div().relative().truncate().child(connection.name.clone());
    let name = match connection.url.clone() {
        Some(url) => name
            .child(label.child(hover_rule(LINK, color(theme(cx).text))))
            .child(Glyph::new(Icon::ArrowUpRight).size(metrics::PROFILE_CONNECTION_LINK))
            .id(ElementId::from(("profile-connection", index)))
            .group(LINK)
            .cursor_pointer()
            .on_click(move |_, _, cx| cx.open_url(&url))
            .into_any_element(),
        None => name.child(label).into_any_element(),
    };
    div()
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_XS))
        .child(badge(&connection.kind, cx))
        .child(name)
        .into_any_element()
}

pub fn connections(list: &[ProfileConnection], cx: &App) -> Option<Div> {
    if list.is_empty() {
        return None;
    }
    let rows: Vec<AnyElement> = list
        .iter()
        .enumerate()
        .map(|(index, connection)| row(index, connection, cx))
        .collect();
    Some(
        titled(tr("common.connections"), true, cx).child(
            div()
                .flex()
                .flex_col()
                .mt(px(metrics::SPACE_XXS))
                .gap(px(metrics::SPACE_MD))
                .children(rows),
        ),
    )
}
