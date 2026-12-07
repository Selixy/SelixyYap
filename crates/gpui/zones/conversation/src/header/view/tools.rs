use gpui::{
    AnyElement, App, Context, Corners, IntoElement, ParentElement, Styled, Window, div, point, px,
};
use selixyyap_chat::ChatEvent;
use selixyyap_core::{application::Action, i18n::tr};
use selixyyap_gpui_kit::{ButtonSize, Glyph, Icon, IconButton, color, input_ground, metrics, theme};

use super::{
    corner::{cornered, popout_shift},
    filters::filters,
};
use crate::{
    conversation::common::sends,
    header::{Facts, Header},
};

const SEARCH_WIDTH: f32 = 244.0;

fn bell(header: &Header, room: &str, cx: &App) -> AnyElement {
    let muted = header
        .session
        .read(cx)
        .app()
        .notifications(room)
        .is_some_and(|known| known.muted);
    let tip = if muted {
        tr("header.notification_settings_muted")
    } else {
        tr("common.notification_settings")
    };
    let (context, room) = (header.context.clone(), room.to_owned());
    let corner = header.bell.clone();
    let drop = px((metrics::HEADER_HEIGHT - metrics::BUTTON_SM) / 2.0);
    let button = IconButton::new(
        "header-bell",
        if muted { Icon::BellOff } else { Icon::Bell },
    )
        .size(ButtonSize::Sm)
        .plain()
        .tooltip(tip)
        .on_click(move |_, window, cx| {
            let event = ChatEvent::BellMenu {
                room: room.clone(),
                position: corner.get(),
            };
            context.emit(&event, window, cx);
        });
    cornered(button, header.bell.clone(), point(px(0.0), drop))
}

fn pins(header: &Header, open: bool) -> IconButton {
    IconButton::new("header-pins", Icon::Pin)
        .size(ButtonSize::Sm)
        .plain()
        .selected(open)
        .tooltip(tr("header.pinned_messages"))
        .on_click(sends(&header.session, move || Action::ShowPins(!open)))
}

fn threads(header: &Header, open: bool) -> IconButton {
    IconButton::new("header-threads", Icon::Thread)
        .size(ButtonSize::Sm)
        .plain()
        .selected(open)
        .tooltip(tr("common.threads"))
        .on_click(sends(&header.session, move || Action::ShowThreads(!open)))
}

fn profile(header: &Header, open: bool) -> IconButton {
    let tip = if open {
        tr("header.hide_profile")
    } else {
        tr("header.show_profile")
    };
    IconButton::new("header-profile", Icon::User)
        .size(ButtonSize::Sm)
        .plain()
        .selected(open)
        .tooltip(tip)
        .on_click(sends(&header.session, move || {
            Action::ShowProfilePanel(!open)
        }))
}

fn members(header: &Header, cx: &mut Context<'_, Header>) -> IconButton {
    let shown = header.members_shown;
    let tip = if shown {
        tr("header.hide_member_list")
    } else {
        tr("header.show_member_list")
    };
    let toggle = cx.listener(|header, _, _, cx| header.toggle_members(cx));
    IconButton::new("header-members", Icon::Users)
        .size(ButtonSize::Sm)
        .plain()
        .selected(shown)
        .tooltip(tip)
        .on_click(toggle)
}

fn search(
    header: &Header,
    facts: &Facts,
    window: &Window,
    cx: &mut Context<'_, Header>,
) -> impl IntoElement + use<> {
    let theme = theme(cx);
    let typed = !header.search.read(cx).text().is_empty();
    let tail = if typed {
        let clear = cx.listener(|header, _, _, cx| header.clear_search(cx));
        IconButton::new("header-search-clear", Icon::X)
            .size(ButtonSize::Xs)
            .plain()
            .tooltip(tr("search.clear_search"))
            .on_click(clear)
            .into_any_element()
    } else {
        Glyph::new(Icon::Search)
            .size(metrics::ICON_SMALL)
            .color(color(theme.muted))
            .into_any_element()
    };
    input_ground(cx, Corners::all(px(metrics::RADIUS_SM)))
        .relative()
        .flex()
        .items_center()
        .w(px(SEARCH_WIDTH))
        .h(px(metrics::BUTTON_SM))
        .ml(px(metrics::SPACE_XXS))
        .px(px(metrics::SPACE_XS))
        .gap(px(metrics::SPACE_XXS))
        .rounded(px(metrics::RADIUS_SM))
        .border_1()
        .border_color(color(theme.outline_field))
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .line_height(px(metrics::SMALL_LINE_HEIGHT))
        .child(div().flex_1().min_w_0().child(header.search.clone()))
        .child(tail)
        .children(filters(
            &header.search,
            facts.people.as_deref().map(Vec::as_slice),
            window,
            cx,
        ))
}

pub(super) fn tools(
    header: &Header,
    facts: &Facts,
    window: &Window,
    cx: &mut Context<'_, Header>,
) -> Vec<AnyElement> {
    let mut tools = Vec::new();
    if let Some(open) = facts.threads {
        let corner = header.anchors.threads.clone();
        tools.push(cornered(threads(header, open), corner, popout_shift()));
    }
    if facts.bell {
        tools.push(bell(header, &facts.room, cx));
    }
    if let Some(open) = facts.pins {
        let corner = header.anchors.pins.clone();
        tools.push(cornered(pins(header, open), corner, popout_shift()));
    }
    if let Some(open) = facts.profile {
        tools.push(profile(header, open).into_any_element());
    }
    if facts.members {
        tools.push(members(header, cx).into_any_element());
    }
    if facts.search.is_some() {
        tools.push(search(header, facts, window, cx).into_any_element());
    }
    tools
}
