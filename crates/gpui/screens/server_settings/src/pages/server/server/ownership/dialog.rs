use std::ops::Range;

use gpui::{
    AnyElement, ClickEvent, FontWeight, HighlightStyle, Hsla, IntoElement, ParentElement, Styled,
    StyledText, div, px,
};
use selixyyap_core::{
    application::{Action, Ownership, OwnershipInput, ServerSettings},
    i18n::{fill, tr},
};
use selixyyap_gpui_kit::{Modal, ModalSize, metrics};

use super::{delete::delete_body, transfer::transfer_body};
use crate::common::Ui;

pub(super) fn sentence(words: &str, names: &[&str], ink: Hsla) -> AnyElement {
    let bold = HighlightStyle {
        font_weight: Some(FontWeight::BOLD),
        ..Default::default()
    };
    let mut text = String::new();
    let mut marks: Vec<(Range<usize>, HighlightStyle)> = Vec::new();
    let (mut rest, mut next) = (words, 0);
    while let Some(open) = rest.find('{')
        && let Some(width) = rest[open..].find('}')
    {
        let key = &rest[open + 1..open + width];
        let index = if key.is_empty() {
            next += 1;
            next - 1
        } else {
            key.parse().unwrap_or_default()
        };
        text.push_str(&rest[..open]);
        if let Some(name) = names.get(index).filter(|name| !name.is_empty()) {
            let start = text.len();
            text.push_str(name);
            marks.push((start..text.len(), bold));
        }
        rest = &rest[open + width + 1..];
    }
    text.push_str(rest);
    div()
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .text_color(ink)
        .child(StyledText::new(text).with_highlights(marks))
        .into_any_element()
}

pub(crate) fn ownership_dialog(ui: Ui<'_>, core: &ServerSettings) -> Option<AnyElement> {
    let ownership = core.ownership.as_ref()?;
    let (title, sending) = match ownership {
        Ownership::Delete(ask) => (
            fill(tr("server_settings.ownership.delete"), &[&ask.name]),
            ask.sending,
        ),
        Ownership::Transfer(ask) => (tr("common.transfer_ownership").to_owned(), ask.sending),
    };
    let mut modal = Modal::new("ownership").title(title).size(ModalSize::Small);
    if !sending {
        let dismiss = ui.handle.send(|| Action::Ownership(OwnershipInput::Cancel));
        modal = modal.on_dismiss(move |window, cx| dismiss(&ClickEvent::default(), window, cx));
    }
    let modal = match ownership {
        Ownership::Delete(ask) => delete_body(ui, modal, ask),
        Ownership::Transfer(ask) => transfer_body(ui, &core.server, modal, ask),
    };
    Some(modal.into_any_element())
}
