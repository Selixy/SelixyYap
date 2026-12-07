use gpui::{
    Context, Entity, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    MouseMoveEvent, ParentElement, Render, Styled, Window, div, px,
};
use selixyyap_chat::Surface;
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{ButtonSize, Icon, IconButton, Level, ground, metrics, theme};
use selixyyap_gpui_session::Session;
use selixyyap_gpui_signin::signed_in;

use super::{
    caption::captions,
    inbox::inbox_button,
    place::{Place, window_title},
};

pub const TITLE_BAR_HEIGHT: f32 = 32.0;
const HELP_URL: &str = "https://support.discord.com";

pub struct TitleBar {
    session: Entity<Session>,
    armed: bool,
    title: String,
}

impl TitleBar {
    pub fn new(session: Entity<Session>, window: &mut Window, cx: &mut Context<'_, Self>) -> Self {
        cx.observe(&session, |_, _, cx| cx.notify()).detach();
        cx.observe_window_activation(window, |_, _, cx| cx.notify())
            .detach();
        Self {
            session,
            armed: false,
            title: String::new(),
        }
    }

    fn press(&mut self, event: &MouseDownEvent, window: &mut Window, _: &mut Context<'_, Self>) {
        self.armed = event.click_count == 1;
        if event.click_count == 2 {
            window.zoom_window();
        }
    }

    fn drag(&mut self, event: &MouseMoveEvent, window: &mut Window, _: &mut Context<'_, Self>) {
        if self.armed && event.pressed_button == Some(MouseButton::Left) {
            self.armed = false;
            window.start_window_move();
        }
    }
}

impl Render for TitleBar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        Session::sync_later(&self.session, window);
        let chat = Session::chat(&self.session, Surface::default(), cx);
        let state = self.session.read(cx).state();
        let title = match signed_in(state) {
            true => window_title(state),
            false => "SelixyYap".to_owned(),
        };
        if self.title != title {
            window.set_window_title(&title);
            self.title = title;
        }
        let place = signed_in(state).then(|| Place::of(state));
        let middle = place.map(|place| place.label(&chat, window.is_window_active(), cx));
        let room = window.viewport_size().height;
        let inbox = signed_in(state).then(|| inbox_button(&self.session, room, cx));
        let help = signed_in(state).then(|| {
            div()
                .flex()
                .flex_none()
                .px(px(metrics::SPACE_XXS))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    IconButton::new("title-help", Icon::HelpCircle)
                        .size(ButtonSize::Xs)
                        .plain()
                        .tooltip(tr("window_bar.help"))
                        .on_click(|_, _, cx| cx.open_url(HELP_URL)),
                )
        });
        ground(cx, Level::Higher, theme(cx).sidebar)
            .id("title-bar")
            .relative()
            .flex()
            .flex_none()
            .justify_end()
            .items_center()
            .w_full()
            .h(px(TITLE_BAR_HEIGHT))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::press))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|bar, _, _, _| bar.armed = false),
            )
            .on_mouse_down_out(cx.listener(|bar, _, _, _| bar.armed = false))
            .on_mouse_move(cx.listener(Self::drag))
            .on_mouse_down(MouseButton::Right, |event, window, _| {
                window.show_window_menu(event.position);
            })
            .children(middle)
            .children(inbox)
            .children(help)
            .children(captions(window, cx))
    }
}
