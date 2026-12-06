use gpui::{
    Context, InteractiveElement, IntoElement, MouseButton, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, canvas, div, prelude::FluentBuilder, px,
};
use selixyyap_core::{application::Action, i18n::tr};
use selixyyap_gpui_kit::{ButtonSize, Glyph, Icon, IconButton, color, metrics, theme};

use crate::{
    composer::{Banner, Composer},
    conversation::PickerTab,
};

const BUTTON_TOP: f32 = 12.0;

fn button(tab: PickerTab, cx: &Context<'_, Composer>) -> impl IntoElement + use<> {
    let (id, icon, tip) = match tab {
        PickerTab::Gifs => ("composer-gifs", Icon::Gif, "composer.open_gif_picker"),
        PickerTab::Stickers => (
            "composer-stickers",
            Icon::Sticker,
            "composer.open_sticker_picker",
        ),
        PickerTab::Emoji => ("composer-emoji", Icon::Smile, "common.add_an_emoji"),
    };
    let open = cx.listener(move |composer, event: &gpui::MouseDownEvent, _, cx| {
        composer.pick(tab, Some(event.position), cx);
    });
    div().on_mouse_down(MouseButton::Left, open).child(
        IconButton::new(id, icon)
            .size(ButtonSize::Sm)
            .plain()
            .tooltip(tr(tip)),
    )
}

fn send(composer: &Composer, cx: &Context<'_, Composer>) -> impl IntoElement + use<> {
    let theme = theme(cx);
    let ready = !composer.input.read(cx).text().trim().is_empty();
    let editing = composer.facts.banner == Some(Banner::Edit);
    let group = SharedString::from("composer-send");
    let ink = if ready {
        color(theme.accent)
    } else {
        color(theme.muted)
    };
    let glyph = Glyph::new(Icon::SendHorizontal).size(metrics::ICON).color(ink);
    let glyph = if ready {
        glyph.group_hover(group.clone(), color(theme.accent_hover))
    } else {
        glyph
    };
    let click = cx.listener(move |composer, _, _, cx| {
        let action = if editing { Action::SaveEdit } else { Action::Send };
        composer
            .session
            .update(cx, |session, cx| session.dispatch(action, cx));
    });
    div()
        .id("composer-send")
        .group(group)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(metrics::SEND_BUTTON))
        .when(ready, |button| button.cursor_pointer().on_click(click))
        .child(glyph)
}

fn apps(cx: &Context<'_, Composer>) -> impl IntoElement + use<> {
    let start = cx.listener(|composer, _, window, cx| composer.insert("/", window, cx));
    IconButton::new("composer-apps", Icon::Apps)
        .size(ButtonSize::Sm)
        .plain()
        .tooltip(tr("common.apps"))
        .on_click(start)
}

fn corner(composer: &Composer) -> impl IntoElement + use<> {
    let corner = composer.corner.clone();
    canvas(
        move |bounds, _, _| corner.set(bounds.top_right()),
        |_, (), _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

pub(super) fn buttons(composer: &Composer, cx: &Context<'_, Composer>) -> impl IntoElement + use<> {
    let facts = &composer.facts;
    let shown = [
        facts.gifs.then_some(PickerTab::Gifs),
        facts.stickers.then_some(PickerTab::Stickers),
        Some(PickerTab::Emoji),
    ];
    div()
        .relative()
        .flex()
        .flex_none()
        .gap(px(metrics::SPACE_XS))
        .pt(px(BUTTON_TOP))
        .child(corner(composer))
        .children(shown.into_iter().flatten().map(|tab| button(tab, cx)))
        .when(facts.apps, |row| row.child(apps(cx)))
        .when(composer.session.read(cx).send_button(), |row| {
            row.child(send(composer, cx))
        })
}
