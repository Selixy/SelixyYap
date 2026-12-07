use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use selixyyap_gpui_kit::{color, metrics, theme};
use selixyyap_gpui_session::Session;

use super::popout::WIDTH;
use crate::{
    overlay::card::{
        PersonCard,
        face::{status_menu, switch_menu},
    },
    people::profile::{SheetLook, edge, profile_scope},
};

impl Render for PersonCard {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let root = div().absolute();
        let Some(view) = self.session.read(cx).state().profile.clone() else {
            return root;
        };
        Session::sync_later(&self.session, window);
        let _scope = profile_scope(&view.profile);
        let look = SheetLook::in_session(&self.session, &view, color(theme(cx).raised), cx);
        let effect = self.sheet.effect(&view, &look);
        let width = if view.large {
            metrics::PROFILE_FULL_WIDTH
        } else {
            WIDTH
        };
        let content = self.content(&view, &look, width, cx);
        if view.large {
            let modal = self.full(&view, look, (content, effect), window, cx);
            return root.child(modal);
        }
        let right = px(metrics::ACCOUNT_PANEL_SPACING + WIDTH + edge(&view.profile));
        let status = view
            .account
            .then(|| status_menu(&self.session, &self.status, right, cx))
            .flatten();
        let switch = view
            .account
            .then(|| switch_menu(&self.session, &self.status, (right, &look.chat), cx))
            .flatten();
        root.child(self.popout(content, effect, (&look, &*view), window))
            .children(status)
            .children(switch)
    }
}
