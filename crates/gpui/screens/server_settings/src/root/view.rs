use gpui::{
    Context, InteractiveElement, IntoElement, KeyDownEvent, ParentElement, Render, Styled, Window,
    div, point, px,
};
use selixyyap_chat::Surface;
use selixyyap_gpui_session::Session;

use super::ServerSettings;
use crate::{
    common::{Handle, Ui, dropdown, server_screen},
    pages::channel_screen,
};

impl Render for ServerSettings {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        if self.shown.is_none() {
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
        let app = session.read(cx).app();
        let ui = Ui::new(self, app, &chat, &handle, cx);
        let frame = match &app.state.channel_settings {
            Some(channel) => Some(channel_screen(ui, channel)),
            None => app
                .state
                .server_settings
                .as_ref()
                .map(|server| server_screen(ui, server)),
        };
        let menu = self.local.menu.as_ref().map(|menu| dropdown(ui, menu));
        let size = window.viewport_size();
        Session::sync_later(&session, window);
        div()
            .absolute()
            .child(
                gpui::anchored().position(point(px(0.), px(0.))).child(
                    div()
                        .id("server-settings")
                        .track_focus(&focus)
                        .on_key_down(keys)
                        .occlude()
                        .w(size.width)
                        .h(size.height)
                        .children(frame.into_iter().flatten()),
                ),
            )
            .children(menu)
    }
}
