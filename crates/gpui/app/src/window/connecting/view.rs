use std::{sync::Arc, time::Duration};

use gpui::{
    Animation, AnimationExt, Context, Entity, InteractiveElement, IntoElement, MouseButton,
    ParentElement, Render, RenderImage, Styled, Task, Window, div, ease_out_quint,
};
use selixyyap_gpui_kit::{Level, ground, theme};
use selixyyap_gpui_session::Session;

use super::{problems::problems, spinner, tip};

const FADE: Duration = Duration::from_millis(200);
const PROBLEMS_AFTER: Duration = Duration::from_secs(10);

pub(crate) struct Connecting {
    session: Entity<Session>,
    shown: bool,
    painted: bool,
    turns: usize,
    tip: &'static str,
    problems: bool,
    image: Option<Arc<RenderImage>>,
    timer: Option<Task<()>>,
}

impl Connecting {
    pub(crate) fn new(
        session: Entity<Session>,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) -> Self {
        cx.observe_in(&session, window, |view, _, window, cx| {
            view.follow(window, cx)
        })
        .detach();
        let mut view = Self {
            session,
            shown: false,
            painted: false,
            turns: 0,
            tip: tip::pick(),
            problems: false,
            image: None,
            timer: None,
        };
        view.follow(window, cx);
        view
    }

    fn follow(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        let state = self.session.read(cx).state();
        let wanted = state.discord_connecting && !state.preview;
        if wanted == self.shown {
            return;
        }
        self.shown = wanted;
        self.turns += 1;
        self.problems = false;
        if wanted {
            self.painted = true;
            self.tip = tip::pick();
            self.image = self.image.take().or_else(spinner::decode);
        }
        let wait = if wanted { PROBLEMS_AFTER } else { FADE };
        self.timer = Some(cx.spawn_in(window, async move |view, cx| {
            cx.background_executor().timer(wait).await;
            let _ = view.update_in(cx, |view, window, cx| view.settle(window, cx));
        }));
        cx.notify();
    }

    fn settle(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        if self.shown {
            self.problems = true;
        } else {
            self.painted = false;
            if let Some(image) = self.image.take() {
                cx.drop_image(image, Some(window));
            }
        }
        cx.notify();
    }
}

impl Render for Connecting {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        if !self.painted {
            return div().into_any_element();
        }
        let content = div()
            .flex()
            .flex_col()
            .items_center()
            .children(self.image.clone().map(spinner::spinner))
            .child(tip::tip(self.tip, cx));
        let screen = ground(cx, Level::Lower, theme(cx).rail)
            .id("connecting")
            .occlude()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .overflow_hidden()
            .on_mouse_move(|event, window, _| {
                if event.pressed_button == Some(MouseButton::Left) {
                    window.start_window_move();
                }
            })
            .on_mouse_down(MouseButton::Right, |event, window, _| {
                window.show_window_menu(event.position);
            })
            .child(content)
            .children(self.problems.then(|| problems(cx)));
        if self.turns == 1 {
            return screen.into_any_element();
        }
        let (from, to) = if self.shown { (0.0, 1.0) } else { (1.0, 0.0) };
        screen
            .with_animation(
                ("connecting-fade", self.turns),
                Animation::new(FADE).with_easing(ease_out_quint()),
                move |screen, done| screen.opacity(from + (to - from) * done),
            )
            .into_any_element()
    }
}
