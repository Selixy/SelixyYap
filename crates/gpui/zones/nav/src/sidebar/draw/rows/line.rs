use gpui::{
    AnyElement, App, Entity, InteractiveElement, IntoElement, MouseButton, ParentElement,
    SharedString, Styled, div, prelude::FluentBuilder, px,
};
use selixyyap_chat::ChatContext;
use selixyyap_core::{application::Action, chat::ChannelKind, i18n::tr};
use selixyyap_gpui_kit::{
    ButtonSize, Icon, IconButton, SectionTitle, Separator, color, metrics, sentence_case, theme,
};
use selixyyap_gpui_session::Session;

use super::{
    channel::{channel_row, person_row},
    direct::direct_row,
    top::{boost_row, dm_heading, top_row},
};
use crate::{
    common::{ROW_GAP, dispatch},
    sidebar::{Sidebar, model::Line},
};

const CATEGORY_ABOVE: f32 = 18.0;
const CATEGORY_BELOW: f32 = 2.0;
const CREATE_INSET: f32 = 9.0;
const DIVIDER_ABOVE: f32 = 10.0;
const DIVIDER_BELOW: f32 = 11.0;
const DIVIDER_OPACITY: f32 = 0.12;

#[derive(Clone)]
pub(super) struct Hands {
    pub(super) session: Entity<Session>,
    pub(super) view: Entity<Sidebar>,
}

fn create(session: &Entity<Session>, fold: &str, cx: &App) -> Option<IconButton> {
    let allowed = session.read(cx).app().may_create_channel(fold);
    let (session, place) = (session.clone(), fold.to_owned());
    allowed.then(|| {
        IconButton::new(SharedString::from(format!("create-in-{fold}")), Icon::Plus)
            .size(ButtonSize::Xs)
            .plain()
            .my(px((metrics::SMALL_LINE_HEIGHT - metrics::BUTTON_XS) / 2.))
            .mr(px(CREATE_INSET))
            .tooltip(tr("sidebar.channels.create_channel"))
            .on_click(move |_, _, cx| {
                cx.stop_propagation();
                let (place, kind) = (place.clone(), ChannelKind::Text);
                dispatch(&session, Action::NewChannel { place, kind }, cx);
            })
    })
}

fn heading(hands: &Hands, name: &str, folded: (&str, bool), cx: &App) -> AnyElement {
    let (fold, collapsed) = folded;
    let (view, key) = (hands.view.clone(), fold.to_owned());
    let (menu_view, menu) = (hands.view.clone(), fold.to_owned());
    let id = SharedString::from(format!("heading-{fold}"));
    let title = SectionTitle::new(id, name.to_owned())
        .when_some(create(&hands.session, fold, cx), SectionTitle::trailing)
        .spacing(CATEGORY_ABOVE, CATEGORY_BELOW)
        .collapsed(collapsed)
        .on_click(move |_, _, cx| {
            view.update(cx, |sidebar, cx| sidebar.toggle_category(&key, cx));
        });
    div()
        .on_mouse_down(MouseButton::Right, move |event, _, cx| {
            menu_view.update(cx, |sidebar, cx| sidebar.open_menu(&menu, event.position, cx));
        })
        .child(title)
        .into_any_element()
}

pub(crate) fn line(
    line: Option<&Line>,
    session: &gpui::Entity<Session>,
    view: &gpui::Entity<Sidebar>,
    chat: &ChatContext,
    cx: &App,
) -> AnyElement {
    let hands = Hands {
        session: session.clone(),
        view: view.clone(),
    };
    let muted = color(theme(cx).muted);
    let content = match line {
        Some(Line::Top(top)) => top_row(top, &hands, cx),
        Some(Line::DmHeading) => dm_heading(session, cx),
        Some(Line::Boost { boosts }) => boost_row(*boosts, &hands, cx),
        Some(Line::Channel(channel)) => channel_row(channel, &hands, cx),
        Some(Line::Direct(direct)) => direct_row(direct, &hands, chat, cx),
        Some(Line::Person(person)) => person_row(person, &hands, chat, cx),
        Some(Line::Heading {
            name,
            fold,
            collapsed,
        }) => heading(&hands, name, (fold, *collapsed), cx),
        Some(Line::Pinned) => {
            let name = sentence_case(tr("sidebar.channels.pinned_channels"));
            SectionTitle::new("pinned-channels", name)
                .spacing(CATEGORY_ABOVE, CATEGORY_BELOW)
                .into_any_element()
        }
        Some(Line::Divider) => Separator::horizontal()
            .bg(color(theme(cx).muted).opacity(DIVIDER_OPACITY))
            .mx(px(metrics::SPACE_MD))
            .mt(px(DIVIDER_ABOVE))
            .mb(px(DIVIDER_BELOW))
            .into_any_element(),
        Some(Line::PinnedEnd) => Separator::horizontal()
            .bg(color(theme(cx).outline))
            .mx(px(metrics::SPACE_MD))
            .my(px(metrics::SPACE_XXS))
            .into_any_element(),
        Some(Line::Empty(text)) => div()
            .p(px(metrics::SPACE_MD))
            .text_center()
            .text_size(px(metrics::SMALL_TEXT_SIZE))
            .text_color(muted)
            .child(*text)
            .into_any_element(),
        None => div().into_any_element(),
    };
    let gap = match line {
        Some(Line::DmHeading) => 0.,
        _ => ROW_GAP,
    };
    div()
        .w_full()
        .py(px(gap))
        .child(content)
        .into_any_element()
}
