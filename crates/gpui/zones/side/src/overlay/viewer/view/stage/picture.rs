use gpui::{
    AnyElement, App, Context, Corners, CursorStyle, Div, InteractiveElement, IntoElement,
    MouseButton, MouseDownEvent, MouseUpEvent, ObjectFit, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use selixyyap_core::chat::ChatMessage;
use selixyyap_gpui_kit::{Motion, animated, metrics};
use selixyyap_side::{fitted, full_picture_note, gallery, natural_size};

use crate::overlay::viewer::{
    media::Frame,
    state::{Shown, Viewer},
    view::chrome::surface,
};

fn loading_note(note: &'static str, cx: &App) -> Option<Div> {
    (!note.is_empty()).then(|| {
        div()
            .absolute()
            .bottom(px(metrics::SPACE_XXS))
            .w_full()
            .flex()
            .justify_center()
            .child(surface(cx).child(note))
    })
}

impl Viewer {
    pub(in crate::overlay::viewer::view) fn picture(
        &mut self,
        shown: &Shown,
        message: &ChatMessage,
        frame: &Frame,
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
        let view = (f32::from(viewport.width), f32::from(viewport.height));
        self.fitted = fitted(natural, view, gallery(message, true).len() > 1);
        let width = px(self.fitted.0 * frame.scale);
        let height = px(self.fitted.1 * frame.scale);
        let picture = div()
            .id("viewer-picture")
            .absolute()
            .left((viewport.width - width) / 2.0 + px(frame.offset.0))
            .top((viewport.height - height) / 2.0 + px(frame.offset.1))
            .w(width)
            .h(height)
            .children(image.map(|image| {
                let id = ("viewer-image", shown.index);
                let corners = Corners::default();
                animated(id, Motion::Media, image, ObjectFit::Contain, corners)
            }));
        let note = loading_note(full_picture_note(loaded), cx);
        div()
            .absolute()
            .size_full()
            .child(self.grabbable(picture, cx))
            .children(note)
            .into_any_element()
    }

    fn grabbable(
        &self,
        picture: gpui::Stateful<Div>,
        cx: &Context<'_, Self>,
    ) -> gpui::Stateful<Div> {
        let press = cx.listener(|viewer, event: &MouseDownEvent, _, cx| {
            cx.stop_propagation();
            viewer.zoom.press(event.position);
        });
        let release = cx.listener(|viewer, event: &MouseUpEvent, window, cx| {
            viewer.zoom.release(event.position, viewer.fitted, window);
            cx.notify();
        });
        let left = cx.listener(|viewer, inside: &bool, _, _| {
            if !inside {
                viewer.zoom.leave();
            }
        });
        let cursor = if self.zoom.zoomed {
            CursorStyle::ZoomOut
        } else {
            CursorStyle::ZoomIn
        };
        picture
            .cursor(cursor)
            .on_mouse_down(MouseButton::Left, press)
            .on_mouse_up(MouseButton::Left, release)
            .on_hover(left)
    }
}
