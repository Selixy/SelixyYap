use std::sync::Arc;

use gpui::{
    AnyElement, Context, Corners, Div, InteractiveElement, IntoElement, MouseButton, ObjectFit,
    ParentElement, RenderImage, Stateful, StatefulInteractiveElement, Styled, Window, div, px,
};
use selixyyap_core::{chat::ChatMessage, i18n::tr};
use selixyyap_gpui_kit::{Icon, IconButton, Motion, animated, metrics, viewer_shade_color};
use selixyyap_side::{gallery, square};

use super::top::control;
use crate::overlay::viewer::{
    media::{Frame, Texture},
    state::{Shown, Viewer},
};

impl Viewer {
    pub(super) fn gallery(
        &mut self,
        shown: &Shown,
        message: &ChatMessage,
        frame: &Frame,
        window: &mut Window,
        cx: &Context<'_, Self>,
    ) -> Vec<AnyElement> {
        let media = gallery(message, true);
        if media.len() < 2 {
            return Vec::new();
        }
        let top = (window.viewport_size().height - px(metrics::VIEWER_CONTROL)) / 2.0;
        let arrow = |id, icon, label, by: isize| {
            let button = IconButton::new(id, icon)
                .plain()
                .glyph_size(metrics::VIEWER_CONTROL_GLYPH)
                .tooltip(tr(label))
                .w_full()
                .h_full()
                .on_click(cx.listener(move |viewer, _, window, cx| viewer.step(by, window, cx)));
            control(cx)
                .absolute()
                .top(top)
                .size(px(metrics::VIEWER_CONTROL))
                .opacity(frame.chrome)
                .child(button)
        };
        let previous = arrow(
            "viewer-previous",
            Icon::ViewerPrevious,
            "image_viewer.previous",
            -1,
        );
        let next = arrow("viewer-next", Icon::ViewerNext, "common.next", 1);
        let strip = self.thumbnails(shown, message, &media, window, cx);
        vec![
            previous
                .left(px(metrics::VIEWER_MARGIN_X))
                .into_any_element(),
            next.right(px(metrics::VIEWER_MARGIN_X)).into_any_element(),
            strip.opacity(frame.chrome).into_any_element(),
        ]
    }

    fn thumbnails(
        &mut self,
        shown: &Shown,
        message: &ChatMessage,
        media: &[usize],
        window: &mut Window,
        cx: &Context<'_, Self>,
    ) -> Div {
        self.thumbs
            .resize_with(message.attachments.len(), Texture::default);
        let mut strip = div()
            .absolute()
            .bottom(px(metrics::VIEWER_MARGIN_Y))
            .w_full()
            .flex()
            .justify_center()
            .gap(px(metrics::VIEWER_THUMB_GAP));
        for (place, &index) in media.iter().enumerate() {
            let preview = message.attachments[index].preview.as_ref();
            let image = preview.and_then(|picture| {
                let key = format!("{}/{index}", shown.item);
                self.thumbs[index].show_made(key, || square(picture), window)
            });
            let ends = (place == 0, place + 1 == media.len());
            let thumb = self.thumb(shown, index, ends, image, cx);
            strip = strip.child(thumb);
        }
        strip
    }

    fn thumb(
        &self,
        shown: &Shown,
        index: usize,
        (first, last): (bool, bool),
        image: Option<Arc<RenderImage>>,
        cx: &Context<'_, Self>,
    ) -> Stateful<Div> {
        let item = shown.item.clone();
        let corner = |end: bool| {
            px(if end {
                metrics::RADIUS_SM
            } else {
                metrics::VIEWER_THUMB_RADIUS
            })
        };
        let (left, right) = (corner(first), corner(last));
        let shade = (index != shown.index).then(|| {
            let shade = div().absolute().top_0().left_0().size_full();
            let shade = shade.bg(viewer_shade_color());
            shade.rounded_l(left).rounded_r(right)
        });
        div()
            .id(("viewer-thumb", index))
            .relative()
            .size(px(metrics::VIEWER_THUMB))
            .cursor_pointer()
            .children(image.map(|image| {
                let corners = Corners {
                    top_left: left,
                    bottom_left: left,
                    top_right: right,
                    bottom_right: right,
                };
                let id = ("viewer-thumb-image", index);
                animated(id, Motion::Media, image, ObjectFit::Cover, corners)
            }))
            .children(shade)
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(move |viewer, _, window, cx| {
                viewer.request(item.clone(), index, window, cx);
            }))
    }
}
