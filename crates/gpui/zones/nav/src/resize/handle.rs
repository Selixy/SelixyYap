// The invisible strip on the sidebar's right edge: dragging it resizes the sidebar.
use gpui::{
    AppContext, Context, CursorStyle, DragMoveEvent, Empty, Entity, InteractiveElement, IntoElement,
    MouseButton, MouseDownEvent, ParentElement, Render, StatefulInteractiveElement, Styled,
    Window, div, prelude::FluentBuilder, px,
};
use selixyyap_gpui_kit::{color, metrics, theme};
use selixyyap_gpui_session::Session;

use super::width::{Width, sidebar_width};

struct Dragged;

pub struct SidebarHandle {
    width: Entity<Width>,
}

impl SidebarHandle {
    pub fn new(session: &Entity<Session>, cx: &mut Context<'_, Self>) -> Self {
        let width = Width::shared(session, cx);
        cx.observe(&width, |_, _, cx| cx.notify()).detach();
        Self { width }
    }
}

impl Render for SidebarHandle {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let dragging = self.width.read(cx).dragging();
        let strong = color(theme(cx).text).opacity(metrics::SIDEBAR_HANDLE_OPACITY);
        let left = sidebar_width(cx) - metrics::SIDEBAR_HANDLE_WIDTH;
        let width = self.width.clone();
        let (down, moved, up) = (width.clone(), width.clone(), width.clone());
        let release = move |_: &gpui::MouseUpEvent, _: &mut Window, cx: &mut gpui::App| {
            up.update(cx, |width, cx| width.finish(cx));
        };
        let released = release.clone();
        div()
            .id("sidebar-handle")
            .absolute()
            .top_0()
            .bottom_0()
            .cursor(CursorStyle::ResizeLeftRight)
            .map(|handle| match dragging {
                true => handle.left_0().w(window.viewport_size().width),
                false => handle
                    .left(px(left))
                    .w(px(metrics::SIDEBAR_HANDLE_WIDTH))
                    .hover(move |style| style.bg(strong)),
            })
            .when(dragging, |handle| {
                let strip = div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left(px(left))
                    .w(px(metrics::SIDEBAR_HANDLE_WIDTH))
                    .bg(strong);
                handle.child(strip)
            })
            .on_mouse_down(MouseButton::Left, move |event: &MouseDownEvent, _, cx| {
                cx.stop_propagation();
                down.update(cx, |width, cx| width.begin(event.position.x.into(), cx));
            })
            .on_drag(Dragged, |_, _, _, cx| cx.new(|_| Empty))
            .on_drag_move(move |event: &DragMoveEvent<Dragged>, _, cx| {
                moved.update(cx, |width, cx| width.follow(event.event.position.x.into(), cx));
            })
            .on_mouse_up(MouseButton::Left, release)
            .on_mouse_up_out(MouseButton::Left, released)
    }
}
