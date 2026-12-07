use gpui::{
    AnyElement, AppContext, Context, InteractiveElement, IntoElement, ParentElement, Render,
    SharedString, Stateful, StatefulInteractiveElement, Styled, Window, div, px,
};
use selixyyap_core::application::{Action, RoleInput};
use selixyyap_gpui_kit::{Glyph, Icon, color, metrics, theme};

use super::row::GROUP;
use crate::common::Ui;

pub(super) const HANDLE: f32 = 32.0;

pub(super) struct Dragged {
    pub role: String,
    pub name: SharedString,
}

struct Ghost {
    name: SharedString,
}

impl Render for Ghost {
    fn render(&mut self, _: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let theme = theme(cx);
        div()
            .px(px(metrics::SPACE_SM))
            .py(px(metrics::SPACE_XS))
            .rounded(px(metrics::RADIUS_XS))
            .bg(color(theme.raised))
            .text_color(color(theme.text))
            .text_size(px(metrics::TEXT_SIZE))
            .child(self.name.clone())
    }
}

pub(super) fn handle(ui: Ui<'_>, index: usize, dragged: Option<Dragged>) -> AnyElement {
    let frame = div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .w(px(HANDLE));
    let Some(dragged) = dragged else {
        return frame.into_any_element();
    };
    frame
        .id(("role-handle", index))
        .cursor_pointer()
        .opacity(0.0)
        .group_hover(GROUP, |style| style.opacity(1.0))
        .child(
            Glyph::new(Icon::Drag)
                .size(metrics::ICON_SMALL)
                .color(ui.ink(|theme| theme.secondary)),
        )
        .on_drag(dragged, |dragged, _, _, cx| {
            let name = dragged.name.clone();
            cx.new(|_| Ghost { name })
        })
        .into_any_element()
}

pub(super) fn drop_target(row: Stateful<gpui::Div>, ui: Ui<'_>, to: usize) -> Stateful<gpui::Div> {
    let session = ui.handle.session().clone();
    let lit = ui.ink(|theme| theme.row_hover);
    row.drag_over::<Dragged>(move |style, _, _, _| style.bg(lit))
        .on_drop(move |dragged: &Dragged, _, cx| {
            let input = RoleInput::Move {
                role: dragged.role.clone(),
                to,
            };
            session.update(cx, |session, cx| {
                session.dispatch(Action::Roles(input), cx);
            });
        })
}
