use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    ParentElement, Styled, Window, div, img, px,
};
use selixyyap_core::chat::ChatMessage;
use selixyyap_gpui_kit::metrics;
use selixyyap_side::{fitted, full_picture_note, natural_size};

use super::bar::surface;
use crate::overlay::viewer::state::{Shown, Viewer};

impl Viewer {
    pub(super) fn picture(
        &mut self,
        shown: &Shown,
        message: &ChatMessage,
        window: &mut Window,
        cx: &Context<'_, Self>,
    ) -> AnyElement {
        let attachment = &message.attachments[shown.index];
        let state = self.session.read(cx).state();
        let viewer = state.viewer.as_ref();
        let loaded = viewer.and_then(|viewer| viewer.pictures.get(&shown.index));
        let full = match loaded {
            Some(Some(Ok(picture))) => Some(picture),
            _ => None,
        };
        let natural = natural_size(full.map(|full| (full.width, full.height)), attachment);
        let image = full.or(attachment.preview.as_ref()).and_then(|picture| {
            let (item, index) = (&shown.item, shown.index);
            let key = format!("{item}/{index}/{}x{}", picture.width, picture.height);
            self.texture.show(key, picture, window)
        });
        let viewport = window.viewport_size();
        let room = (f32::from(viewport.width), f32::from(viewport.height));
        let (width, height) = fitted(natural, room);
        let scale = self.zoom.scale();
        let (width, height) = (px(width * scale), px(height * scale));
        let press = cx.listener(|viewer, event: &MouseDownEvent, _, cx| {
            cx.stop_propagation();
            viewer.zoom.press(event.position);
        });
        let picture = div()
            .id("viewer-picture")
            .absolute()
            .left((viewport.width - width) / 2.0 + self.zoom.offset.x)
            .top((viewport.height - height) / 2.0 + self.zoom.offset.y)
            .w(width)
            .h(height)
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, press)
            .children(image.map(|image| img(image).size_full()));
        let note = full_picture_note(loaded);
        let note = (!note.is_empty()).then(|| {
            div()
                .absolute()
                .bottom(px(metrics::SPACE_LG))
                .w_full()
                .flex()
                .justify_center()
                .child(surface(cx).child(note))
        });
        div()
            .absolute()
            .size_full()
            .child(picture)
            .children(note)
            .into_any_element()
    }
}
