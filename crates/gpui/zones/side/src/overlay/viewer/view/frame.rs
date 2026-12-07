use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, MouseButton, MouseMoveEvent,
    ParentElement, Render, Styled, Window, anchored, black, deferred, div, point, px,
};
use selixyyap_chat::{Surface, whole_text};
use selixyyap_core::chat::ChatMessage;
use selixyyap_gpui_kit::VIEWER_SCRIM_ALPHA;
use selixyyap_gpui_session::Session;

use crate::overlay::viewer::{
    media::Frame,
    state::{Kind, Shown, Viewer},
};

const ABOVE: usize = 2;

impl Viewer {
    fn body(
        &mut self,
        shown: &Shown,
        frame: &Frame,
        window: &mut Window,
        cx: &Context<'_, Self>,
    ) -> Option<(AnyElement, Vec<AnyElement>)> {
        let session = self.session.clone();
        let message: &ChatMessage = &session.read(cx).state().message(&shown.item)?.clone();
        let file = message.attachments.get(shown.index)?;
        let text = shown.kind == Kind::File && file.text.previews();
        let body = match shown.kind {
            Kind::Picture => self.picture(shown, message, frame, window, cx),
            Kind::Video => self.video(shown, message, window, cx),
            Kind::Voice => self.voice(shown, message, cx),
            Kind::File if text => {
                let ctx = Session::chat(&self.session, Surface::Timeline, cx);
                let height = window.viewport_size().height;
                let whole = whole_text(message, &ctx, shown.index, height, cx);
                let middle = div().size_full().flex().items_center().justify_center();
                middle.child(whole).into_any_element()
            }
            Kind::File => self.file(shown, message, cx),
        };
        let chrome = if text {
            Vec::new()
        } else {
            self.chrome(shown, message, frame, window, cx)
        };
        Some((body, chrome))
    }

    fn pointer(
        &self,
        backdrop: gpui::Stateful<gpui::Div>,
        cx: &Context<'_, Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let press = cx.listener(|viewer, _, _, cx| {
            viewer.dismiss = true;
            viewer.menu = false;
            cx.notify();
        });
        let release = cx.listener(|viewer, _, window, cx| {
            viewer.zoom.leave();
            if std::mem::take(&mut viewer.dismiss) {
                viewer.close(window, cx);
            }
        });
        let drag = cx.listener(|viewer, event: &MouseMoveEvent, window, cx| {
            if viewer.zoom.drag(event.position, viewer.fitted, window) {
                cx.notify();
            }
        });
        backdrop
            .on_mouse_down(MouseButton::Left, press)
            .on_mouse_up(MouseButton::Left, release)
            .on_mouse_move(drag)
            .on_scroll_wheel(cx.listener(Self::wheel))
    }
}

impl Render for Viewer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let empty = || div().absolute().into_any_element();
        let Some(shown) = self.shown.clone() else {
            return empty();
        };
        let frame = self.zoom.frame();
        if self.zoom.closing && !frame.moving {
            cx.defer_in(window, Self::finish);
            return empty();
        }
        let Some((body, chrome)) = self.body(&shown, &frame, window, cx) else {
            return empty();
        };
        Session::sync_later(&self.session, window);
        if frame.moving {
            window.request_animation_frame();
        }
        let viewport = window.viewport_size();
        let backdrop = div()
            .id("viewer")
            .track_focus(self.hold.handle())
            .on_key_down(cx.listener(Self::key))
            .occlude()
            .relative()
            .overflow_hidden()
            .w(viewport.width)
            .h(viewport.height)
            .bg(black().opacity(VIEWER_SCRIM_ALPHA * frame.opacity));
        let content = div()
            .absolute()
            .size_full()
            .opacity(frame.opacity)
            .child(body)
            .children(chrome);
        let backdrop = self.pointer(backdrop, cx).child(content);
        let overlay = anchored().position(point(px(0.0), px(0.0))).child(backdrop);
        deferred(overlay).with_priority(ABOVE).into_any_element()
    }
}
