use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder, px,
};
use selixyyap_core::{
    application::{Action, EmojiInput, ExpressionRules},
    chat::ServerEmoji,
    i18n::tr,
};
use selixyyap_gpui_kit::{ButtonSize, Icon, IconButton, border_subtle, color, metrics};

use super::name::name;
use crate::{
    common::{Ui, avatar, line, reveal},
    pages::server::expressions::{
        emoji::list::{IMAGE_COLUMN, ROW},
        shared::shown,
    },
};

const IMAGE_INSET: f32 = 9.0;
const EMOJI: f32 = 32.0;
const FACE: f32 = 20.0;

fn picture(ui: Ui<'_>, listed: &ServerEmoji, index: usize) -> AnyElement {
    let image = match ui.chat.pictures.get_moving(&listed.picture) {
        Some(image) => shown(("emoji", index), image, EMOJI),
        None => div().size(px(EMOJI)).into_any_element(),
    };
    div()
        .flex()
        .flex_none()
        .items_center()
        .w(px(IMAGE_COLUMN))
        .pl(px(IMAGE_INSET))
        .child(image)
        .into_any_element()
}

fn uploader(ui: Ui<'_>, listed: &ServerEmoji, index: usize) -> AnyElement {
    let by = listed.user.as_ref().map(|user| {
        let username = user.username.clone().map(|username| {
            div()
                .truncate()
                .text_size(px(metrics::TIME_TEXT_SIZE))
                .line_height(px(metrics::EMOJI_UPLOADER_USERNAME_LINE))
                .text_color(ui.ink(|theme| theme.muted))
                .child(username)
        });
        let names = div()
            .flex()
            .flex_col()
            .min_w_0()
            .child(
                div()
                    .truncate()
                    .text_size(px(metrics::SMALL_TEXT_SIZE))
                    .line_height(px(metrics::EMOJI_UPLOADER_NAME_LINE))
                    .child(user.name.clone()),
            )
            .children(username);
        let face = avatar(ui, ("emoji-by", index), (&user.avatar, &user.name), FACE);
        line().child(face).child(names)
    });
    div()
        .flex_1()
        .min_w_0()
        .ml(px(-metrics::EMOJI_UPLOADER_OUTDENT))
        .children(by)
        .into_any_element()
}

fn delete(ui: Ui<'_>, listed: &ServerEmoji, (index, group): (usize, &SharedString)) -> AnyElement {
    let id = listed.id.clone();
    let press = ui.handle.act(move |screen, _, cx| {
        screen.commit_rename(cx);
        screen.dispatch(Action::Emoji(EmojiInput::Delete(id.clone())), cx);
    });
    reveal(
        group,
        IconButton::new(("emoji-delete", index), Icon::X)
            .size(ButtonSize::Sm)
            .tooltip(tr("common.delete"))
            .on_click(press),
    )
    .flex_none()
    .into_any_element()
}

pub(crate) fn emoji_row(
    ui: Ui<'_>,
    listed: &ServerEmoji,
    rules: &ExpressionRules<'_>,
    (index, last): (usize, bool),
) -> AnyElement {
    let may_change = rules.may_change(listed.user.as_ref().map(|user| user.id.as_str()));
    let hover = ui.ink(|theme| theme.row_hover);
    let group = SharedString::from(format!("emoji-{index}"));
    line()
        .id(("emoji-row", index))
        .group(group.clone())
        .w(px(metrics::LAYER_CONTENT_WIDTH))
        .h(px(ROW))
        .pt(px(metrics::EMOJI_ROW_TOP_INSET))
        .gap(px(0.0))
        .px(px(metrics::SPACE_MD))
        .border_l_1()
        .border_r_1()
        .border_b_1()
        .border_color(color(border_subtle(ui.cx)))
        .when(last, |row| row.rounded_b(px(metrics::TABLE_RADIUS)))
        .hover(move |style| style.bg(hover))
        .child(picture(ui, listed, index))
        .child(name(ui, listed, (may_change, index)))
        .child(uploader(ui, listed, index))
        .child(match may_change {
            true => delete(ui, listed, (index, &group)),
            false => div()
                .flex_none()
                .w(px(metrics::BUTTON_SM))
                .into_any_element(),
        })
        .into_any_element()
}
