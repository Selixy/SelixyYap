// Les entrées du haut : amis, Nitro, boutique, quêtes, événements, salons, membres, boosts.

use gpui::{AnyElement, App, Entity, IntoElement, SharedString, Styled, px};
use selixyyap_core::{
    application::{Action, DmScreen},
    chat::SettingsSection,
};
use selixyyap_gpui_kit::{Badge, Glyph, ListItem, color, metrics, theme};
use selixyyap_gpui_session::Session;

use crate::{
    common::dispatch,
    sidebar::{
        Sidebar,
        draw::rows::Hands,
        model::{TopItem, TopKind},
    },
};

const TOP_ROW_HEIGHT: f32 = 38.0;

pub(super) fn open_settings(
    session: &Entity<Session>,
    view: &Entity<Sidebar>,
    section: SettingsSection,
    cx: &mut App,
) {
    let Some(server) = view.read(cx).server().map(str::to_owned) else {
        return;
    };
    dispatch(session, Action::OpenServerSettings(server), cx);
    dispatch(session, Action::ServerSettingsSection(section), cx);
}

pub(crate) fn top_row(item: &TopItem, hands: &Hands, cx: &App) -> AnyElement {
    let (session, view) = (hands.session.clone(), hands.view.clone());
    let kind = item.kind;
    let height = match kind {
        TopKind::Friends | TopKind::Nitro | TopKind::Shop | TopKind::Quests => TOP_ROW_HEIGHT,
        _ => metrics::LIST_ITEM_HEIGHT,
    };
    let colors = theme(cx);
    let ink = if item.selected {
        colors.text
    } else {
        colors.muted
    };
    let glyph = Glyph::new(kind.icon())
        .size(metrics::ICON_MEDIUM)
        .color(color(ink));
    let list_item = ListItem::new(SharedString::from(kind.element()))
        .leading(glyph)
        .label(item.label.clone())
        .selected(item.selected)
        .gap(px(metrics::SPACE_SM))
        .text_size(px(metrics::TEXT_SIZE))
        .min_h(px(height))
        .on_click(move |event, _, cx| match kind {
            TopKind::Events => {
                view.update(cx, |sidebar, cx| sidebar.open_events(event.position(), cx));
            }
            TopKind::Boosts => open_settings(&session, &view, SettingsSection::BoostPerks, cx),
            TopKind::Browse => dispatch(&session, Action::BrowseChannels, cx),
            TopKind::Members => open_settings(&session, &view, SettingsSection::Members, cx),
            TopKind::Friends => dispatch(&session, Action::OpenDmScreen(DmScreen::Contacts), cx),
            _ => kind.page().into_iter().for_each(|page| cx.open_url(page)),
        });
    match item.badge {
        Some(count) => list_item
            .trailing(Badge::new(count.to_string()))
            .into_any_element(),
        None => list_item.into_any_element(),
    }
}
