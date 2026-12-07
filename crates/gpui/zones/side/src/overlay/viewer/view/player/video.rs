use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, MouseButton, ParentElement, Styled,
    Window, div, img, px,
};
use selixyyap_core::{chat::ChatMessage, i18n::tr, links::openable};
use selixyyap_gpui_kit::{Button, Icon, IconButton, Spinner, metrics};
use selixyyap_side::{fitted, gallery, natural_size};

use crate::overlay::viewer::{
    media::video_of,
    state::{Shown, Viewer},
    view::chrome::surface,
};

impl Viewer {
    pub(in crate::overlay::viewer::view) fn video(
        &mut self,
        shown: &Shown,
        message: &ChatMessage,
        window: &mut Window,
        cx: &Context<'_, Self>,
    ) -> AnyElement {
        let attachment = &message.attachments[shown.index];
        let video = video_of(self.session.read(cx).state(), shown);
        let natural = natural_size(video.and_then(|video| video.size), attachment);
        let image = match &attachment.preview {
            Some(picture) if video.is_none_or(|video| video.frames.is_none()) => {
                let key = format!("{}/{}/poster", shown.item, shown.index);
                self.texture.show(key, picture, window)
            }
            _ => self.texture.image(),
        };
        let viewport = window.viewport_size();
        let room = (f32::from(viewport.width), f32::from(viewport.height));
        let (width, height) = fitted(natural, room, gallery(message, true).len() > 1);
        let loading = video.is_some_and(|video| video.loading);
        let playing = video.is_some_and(|video| video.playing);
        let error = video.and_then(|video| video.error.as_deref());
        let middle: Option<AnyElement> = match error {
            Some(error) => {
                let open = attachment
                    .url
                    .clone()
                    .filter(|url| openable(url))
                    .map(|url| {
                        Button::new("viewer-external", tr("common.open_link"))
                            .icon(Icon::ExternalLink)
                            .on_click(move |_, _, cx| cx.open_url(&url))
                    });
                let words = surface(cx).child(error.to_owned()).children(open);
                Some(words.into_any_element())
            }
            None if loading => Some(Spinner::new("viewer-loading").into_any_element()),
            None if !playing => {
                let play = IconButton::new("viewer-start", Icon::Play)
                    .tooltip(tr("playback.play"))
                    .on_click(cx.listener(|viewer, _, window, cx| viewer.toggle(window, cx)));
                Some(surface(cx).child(play).into_any_element())
            }
            None => None,
        };
        let screen = div()
            .id("viewer-video")
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .w(px(width))
            .h(px(height))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .children(image.map(|image| img(image).absolute().size_full()))
            .children(middle.map(|middle| div().absolute().child(middle)));
        div()
            .absolute()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(metrics::SPACE_XS))
            .child(screen)
            .children(video.map(|video| self.controls(video, cx)))
            .into_any_element()
    }
}
