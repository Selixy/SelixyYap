use std::{cell::Cell, rc::Rc};

use gpui::{App, IntoElement, RenderOnce, TestAppContext, Window, div, point, px, size};

use super::{guard::scoped, standard_light, themed};

#[derive(IntoElement)]
struct Probe(Rc<Cell<bool>>);

impl RenderOnce for Probe {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.0.set(scoped().is_some());
        div()
    }
}

#[gpui::test]
fn a_component_rendered_later_still_sees_the_theme(cx: &mut TestAppContext) {
    let seen = Rc::new(Cell::new(false));
    let probe = Probe(seen.clone());
    let window = cx.add_empty_window();
    window.draw(point(px(0.), px(0.)), size(px(100.), px(100.)), |_, _| {
        themed(standard_light(), probe)
    });
    assert!(seen.get());
    assert!(scoped().is_none());
}
