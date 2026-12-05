use gpui::{AnyElement, ClickEvent, IntoElement, ParentElement, Styled, div};
use selixyyap_core::{
    application::{Action, ServerSettings, StickerInput, StickersPage},
    chat::ServerPicture,
    i18n::tr,
};
use selixyyap_gpui_kit::{ButtonKind, Modal, ModalSize};

use crate::{
    common::{Submitted, Ui, Want, answers, button, heading, label, line, note, problem, stack},
    pages::server::expressions::shared::{preview, shown, stage},
};

const TAGS: &str = "sticker-tags";
const NAME: &str = "sticker-name";
const DESCRIPTION: &str = "sticker-description";
const SIDE: f32 = 160.0;
const STAGE: f32 = 180.0;

pub(crate) fn sticker_fields(page: &StickersPage) -> Vec<Want> {
    let Some(draft) = &page.draft else {
        return Vec::new();
    };
    let save: Submitted = |screen, _, cx| {
        screen.dispatch(Action::Stickers(StickerInput::Save), cx);
    };
    let tags = Want::new(TAGS, draft.form.tags.clone(), |screen, _, text, cx| {
        screen.dispatch(Action::Stickers(StickerInput::Tags(text)), cx);
    })
    .hint(tr("server_settings.expressions.type_or_paste_an_emoji"));
    let name = Want::new(NAME, draft.form.name.clone(), |screen, _, text, cx| {
        screen.dispatch(Action::Stickers(StickerInput::Name(text)), cx);
    })
    .hint(tr("server_settings.expressions.e_g_cat_hug"));
    let about = Want::new(
        DESCRIPTION,
        draft.form.description.clone(),
        |screen, _, text, cx| {
            screen.dispatch(Action::Stickers(StickerInput::Description(text)), cx);
        },
    );
    vec![tags.submit(save), name.submit(save), about.submit(save)]
}

fn picture(ui: Ui<'_>, page: &StickersPage) -> AnyElement {
    let draft = page.draft.as_ref();
    let editing = draft.and_then(|draft| draft.editing.as_ref());
    let kept = editing
        .and_then(|id| page.stickers.iter().find(|listed| &listed.id == id))
        .and_then(|listed| listed.picture.as_deref())
        .and_then(|url| ui.chat.pictures.get_moving(url));
    let art = match (kept, draft.and_then(|draft| draft.file.as_ref())) {
        (Some(image), _) => shown("sticker-kept", image, SIDE),
        (None, Some(file)) => preview(ui, &file.preview, SIDE),
        (None, None) if editing.is_some() => div().into_any_element(),
        (None, None) => note(ui, tr("common.preview")).into_any_element(),
    };
    stage(ui, STAGE, art)
}

fn file_row(ui: Ui<'_>, core: &ServerSettings, page: &StickersPage) -> AnyElement {
    let Some(draft) = &page.draft else {
        return div().into_any_element();
    };
    let ready = !draft.saving && core.reading.is_none();
    let words = if draft.file.is_some() {
        label(ui, draft.file_name.clone())
    } else {
        note(
            ui,
            tr("server_settings.expressions.file_should_be_apng_jpg_png_or_gif_512_k"),
        )
    };
    let browse = ready.then(|| {
        ui.handle.act(|screen, _, cx| {
            screen.pick(ServerPicture::Sticker, cx);
        })
    });
    stack()
        .child(heading(ui, tr("server_settings.expressions.file")))
        .child(
            line()
                .child(div().flex_1().min_w_0().child(words))
                .child(button(
                    "sticker-browse",
                    tr("server_settings.expressions.browse"),
                    ButtonKind::Secondary,
                    browse,
                )),
        )
        .into_any_element()
}

fn field(ui: Ui<'_>, words: &'static str, key: &'static str) -> AnyElement {
    stack()
        .child(heading(ui, words))
        .children(
            ui.screen
                .fields
                .input(key, "")
                .map(|input| div().w_full().child(input)),
        )
        .into_any_element()
}

pub(crate) fn sticker_dialog(
    ui: Ui<'_>,
    core: &ServerSettings,
    page: &StickersPage,
) -> Option<AnyElement> {
    let draft = page.draft.as_ref()?;
    let (saving, editing) = (draft.saving, draft.editing.is_some());
    let title = if editing {
        tr("server_settings.expressions.edit_sticker")
    } else {
        tr("common.upload_sticker")
    };
    let cancel = || Action::Stickers(StickerInput::Cancel);
    let save = || Action::Stickers(StickerInput::Save);
    let mut modal = Modal::new("sticker-form")
        .title(title)
        .size(ModalSize::Medium)
        .child(picture(ui, page))
        .children((!editing).then(|| file_row(ui, core, page)))
        .child(field(
            ui,
            tr("server_settings.expressions.related_emoji"),
            TAGS,
        ))
        .child(field(
            ui,
            tr("server_settings.expressions.sticker_name"),
            NAME,
        ))
        .child(field(ui, tr("common.description"), DESCRIPTION))
        .child(note(
            ui,
            tr("server_settings.expressions.descriptions_are_optional_but_must_be_mo"),
        ))
        .children(draft.error.clone().map(|error| problem(ui, error)));
    if !saving {
        let dismiss = ui.handle.send(cancel);
        modal = modal.on_dismiss(move |window, cx| dismiss(&ClickEvent::default(), window, cx));
    }
    let words = if saving {
        tr("common.saving")
    } else if editing {
        tr("server_settings.expressions.update")
    } else {
        tr("server_settings.expressions.upload")
    };
    let confirm = (
        words.into(),
        ButtonKind::Primary,
        draft.ready().then(|| ui.handle.send(save)),
    );
    let back = (!saving).then(|| ui.handle.send(cancel));
    Some(answers(modal, back, confirm).into_any_element())
}
