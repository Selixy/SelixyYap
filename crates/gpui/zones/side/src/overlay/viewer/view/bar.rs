use gpui::{
    App, ClipboardItem, Context, Div, FontWeight, InteractiveElement, MouseButton, ParentElement,
    Styled, div, px,
};
use selixyyap_core::{chat::ChatMessage, i18n::tr, links::openable};
use selixyyap_gpui_kit::{Icon, IconButton, color, floating_surface, metrics, theme};
use selixyyap_side::{gallery, gallery_place, media_offers};

use crate::overlay::viewer::state::{Shown, Viewer};

const STEP_INSET: f32 = metrics::SPACE_MD;

pub(super) fn surface(cx: &App) -> Div {
    floating_surface(cx)
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_XS))
        .p(px(metrics::SPACE_XS))
        .rounded(px(metrics::RADIUS_SM))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
}

impl Viewer {
    pub(super) fn bar(&self, shown: &Shown, message: &ChatMessage, cx: &Context<'_, Self>) -> Div {
        let attachment = &message.attachments[shown.index];
        let preview = self.session.read(cx).state().preview;
        let url = attachment.url.clone();
        let offers = media_offers(attachment.video, preview, url.is_some());
        let place = gallery_place(&gallery(message, true), shown.index);
        let words = div()
            .flex_1()
            .min_w_0()
            .px(px(metrics::SPACE_XS))
            .child(
                div()
                    .truncate()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(attachment.name.clone()),
            )
            .children(place.map(|place| {
                div()
                    .text_size(px(metrics::TIME_TEXT_SIZE))
                    .text_color(color(theme(cx).muted))
                    .child(place)
            }));
        let save = offers.save.then(|| {
            IconButton::new("viewer-save", Icon::Download)
                .tooltip(tr("common.save"))
                .on_click(cx.listener(|viewer, _, _, cx| viewer.save(cx)))
        });
        let links = url.filter(|_| offers.link).map(|url| {
            let (copied, opened) = (url.to_string(), url.to_string());
            let copy = IconButton::new("viewer-copy", Icon::Link)
                .tooltip(tr("common.copy_link"))
                .on_click(move |_, _, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(copied.clone()));
                });
            let open = openable(&url).then(|| {
                IconButton::new("viewer-open", Icon::ExternalLink)
                    .tooltip(tr("common.open_link"))
                    .on_click(move |_, _, cx| cx.open_url(&opened))
            });
            [Some(copy), open]
        });
        let close = IconButton::new("viewer-close", Icon::X)
            .tooltip(tr("common.close"))
            .on_click(cx.listener(|viewer, _, window, cx| viewer.close(window, cx)));
        let bar = surface(cx)
            .w_full()
            .child(words)
            .children(save)
            .children(links.into_iter().flatten().flatten())
            .child(close);
        div()
            .absolute()
            .top(px(metrics::SPACE_XS))
            .left(px(metrics::SPACE_MD))
            .right(px(metrics::SPACE_MD))
            .child(bar)
    }

    pub(super) fn steps(
        &self,
        shown: &Shown,
        message: &ChatMessage,
        cx: &Context<'_, Self>,
    ) -> Option<[Div; 2]> {
        gallery_place(&gallery(message, true), shown.index)?;
        let step = |id: &'static str, icon, by: isize| {
            let button = IconButton::new(id, icon)
                .on_click(cx.listener(move |viewer, _, window, cx| viewer.step(by, window, cx)));
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .flex()
                .items_center()
                .child(surface(cx).child(button))
        };
        Some([
            step("viewer-previous", Icon::ChevronLeft, -1).left(px(STEP_INSET)),
            step("viewer-next", Icon::ChevronRight, 1).right(px(STEP_INSET)),
        ])
    }
}
