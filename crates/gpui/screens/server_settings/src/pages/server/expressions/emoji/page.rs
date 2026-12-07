use gpui::{
    AnyElement, App, ExternalPaths, FontWeight, InteractiveElement, IntoElement, ParentElement,
    Styled, Window, div, px,
};
use selixyyap_core::{
    application::{Action, EmojiPage, ServerSettings},
    chat::ServerPicture,
    i18n::{fill, tr},
};
use selixyyap_gpui_kit::{ButtonKind, ButtonSize, metrics};

use super::{list::emoji_list, uploader::uploader};
use crate::common::{Ui, button, heading, note, page as column, title};

fn head_parts(ui: Ui<'_>, core: &ServerSettings, page: &EmojiPage) -> Vec<AnyElement> {
    let rules = ui.app.expression_rules(&core.server);
    let may_upload =
        (rules.manage || rules.create) && (page.free(false) > 0 || page.free(true) > 0);
    let ready = core.reading.is_none() && page.upload.is_none();
    let upload = may_upload.then(|| {
        let press = ui.handle.act(|screen, _, cx| {
            screen.commit_rename(cx);
            screen.pick(ServerPicture::Emoji, cx);
        });
        let button = button(
            "emoji-upload",
            tr("common.upload_emoji"),
            ButtonKind::Primary,
            ready.then_some(press),
        )
        .size(ButtonSize::Md);
        uploader(ui, div().flex().child(button))
    });
    let about = fill(
        tr("server_settings.expressions.add_up_to_custom_emojis_that_anyone_can"),
        &[&page.slots()],
    );
    let head = div()
        .flex()
        .flex_col()
        .gap(px(metrics::SPACE_XXS))
        .child(title(ui, tr("common.emoji")))
        .child(heading(ui, about).font_weight(FontWeight::NORMAL));
    vec![head.into_any_element()]
    .into_iter()
    .chain(upload)
    .collect()
}

fn empty(ui: Ui<'_>) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .flex_1()
        .gap(px(metrics::SPACE_XS))
        .child(
            div()
                .text_size(px(metrics::TEXT_SIZE))
                .font_weight(FontWeight::BOLD)
                .text_color(ui.ink(|theme| theme.text))
                .child(tr("server_settings.expressions.no_emoji")),
        )
        .child(note(
            ui,
            tr("server_settings.expressions.get_the_party_started_by_uploading_an_em"),
        ))
        .into_any_element()
}

pub(crate) fn emoji_page(ui: Ui<'_>, core: &ServerSettings, page: &EmojiPage) -> AnyElement {
    let screen = ui.handle.screen();
    let drop = move |files: &ExternalPaths, _: &mut Window, cx: &mut App| {
        let paths = files.paths().to_vec();
        screen
            .update(cx, |screen, cx| {
                screen.dispatch(Action::DropEmojis(paths), cx);
            })
            .ok();
    };
    let mut content = column()
        .id("emoji-drop")
        .on_drop(drop)
        .flex_1()
        .min_h_0()
        .children(head_parts(ui, core, page));
    if page.emojis.is_empty() {
        content = content.child(empty(ui));
    } else {
        content = content.child(emoji_list(ui, page));
    }
    content.into_any_element()
}
