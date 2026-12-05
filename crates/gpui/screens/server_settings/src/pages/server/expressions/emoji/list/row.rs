use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use selixyyap_core::{
    application::{Action, EmojiInput, ExpressionRules},
    chat::ServerEmoji,
    i18n::tr,
};
use selixyyap_gpui_kit::{ButtonSize, Icon, IconButton, metrics};

use super::{rename::RENAME, rows::ROW};
use crate::{
    common::{Ui, avatar, label, line, reveal},
    pages::server::expressions::shared::shown,
};

const IMAGE_COLUMN: f32 = 48.0;
const EMOJI: f32 = 32.0;
const FACE: f32 = 24.0;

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
        .child(image)
        .into_any_element()
}

fn name(ui: Ui<'_>, listed: &ServerEmoji, (may_change, index): (bool, usize)) -> AnyElement {
    let editing = ui
        .screen
        .local
        .renaming
        .as_ref()
        .is_some_and(|(id, _)| *id == listed.id);
    let input = ui
        .screen
        .fields
        .input(RENAME, &listed.id)
        .filter(|_| editing);
    if let Some(input) = input {
        return div().flex_1().min_w_0().child(input).into_any_element();
    }
    let cell = div()
        .id(("emoji-name", index))
        .flex_1()
        .min_w_0()
        .px(px(metrics::SPACE_XS))
        .py(px(metrics::SPACE_XXS))
        .rounded(px(metrics::RADIUS_XS))
        .child(label(ui, format!(":{}:", listed.name)));
    if !may_change {
        return cell.into_any_element();
    }
    let hover = ui.ink(|theme| theme.field);
    let screen = ui.handle.screen();
    let (id, written) = (listed.id.clone(), listed.name.clone());
    cell.cursor_text()
        .hover(move |style| style.bg(hover))
        .on_click(move |_, window, cx| {
            let (id, written) = (id.clone(), written.clone());
            screen
                .update(cx, |screen, cx| screen.rename(id, written, window, cx))
                .ok();
        })
        .into_any_element()
}

fn uploader(ui: Ui<'_>, listed: &ServerEmoji, index: usize) -> AnyElement {
    let by = listed.user.as_ref().map(|user| {
        line()
            .child(avatar(
                ui,
                ("emoji-by", index),
                (&user.avatar, &user.name),
                FACE,
            ))
            .child(label(ui, user.name.clone()))
    });
    div().flex_1().min_w_0().children(by).into_any_element()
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

pub(super) fn emoji_row(
    ui: Ui<'_>,
    listed: &ServerEmoji,
    rules: &ExpressionRules<'_>,
    index: usize,
) -> AnyElement {
    let may_change = rules.may_change(listed.user.as_ref().map(|user| user.id.as_str()));
    let hover = ui.ink(|theme| theme.row_hover);
    let group = SharedString::from(format!("emoji-{index}"));
    line()
        .id(("emoji-row", index))
        .group(group.clone())
        .h(px(ROW))
        .gap(px(metrics::SPACE_MD))
        .px(px(metrics::SPACE_XS))
        .rounded(px(metrics::RADIUS_SM))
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
