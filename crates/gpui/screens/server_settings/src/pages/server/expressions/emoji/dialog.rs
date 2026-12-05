use gpui::{AnyElement, ClickEvent, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{
    application::{Action, EmojiInput, EmojiPage},
    i18n::tr,
};
use selixyyap_gpui_kit::{ButtonKind, Modal, ModalSize};

use crate::{
    common::{Ui, Want, answers, heading, problem, stack},
    pages::server::expressions::shared::{preview, stage},
};

pub(crate) const EMOJI_NAME: &str = "emoji-upload-name";

const SIZES: [f32; 3] = [128.0, 48.0, 22.0];
const STAGE: f32 = 144.0;

pub(crate) fn emoji_fields(page: &EmojiPage) -> Vec<Want> {
    let Some(upload) = &page.upload else {
        return Vec::new();
    };
    let name = Want::new(EMOJI_NAME, upload.name.clone(), |screen, _, text, cx| {
        screen.dispatch(Action::Emoji(EmojiInput::Name(text)), cx);
    })
    .submit(|screen, _, cx| screen.dispatch(Action::Emoji(EmojiInput::Finish), cx))
    .focused();
    vec![name]
}

pub(crate) fn emoji_dialog(ui: Ui<'_>, page: &EmojiPage) -> Option<AnyElement> {
    let upload = page.upload.as_ref()?;
    let saving = upload.saving;
    let sizes = SIZES.into_iter().map(|side| match &upload.picture {
        Some(picked) => preview(ui, &picked.preview, side),
        None => div().size(px(side)).into_any_element(),
    });
    let sizes = div().flex().items_center().gap(px(24.0)).children(sizes);
    let ready = upload.picture.is_some() && upload.name.chars().count() >= 2 && !saving;
    let field = ui.screen.fields.input(EMOJI_NAME, "");
    let name = stack()
        .child(heading(ui, tr("common.name")))
        .children(field.map(|input| div().w_full().child(input)));
    let cancel = || Action::Emoji(EmojiInput::Cancel);
    let finish = || Action::Emoji(EmojiInput::Finish);
    let mut modal = Modal::new("emoji-upload")
        .title(tr("common.upload_emoji"))
        .size(ModalSize::Small)
        .child(stage(ui, STAGE, sizes))
        .child(name)
        .children(upload.error.clone().map(|error| problem(ui, error)));
    if !saving {
        let dismiss = ui.handle.send(cancel);
        modal = modal.on_dismiss(move |window, cx| dismiss(&ClickEvent::default(), window, cx));
    }
    let label = if saving {
        tr("server_settings.expressions.uploading")
    } else {
        tr("server_settings.expressions.upload")
    };
    let confirm = (
        label.into(),
        ButtonKind::Primary,
        ready.then(|| ui.handle.send(finish)),
    );
    let back = (!saving).then(|| ui.handle.send(cancel));
    Some(answers(modal, back, confirm).into_any_element())
}
