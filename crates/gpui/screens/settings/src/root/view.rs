use gpui::{
    Context, InteractiveElement, IntoElement, KeyDownEvent, ParentElement, Render, Styled, Window,
    div, point, px,
};
use selixyyap_chat::Surface;
use selixyyap_gpui_session::Session;

use super::Settings;
use crate::{
    common::{Handle, SettingsWindow, Ui},
    frame::{account_header, groups, logout_dialog, nav_footer, search_field},
    pages::{Section, page_pinned, page_sections},
};

impl Render for Settings {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        if !self.open {
            return div();
        }
        let session = self.session.clone();
        let chat = Session::chat(&session, Surface::Preview, cx);
        let handle = Handle::new(session.clone(), cx.entity().downgrade());
        let focus = self.focus.clone();
        let keys = cx.listener(|screen, event: &KeyDownEvent, _, cx| {
            if event.keystroke.key == "escape" {
                screen.escape(cx);
            }
        });
        self.scroll_nav(window, cx);
        let query = self.search.read(cx).text().to_owned();
        let nav = groups(self, &query, cx);
        let editing = cx.listener(|screen, _, _, cx| {
            screen.select(Section::Profile, cx);
        });
        let close = cx.listener(|screen, _, _, cx| {
            screen.close(cx);
        });
        let app = session.read(cx).app();
        let ui = Ui::new(self, app, &chat, &handle, cx);
        let header = account_header(
            ui,
            self.section == Section::Profile,
            std::rc::Rc::new(editing),
        );
        let frame = SettingsWindow {
            title: self.section.title().into(),
            header,
            search: search_field(&self.search, cx).into_any_element(),
            groups: nav,
            sections: page_sections(ui, self.section, &self.profile),
            pinned: page_pinned(ui, self.section),
            footer: Some(nav_footer(ui)),
            scroll: self.scroll.clone(),
            nav: self.nav.clone(),
        }
        .view(ui, close);
        let shown = if self.section == Section::Profile {
            self.profile.clone().into_any_element()
        } else {
            frame
        };
        let popup = self
            .menu
            .as_ref()
            .map(|menu| crate::common::dropdown(ui, menu));
        let asking = self.logging_out.then(|| logout_dialog(ui));
        let size = window.viewport_size();
        Session::sync_later(&session, window);
        div()
            .absolute()
            .child(
                gpui::anchored().position(point(px(0.), px(0.))).child(
                    div()
                        .id("user-settings")
                        .track_focus(&focus)
                        .on_key_down(keys)
                        .occlude()
                        .w(size.width)
                        .h(size.height)
                        .child(shown),
                ),
            )
            .children(popup)
            .children(asking)
    }
}
