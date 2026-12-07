use gpui::{
    AnyElement, FontWeight, InteractiveElement, IntoElement, ParentElement, SharedString,
    Styled, div, px,
};
use selixyyap_core::{
    application::{Action, ExpressionRules, StickerInput},
    chat::ServerSticker,
    i18n::tr,
};
use selixyyap_gpui_kit::{ButtonSize, Icon, IconButton, metrics};

use crate::{
    common::{Ui, reveal},
    pages::server::expressions::shared::shown,
};

const WIDTH: f32 = 140.0;
const HEIGHT: f32 = 160.0;
const PICTURE: f32 = 80.0;

fn buttons(
    ui: Ui<'_>,
    listed: &ServerSticker,
    (index, group): (usize, &SharedString),
) -> AnyElement {
    let (edit, delete) = (listed.id.clone(), listed.id.clone());
    let edit = ui
        .handle
        .send(move || Action::Stickers(StickerInput::Edit(edit.clone())));
    let delete = ui
        .handle
        .send(move || Action::Stickers(StickerInput::Delete(delete.clone())));
    let both = div()
        .flex()
        .gap(px(2.0))
        .child(
            IconButton::new(("sticker-edit", index), Icon::Pencil)
                .size(ButtonSize::Xs)
                .tooltip(tr("common.edit"))
                .on_click(edit),
        )
        .child(
            IconButton::new(("sticker-delete", index), Icon::X)
                .size(ButtonSize::Xs)
                .tooltip(tr("common.delete"))
                .on_click(delete),
        );
    reveal(group, both)
        .absolute()
        .top(px(metrics::SPACE_XXS))
        .right(px(metrics::SPACE_XXS))
        .into_any_element()
}

pub(super) fn sticker_tile(
    ui: Ui<'_>,
    listed: &ServerSticker,
    rules: &ExpressionRules<'_>,
    index: usize,
) -> AnyElement {
    let image = listed
        .picture
        .as_deref()
        .and_then(|url| ui.chat.pictures.get_moving(url));
    let art = match image {
        Some(image) => shown(("sticker-art", index), image, PICTURE),
        None => div().size(px(PICTURE)).into_any_element(),
    };
    let uploader = listed
        .user
        .as_ref()
        .map(|user| user.name.clone())
        .unwrap_or_default();
    let words = |text: String, size: f32, weight, ink| {
        div()
            .w_full()
            .truncate()
            .text_center()
            .text_size(px(size))
            .font_weight(weight)
            .text_color(ink)
            .child(text)
    };
    let may_change = rules.may_change(listed.user_id.as_deref());
    let group = SharedString::from(format!("sticker-{index}"));
    div()
        .id(("sticker", index))
        .group(group.clone())
        .relative()
        .flex()
        .flex_col()
        .flex_none()
        .items_center()
        .gap(px(6.0))
        .w(px(WIDTH))
        .h(px(HEIGHT))
        .p(px(10.0))
        .rounded(px(metrics::RADIUS_SM))
        .bg(ui.ink(|theme| theme.panel))
        .child(art)
        .child(words(
            listed.form.name.clone(),
            metrics::SMALL_TEXT_SIZE,
            FontWeight::SEMIBOLD,
            ui.ink(|theme| theme.text),
        ))
        .child(words(
            uploader,
            metrics::TIME_TEXT_SIZE,
            FontWeight::NORMAL,
            ui.ink(|theme| theme.secondary),
        ))
        .children(may_change.then(|| buttons(ui, listed, (index, &group))))
        .into_any_element()
}
