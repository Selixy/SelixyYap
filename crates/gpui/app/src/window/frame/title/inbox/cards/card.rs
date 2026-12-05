use gpui::{
    AnyElement, App, ClickEvent, Div, ElementId, FontWeight, InteractiveElement, IntoElement,
    ParentElement, SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};
use selixyyap_chat::{ChatContext, people::Avatar};
use selixyyap_core::{application::AppState, chat::ChatRoom};
use selixyyap_gpui_kit::{Glyph, Icon, IconButton, border_subtle, card_rest, color, metrics, theme};
use selixyyap_gpui_nav::server_icon;

pub(super) struct Head<'a> {
    pub(super) id: ElementId,
    pub(super) room: &'a str,
    pub(super) open: Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>,
    pub(super) buttons: Vec<IconButton>,
}

fn picture(
    state: &AppState,
    room: Option<&ChatRoom>,
    id: ElementId,
    chat: &ChatContext,
    cx: &App,
) -> AnyElement {
    let side = metrics::ACCOUNT_AVATAR;
    if let Some(server) = room.and_then(|room| state.room_server(&room.id)) {
        let icon = server.icon.as_deref();
        return server_icon(icon, &server.name, side, metrics::RADIUS_SM, chat, cx);
    }
    let name = room.map(|room| room.name.clone()).unwrap_or_default();
    let face = room.and_then(|room| room.avatar.as_deref());
    Avatar::new(ElementId::NamedChild(Box::new(id), "face".into()), name, chat.clone())
        .size(side)
        .picture(face)
        .into_any_element()
}

fn names(state: &AppState, room: Option<&ChatRoom>, cx: &App) -> Div {
    let colors = theme(cx);
    let server = room.and_then(|room| state.room_server(&room.id));
    let mut place = server.map(|server| server.name.clone()).unwrap_or_default();
    if let Some(room) = room.filter(|room| server.is_some() && !room.category.is_empty()) {
        place = format!("{place} › {}", room.category);
    }
    let hash = server.is_some().then(|| {
        Glyph::new(Icon::Hash)
            .size(metrics::ICON_SMALL)
            .color(color(colors.secondary))
    });
    let name = room.map(|room| room.name.clone()).unwrap_or_default();
    let title = div()
        .flex()
        .items_center()
        .text_size(px(metrics::TEXT_SIZE))
        .line_height(px(metrics::NAV_LINE_HEIGHT))
        .font_weight(FontWeight::SEMIBOLD)
        .children(hash)
        .child(div().truncate().child(SharedString::from(name)));
    let place = (!place.is_empty()).then(|| {
        div()
            .truncate()
            .text_size(px(metrics::TIME_TEXT_SIZE))
            .line_height(px(metrics::TINY_LINE_HEIGHT))
            .child(SharedString::from(place))
    });
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .text_color(color(colors.text))
        .child(title)
        .children(place)
}

pub(super) fn head(state: &AppState, head: Head<'_>, chat: &ChatContext, cx: &App) -> AnyElement {
    let room = state.rooms.iter().find(|known| known.id == head.room);
    let room = room.map(|room| room.as_ref());
    let open = head.open;
    let chevron = Glyph::new(Icon::ChevronRight)
        .size(metrics::SPACE_SM)
        .color(color(theme(cx).secondary));
    let face = head.id.clone();
    let names = names(state, room, cx)
        .id(head.id)
        .cursor_pointer()
        .on_click(move |event, window, cx| open(event, window, cx));
    div()
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_XS))
        .p(px(metrics::SPACE_SM))
        .child(picture(state, room, face, chat, cx))
        .child(chevron)
        .child(names)
        .child(div().flex().gap(px(metrics::SPACE_XS)).children(head.buttons))
        .into_any_element()
}

pub(super) fn card(cx: &App) -> Div {
    div()
        .flex()
        .flex_col()
        .flex_none()
        .overflow_hidden()
        .rounded(px(metrics::RADIUS_MD))
        .border(px(metrics::BORDER))
        .border_color(color(border_subtle(cx)))
        .bg(color(card_rest(cx)))
}
