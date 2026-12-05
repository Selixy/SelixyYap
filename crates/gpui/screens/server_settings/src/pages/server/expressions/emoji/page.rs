use gpui::{AnyElement, FontWeight, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{
    application::{EmojiPage, ServerSettings},
    chat::ServerPicture,
    i18n::{fill, tr},
};
use selixyyap_gpui_kit::{ButtonKind, metrics};

use super::list::emoji_list;
use crate::common::{Ui, button, intro, line, note, page as column, title};

const IMAGE_COLUMN: f32 = 48.0;
const BUTTON_COLUMN: f32 = 32.0;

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
        div()
            .flex()
            .child(button(
                "emoji-upload",
                tr("common.upload_emoji"),
                ButtonKind::Primary,
                ready.then_some(press),
            ))
            .into_any_element()
    });
    let about = fill(
        tr("server_settings.expressions.add_up_to_custom_emojis_that_anyone_can"),
        &[&page.slots()],
    );
    vec![
        title(ui, tr("common.emoji")).into_any_element(),
        intro(ui, about).into_any_element(),
    ]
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

fn columns(ui: Ui<'_>) -> AnyElement {
    line()
        .gap(px(metrics::SPACE_MD))
        .px(px(metrics::SPACE_XS))
        .child(div().w(px(IMAGE_COLUMN)).child(
            note(ui, tr("server_settings.expressions.image")).font_weight(FontWeight::MEDIUM),
        ))
        .child(
            div()
                .flex_1()
                .px(px(metrics::SPACE_XS))
                .child(note(ui, tr("common.name")).font_weight(FontWeight::MEDIUM)),
        )
        .child(div().flex_1().child(
            note(ui, tr("server_settings.expressions.uploaded_by")).font_weight(FontWeight::MEDIUM),
        ))
        .child(div().w(px(BUTTON_COLUMN)))
        .into_any_element()
}

pub(crate) fn emoji_page(ui: Ui<'_>, core: &ServerSettings, page: &EmojiPage) -> AnyElement {
    let mut content = column()
        .flex_1()
        .min_h_0()
        .children(head_parts(ui, core, page));
    if page.emojis.is_empty() {
        content = content.child(empty(ui));
    } else {
        content = content.child(columns(ui)).child(emoji_list(ui, page));
    }
    content.into_any_element()
}
