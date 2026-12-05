use gpui::{
    AnyElement, AppContext, Context, InteractiveElement, IntoElement, ParentElement, Render,
    SharedString, Stateful, StatefulInteractiveElement, Styled, Window, div, px,
};
use selixyyap_core::application::{Action, RoleInput};
use selixyyap_gpui_kit::{color, metrics, theme};

use crate::common::Ui;

pub(super) const HANDLE: f32 = 20.0;
const DOT: f32 = 3.0;
const DIM: f32 = 0.5;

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

fn dots(ui: Ui<'_>) -> gpui::Div {
    let column = || {
        div()
            .flex()
            .flex_col()
            .gap(px(DOT))
            .children((0..3).map(|_| {
                div()
                    .size(px(DOT))
                    .rounded(px(DOT))
                    .bg(ui.ink(|theme| theme.muted))
            }))
    };
    div().flex().gap(px(DOT)).child(column()).child(column())
}

pub(super) fn handle(ui: Ui<'_>, index: usize, dragged: Option<Dragged>) -> AnyElement {
    let frame = div().flex().flex_none().justify_center().w(px(HANDLE));
    let Some(dragged) = dragged else {
        return frame.into_any_element();
    };
    frame
        .id(("role-handle", index))
        .cursor_pointer()
        .opacity(DIM)
        .hover(|style| style.opacity(1.0))
        .child(dots(ui))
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
