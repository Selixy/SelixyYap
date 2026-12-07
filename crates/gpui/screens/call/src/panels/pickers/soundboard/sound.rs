use gpui::{
    AnyElement, App, Corners, Entity, InteractiveElement, IntoElement, ObjectFit, ParentElement,
    SharedString, StatefulInteractiveElement, Styled, div, prelude::FluentBuilder, px,
};
use selixyyap_chat::Pictures;
use selixyyap_core::{
    i18n,
    i18n::tr,
    voice::{Command, SoundChoice},
};
use selixyyap_gpui_kit::{ButtonSize, Icon, IconButton, Motion, animated, color, metrics, theme};
use selixyyap_gpui_session::Session;

use crate::common::command;

const EMOJI: f32 = 18.0;

fn press(
    session: &Entity<Session>,
    chosen: Command,
) -> impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut App) + 'static {
    let session = session.clone();
    move |_, _, cx| {
        cx.stop_propagation();
        command(&session, chosen.clone(), cx);
    }
}

fn face(sound: &SoundChoice, pictures: &Pictures) -> Option<AnyElement> {
    let picture = sound.picture.as_deref().and_then(|url| pictures.get(url));
    match picture {
        Some(picture) => {
            let art = animated(
                SharedString::from(sound.id.clone()),
                Motion::Emoji,
                picture,
                ObjectFit::Contain,
                Corners::default(),
            );
            Some(div().size(px(EMOJI)).child(art).into_any_element())
        }
        None => {
            let emoji = SharedString::from(sound.emoji.clone());
            (!emoji.is_empty()).then(|| div().child(emoji).into_any_element())
        }
    }
}

pub(super) fn sound_row(
    session: &Entity<Session>,
    sound: &SoundChoice,
    (disabled, pictures): (bool, &Pictures),
    cx: &App,
) -> AnyElement {
    let colors = theme(cx);
    let hover = color(colors.row_hover);
    let id = |kind: &str| SharedString::from(format!("call-sound-{kind}-{}", sound.id));
    let (star, label) = if sound.favorite {
        (Icon::StarFilled, tr("common.remove_from_favorites"))
    } else {
        (Icon::Star, tr("common.add_to_favorites"))
    };
    let favorite = Command::FavoriteSound(sound.id.clone(), !sound.favorite);
    let preview = Command::PreviewSound(sound.id.clone());
    let heard = i18n::fill(tr("call.soundboard.preview"), &[&sound.name]);
    let play = Command::Soundboard(sound.id.clone());
    div()
        .id(id("row"))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(metrics::SPACE_XS))
        .h(px(metrics::BUTTON_SM))
        .px(px(metrics::SPACE_XS))
        .rounded(px(metrics::RADIUS_XS))
        .when(disabled, |row| row.opacity(metrics::DISABLED_OPACITY))
        .when(!disabled, |row| {
            row.cursor_pointer()
                .hover(move |style| style.bg(hover))
                .on_click(press(session, play))
        })
        .children(face(sound, pictures))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .child(sound.name.clone()),
        )
        .child(
            IconButton::new(id("preview"), Icon::Volume2)
                .size(ButtonSize::Xs)
                .tooltip(heard)
                .on_click(press(session, preview)),
        )
        .child(
            IconButton::new(id("favorite"), star)
                .size(ButtonSize::Xs)
                .tooltip(label)
                .on_click(press(session, favorite)),
        )
        .into_any_element()
}
