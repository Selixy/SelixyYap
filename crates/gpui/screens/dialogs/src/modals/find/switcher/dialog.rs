use gpui::{
    App, Context, Entity, FontWeight, IntoElement, ParentElement, ScrollHandle, Styled, Window,
    div, px,
};
use selixyyap_chat::Surface;
use selixyyap_core::{
    application::{Action, Application},
    i18n::tr,
};
use selixyyap_gpui_kit::{Decor, Scroller, TextInput, color, metrics, theme};
use selixyyap_gpui_session::Session;

use super::{Switcher, list::rows};
use crate::common::{Answer, Dialog, FieldShape, Host, Sheet, field, note};

const LIST_MOST: f32 = 296.0;
const LIST_LEAST: f32 = 40.0;
const AROUND_LIST: f32 = 192.0;
const LAYER: usize = 3;
const TITLE_RISE: f32 = 28.0;

impl Dialog for Switcher {
    type Key = ();

    const LAYER: usize = LAYER;

    fn key(app: &Application) -> Option<()> {
        app.state.switcher.as_ref().map(|_| ())
    }

    fn open(_: &Entity<Session>, _: &mut Window, cx: &mut Context<'_, Host<Self>>) -> Self {
        let input = field(
            (tr("switcher.where_would_you_like_to_go"), FieldShape::Line),
            "",
            |switcher: &mut Self, query| {
                switcher.chosen = 0;
                Some(Action::SearchSwitcher(query))
            },
            cx,
        );
        Self {
            input,
            places: Vec::new(),
            chosen: 0,
            scroll: ScrollHandle::new(),
            made_for: None,
        }
    }

    fn input(&self) -> Option<Entity<TextInput>> {
        Some(self.input.clone())
    }

    fn answer(&mut self, answer: Answer, _: &Application, _: &App) -> Option<Action> {
        match answer {
            Answer::Dismiss => Some(Action::CloseSwitcher),
            Answer::Submit => self.go(),
            Answer::Step(by) => {
                self.step(by);
                None
            }
        }
    }

    fn view(
        &mut self,
        session: &Entity<Session>,
        window: &mut Window,
        cx: &mut Context<'_, Host<Self>>,
    ) -> Sheet {
        let state = &session.read(cx).app().state;
        self.refresh(state);
        let previous = state.switcher.as_ref().is_some_and(String::is_empty);
        let nothing = self.places.is_empty() && !previous;
        let chat = Session::chat(session, Surface::Preview, cx);
        let room = f32::from(window.viewport_size().height) - AROUND_LIST;
        let list = Scroller::new("switcher-list")
            .track(&self.scroll)
            .max_h(px(room.clamp(LIST_LEAST, LIST_MOST)))
            .children(rows(self, &chat, cx));
        let theme = theme(cx);
        let title = div()
            .absolute()
            .top(px(-TITLE_RISE))
            .w_full()
            .text_center()
            .text_size(px(metrics::TEXT_SIZE))
            .line_height(px(metrics::NAV_LINE_HEIGHT))
            .font_weight(FontWeight::BOLD)
            .child(tr("switcher.search_servers_channels_or_dms"))
            .into_any_element();
        let section = div()
            .px(px(metrics::SPACE_XS))
            .text_size(px(metrics::SMALL_TEXT_SIZE))
            .line_height(px(metrics::SMALL_LINE_HEIGHT))
            .font_weight(FontWeight::MEDIUM)
            .text_color(color(theme.secondary))
            .child(tr("switcher.previous_channels"));
        let tip = div()
            .flex()
            .flex_wrap()
            .gap(px(metrics::SPACE_XXS))
            .text_size(px(metrics::TIME_TEXT_SIZE))
            .line_height(px(metrics::TINY_LINE_HEIGHT))
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(color(theme.live))
                    .child(tr("switcher.pro_tip")),
            )
            .child(tr("switcher.pro_tip_body"))
            .child(
                div()
                    .text_color(color(theme.link))
                    .child(tr("switcher.learn_more")),
            );
        Sheet::new("quick-switcher")
            .palette()
            .decorate(move |_, _| Decor {
                back: Vec::new(),
                front: vec![title],
            })
            .child(self.input.clone())
            .children((previous && !self.places.is_empty()).then_some(section))
            .child(list)
            .children(nothing.then(|| note(tr("switcher.nothing_goes_by_that_name"), cx)))
            .child(tip)
    }
}
