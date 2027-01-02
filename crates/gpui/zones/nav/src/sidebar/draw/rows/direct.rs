use gpui::{
    AnyElement, App, Div, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder, px,
};
use selixyyap_chat::{
    ChatContext,
    people::{
        Avatar, Badge as Mark, BadgeKind, Name, PlateLook, Status, StatusLine, plate, plate_color,
    },
};
use selixyyap_core::{application::Action, network::Network};
use selixyyap_gpui_kit::{Badge, Glyph, Icon, ListItem, Spinner, color, metrics, theme};

use super::Hands;
use selixyyap_look::count_badge;

use crate::{
    common::{dispatch, list_width},
    sidebar::model::Direct,
};

const AVATAR_SIDE: f32 = 32.0;
const PLATE_HEIGHT: f32 = metrics::LIST_ITEM_TALL_HEIGHT;

fn behind(direct: &Direct, chat: &ChatContext, cx: &App) -> Option<Div> {
    let worn = direct.nameplate.as_ref()?;
    let picture = chat.pictures.get(&worn.picture)?;
    let shown = plate(PlateLook {
        picture,
        palette: plate_color(worn, theme(cx).dark),
        group: SharedString::from(format!("dm-row-{}", direct.id)),
        selected: direct.selected,
        account: false,
        dim: 1.,
        radius: metrics::RADIUS_SM,
        size: (
            list_width(cx) - 2. * metrics::SPACE_XS - metrics::BORDER,
            PLATE_HEIGHT,
        ),
        at: (-metrics::SPACE_XS, (AVATAR_SIDE - PLATE_HEIGHT) / 2.),
    });
    if direct.selected {
        return Some(shown);
    }
    let group = SharedString::from(format!("dm-row-{}", direct.id));
    Some(
        shown
            .opacity(0.)
            .group_hover(group, |style| style.opacity(1.)),
    )
}

fn label(direct: &Direct, chat: &ChatContext) -> impl IntoElement {
    let name = match &direct.style {
        Some(style) => Name::new(
            SharedString::from(format!("dm-name-{}", direct.id)),
            direct.name.clone(),
            chat.clone(),
        )
        .style(Some(style.clone()))
        .inherit()
        .line(metrics::NAV_LINE_HEIGHT)
        .effect(direct.selected && direct.nameplate.is_some())
        .hover_group(SharedString::from(format!("dm-row-{}", direct.id)))
        .into_any_element(),
        None => div()
            .min_w_0()
            .truncate()
            .child(direct.name.clone())
            .into_any_element(),
    };
    let tag = direct.tag.clone().map(BadgeKind::Tag);
    let official = direct.official.then_some(BadgeKind::Official);
    div()
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_XXS))
        .child(name)
        .children(
            tag.into_iter()
                .chain(official)
                .map(|kind| Mark::new(kind, chat.clone())),
        )
}

fn close(direct: &Direct, hands: &Hands, cx: &App) -> impl IntoElement {
    let session = hands.session.clone();
    let room = direct.id.clone();
    let group = SharedString::from(format!("dm-row-{}", direct.id));
    div()
        .id(SharedString::from(format!("dm-close-{}", direct.id)))
        .flex_none()
        .invisible()
        .opacity(metrics::LIST_CLOSE_OPACITY)
        .group_hover(group, |style| style.visible())
        .hover(|style| style.opacity(metrics::LIST_CLOSE_HOVER_OPACITY))
        .cursor_pointer()
        .child(
            Glyph::new(Icon::X)
                .size(metrics::ICON_SMALL)
                .color(color(theme(cx).muted)),
        )
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            dispatch(&session, Action::CloseDm(room.clone()), cx);
        })
}

fn marks(direct: &Direct, hands: &Hands, cx: &App) -> impl IntoElement {
    let muted = color(theme(cx).muted);
    let glyph = |icon| Glyph::new(icon).size(metrics::ICON_SMALL).color(muted);
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(metrics::SPACE_XXS))
        .when(direct.call, |marks| marks.child(glyph(Icon::Phone)))
        .child(Badge::new(count_badge(direct.mentions)))
        .child(close(direct, hands, cx))
}

fn status_line(direct: &Direct) -> Option<AnyElement> {
    if direct.typing {
        let dots = Spinner::typing(SharedString::from(format!("dm-typing-{}", direct.id)));
        return Some(
            div()
                .flex()
                .items_center()
                .h(px(metrics::TINY_LINE_HEIGHT))
                .child(dots)
                .into_any_element(),
        );
    }
    if direct.status.is_none() && direct.voice.is_none() {
        return None;
    }
    let line = StatusLine::new(
        SharedString::from(format!("dm-status-{}", direct.id)),
        &direct.activities,
        direct.status.clone(),
    );
    Some(line.voice(direct.voice.clone()).into_any_element())
}

pub(super) fn direct_row(
    direct: &Direct,
    hands: &Hands,
    chat: &ChatContext,
    cx: &App,
) -> AnyElement {
    let avatar = Avatar::new(
        SharedString::from(format!("dm-face-{}", direct.id)),
        direct.name.clone(),
        chat.clone(),
    )
    .size(AVATAR_SIDE)
    .picture(direct.avatar.as_deref())
    .decoration(direct.decoration.as_deref())
    .status(direct.presence.map(Status::from))
    .logo(Some(Network::of(&direct.id)))
    .ground(color(theme(cx).sidebar));
    let (session, view) = (hands.session.clone(), hands.view.clone());
    let (room, menu, near) = (direct.id.clone(), direct.id.clone(), direct.id.clone());
    let watcher = hands.session.clone();
    let item = ListItem::new(SharedString::from(format!("dm-{}", direct.id)))
        .leading(
            div()
                .relative()
                .flex_none()
                .children(behind(direct, chat, cx))
                .child(avatar),
        )
        .label(label(direct, chat))
        .trailing(marks(direct, hands, cx))
        .selected(direct.selected)
        .unread(direct.unread && !direct.muted)
        .muted(direct.muted)
        .on_dwell(move |cx| dispatch(&watcher, Action::PrefetchHistory(near.clone()), cx))
        .on_click(move |_, _, cx| dispatch(&session, Action::SelectRoom(room.clone()), cx))
        .on_context_menu(move |event, _, cx| {
            view.update(cx, |sidebar, cx| {
                sidebar.open_menu(&menu, event.position, cx);
            });
        })
        .gap(px(metrics::SPACE_SM))
        .text_size(px(metrics::TEXT_SIZE))
        .min_h(px(metrics::LIST_ITEM_TALL_HEIGHT));
    let item = match status_line(direct) {
        Some(line) => item.sublabel(line),
        None => item,
    };
    div()
        .group(SharedString::from(format!("dm-row-{}", direct.id)))
        .child(item)
        .into_any_element()
}
