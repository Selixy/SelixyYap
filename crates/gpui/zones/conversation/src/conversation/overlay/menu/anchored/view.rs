use gpui::{Context, IntoElement, ParentElement, Render, Window, div};
use selixyyap_gpui_nav::{bell_menu, person_menu, profile_menu};

use super::{Anchor, AnchoredMenu};

impl Render for AnchoredMenu {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let Some(open) = &self.open else {
            return div();
        };
        let this = cx.weak_entity();
        let dismiss = move |window: &mut Window, cx: &mut gpui::App| {
            this.update(cx, |menu, cx| menu.close(window, cx)).ok();
        };
        let menu = match &open.target {
            Anchor::Person(user) => {
                person_menu(&self.session, user, open.position, &self.focus, dismiss, cx)
            }
            Anchor::Bell(room) => {
                bell_menu(&self.session, room, open.position, &self.focus, dismiss, cx)
            }
            Anchor::Profile(user, menu) => profile_menu(
                &self.session,
                user,
                *menu,
                open.position,
                &self.focus,
                dismiss,
                cx,
            ),
        };
        div().child(menu)
    }
}
