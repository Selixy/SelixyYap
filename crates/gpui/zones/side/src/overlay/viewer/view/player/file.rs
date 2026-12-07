use gpui::{AnyElement, Context, FontWeight, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{
    chat::{ChatMessage, file_size},
    i18n::tr,
    links::openable,
};
use selixyyap_gpui_kit::{Button, ButtonKind, Glyph, Icon, color, metrics, theme};

use crate::overlay::viewer::{
    state::{Shown, Viewer},
    view::chrome::surface,
};

const CARD_WIDTH: f32 = metrics::MODAL_SMALL_WIDTH;

impl Viewer {
    pub(in crate::overlay::viewer::view) fn file(
        &self,
        shown: &Shown,
        message: &ChatMessage,
        cx: &Context<'_, Self>,
    ) -> AnyElement {
        let attachment = &message.attachments[shown.index];
        let theme = theme(cx);
        let size = attachment.size.map(|size| {
            div()
                .text_size(px(metrics::TIME_TEXT_SIZE))
                .text_color(color(theme.muted))
                .child(file_size(size))
        });
        let words = div()
            .flex_1()
            .min_w_0()
            .child(
                div()
                    .truncate()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(attachment.name.clone()),
            )
            .children(size);
        let save = (!self.session.read(cx).state().preview).then(|| {
            Button::new("viewer-file-save", tr("common.save"))
                .icon(Icon::Download)
                .on_click(cx.listener(|viewer, _, _, cx| viewer.save(cx)))
        });
        let open = attachment
            .url
            .clone()
            .filter(|url| openable(url))
            .map(|url| {
                Button::new("viewer-file-open", tr("common.open_link"))
                    .kind(ButtonKind::Secondary)
                    .icon(Icon::ExternalLink)
                    .on_click(move |_, _, cx| cx.open_url(&url))
            });
        let card = surface(cx)
            .w(px(CARD_WIDTH))
            .child(Glyph::new(Icon::File).color(color(theme.secondary)))
            .child(words)
            .children(save)
            .children(open);
        div()
            .absolute()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(card)
            .into_any_element()
    }
}
