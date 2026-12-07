use gpui::{
    AnyElement, App, Entity, Focusable, FontWeight, InteractiveElement, IntoElement,
    ParentElement, StatefulInteractiveElement, Styled, div, px,
};
use selixyyap_core::{chat::ChatMember, i18n::tr};
use selixyyap_gpui_kit::{Glyph, Icon, TextInput, color, metrics, theme};

use super::FROM;

const FILTERS: [(Icon, &str, &str); 4] = [
    (Icon::User, "search.from_user", "search.from_hint"),
    (Icon::Hash, "search.in_channel", "search.in_hint"),
    (Icon::Link, "search.has_type", "search.has_hint"),
    (Icon::AtSign, "search.mentions_user", "search.mentions_hint"),
];

pub(super) fn filter_rows(search: &Entity<TextInput>, cx: &App) -> Vec<AnyElement> {
    FILTERS
        .into_iter()
        .enumerate()
        .map(|(index, filter)| filter_row(index, filter, search, cx).into_any_element())
        .collect()
}

fn filter_row(
    index: usize,
    filter: (Icon, &'static str, &'static str),
    search: &Entity<TextInput>,
    cx: &App,
) -> impl IntoElement + use<> {
    let theme = theme(cx);
    let (icon, title, hint) = filter;
    let hint = tr(hint);
    let (token, kind) = hint.split_once(' ').unwrap_or((hint, ""));
    let search = search.clone();
    let hovered = color(theme.hover);
    div()
        .id(("search-filter", index))
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_XS))
        .mt(px(metrics::SPACE_XXS))
        .h(px(metrics::FILTER_ROW_HEIGHT))
        .px(px(metrics::SPACE_XS))
        .rounded(px(metrics::RADIUS_SM))
        .cursor_pointer()
        .hover(move |style| style.bg(hovered))
        .on_click(move |_, window, cx| {
            search.update(cx, |input, cx| input.set_text(&format!("{token} "), cx));
            window.focus(&search.focus_handle(cx));
        })
        .child(
            Glyph::new(icon)
                .size(metrics::ICON_MEDIUM)
                .color(color(theme.secondary)),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .text_size(px(metrics::SMALL_TEXT_SIZE))
                .line_height(px(metrics::SMALL_LINE_HEIGHT))
                .font_weight(FontWeight::MEDIUM)
                .child(div().text_color(color(theme.text)).child(tr(title)))
                .child(
                    div()
                        .flex()
                        .gap(px(metrics::SPACE_XXS))
                        .text_color(color(theme.secondary))
                        .child(div().font_weight(FontWeight::SEMIBOLD).child(token))
                        .child(kind),
                ),
        )
}

pub(super) fn user_row(
    index: usize,
    member: &ChatMember,
    search: &Entity<TextInput>,
    cx: &App,
) -> AnyElement {
    let theme = theme(cx);
    let login = member.username.clone().unwrap_or_else(|| member.name.clone());
    let shown = login.clone();
    let name = member.name.clone();
    let search = search.clone();
    let hovered = color(theme.hover);
    div()
        .id(("search-user", index))
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_XS))
        .mt(px(metrics::SPACE_XXS))
        .h(px(metrics::FILTER_USER_ROW_HEIGHT))
        .px(px(metrics::SPACE_XS))
        .rounded(px(metrics::RADIUS_SM))
        .cursor_pointer()
        .hover(move |style| style.bg(hovered))
        .on_click(move |_, window, cx| {
            search.update(cx, |input, cx| input.set_text(&format!("{FROM}{login} "), cx));
            window.focus(&search.focus_handle(cx));
        })
        .child(
            div()
                .min_w_0()
                .truncate()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(color(theme.text))
                .child(name),
        )
        .child(
            div()
                .min_w_0()
                .truncate()
                .text_size(px(metrics::SMALL_TEXT_SIZE))
                .text_color(color(theme.secondary))
                .child(shown),
        )
        .into_any_element()
}
