use gpui::{
    App, Div, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, px, relative,
};
use selixyyap_chat_core::{ChatContext, ChatEvent};
use selixyyap_core::{
    chat::{ChatMessage, Uploading, file_size},
    i18n::{tr, trn},
};
use selixyyap_gpui_kit::{Glyph, Icon, Tooltip, color, metrics, theme};

use crate::common::*;

const BAR_HEIGHT: f32 = 4.0;
const BAR_RADIUS: f32 = 5.0;
const PROGRESS_HEIGHT: f32 = 16.0;
const NAME_SIZE: f32 = 16.0;

fn name(message: &ChatMessage, total: u64, cx: &App) -> Div {
    let theme = theme(cx);
    let named = match message.attachments.as_slice() {
        [file] => file.name.clone(),
        files => trn("Uploading {n} File", "Uploading {n} Files", files.len()),
    };
    div()
        .flex()
        .items_end()
        .child(
            div()
                .truncate()
                .text_size(px(NAME_SIZE))
                .text_color(color(theme.text))
                .child(named),
        )
        .child(
            div()
                .flex_none()
                .ml(px(metrics::SPACE_XXS))
                .text_color(color(theme.muted))
                .child(file_size(total)),
        )
}

fn bar(upload: Uploading, cx: &App) -> Div {
    let theme = theme(cx);
    let done = upload.sent as f32 / upload.total.max(1) as f32;
    div()
        .flex_1()
        .h(px(BAR_HEIGHT))
        .rounded(px(BAR_RADIUS))
        .bg(color(theme.hover))
        .child(
            div()
                .h_full()
                .w(relative(done.min(1.0)))
                .rounded(px(BAR_RADIUS))
                .bg(color(theme.accent)),
        )
}

fn cancel(message: &ChatMessage, ctx: &ChatContext, cx: &App) -> impl IntoElement {
    let theme = theme(cx);
    let lit = color(theme.text);
    let event = ChatEvent::CancelSend(message.item.clone());
    pressable("cancel-upload", ctx, event)
        .flex_none()
        .ml(px(metrics::SPACE_XXS))
        .text_color(color(theme.secondary))
        .hover(move |style| style.text_color(lit))
        .tooltip(Tooltip::text(tr("message.cancel_upload")))
        .child(Glyph::new(Icon::X).size(metrics::ICON_MEDIUM))
}

pub(super) fn upload(message: &ChatMessage, ctx: &ChatContext, cx: &App) -> Option<Div> {
    let upload = message.upload?;
    let theme = theme(cx);
    let progress = div()
        .flex()
        .items_center()
        .h(px(PROGRESS_HEIGHT))
        .child(bar(upload, cx))
        .child(cancel(message, ctx, cx));
    let card = panel(cx)
        .flex()
        .items_center()
        .w_full()
        .p(px(metrics::SPACE_MD))
        .child(
            Glyph::new(Icon::File)
                .size(FILE_ICON)
                .color(color(theme.secondary)),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .ml(px(metrics::SPACE_XS))
                .child(name(message, upload.total, cx))
                .child(progress),
        );
    Some(div().w_full().max_w(px(BLOCK_WIDTH)).py(px(ROW_PADDING)).child(card))
}
