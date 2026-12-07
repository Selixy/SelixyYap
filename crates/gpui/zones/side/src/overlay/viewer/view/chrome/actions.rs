use gpui::{Context, Div, InteractiveElement, ParentElement, Styled, div, px, transparent_black};
use selixyyap_core::{application::Action, chat::ChatMessage, i18n::tr, links::openable};
use selixyyap_gpui_kit::{Icon, IconButton, icon_hover_colors, metrics};

use super::top::control;
use crate::overlay::viewer::state::{Kind, Shown, Viewer};

fn action(id: &'static str, icon: Icon, label: Option<&'static str>) -> IconButton {
    let button = IconButton::new(id, icon)
        .plain()
        .glyph_size(metrics::VIEWER_ACTION_GLYPH)
        .w(px(metrics::VIEWER_ACTION - 2.0 * metrics::BORDER))
        .h(px(metrics::VIEWER_ACTION - 2.0 * metrics::BORDER));
    match label {
        Some(label) => button.tooltip(label),
        None => button,
    }
}

fn framed(button: IconButton) -> Div {
    let [ground, edge] = icon_hover_colors();
    div()
        .rounded(px(metrics::RADIUS_SM))
        .border(px(metrics::BORDER))
        .border_color(transparent_black())
        .hover(move |style| style.bg(ground).border_color(edge))
        .child(button)
}

impl Viewer {
    pub(super) fn actions(
        &self,
        shown: &Shown,
        message: &ChatMessage,
        cx: &Context<'_, Self>,
    ) -> Div {
        let attachment = &message.attachments[shown.index];
        let [zoom, forward] = self.leading(shown, message, cx);
        let save = (shown.kind == Kind::Video).then(|| {
            action(
                "viewer-save",
                Icon::Download,
                Some(tr("image_viewer.save_video")),
            )
            .on_click(cx.listener(|viewer, _, _, cx| viewer.save(cx)))
        });
        let url = attachment.url.clone().filter(|url| openable(url));
        let open = url.map(|url| {
            let label = Some(tr("image_viewer.open_in_browser"));
            action("viewer-open", Icon::ExternalLink, label)
                .on_click(move |_, _, cx| cx.open_url(&url))
        });
        let hint = (!self.menu).then(|| tr("common.more"));
        let more = action("viewer-more", Icon::Ellipsis, hint).on_click(cx.listener(
            |viewer, _, _, cx| {
                viewer.menu = !viewer.menu;
                cx.notify();
            },
        ));
        control(cx)
            .absolute()
            .top(px(metrics::VIEWER_MARGIN_Y))
            .right(px(metrics::VIEWER_ACTIONS_END))
            .p(px(metrics::VIEWER_ACTIONS_PADDING))
            .gap(px(metrics::SPACE_XXS))
            .children(
                [zoom, forward, save, open, Some(more)]
                    .into_iter()
                    .flatten()
                    .map(framed),
            )
    }

    fn leading(
        &self,
        shown: &Shown,
        message: &ChatMessage,
        cx: &Context<'_, Self>,
    ) -> [Option<IconButton>; 2] {
        let zoom = (shown.kind == Kind::Picture).then(|| {
            let (icon, label) = if self.zoom.zoomed {
                (Icon::ViewerZoomOut, "image_viewer.zoom_out")
            } else {
                (Icon::ViewerZoomIn, "image_viewer.zoom_in")
            };
            action("viewer-zoom", icon, Some(tr(label))).on_click(cx.listener(
                |viewer, _, _, cx| {
                    viewer.zoom.set_zoomed(!viewer.zoom.zoomed);
                    cx.notify();
                },
            ))
        });
        let forward = message.can_forward.then(|| {
            let item = message.item.clone();
            let label = Some(tr("menus.forward"));
            action("viewer-forward", Icon::Forward, label).on_click(cx.listener(
                move |viewer, _, window, cx| {
                    viewer.finish(window, cx);
                    viewer.dispatch(Action::StartForward(item.clone()), cx);
                },
            ))
        });
        [zoom, forward]
    }
}
