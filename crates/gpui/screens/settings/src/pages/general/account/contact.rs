// The e-mail and phone rows of the account page, each with its reveal link.
use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, px,
};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::metrics;

use super::{edit, mask};
use crate::{
    common::{Ui, setting_label, setting_row},
    root::Reveal,
};

fn reveal_link(ui: Ui<'_>, id: &'static str, part: Reveal, shown: bool) -> AnyElement {
    let words = if shown {
        tr("settings.account.hide")
    } else {
        tr("settings.account.reveal")
    };
    div()
        .id(id)
        .cursor_pointer()
        .text_size(px(metrics::TEXT_SIZE))
        .line_height(px(metrics::NAV_LINE_HEIGHT))
        .text_color(ui.ink(|theme| theme.link))
        .on_click(
            ui.handle
                .act(move |screen, _, _| screen.reveal.toggle(part)),
        )
        .child(words)
        .into_any_element()
}

fn contact(
    ui: Ui<'_>,
    label: &'static str,
    id: &'static str,
    part: Reveal,
    value: &str,
    hidden: String,
) -> AnyElement {
    let shown = ui.screen.reveal.shows(part);
    let words = if shown { value.to_owned() } else { hidden };
    let value = div()
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_XXS))
        .child(setting_label(ui, words))
        .child(reveal_link(ui, id, part, shown));
    let trailing = div()
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_MD))
        .child(value)
        .child(edit(id));
    setting_row(ui, label, Vec::new(), Some(trailing.into_any_element()))
}

pub(super) fn contacts(ui: Ui<'_>) -> Vec<AnyElement> {
    let state = ui.handle.session().read(ui.cx).state();
    let mut rows = Vec::new();
    if let Some(address) = &state.account_email {
        let hidden = mask::email(address);
        rows.push(contact(
            ui,
            tr("settings.account.email"),
            "email",
            Reveal::Email,
            address,
            hidden,
        ));
    }
    if let Some(number) = &state.account_phone {
        let hidden = mask::phone(number);
        rows.push(contact(
            ui,
            tr("settings.account.phone_number"),
            "phone",
            Reveal::Phone,
            number,
            hidden,
        ));
    }
    rows
}
