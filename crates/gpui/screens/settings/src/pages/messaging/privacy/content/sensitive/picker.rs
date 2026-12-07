use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, px,
};
use selixyyap_core::{
    application::Action,
    i18n::tr,
    selixyyap_discord::{
        content_filter::{Filters, Media, Redaction},
        privacy::Change,
    },
};
use selixyyap_gpui_kit::{Glyph, Icon, metrics};

use crate::common::{
    Dropdown, FILTER_CHEVRON, FILTER_SELECT_HEIGHT, FILTER_SELECT_WIDTH, Pick, Ui,
};

fn look(redaction: Redaction) -> (Icon, &'static str) {
    match redaction {
        Redaction::Show => (Icon::FilterShow, "settings.messaging.filter_show"),
        Redaction::Blur => (Icon::FilterBlur, "settings.messaging.filter_blur"),
        Redaction::Block => (Icon::FilterBlock, "settings.messaging.filter_block"),
    }
}

fn picks(
    ui: Ui<'_>,
    media: Media,
    filters: Filters,
    slot: fn(&mut Filters) -> &mut Redaction,
) -> Vec<Pick> {
    let current = *slot(&mut { filters });
    [Redaction::Show, Redaction::Blur, Redaction::Block]
        .into_iter()
        .map(|redaction| {
            let mut next = filters;
            *slot(&mut next) = redaction;
            let send = ui
                .handle
                .send(move || Action::ChangePrivacy(Change::ContentFilter(media, next)));
            let (icon, key) = look(redaction);
            Pick::new(tr(key), send)
                .icon(icon)
                .chosen(redaction == current)
        })
        .collect()
}

pub(super) fn picker(
    ui: Ui<'_>,
    id: &'static str,
    media: Media,
    filters: Filters,
    slot: fn(&mut Filters) -> &mut Redaction,
) -> AnyElement {
    let (icon, key) = look(*slot(&mut { filters }));
    let picks = picks(ui, media, filters, slot);
    let open = ui.handle.act(move |screen, event, _| {
        screen.menu = Some(Dropdown::new(event.position(), picks.clone()));
    });
    let ink = ui.ink(|theme| theme.text);
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .w(px(FILTER_SELECT_WIDTH))
        .h(px(FILTER_SELECT_HEIGHT))
        .pl(px(metrics::SPACE_SM))
        .pr(px(metrics::SPACE_XS))
        .gap(px(metrics::SPACE_XS))
        .cursor_pointer()
        .text_size(px(metrics::TEXT_SIZE))
        .text_color(ink)
        .child(Glyph::new(icon).size(metrics::ICON_SMALL).color(ink))
        .child(div().flex_1().child(tr(key)))
        .child(
            Glyph::new(Icon::ChevronDown)
                .size(FILTER_CHEVRON)
                .color(ink),
        )
        .on_click(open)
        .into_any_element()
}
