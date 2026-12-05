use std::path::Path;

use gpui::{AnyElement, Context, ElementId, IntoElement, ParentElement};
use selixyyap_core::{
    application::{Action, ModalField},
    i18n::{self, tr},
};
use selixyyap_gpui_kit::{Button, ButtonKind, Icon};

use super::Bot;
use crate::common::{Host, attached, note, pick_files, stack};

const FILES_PER_FIELD: usize = 1000;

fn row(
    (index, place): (usize, usize),
    path: &Path,
    saving: bool,
    cx: &Context<'_, Host<Bot>>,
) -> AnyElement {
    let id = ElementId::from(("bot-file", index * FILES_PER_FIELD + place));
    let removed = move |_: &mut Bot| Some(Action::RemoveModalFile { index, file: place });
    attached(id, path, (!saving).then(|| removed), cx)
}

pub(super) fn uploads(
    index: usize,
    asked: &ModalField,
    saving: bool,
    cx: &Context<'_, Host<Bot>>,
) -> AnyElement {
    let files = asked
        .files
        .iter()
        .enumerate()
        .map(|(place, path)| row((index, place), path, saving, cx));
    let more = (asked.files.len() < asked.max_values).then(|| {
        let id = ElementId::from(("bot-upload", index));
        Button::new(id, tr("bot_modal.choose_files"))
            .kind(ButtonKind::Secondary)
            .icon(Icon::CirclePlus)
            .disabled(saving)
            .on_click(cx.listener(move |_, _, _, cx| {
                let added = move |files| Action::AddModalFiles { index, files };
                pick_files(tr("bot_modal.choose_files"), added, cx);
            }))
    });
    let limit = note(i18n::fill(tr("bot_modal.up_to"), &[&asked.max_values]), cx);
    stack()
        .children(files)
        .children(more)
        .child(limit)
        .into_any_element()
}
