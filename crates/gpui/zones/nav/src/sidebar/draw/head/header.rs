use std::{cell::Cell, rc::Rc};

use gpui::{
    AnyElement, App, Bounds, Entity, Hsla, InteractiveElement, IntoElement, ParentElement, Pixels,
    StatefulInteractiveElement, Styled, canvas, div, prelude::FluentBuilder, px,
};
use selixyyap_core::{application::Action, i18n::tr};
use selixyyap_gpui_kit::{
    Button, ButtonKind, ButtonSize, Glyph, HeaderBar, Icon, IconButton, Level, color, metrics,
    notice_shown, theme,
};
use selixyyap_gpui_session::Session;

use crate::{common::dispatch, sidebar::Sidebar};

const HEADER_ID: &str = "sidebar-header";

fn search(session: &Entity<Session>, outline: Hsla) -> impl IntoElement + use<> {
    let session = session.clone();
    div()
        .id(HEADER_ID)
        .flex()
        .flex_none()
        .items_center()
        .w_full()
        .h(px(metrics::HEADER_HEIGHT))
        .px(px(metrics::SPACE_XS))
        .border_b_1()
        .border_color(outline)
        .child(
            Button::new("dm-search", tr("sidebar.top.find_a_conversation"))
                .kind(ButtonKind::Secondary)
                .size(ButtonSize::Sm)
                .w_full()
                .on_click(move |_, _, cx| dispatch(&session, Action::ToggleSwitcher, cx)),
        )
}

pub(crate) fn header(
    session: &Entity<Session>,
    server: Option<&str>,
    view: &Entity<Sidebar>,
    bounds: &Rc<Cell<Bounds<Pixels>>>,
    cx: &App,
) -> AnyElement {
    let colors = theme(cx);
    let (hover, outline) = (color(colors.row_hover), color(colors.outline));
    let corner = if notice_shown(cx) {
        px(0.0)
    } else {
        px(metrics::RADIUS_MD - metrics::BORDER)
    };
    let state = session.read(cx).state();
    let found = server.and_then(|id| state.servers.iter().find(|known| known.id == id));
    let Some(server) = found else {
        return search(session, outline).into_any_element();
    };
    let chevron = Glyph::new(Icon::ChevronDown)
        .size(metrics::ICON_SMALL)
        .color(color(colors.text));
    let (session, invited) = (session.clone(), server.id.clone());
    let invite = IconButton::new("sidebar-invite", Icon::UserPlus)
        .size(ButtonSize::Sm)
        .plain()
        .tooltip(tr("place_menus.invite_to_server"))
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            dispatch(&session, Action::OpenInvite(invited.clone()), cx);
        });
    let name = div()
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_XXS))
        .child(div().truncate().child(server.name.clone()))
        .child(chevron);
    let bar = HeaderBar::new()
        .level(Level::High)
        .title(name)
        .when(server.verified, |bar| bar.icon(Icon::Verified))
        .tool(invite)
        .pr(px(metrics::SPACE_XS))
        .border_color(outline);
    let (view, place) = (view.clone(), server.id.clone());
    let bounds = bounds.clone();
    let measure = canvas(move |bar, _, _| bounds.set(bar), |_, _, _, _| {})
        .absolute()
        .size_full();
    div()
        .id(HEADER_ID)
        .flex_none()
        .cursor_pointer()
        .rounded_tl(corner)
        .hover(move |style| style.bg(hover))
        .relative()
        .child(measure)
        .child(bar)
        .on_click(move |_, _, cx| {
            view.update(cx, |sidebar, cx| {
                sidebar.open_header_menu(&place, cx);
            });
        })
        .into_any_element()
}
