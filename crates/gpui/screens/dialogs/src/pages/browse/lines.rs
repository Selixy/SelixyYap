use gpui::{
    AnyElement, App, ElementId, Entity, IntoElement, ParentElement, SharedString, Styled, div, px,
};
use selixyyap_core::{
    application::{Action, BrowsedChannel, BrowsedKind},
    i18n::tr,
};
use selixyyap_dialogs::{BROWSE_LOCKED, BrowseLine, browse_open_label};
use selixyyap_gpui_kit::{Button, ButtonKind, ButtonSize, Glyph, Icon, ListItem, Switch, metrics};
use selixyyap_gpui_session::Session;

use crate::common::{heading, send_on_click, send_on_toggle};

fn follow(session: &Entity<Session>, index: usize, channel: &BrowsedChannel) -> Switch {
    let room = channel.id.clone();
    let follow = !channel.followed;
    let toggled = send_on_toggle(session, move || Action::BrowseFollow {
        room: room.clone(),
        follow,
    });
    Switch::new(ElementId::from(("browse-follow", index)), channel.followed).on_toggle(toggled)
}

fn category(
    session: &Entity<Session>,
    index: usize,
    channel: &BrowsedChannel,
    cx: &App,
) -> AnyElement {
    let words = heading(channel.name.clone(), cx).flex_1().truncate();
    div()
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_SM))
        .pt(px(metrics::SPACE_MD))
        .child(words)
        .child(heading(tr("browse_channels.follow_category"), cx))
        .child(follow(session, index, channel))
        .into_any_element()
}

fn channel(session: &Entity<Session>, index: usize, channel: &BrowsedChannel) -> AnyElement {
    let icon = match channel.kind {
        BrowsedKind::Voice => Icon::Volume2,
        BrowsedKind::Forum => Icon::MessageSquareText,
        BrowsedKind::Announcement => Icon::Megaphone,
        BrowsedKind::Category | BrowsedKind::Text => Icon::Hash,
    };
    let room = channel.id.clone();
    let open = Button::new(
        ElementId::from(("browse-open", index)),
        browse_open_label(channel.kind),
    )
    .kind(ButtonKind::Secondary)
    .size(ButtonSize::Sm)
    .on_click(send_on_click(session, move || {
        Action::SelectRoom(room.clone())
    }));
    let end = div()
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_XS))
        .child(open)
        .child(follow(session, index, channel).disabled(channel.by_category));
    let mut row = ListItem::new(ElementId::from(("browse-row", index)))
        .leading(Glyph::new(icon).size(metrics::ICON_MEDIUM))
        .label(SharedString::from(channel.name.clone()))
        .muted(channel.by_category)
        .trailing(end);
    let detail = if channel.by_category {
        tr(BROWSE_LOCKED).to_owned()
    } else {
        channel.topic.clone()
    };
    if !detail.is_empty() {
        row = row.sublabel(SharedString::from(detail));
    }
    row.into_any_element()
}

pub(super) fn line(
    session: &Entity<Session>,
    index: usize,
    shown: BrowseLine<'_>,
    cx: &App,
) -> AnyElement {
    match shown {
        BrowseLine::Category(found) => category(session, index, found, cx),
        BrowseLine::Channel(found) => channel(session, index, found),
    }
}
