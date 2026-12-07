mod people;
mod rows;

use gpui::{
    AnyElement, App, Entity, Focusable, FontWeight, InteractiveElement, IntoElement,
    ParentElement, Styled, Window, deferred, div, px,
};
use selixyyap_core::{chat::ChatMember, i18n::tr};
use selixyyap_gpui_kit::{
    TextInput, border_subtle, color, floating_surface, metrics, popout_shadow, theme,
};

const FROM: &str = "de:";

fn panel(title: &str, rows: Vec<AnyElement>, cx: &App) -> AnyElement {
    let theme = theme(cx);
    let title = div()
        .flex()
        .items_center()
        .h(px(metrics::FILTERS_HEADING_HEIGHT))
        .px(px(metrics::SPACE_XS))
        .text_size(px(metrics::TIME_TEXT_SIZE))
        .line_height(px(metrics::TINY_LINE_HEIGHT))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(color(theme.secondary))
        .child(title.to_owned());
    let surface = floating_surface(cx)
        .border_color(color(border_subtle(cx)))
        .shadow(vec![popout_shadow()])
        .occlude()
        .absolute()
        .top(px(metrics::FILTERS_TOP))
        .right(px(metrics::FILTERS_RIGHT))
        .w(px(metrics::FILTERS_WIDTH))
        .px(px(metrics::SPACE_XS))
        .py(px(metrics::SPACE_SM))
        .child(title)
        .children(rows);
    deferred(surface).into_any_element()
}

pub(super) fn filters(
    search: &Entity<TextInput>,
    people: Option<&[ChatMember]>,
    window: &Window,
    cx: &App,
) -> Option<AnyElement> {
    if !search.focus_handle(cx).is_focused(window) {
        return None;
    }
    let text = search.read(cx).text();
    if text.is_empty() {
        return Some(panel(
            tr("search.filters"),
            rows::filter_rows(search, cx),
            cx,
        ));
    }
    let query = people::from_query(text)?;
    let members = people?;
    Some(panel(
        tr("search.from_users"),
        people::user_rows(members, query, search, cx),
        cx,
    ))
}
