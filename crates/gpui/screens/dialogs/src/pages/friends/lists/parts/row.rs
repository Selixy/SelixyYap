// Les parties communes des lignes : la personne, le bouton rond, le titre de liste et la liste vide.

use gpui::{AnyElement, App, ElementId, Entity, IntoElement, ParentElement, Styled, div, px};
use selixyyap_chat::{
    Surface,
    people::{Avatar, Status},
};
use selixyyap_core::i18n;
use selixyyap_gpui_kit::{
    ButtonSize, Glyph, Icon, IconButton, ListRow, TextInput, color, metrics, plain_theme, theme,
};
use selixyyap_gpui_session::Session;

use crate::common::note;

pub(in crate::pages::friends) struct Face<'a> {
    pub id: ElementId,
    pub name: &'a str,
    pub photo: Option<&'a str>,
    pub decoration: Option<&'a str>,
}

pub(in crate::pages::friends) fn person(
    session: &Entity<Session>,
    face: Face<'_>,
    (status, label): (Option<Status>, impl IntoElement),
    cx: &App,
) -> ListRow {
    let chat = Session::chat(session, Surface::Preview, cx);
    let id = face.id;
    let avatar = Avatar::new(id.clone(), face.name.to_owned(), chat)
        .size(metrics::LIST_ITEM_HEIGHT)
        .picture(face.photo)
        .decoration(face.decoration)
        .status(status);
    ListRow::new(id).leading(avatar).label(label)
}

pub(in crate::pages::friends) fn search(
    filter: Entity<TextInput>,
    focused: bool,
    cx: &App,
) -> impl IntoElement {
    let colors = theme(cx);
    let edge = if focused {
        colors.text
    } else {
        colors.outline_field
    };
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(metrics::SPACE_XXS))
        .h(px(metrics::FIELD_MIN_HEIGHT))
        .mt(px(metrics::SPACE_SM))
        .ml(px(metrics::LIST_SEARCH_MARGIN))
        .mr(px(metrics::SPACE_MD))
        .pl(px(metrics::SPACE_XXS))
        .pr(px(metrics::SPACE_SM))
        .rounded(px(metrics::RADIUS_SM))
        .border_1()
        .border_color(color(edge))
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(metrics::SEARCH_ICON_BOX))
                .child(
                    Glyph::new(Icon::Search)
                        .size(metrics::ICON_SMALL)
                        .color(color(colors.muted)),
                ),
        )
        .child(div().flex_1().child(filter))
}

pub(in crate::pages::friends) fn round(
    id: ElementId,
    icon: Icon,
    label: Option<&'static str>,
    cx: &App,
) -> IconButton {
    let button = IconButton::new(id, icon);
    match label {
        Some(label) => button.tooltip(label),
        None => button,
    }
    .size(ButtonSize::Sm)
    .w(px(metrics::ROUND_ACTION))
    .h(px(metrics::ROUND_ACTION))
    .rounded_full()
    .bg(color(plain_theme(cx).chat))
}

pub(in crate::pages::friends) fn titled(words: &str, count: usize, cx: &App) -> AnyElement {
    div()
        .pt(px(metrics::SPACE_LG))
        .pb(px(metrics::SPACE_MD))
        .ml(px(metrics::LIST_ROW_PADDING))
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .line_height(px(metrics::SMALL_LINE_HEIGHT))
        .font_weight(gpui::FontWeight::MEDIUM)
        .text_color(color(theme(cx).text))
        .child(i18n::fill(words, &[&count]))
        .into_any_element()
}

pub(in crate::pages::friends) fn empty(
    title: &'static str,
    detail: &'static str,
    cx: &App,
) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(metrics::SPACE_XS))
        .py(px(metrics::SPACE_LG))
        .child(title)
        .child(note(detail, cx))
        .into_any_element()
}
